// SPDX-License-Identifier: Apache-2.0
//! Local bookmarks and status for game hosts, ported from Online/host_directory.cpp.
//! This UI service intentionally uses wall time and OS DNS outside the simulation.
//! DNS workers never touch game handles. All transport callbacks are synchronous
//! on the thread driving the directory.
use serde_json::{Value as J, json};
use std::{
    collections::VecDeque,
    fs::File,
    io::{self, Read},
    net::{IpAddr, SocketAddr, ToSocketAddrs},
    path::{Path, PathBuf},
    sync::{Arc, Mutex, OnceLock, Weak, mpsc},
    thread,
    time::{Duration, Instant},
};

const MAX_HOSTS: usize = 128;
const MAX_BYTES: usize = 131072;
const PARALLEL: usize = 6;
const LOOKUP_LIMIT: Duration = Duration::from_secs(6);
const STATUS_LIMIT: Duration = Duration::from_secs(3);
const REFRESH: Duration = Duration::from_secs(20);

#[derive(Debug, Clone)]
struct Endpoint {
    host: String,
    port: u16,
}
impl Endpoint {
    fn parse(input: &str, default: u16) -> Option<Self> {
        let raw = input.trim_matches([' ', '\t']);
        if raw.is_empty() || raw.len() > 260 {
            return None;
        }
        let (host, port) = if let Some(rest) = raw.strip_prefix('[') {
            let (host, tail) = rest.split_once(']')?;
            if !host.contains(':') {
                return None;
            }
            (
                host,
                if tail.is_empty() {
                    None
                } else {
                    Some(tail.strip_prefix(':')?)
                },
            )
        } else if raw.matches(':').count() == 1 {
            let (host, port) = raw.split_once(':')?;
            (host, Some(port))
        } else {
            (raw, None)
        };
        if host.is_empty()
            || host.len() > 253
            || !host
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b".-_:".contains(&c))
        {
            return None;
        }
        let port = match port {
            Some(s) if s.len() <= 5 && s.bytes().all(|b| b.is_ascii_digit()) => {
                s.parse::<u16>().ok()?
            }
            None => default,
            _ => return None,
        };
        if port == 0 {
            return None;
        }
        let host = match host.parse::<IpAddr>() {
            Ok(ip) => ip.to_string(),
            Err(_) if host.contains(':') => return None,
            Err(_) => host.to_ascii_lowercase(),
        };
        Some(Self { host, port })
    }

    fn address(&self) -> String {
        if self.host.contains(':') {
            format!("[{}]:{}", self.host, self.port)
        } else {
            format!("{}:{}", self.host, self.port)
        }
    }
}

fn resolve_order(addresses: impl IntoIterator<Item = SocketAddr>) -> Vec<String> {
    let (mut v4, mut v6) = (VecDeque::new(), VecDeque::new());
    for ip in addresses {
        let family = if ip.is_ipv4() { &mut v4 } else { &mut v6 };
        if !family.contains(&ip) {
            family.push_back(ip);
        }
    }
    let mut result = Vec::with_capacity(v4.len() + v6.len());
    while !v4.is_empty() || !v6.is_empty() {
        for list in [&mut v4, &mut v6] {
            if let Some(addr) = list.pop_front() {
                result.push(addr.to_string());
            }
        }
    }
    result
}

type Lookup = Arc<OnceLock<Vec<String>>>;
type Job = (Endpoint, Weak<OnceLock<Vec<String>>>);

struct Pool {
    queue: Option<mpsc::Sender<Job>>,
    workers: Vec<thread::JoinHandle<()>>,
}

impl Pool {
    fn new() -> Self {
        let (send, recv) = mpsc::channel::<Job>();
        let queue = Arc::new(Mutex::new(recv));
        let mut workers = Vec::new();
        for i in 0..3 {
            let worker = queue.clone();
            let run = move || loop {
                let job = worker.lock().unwrap_or_else(|e| e.into_inner()).recv();
                let Ok((endpoint, lookup)) = job else {
                    break;
                };
                // Cancelled lookups waiting on the queue cost no DNS traffic.
                let Some(result) = lookup.upgrade() else {
                    continue;
                };
                let addresses = (endpoint.host.as_str(), endpoint.port)
                    .to_socket_addrs()
                    .map(resolve_order)
                    .unwrap_or_default();
                let _ = result.set(addresses);
            };
            if let Ok(t) = thread::Builder::new()
                .name(format!("host-lookup-{i}"))
                .spawn(run)
            {
                workers.push(t);
            }
        }
        Self {
            queue: Some(send),
            workers,
        }
    }
}
impl Drop for Pool {
    fn drop(&mut self) {
        self.queue.take();
        for thread in self.workers.drain(..) {
            let _ = thread.join();
        }
    }
}

#[derive(Default)]
struct Resolver(OnceLock<Pool>);
impl Resolver {
    fn start(&self, endpoint: Option<Endpoint>) -> Lookup {
        let result = Lookup::default();
        let ready = match endpoint {
            None => Vec::new(),
            Some(e) if e.host.parse::<IpAddr>().is_ok() => vec![e.address()],
            Some(e) => {
                let pool = self.0.get_or_init(Pool::new);
                if let Some(tx) = &pool.queue
                    && tx.send((e, Arc::downgrade(&result))).is_ok()
                {
                    return result;
                }
                Vec::new()
            }
        };
        let _ = result.set(ready);
        result
    }
}

#[derive(Clone, Default)]
struct Entry {
    name: String,
    address: String,
    status: J,
    lookup: Option<Lookup>,
    candidates: VecDeque<String>,
    probe: u32,
    started: Duration,
    next: Duration,
}
impl Entry {
    fn active(&self) -> bool {
        self.lookup.is_some() || self.probe != 0 || !self.candidates.is_empty()
    }

    fn update(&mut self, net: &mut impl Network, now: Duration) {
        if !self.active() {
            return;
        }
        if let Some(job) = self.lookup.as_ref() {
            if let Some(addresses) = job.get() {
                self.candidates.extend(addresses.iter().cloned());
            } else if now - self.started < LOOKUP_LIMIT {
                return;
            }
            self.lookup = None;
        }
        while self.probe == 0 {
            let Some(address) = self.candidates.pop_front() else {
                break;
            };
            self.probe = net.begin(&address);
            self.started = now;
        }
        let mut reply = json!({});
        if self.probe != 0 {
            let elapsed = now - self.started;
            let result = net.poll(self.probe, &mut reply);
            if result == 0 && elapsed < STATUS_LIMIT {
                return;
            }
            if result > 0 && reply.get("ping").is_none() {
                reply["ping"] = json!(elapsed.as_millis() as u64);
                reply["estimated_ping"] = json!(true);
            }
            net.close(self.probe);
            self.probe = 0;
            if result < 1 && !self.candidates.is_empty() {
                return;
            }
        }
        if reply.get("state").is_none() {
            reply["state"] = json!("offline");
        }
        self.status = reply;
        self.candidates.clear();
        self.next = now + REFRESH;
    }
}

pub(super) trait Network {
    fn init(&mut self);
    fn update(&mut self);
    fn dispose(&mut self);
    fn begin(&mut self, address: &str) -> u32;
    fn poll(&mut self, id: u32, reply: &mut J) -> i32;
    fn close(&mut self, id: u32);
}

#[derive(Default)]
struct Directory {
    hosts: Vec<Entry>,
    retired: Vec<u32>,
    readonly: bool,
    browsing: bool,
    transport: bool,
    port: u16,
    path: PathBuf,
}

fn load(path: &Path, port: u16) -> io::Result<Vec<Entry>> {
    let mut bytes = Vec::new();
    File::open(path)?
        .take(MAX_BYTES as u64)
        .read_to_end(&mut bytes)?;
    if bytes.len() >= MAX_BYTES {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let rows: Vec<J> = serde_json::from_slice(&bytes)?;
    if rows.len() > MAX_HOSTS {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(rows
        .into_iter()
        .filter_map(|row| {
            let address = Endpoint::parse(row["address"].as_str()?, port)?.address();
            Some(Entry {
                name: row["name"].as_str()?.to_owned(),
                address,
                ..Entry::default()
            })
        })
        .collect())
}

impl Directory {
    fn open(root: &Path, port: u16) -> Self {
        let path = root.join("Data/saved_hosts.json");
        let mut dir = Self {
            port,
            path,
            ..Self::default()
        };
        match load(&dir.path, port) {
            Ok(hosts) => dir.hosts = hosts,
            Err(e) => dir.readonly = e.kind() != io::ErrorKind::NotFound,
        }
        dir
    }

    fn store(&mut self, hosts: Vec<Entry>, retire: u32) -> io::Result<()> {
        if self.readonly {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        let rows = hosts
            .iter()
            .map(|h| json!({"name":h.name,"address":h.address}))
            .collect::<Vec<_>>();
        let mut data = serde_json::to_vec(&rows)?;
        data.push(b'\n');
        if data.len() >= MAX_BYTES {
            return Err(io::ErrorKind::InvalidData.into());
        }
        crate::save_io::replace(&self.path, &data)?;
        self.hosts = hosts;
        if retire != 0 {
            self.retired.push(retire);
        }
        Ok(())
    }

    fn save(
        &mut self,
        previous: &str,
        name: &str,
        address: &str,
        remember: bool,
    ) -> Result<(), &'static str> {
        let address = Endpoint::parse(address, self.port)
            .ok_or("Enter a hostname or IP address and a valid optional port.")?
            .address();
        if name.len() > 96 || name.bytes().any(|c| c.is_ascii_control()) {
            return Err("Choose a shorter host name without control characters.");
        }
        let existing = self.hosts.iter().position(|e| e.address == address);
        if remember && existing.is_some() {
            return Ok(());
        }
        let index = if previous.is_empty() {
            existing.unwrap_or(self.hosts.len())
        } else {
            self.hosts
                .iter()
                .position(|e| e.address == previous)
                .ok_or("This host entry has changed.")?
        };
        if existing.is_some_and(|i| i != index) {
            return Err("That address is already saved.");
        }
        if index >= MAX_HOSTS {
            return Err("The host list is full.");
        }
        let mut next = self.hosts.clone();
        if index == next.len() {
            next.push(Entry::default());
        }
        let row = &mut next[index];
        let mut retire = 0;
        if row.address != address {
            retire = row.probe;
            *row = Entry {
                address,
                ..Entry::default()
            };
        }
        row.name = if name.is_empty() {
            row.address.clone()
        } else {
            name.to_owned()
        };
        self.store(next, retire)
            .map_err(|_| "Could not save the host list.")
    }

    fn remove(&mut self, address: &str) -> bool {
        let Some(index) = self.hosts.iter().position(|e| e.address == address) else {
            return false;
        };
        let mut next = self.hosts.clone();
        let old = next.remove(index);
        self.store(next, old.probe).is_ok()
    }

    fn view(&self) -> Vec<u8> {
        let rows = self
            .hosts
            .iter()
            .map(|e| {
                let mut row = e.status.clone();
                row["name"] = json!(e.name);
                row["address"] = json!(e.address);
                if row.get("state").is_none() {
                    row["state"] = json!("checking");
                }
                row
            })
            .collect::<Vec<_>>();
        let mut bytes = serde_json::to_vec(&rows).unwrap_or_default();
        bytes.push(b'\n');
        bytes
    }

    fn refresh(&mut self) {
        self.browsing = true;
        for host in &mut self.hosts {
            if host.lookup.is_none() && host.probe == 0 {
                host.next = Duration::ZERO;
            }
        }
    }

    fn close(&mut self, net: &mut impl Network) {
        self.browsing = false;
        for host in &mut self.hosts {
            if host.probe != 0 {
                self.retired.push(host.probe);
            }
            host.probe = 0;
            host.lookup = None;
            host.candidates.clear();
            host.next = Duration::ZERO;
        }
        for id in self.retired.drain(..) {
            net.close(id);
        }
        if self.transport {
            net.dispose();
            self.transport = false;
        }
    }

    fn update(&mut self, net: &mut impl Network, resolver: &Resolver, now: Duration) {
        if !self.browsing {
            return;
        }
        for id in self.retired.drain(..) {
            net.close(id);
        }
        if self.hosts.is_empty() {
            return;
        }
        if !self.transport {
            net.init();
            self.transport = true;
        }
        net.update();
        let mut due = Vec::new();
        let mut active = 0;
        for host in &mut self.hosts {
            if host.active() {
                active += 1;
            } else if host.next <= now {
                due.push(host);
            }
        }
        // A stable oldest-first schedule keeps slow lookups from starving later rows.
        due.sort_by_key(|h| h.next);
        for host in due.into_iter().take(PARALLEL.saturating_sub(active)) {
            host.lookup = Some(resolver.start(Endpoint::parse(&host.address, self.port)));
            host.started = now;
        }
        for host in &mut self.hosts {
            host.update(net, now);
        }
    }
}

pub(super) struct Browser {
    dir: Mutex<Directory>,
    dns: Resolver,
    start: Instant,
    port: u16,
}

impl Browser {
    pub(super) fn open(root: &Path, port: u16) -> Self {
        let dir = if root.as_os_str().is_empty() {
            Directory {
                readonly: true,
                port,
                ..Directory::default()
            }
        } else {
            Directory::open(root, port)
        };
        Self {
            dir: Mutex::new(dir),
            dns: Resolver::default(),
            start: Instant::now(),
            port,
        }
    }
    fn lock(&self) -> std::sync::MutexGuard<'_, Directory> {
        self.dir.lock().unwrap_or_else(|e| e.into_inner())
    }
    pub(super) fn save(
        &self,
        old: &str,
        label: &str,
        address: &str,
        remember: bool,
    ) -> Result<(), &'static str> {
        self.lock().save(old, label, address, remember)
    }
    pub(super) fn remove(&self, address: &str) -> bool {
        self.lock().remove(address)
    }
    pub(super) fn view(&self) -> Vec<u8> {
        self.lock().view()
    }
    pub(super) fn refresh(&self) {
        self.lock().refresh();
    }
    pub(super) fn close(&self, net: &mut impl Network) {
        self.lock().close(net);
    }
    pub(super) fn update(&self, net: &mut impl Network) {
        self.lock().update(net, &self.dns, self.start.elapsed());
    }
    pub(super) fn resolve(&self, owner: usize, input: &str) {
        let lookup = self.dns.start(Endpoint::parse(input, self.port));
        self::begin(owner, lookup);
    }
}

use std::collections::BTreeMap;

// Only the engine thread takes a result or cancels the attempt. DNS
// workers own weak references to its result, never a pointer to a session.
// Every owner has at most one attempt. Its DNS answers and untried routes
// are retired together even if the transport never started.
enum Attempt {
    Resolving(Lookup),
    Fallback(VecDeque<String>),
}
static DIRECT: Mutex<BTreeMap<usize, Attempt>> = Mutex::new(BTreeMap::new());
fn attempts() -> std::sync::MutexGuard<'static, BTreeMap<usize, Attempt>> {
    DIRECT.lock().unwrap_or_else(|e| e.into_inner())
}
fn begin(owner: usize, lookup: Lookup) {
    attempts().insert(owner, Attempt::Resolving(lookup));
}
pub(crate) fn cancel(owner: usize) {
    attempts().remove(&owner);
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Route {
    Idle,
    Connect { address: String, more: bool },
    Failed,
}

pub(crate) fn next(owner: usize, retry: bool) -> Route {
    let mut state = attempts();
    let Some(job) = state.get_mut(&owner) else {
        return Route::Idle;
    };
    if let Attempt::Resolving(lookup) = job {
        let Some(addresses) = lookup.get() else {
            return Route::Idle;
        };
        *job = Attempt::Fallback(addresses.iter().cloned().collect());
    } else if !retry {
        return Route::Idle;
    }
    let Attempt::Fallback(routes) = job else {
        unreachable!()
    };
    let candidate = routes.pop_front();
    let more = !routes.is_empty();
    if !more {
        state.remove(&owner);
    }
    match candidate {
        Some(address) => Route::Connect { address, more },
        None => Route::Failed,
    }
}

#[cfg(test)]
mod direct_tests {
    use super::*;
    #[test]
    fn an_old_resolution_cannot_replace_a_new_attempt_or_survive_a_cancel() {
        let owner = 1;
        let stale = Lookup::default();
        let newer = Lookup::default();
        begin(owner, stale.clone());
        assert_eq!(next(owner, false), Route::Idle);
        begin(owner, newer.clone());
        stale.set(vec!["127.0.0.1:1".into()]).unwrap();
        assert_eq!(next(owner, false), Route::Idle);
        cancel(owner);
        newer.set(vec!["127.0.0.1:2".into()]).unwrap();
        assert_eq!(next(owner, true), Route::Idle);
    }
    #[test]
    fn fallbacks_only_advance_on_failure_and_empty_dns_results_fail_once() {
        let owner = 2;
        let job = Lookup::default();
        job.set(vec!["[::1]:42".into(), "127.0.0.1:42".into()])
            .unwrap();
        begin(owner, job);
        assert_eq!(
            next(owner, false),
            Route::Connect {
                address: "[::1]:42".into(),
                more: true
            }
        );
        assert_eq!(next(owner, false), Route::Idle);
        assert_eq!(
            next(owner, true),
            Route::Connect {
                address: "127.0.0.1:42".into(),
                more: false
            }
        );
        assert_eq!(next(owner, true), Route::Idle);
        let empty = Lookup::default();
        empty.set(vec![]).unwrap();
        begin(owner, empty);
        assert_eq!(next(owner, false), Route::Failed);
        assert_eq!(next(owner, false), Route::Idle);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    #[derive(Default)]
    struct Mock {
        started: Vec<String>,
        closed: Vec<u32>,
        live: bool,
        reply: i32,
    }
    impl Network for Mock {
        fn init(&mut self) {
            assert!(!self.live);
            self.live = true;
        }
        fn update(&mut self) {
            assert!(self.live);
        }
        fn dispose(&mut self) {
            assert!(self.live);
            self.live = false;
        }
        fn begin(&mut self, address: &str) -> u32 {
            self.started.push(address.into());
            self.started.len() as u32
        }
        fn poll(&mut self, _id: u32, reply: &mut J) -> i32 {
            if self.reply > 0 {
                *reply = json!({"state":"online","players":3});
            }
            self.reply
        }
        fn close(&mut self, id: u32) {
            self.closed.push(id);
        }
    }
    #[test]
    fn canonical_endpoints_and_bad_ports() {
        for (input, want) in [
            ("  EXample.org\t", "example.org:42"),
            ("127.0.0.1:009", "127.0.0.1:9"),
            ("[::1]:500", "[::1]:500"),
            ("2001:0db8::a", "[2001:db8::a]:42"),
        ] {
            assert_eq!(Endpoint::parse(input, 42).unwrap().address(), want);
        }
        for bad in [
            "",
            "[]",
            "[localhost]",
            "[::1]x",
            "host:",
            "host:-1",
            "host:65536",
            "host:0",
            "host:000001",
            "a b",
            "user@host",
            "host/foo",
            "host\0name",
        ] {
            assert!(Endpoint::parse(bad, 42).is_none(), "{bad}");
        }
    }
    #[test]
    fn numeric_immediate_and_dual_stack_order() {
        let resolver = Resolver::default();
        let job = resolver.start(Endpoint::parse("[::1]", 42));
        assert_eq!(job.get().unwrap(), &["[::1]:42"]);
        assert!(resolver.0.get().is_none());
        let input = ["[::1]:1", "127.0.0.1:1", "[::1]:1", "127.0.0.2:1"];
        assert_eq!(
            resolve_order(input.map(|s| s.parse().unwrap())),
            ["127.0.0.1:1", "[::1]:1", "127.0.0.2:1"]
        );
    }
    #[test]
    fn refresh_fairness_and_close() {
        let mut dir = Directory::default();
        let mut net = Mock::default();
        let dns = Resolver::default();
        for id in 1..=8 {
            dir.hosts.push(Entry {
                address: format!("127.0.0.1:{id}"),
                ..Entry::default()
            });
        }
        dir.refresh();
        dir.update(&mut net, &dns, Duration::ZERO);
        assert_eq!(net.started.len(), 6);
        dir.update(&mut net, &dns, STATUS_LIMIT);
        assert_eq!(net.closed.len(), 6);
        assert_eq!(dir.hosts[0].status["state"], "offline");
        dir.update(&mut net, &dns, STATUS_LIMIT);
        assert_eq!(net.started.len(), 8);
        net.reply = 1;
        dir.update(&mut net, &dns, STATUS_LIMIT + Duration::from_millis(39));
        assert_eq!(dir.hosts[7].status["ping"], 39);
        assert_eq!(dir.hosts[7].status["estimated_ping"], true);
        net.reply = 0;
        dir.update(&mut net, &dns, STATUS_LIMIT + REFRESH);
        assert_eq!(net.started.len(), 14);
        dir.close(&mut net);
        assert_eq!(net.closed.len(), 14);
        assert!(!net.live);
        assert!(!dir.hosts.iter().any(Entry::active));
    }
    #[test]
    fn alternatives_and_lookup_timeout() {
        let mut host = Entry {
            candidates: VecDeque::from(["first".into(), "second".into()]),
            ..Entry::default()
        };
        let mut net = Mock {
            reply: -1,
            ..Mock::default()
        };
        host.update(&mut net, Duration::ZERO);
        assert!(host.active());
        net.reply = 1;
        host.update(&mut net, Duration::from_millis(1));
        assert_eq!(net.started, ["first", "second"]);
        assert_eq!(host.status["players"], 3);
        host.lookup = Some(Lookup::default());
        host.update(&mut net, LOOKUP_LIMIT + Duration::from_secs(1));
        assert_eq!(host.status["state"], "offline");
    }
    #[test]
    fn bookmark_replacement_and_corrupt_file() {
        let root = std::env::temp_dir().join(format!(
            "lich-hosts-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&root).unwrap();
        let mut dir = Directory::open(&root, 70);
        dir.save("", "Game", "Host", false).unwrap();
        dir.save("", "", "host:70", true).unwrap();
        assert_eq!(dir.hosts[0].name, "Game");
        dir.save("", "", "other", false).unwrap();
        assert!(dir.save("host:70", "Other", "other", false).is_err());
        assert!(dir.save("missing", "name", "third", false).is_err());
        dir.hosts[0].probe = 31;
        dir.save("host:70", "Changed", "different", false).unwrap();
        assert_eq!(dir.retired, [31]);
        assert!(dir.remove("other:70"));
        let reopened = Directory::open(&root, 70);
        assert_eq!(dir.view(), reopened.view());
        fs::write(&dir.path, b"broken").unwrap();
        let mut bad = Directory::open(&root, 70);
        assert!(bad.save("", "", "host", false).is_err());
        assert_eq!(fs::read(&bad.path).unwrap(), b"broken");
        fs::remove_dir_all(root).unwrap();
    }
}
