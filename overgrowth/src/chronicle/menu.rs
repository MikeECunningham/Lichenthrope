//! Front-end command connections. All engine calls stay on the menu thread.
//! A worker handles addresses, admission and the invitation, then another
//! compares mounted data and starts the reliable command transport.
mod party;
use super::{
    Header,
    environment::{Environment, Scan},
    invite::Invite,
    link::{Attempt, Link, Options},
};
use crate::host_abi::Text;
pub(crate) use party::frame;
use std::{
    cell::RefCell,
    sync::Arc,
    thread::{Builder, JoinHandle},
};

pub(super) struct Ready {
    pub link: Link,
    pub header: Header,
    pub environment: Environment,
    pub count: usize,
    pub prediction: u8,
}
type Stage<T> = JoinHandle<Result<T, String>>;
type Negotiated = (Link, Header);
enum Work {
    Admission(Stage<Negotiated>),
    Content(Stage<Ready>),
    Finished,
}
struct Pending {
    work: Work,
    attempt: Arc<Attempt>,
    peers: Option<u8>,
    prediction: u8,
}

fn worker<T: Send + 'static>(
    f: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<Stage<T>, String> {
    Builder::new()
        .name("Lichenthrope lobby".into())
        .spawn(f)
        .map_err(|e| e.to_string())
}

fn number(s: &str) -> Result<u8, String> {
    s.parse().map_err(|_| "Expected a whole number.".into())
}

impl Pending {
    fn start(operation: &str, args: &str) -> Result<Self, String> {
        if !super::active() || super::streaming() {
            return Err("Return to the menu before starting a new connection.".into());
        }
        let fields: Vec<_> = args.split('\n').collect();
        let mut options = Options::default();
        let (draft, code) = match (operation, fields.as_slice()) {
            ("host", [map, port, peers, delay, prediction, code]) => {
                let port = port
                    .parse::<u16>()
                    .ok()
                    .filter(|p| *p >= 1024)
                    .ok_or("Choose a port from 1024 to 65535.")?;
                let (draft, local) = Invite::from_menu(map)?;
                options.host = Some(format!("0.0.0.0:{port}"));
                options.seats = Some(local);
                options.peers = Some(number(peers)?);
                options.delay = Some(number(delay)?);
                options.prediction = Some(number(prediction)?);
                (Some(super::resume::Offer::Start(Box::new(draft))), *code)
            }
            ("continue", [index, port, peers, seats, delay, prediction, code]) => {
                if !super::library::ready_to_join() {
                    return Err("Leave the current session before resuming another.".into());
                }
                let point = super::library::party(index.parse().map_err(|_| "Choose a replay.")?)?;
                let port = port
                    .parse::<u16>()
                    .ok()
                    .filter(|p| *p >= 1024)
                    .ok_or("Choose a port from 1024 to 65535.")?;
                let (seats, peers) = (number(seats)?, number(peers)?);
                if u32::from(seats) + u32::from(peers) > point.players
                    || u32::from(seats) + 16 * u32::from(peers) < point.players
                {
                    return Err(format!(
                        "Choose computers for {} players in total.",
                        point.players
                    ));
                }
                options.host = Some(format!("0.0.0.0:{port}"));
                options.seats = Some(seats);
                options.peers = Some(peers);
                options.delay = Some(number(delay)?);
                options.prediction = Some(number(prediction)?);
                (Some(super::resume::Offer::Continue(point)), *code)
            }
            ("join", [address, local, prediction, code]) => {
                if !super::library::ready_to_join() {
                    return Err("Leave the current session before joining another.".into());
                }
                let address = address.trim();
                if address.is_empty()
                    || address.len() > 255
                    || address.chars().any(char::is_whitespace)
                {
                    return Err("Enter a host name or IP address.".into());
                }
                options.join = Some(if address.parse::<std::net::Ipv6Addr>().is_ok() {
                    format!("[{address}]:57123")
                } else if address.contains(':') {
                    address.to_owned()
                } else {
                    format!("{address}:57123")
                });
                options.seats = Some(number(local)?);
                options.prediction = Some(number(prediction)?);
                (None, *code)
            }
            _ => return Err("Check the connection settings.".into()),
        };
        options.validate()?;
        let secret = code.trim().to_owned();
        let peers = options.peers;
        let prediction = options.prediction.unwrap_or(8);
        let attempt = Arc::new(Attempt::default());
        let ticket = Arc::clone(&attempt);
        let root = super::library::root();
        let work = Work::Admission(worker(move || {
            Link::invite(options, &secret, draft, &root, &ticket)
        })?);
        Ok(Self {
            work,
            attempt,
            peers,
            prediction,
        })
    }

    fn message(&self) -> String {
        match &self.work {
            Work::Admission(_) => match self.peers {
                Some(n) => format!(
                    "Waiting for guests    {} / {n} computers connected",
                    self.attempt.admitted()
                ),
                None => "Connecting to the host...".into(),
            },
            Work::Finished => String::new(),
            Work::Content(_) => "Checking map, mods and gameplay data...".into(),
        }
    }
    fn advance(&mut self) -> Result<Option<Ready>, String> {
        let panicked = "Unable to complete the connection.";
        match std::mem::replace(&mut self.work, Work::Finished) {
            Work::Admission(task) => {
                let (mut link, header) = task.join().map_err(|_| panicked)??;
                let scan = Scan::collect(&header.level)?;
                let prediction = self.prediction;
                let ticket = Arc::clone(&self.attempt);
                self.work = Work::Content(worker(move || {
                    let (mut environment, count) = scan.finish()?;
                    ticket.check()?;
                    if let Some(recorded) = &header.environment {
                        environment.compare(recorded)?;
                        // A new connection still has to announce its controllers'
                        // preferences. They take effect only on its arrival tick.
                        if !link.catching_up() {
                            environment = recorded.clone();
                        }
                    }
                    link.environment(&mut environment)?;
                    if header
                        .environment
                        .as_ref()
                        .is_some_and(|e| e != &environment)
                    {
                        return Err("The recorded gameplay rules must match for every seat.".into());
                    }
                    ticket.check()?;
                    Ok(Ready {
                        link,
                        header,
                        environment,
                        count,
                        prediction,
                    })
                })?);
                Ok(None)
            }
            Work::Content(task) => Ok(Some(task.join().map_err(|_| panicked)??)),
            Work::Finished => Err(panicked.to_owned()),
        }
    }

    fn done(&self) -> bool {
        match &self.work {
            Work::Admission(h) => h.is_finished(),
            Work::Content(h) => h.is_finished(),
            Work::Finished => true,
        }
    }
}

#[derive(Default)]
struct Menu {
    host: bool,
    pending: Option<Pending>,
    notice: String,
    result: String,
}

thread_local! {
    static MENU:RefCell<Menu>=RefCell::new(Menu::default());
}
pub(super) fn disconnected() {
    MENU.with_borrow_mut(|menu| {
        menu.result = "Command Link ended because a connection was lost.".into();
    });
}
impl Menu {
    fn cancel(&mut self) {
        if let Some(job) = self.pending.take() {
            job.attempt.cancel()
        }
        self.notice.clear()
    }
    fn poll(&mut self) -> Result<String, String> {
        if self.pending.as_ref().is_none_or(|p| !p.done()) {
            return Ok(String::new());
        }
        let mut job = self.pending.take().unwrap();
        if let Some(ready) = job.advance()? {
            return super::library::connect(ready);
        }
        self.pending = Some(job);
        Ok(String::new())
    }

    fn action(&mut self, kind: &str, value: &str) -> Result<String, String> {
        if let Some(operation) = kind.strip_prefix("replay_") {
            return Ok(super::watch::action(operation, value));
        }
        match kind {
            "choose_map" if self.host => {
                lichenthrope_game::timeline::prepare_launcher(value);
                Ok(String::new())
            }
            "chosen_map" if self.host => Ok(lichenthrope_game::timeline::resume_launcher(value)),
            "role" => {
                match value {
                    "ordinary" => {
                        self.host = false;
                        lichenthrope_game::timeline::prepare_launcher("");
                    }
                    "host" => self.host = true,
                    _ => (),
                }
                Ok(if self.host { "host" } else { "" }.into())
            }
            "result" => Ok(std::mem::take(&mut self.result)),
            "session" => Ok(super::SESSION.with(|cell| {
                let Ok(session) = cell.try_borrow() else {
                    return String::new();
                };
                match session.as_ref().and_then(|s| s.link.as_ref()) {
                    Some(link) if link.local_base == 0 => "host",
                    Some(_) => "guest",
                    None => "",
                }
                .into()
            })),
            "lobby_match" => Ok(if lichenthrope_game::screening::playing() {
                "1"
            } else {
                "0"
            }
            .into()),
            "late_join" => Ok(super::SESSION.with(|cell| {
                let Ok(session) = cell.try_borrow() else {
                    return String::new();
                };
                let Some(s) = session.as_ref() else {
                    return String::new();
                };
                if s.first_mismatch.is_some()
                    || s.writer.is_none()
                    || s.reader.is_some()
                    || !s.link.as_ref().is_some_and(|l| l.local_base == 0)
                {
                    return String::new();
                }
                let change = match value {
                    "open" => Some(true),
                    "close" => Some(false),
                    _ => None,
                };
                // SAFETY: host menu action on the owner thread. Only the
                // dormant lobby changes. No simulation state is mutated.
                match unsafe { lichenthrope_game::screening::admission(change) } {
                    Some(true) => "1",
                    Some(false) => "0",
                    None => "",
                }
                .into()
            })),
            "keep_current" if self.pending.is_none() => {
                super::library::history::keep_current(value)
            }
            "autosaves" | "delete_auto" | "keep_auto" | "saved_run" if self.pending.is_none() => {
                super::library::history::manage(kind, value)
            }
            "party_status" => Ok(party::status()),
            "code" => code(),
            "host" | "join" | "continue" => {
                self.cancel();
                self.pending = Some(Pending::start(kind, value)?);
                Ok("waiting".into())
            }
            "busy" => Ok(if self.pending.is_some() { "yes" } else { "" }.into()),
            "notice" => Ok(self
                .pending
                .as_ref()
                .map_or_else(|| self.notice.clone(), Pending::message)),
            "cancel" => {
                self.cancel();
                Ok(String::new())
            }
            "poll" => self.poll(),
            _ => Err("Unknown connection operation.".into()),
        }
    }
}

fn code() -> Result<String, String> {
    const ALPHABET: &[u8; 32] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let mut entropy = [0u8; 20];
    getrandom::fill(&mut entropy).map_err(|_| "Unable to make an invitation code.")?;
    Ok(entropy
        .into_iter()
        .map(|n| char::from(ALPHABET[usize::from(n & 31)]))
        .collect())
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_link_action(out: *mut Text, kind: &Text, input: &Text) -> *mut Text {
    let result = MENU.with_borrow_mut(|menu| {
        let Ok(kind) = std::str::from_utf8(kind.bytes()) else {
            return String::new();
        };
        let Ok(value) = std::str::from_utf8(input.bytes()) else {
            return String::new();
        };
        if value.len() > 2048 {
            return String::new();
        }
        menu.action(kind, value).unwrap_or_else(|error| {
            menu.cancel();
            menu.notice = error;
            String::new()
        })
    });
    unsafe { Text::create(out, result.as_bytes()) }
}
