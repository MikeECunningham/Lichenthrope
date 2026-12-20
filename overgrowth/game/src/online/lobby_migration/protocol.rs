// SPDX-License-Identifier: Apache-2.0
//! Deliberate host transfer at the pre-game lobby. Reachability is established
//! before the incumbent leaves, and the incumbent moves last. A failed switch
//! returns to the captured roster without admitting unrelated connections.
//!
//! Only protocol state is held under the mutex. Each engine effect executes
//! outside the lock. Stopping multiplayer can synchronously reenter this
//! module, and snapshotting queries the current phase.
use Phase::*;
use serde_json::{Value as J, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{LazyLock, Mutex, MutexGuard},
};

pub(super) const SERVER: u8 = 255;
const PROBE_TIMEOUT: f64 = 20.;
const SWITCH_TIMEOUT: f64 = 25.;
const RECOVERY_TIMEOUT: f64 = 45.;
const RETRY: f64 = 0.5;
const CANCEL: &str = "Host transfer cancelled.";

pub(super) fn text(v: &J) -> &str {
    v.as_str().unwrap_or_default()
}
pub(super) fn flag(v: &J) -> bool {
    v.as_bool().unwrap_or(false)
}
pub(super) fn id(v: &J) -> Option<u32> {
    u32::try_from(v.as_u64()?).ok()
}
pub(super) fn peer(v: &J) -> Option<u8> {
    u8::try_from(v.as_u64()?).ok()
}
fn rows(v: &J) -> &[J] {
    v.as_array().map_or(&[], Vec::as_slice)
}

#[derive(Default, Debug, PartialEq, Eq, Clone, Copy)]
enum Phase {
    #[default]
    Idle,
    CoordinatorInit,
    AwaitListener,
    Checking,
    CandidateReady,
    Probe,
    CandidateCommit,
    ClientCommit,
    OldHostWaiting,
    CandidateHosting,
    ClientJoining,
    RollbackHosting,
    RollbackJoining,
    Complete,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Effect {
    Discover,
    RememberHost,
    Listen,
    Port,
    Submit,
    Broadcast,
    Direct,
    Probe,
    Reply,
    StopProbes,
    Restore,
    Join,
    Stop,
    Admit,
    Invite,
}
#[derive(Debug)]
struct Task(Effect, J);
impl Task {
    fn empty(kind: Effect) -> Self {
        Self(kind, json!({}))
    }
    fn reply(msg: &str) -> Self {
        Self(Effect::Reply, json!({"value":msg}))
    }
    fn direct(peer: u8, message: J) -> Self {
        Self(Effect::Direct, json!({"peer":peer,"message":message}))
    }
}
type Plan = Vec<Task>;
#[derive(Default)]
struct Address {
    ip: String,
    steam: u64,
}
impl Address {
    fn read(row: &J) -> Self {
        Self {
            ip: text(&row["ip"]).into(),
            steam: row["steam"].as_u64().unwrap_or_default(),
        }
    }
    fn join(&self) -> Task {
        Task(Effect::Join, json!({"ip":self.ip,"steam":self.steam}))
    }
}
struct Handoff {
    phase: Phase,
    status: String,
    secret: String,
    snapshot: J,
    join_token: String,
    destination: Address,
    rollback: Address,
    origin: u8,
    candidate: u8,
    target: u32,
    actor: u32,
    original_host: u32,
    tokens: BTreeMap<u8, String>,
    ready: BTreeSet<u8>,
    admitted: BTreeSet<u8>,
    deadline: f64,
    due: f64,
    restarting: bool,
}
impl Default for Handoff {
    fn default() -> Self {
        Self {
            phase: Idle,
            status: String::new(),
            secret: String::new(),
            snapshot: J::Null,
            join_token: String::new(),
            destination: Address::default(),
            rollback: Address::default(),
            origin: SERVER,
            candidate: 0,
            target: 0,
            actor: 0,
            original_host: u32::from(SERVER),
            tokens: BTreeMap::new(),
            ready: BTreeSet::new(),
            admitted: BTreeSet::new(),
            deadline: 0.,
            due: 0.,
            restarting: false,
        }
    }
}

impl Handoff {
    fn busy(&self) -> bool {
        !matches!(self.phase, Idle | Complete)
    }
    fn flags(&self) -> u32 {
        match self.phase {
            Idle => 0,
            Complete => 2,
            Checking | Probe | OldHostWaiting => 1 | 4,
            RollbackJoining => 1 | 8,
            _ => 1,
        }
    }
    fn phase(&mut self, phase: Phase, status: &str) {
        self.phase = phase;
        self.status = status.to_owned();
    }
    fn done(&mut self, status: &str) {
        *self = Self {
            status: status.into(),
            origin: self.origin,
            ..Self::default()
        };
    }
    fn finish(&mut self, status: &str, plan: &mut Plan) {
        self.done(status);
        plan.push(Task::empty(Effect::StopProbes));
    }
    fn message(&self, action: &str) -> J {
        json!({"action":format!("handoff_{action}"),"secret":self.secret})
    }
    fn cancel(&mut self, reason: &str, send: bool, plan: &mut Plan) {
        if send {
            let mut msg = self.message("cancel");
            msg["reason"] = json!(reason);
            plan.push(Task(Effect::Broadcast, msg));
        }
        self.finish(reason, plan);
    }
    fn probe(&self) -> Task {
        Task(
            Effect::Probe,
            json!({"ip":self.destination.ip,"steam":self.destination.steam,"secret":self.secret}),
        )
    }
    fn restore(&self, start: bool) -> Task {
        let candidate = self.phase == CandidateCommit;
        Task(
            Effect::Restore,
            json!({"start":start,"origin":self.origin,"snapshot":self.snapshot,
            "target":if candidate{self.target}else{self.original_host}}),
        )
    }
    fn token_table(v: &J) -> Option<BTreeMap<u8, String>> {
        let mut tokens = BTreeMap::new();
        for row in rows(v) {
            let token = row["token"].as_str()?;
            if token.is_empty() || tokens.insert(peer(&row["peer"])?, token.into()).is_some() {
                return None;
            }
        }
        Some(tokens)
    }
    fn stopped(&mut self, lost: bool, now: f64, plan: &mut Plan) {
        if self.restarting {
            return;
        }
        match self.phase {
            ClientJoining if lost => {
                self.deadline = now;
                self.status = "The new host disconnected; restoring the original lobby...".into();
            }
            RollbackJoining if lost => self.due = now + RETRY,
            _ => self.finish("", plan),
        }
    }
    fn begin(&mut self, a: &J) -> bool {
        if self.busy() || !flag(&a["allowed"]) {
            return false;
        }
        if !flag(&a["supported"]) {
            self.status = "Host transfer needs an online lobby.".into();
            return false;
        }
        *self = Self {
            target: id(&a["target"]).unwrap_or_default(),
            actor: id(&a["actor"]).unwrap_or_default(),
            ..Self::default()
        };
        self.phase(CoordinatorInit, "Preparing host transfer...");
        true
    }
    fn admit(&mut self, a: &J, plan: &mut Plan) -> bool {
        if !flag(&a["hosting"]) || !matches!(self.phase, CandidateHosting | RollbackHosting) {
            return false;
        }
        let (Some(old), Some(new)) = (peer(&a["old"]), peer(&a["new"])) else {
            return false;
        };
        let token = text(&a["token"]);
        if token.is_empty()
            || self.tokens.get(&old).map(String::as_str) != Some(token)
            || !self.admitted.insert(old)
        {
            return false;
        }
        // Reserve this origin before any callback can broadcast a new
        // snapshot. A failed bind releases the reservation for retry.
        plan.push(Task(Effect::Admit, json!({"old":old,"new":new})));
        true
    }
    fn prepare(&mut self, a: &J, m: &J, now: f64, plan: &mut Plan) {
        if self.busy()
            || !flag(&a["waiting"])
            || text(&m["secret"]).len() < 32
            || !m["snapshot"].is_object()
        {
            return;
        }
        let (Some(origin), Some(candidate), Some(target), Some(token)) = (
            peer(&a["origin"]),
            peer(&m["candidate"]),
            id(&m["target"]),
            m["join_token"].as_str(),
        ) else {
            return;
        };
        if token.is_empty() {
            return;
        }
        let tokens = if origin == candidate {
            let Some(table) = Self::token_table(&m["tokens"]) else {
                return;
            };
            if table.get(&candidate).map(String::as_str) != Some(token)
                || !table.contains_key(&SERVER)
            {
                return;
            }
            table
        } else {
            BTreeMap::new()
        };
        *self = Self {
            secret: text(&m["secret"]).into(),
            snapshot: m["snapshot"].clone(),
            original_host: id(&m["snapshot"]["decision_host"]).unwrap_or(255),
            destination: Address::read(m),
            tokens,
            origin,
            candidate,
            target,
            join_token: token.into(),
            ..Self::default()
        };
        plan.push(Task::empty(Effect::RememberHost));
        if origin == candidate {
            self.phase(CandidateReady, "Opening the new host's multiplayer port...");
            self.deadline = now + RECOVERY_TIMEOUT;
            plan.push(Task(
                Effect::Listen,
                json!({"secret":self.secret,"saved_mods":self.snapshot["saved_mods"]}),
            ));
        } else {
            self.phase(Probe, "Checking connection to the new host...");
            self.deadline = now + PROBE_TIMEOUT;
            plan.push(self.probe());
        }
    }
    fn control(&mut self, a: &J, now: f64, plan: &mut Plan) -> bool {
        let m = &a["message"];
        let Some(action) = text(&m["action"]).strip_prefix("handoff_") else {
            return false;
        };
        if !flag(&a["supported"]) {
            return true;
        }
        let Some(from) = peer(&a["from"]) else {
            return true;
        };
        let from_host = flag(&a["client"]) && from == 0;
        if action == "prepare" {
            if from_host {
                self.prepare(a, m, now, plan);
            }
            return true;
        }
        if self.secret.is_empty() || text(&m["secret"]) != self.secret {
            return true;
        }
        match action {
            "cancel" if from_host => self.finish(m["reason"].as_str().unwrap_or(CANCEL), plan),
            "finish" if from_host && self.phase == ClientJoining => {
                self.phase(Complete, "Host transferred.");
                self.due = now + 1.;
            }
            "commit" if from_host && matches!(self.phase, CandidateReady | Probe) => {
                let candidate = self.origin == self.candidate;
                self.phase(
                    if candidate {
                        CandidateCommit
                    } else {
                        ClientCommit
                    },
                    "Moving the lobby to its new host...",
                );
                self.due = if candidate { now } else { now + 0.6 };
                self.deadline = now + SWITCH_TIMEOUT;
            }
            "listener" | "ready"
                if flag(&a["hosting"])
                    && matches!(self.phase, AwaitListener | Checking)
                    && self.tokens.get(&from).map(String::as_str) == Some(text(&m["token"])) =>
            {
                if action == "ready" && self.phase == Checking {
                    self.ready.insert(from);
                }
                if action == "listener" && from == self.candidate && self.phase == AwaitListener {
                    if !flag(&m["ok"]) {
                        let reason = if m["compatible"] == false {
                            "The new host has incompatible save mods."
                        } else {
                            "The new host cannot open its multiplayer port; the original lobby is unchanged."
                        };
                        self.cancel(reason, true, plan);
                    } else {
                        let mut addr = json!({"ip":self.destination.ip});
                        if let Some(port) = id(&m["port"]).and_then(|p| u16::try_from(p).ok()) {
                            addr["port"] = json!(port);
                        }
                        plan.push(Task(Effect::Port, addr));
                    }
                }
            }
            _ => {}
        }
        true
    }
    fn discovered(&mut self, out: &J, now: f64, plan: &mut Plan) {
        if !flag(&out["allowed"]) {
            self.done(CANCEL);
            return;
        }
        let Some(candidate) = peer(&out["candidate"]) else {
            self.done("That player left the lobby.");
            return;
        };
        if !flag(&out["ok"]) {
            self.done("Cannot find the new host's address.");
            return;
        }
        let Some(tokens) = Self::token_table(&out["tokens"]) else {
            self.done(CANCEL);
            return;
        };
        let (Some(coordinator), Some(target)) = (tokens.get(&SERVER), tokens.get(&candidate))
        else {
            self.done(CANCEL);
            return;
        };
        self.secret = text(&out["secret"]).into();
        self.candidate = candidate;
        self.destination = Address::read(out);
        self.snapshot = out["snapshot"].clone();
        self.original_host = id(&self.snapshot["decision_host"]).unwrap_or(255);
        self.join_token = coordinator.clone();
        let mut prepare = self.message("prepare");
        prepare["snapshot"] = self.snapshot.clone();
        prepare["target"] = json!(self.target);
        prepare["candidate"] = json!(candidate);
        prepare["join_token"] = json!(target);
        prepare["tokens"] = J::Array(
            tokens
                .iter()
                .map(|(&peer, token)| json!({"peer":peer,"token":token}))
                .collect(),
        );
        self.tokens = tokens;
        self.phase = AwaitListener;
        self.deadline = now + PROBE_TIMEOUT;
        plan.push(Task::direct(candidate, prepare));
    }
    fn notify_others(&mut self, out: &J, now: f64, plan: &mut Plan) {
        self.destination.ip = text(&out["ip"]).into();
        self.phase(
            Checking,
            "Checking that every client can reach the new host...",
        );
        self.deadline = now + PROBE_TIMEOUT;
        self.ready.insert(self.candidate);
        let mut message = self.message("prepare");
        let mut snapshot = self.snapshot.clone();
        // No ordinary peer may receive another client's admission tokens
        // or the candidate's private save-only mod sections.
        if let Some(fields) = snapshot.as_object_mut() {
            fields.remove("saved_mods");
        }
        message["snapshot"] = snapshot;
        message["target"] = json!(self.target);
        message["candidate"] = json!(self.candidate);
        message["ip"] = json!(self.destination.ip);
        message["steam"] = json!(self.destination.steam);
        for (&peer, token) in &self.tokens {
            if peer == SERVER || peer == self.candidate {
                continue;
            }
            message["join_token"] = json!(token);
            plan.push(Task::direct(peer, message.clone()));
        }
        plan.push(self.probe());
    }
    fn restored(&mut self, out: &J, now: f64, plan: &mut Plan) {
        self.restarting = false;
        if self.phase == CandidateCommit {
            if !flag(&out["ok"]) {
                self.finish("The lobby could not be restored on the new host.", plan);
                return;
            }
            self.admitted.insert(self.origin);
            self.phase(
                CandidateHosting,
                "New host ready; restoring the remaining clients...",
            );
            plan.push(Task::empty(Effect::Invite));
            plan.push(Task::reply("hosting"));
        } else {
            let never_left = self.phase == OldHostWaiting;
            if !flag(&out["ok"]) && !never_left {
                self.done("The original lobby could not be restored.");
                return;
            }
            self.admitted.clear();
            self.admitted.insert(SERVER);
            self.deadline = now + RECOVERY_TIMEOUT;
            self.phase(
                RollbackHosting,
                if never_left {
                    "Transfer did not complete; restoring the original lobby..."
                } else {
                    "The original host is back; restoring the remaining clients..."
                },
            );
            if never_left {
                plan.push(Task::empty(Effect::StopProbes));
            }
        }
    }
    fn rejoined(&self, a: &J) -> bool {
        if !flag(&a["client"]) || !flag(&a["waiting"]) || id(&a["host"]) != Some(self.original_host)
        {
            return false;
        }
        let expected = rows(&self.snapshot["players"])
            .iter()
            .filter(|p| !flag(&p["bot"]) && peer(&p["peer"]) == Some(self.origin))
            .filter_map(|p| id(&p["id"]))
            .collect::<BTreeSet<_>>();
        !expected.is_empty()
            && expected
                == rows(&a["local"])
                    .iter()
                    .filter_map(id)
                    .collect::<BTreeSet<_>>()
    }
    fn update(&mut self, a: &J, now: f64, plan: &mut Plan) {
        let reply = text(&a["reply"]);
        match self.phase {
            Idle => return,
            Complete => {
                if now >= self.due {
                    let status = std::mem::take(&mut self.status);
                    self.finish(&status, plan);
                }
                return;
            }
            CoordinatorInit => {
                plan.push(Task(
                    Effect::Discover,
                    json!({"target":self.target,"actor":self.actor}),
                ));
                return;
            }
            Checking => {
                if reply == "ready" {
                    self.ready.insert(SERVER);
                }
                if self.ready.len() == self.tokens.len() {
                    plan.push(Task(Effect::Broadcast, self.message("commit")));
                    self.phase(
                        OldHostWaiting,
                        "Waiting for the other clients to join the new host...",
                    );
                    self.deadline = now + SWITCH_TIMEOUT;
                    return;
                }
            }
            Probe if reply == "ready" && self.ready.is_empty() => {
                let mut msg = self.message("ready");
                msg["token"] = json!(self.join_token);
                plan.push(Task(Effect::Submit, msg));
                self.ready.insert(self.origin);
            }
            CandidateCommit if now >= self.due => {
                self.restarting = true;
                plan.push(Task::empty(Effect::Stop));
                plan.push(self.restore(true));
                return;
            }
            CandidateHosting => {
                if self
                    .tokens
                    .keys()
                    .all(|p| *p == SERVER || self.admitted.contains(p))
                {
                    plan.push(Task::reply("joined"));
                }
                if self.admitted.len() == self.tokens.len() {
                    plan.push(Task(Effect::Broadcast, self.message("finish")));
                    self.phase(
                        Complete,
                        "Host transferred. The original host may disconnect.",
                    );
                    self.due = now + 1.;
                    plan.push(Task::reply("finished"));
                    return;
                }
            }
            OldHostWaiting if matches!(reply, "joined" | "finished") => {
                self.phase = ClientCommit;
                self.due = now;
            }
            RollbackJoining => {
                if self.rejoined(a) {
                    self.finish("Reconnected to the original lobby.", plan);
                    return;
                }
                if now < self.deadline
                    && now >= self.due
                    && !flag(&a["active"])
                    && !flag(&a["stopping"])
                {
                    self.restarting = true;
                    self.due = now + RETRY;
                    plan.push(self.rollback.join());
                }
            }
            RollbackHosting
                if self
                    .tokens
                    .keys()
                    .all(|p| *p == SERVER || *p == self.candidate || self.admitted.contains(p)) =>
            {
                self.finish(
                    "Original lobby restored. The failed host can reconnect.",
                    plan,
                );
                return;
            }
            _ => {}
        }
        if self.phase == ClientCommit && now >= self.due {
            self.restarting = true;
            plan.push(Task::empty(Effect::Stop));
            plan.push(self.destination.join());
            self.phase(ClientJoining, "Rejoining the lobby on its new host...");
            return;
        }
        if now < self.deadline {
            return;
        }
        match self.phase{
            AwaitListener|Checking=>self.cancel("Host transfer cancelled: a client could not reach the new host. Check its UDP port or Steam connection.",flag(&a["hosting"]),plan),
            Probe|CandidateReady=>self.finish("Host transfer cancelled; staying in the original lobby.",plan),
            OldHostWaiting if flag(&a["hosting"])=>plan.push(self.restore(false)),
            ClientJoining|CandidateHosting=>{
                self.restarting=true;
                plan.push(Task::empty(Effect::Stop));
                plan.push(Task::empty(Effect::StopProbes));
                if self.origin==SERVER{
                    // The coordinator already stopped its listener. It must
                    // create one again instead of connecting to itself.
                    plan.push(self.restore(true));
                }else{
                    plan.push(self.rollback.join());
                    self.phase(RollbackJoining,"Transfer did not complete; reconnecting to the original host...");
                    self.due=now+RETRY;
                    self.deadline=now+RECOVERY_TIMEOUT;
                }
            }
            RollbackHosting=>self.finish("The original host is hosting again.",plan),
            RollbackJoining=>{
                self.done("Could not reconnect to the original host.");
                self.restarting=true;
                plan.push(Task::empty(Effect::Stop));plan.push(Task::empty(Effect::StopProbes));
            }
            _=>self.finish(CANCEL,plan)
        }
    }
    fn feedback(&mut self, task: &Task, result: &J, now: f64, plan: &mut Plan) -> bool {
        match task.0 {
            Effect::Discover if self.phase == CoordinatorInit => self.discovered(result, now, plan),
            Effect::RememberHost => self.rollback = Address::read(result),
            Effect::Listen if self.phase == CandidateReady => {
                let mut response = self.message("listener");
                for field in ["port", "ok", "compatible"] {
                    response[field] = result[field].clone();
                }
                response["token"] = json!(self.join_token);
                plan.push(Task(Effect::Submit, response));
            }
            Effect::Port if self.phase == AwaitListener => self.notify_others(result, now, plan),
            Effect::Restore => self.restored(result, now, plan),
            Effect::Admit if !flag(&result["ok"]) => {
                if let Some(old) = peer(&task.1["old"]) {
                    self.admitted.remove(&old);
                }
                return false;
            }
            Effect::Join => self.restarting = false,
            Effect::Stop if self.phase == Idle => self.restarting = false,
            _ => {}
        }
        true
    }
}

static STATE: LazyLock<Mutex<Handoff>> = LazyLock::new(|| Mutex::new(Handoff::default()));
fn state() -> MutexGuard<'static, Handoff> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

pub(super) enum Event {
    Begin,
    Control,
    Update,
    Stopping,
    Admission,
}

/// Hand off owned values, without retaining a lock, a player iterator or a
/// pointer into the current session across a possibly reentrant operation.
pub(super) fn dispatch(
    event: Event,
    now: f64,
    a: &J,
    mut apply: impl FnMut(Effect, &J) -> J,
) -> bool {
    let mut plan = vec![];
    {
        let mut s = state();
        match event {
            Event::Begin => return s.begin(a),
            Event::Control => {
                if !s.control(a, now, &mut plan) {
                    return false;
                }
            }
            Event::Update => s.update(a, now, &mut plan),
            Event::Stopping => s.stopped(flag(&a["lost"]), now, &mut plan),
            Event::Admission => {
                if !s.admit(a, &mut plan) {
                    return false;
                }
            }
        }
    }
    while !plan.is_empty() {
        for task in std::mem::take(&mut plan) {
            let result = apply(task.0, &task.1);
            if !state().feedback(&task, &result, now, &mut plan) {
                return false;
            }
        }
    }
    true
}

pub(super) fn flags() -> u32 {
    state().flags()
}
pub(super) fn busy() -> bool {
    state().busy()
}
pub(super) fn origin() -> u32 {
    u32::from(state().origin)
}
pub(super) fn join_token() -> String {
    state().join_token.clone()
}
pub(super) fn status() -> String {
    state().status.clone()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn candidate() -> Handoff {
        Handoff {
            phase: CandidateHosting,
            origin: 2,
            candidate: 2,
            target: 42,
            secret: "secret".into(),
            deadline: 30.,
            tokens: BTreeMap::from([(2, "a".into()), (4, "b".into()), (SERVER, "c".into())]),
            admitted: BTreeSet::from([2]),
            ..Handoff::default()
        }
    }
    #[test]
    fn a_reserved_origin_can_retry_a_failed_bind_but_cannot_be_claimed_twice() {
        let mut h = candidate();
        let mut plan = vec![];
        let bad = json!({"old":4,"new":1,"hosting":true,"token":"wrong"});
        assert!(!h.admit(&bad, &mut plan));
        let good = json!({"old":4,"new":1,"hosting":true,"token":"b"});
        assert!(h.admit(&good, &mut plan));
        assert!(!h.admit(&good, &mut plan));
        assert!(!h.feedback(&plan.pop().unwrap(), &json!({"ok":false}), 0., &mut plan));
        assert!(h.admit(&good, &mut plan));
        assert!(h.feedback(&plan.pop().unwrap(), &json!({"ok":true}), 0., &mut plan));
        assert!(!h.admit(&good, &mut plan));
        h.update(&J::Null, 5., &mut plan);
        assert_eq!(plan[0].0, Effect::Reply);
        assert_eq!(plan[0].1["value"], "joined");
        assert_eq!(h.phase, CandidateHosting);
    }
    #[test]
    fn ordinary_preparations_are_redacted_and_bound_to_their_recipient() {
        let mut h = candidate();
        h.phase = AwaitListener;
        h.snapshot = json!({"saved_mods":{"private":true},"session_mods":{"public":true}});
        h.tokens.insert(5, "d".into());
        let mut plan = vec![];
        h.notify_others(&json!({"ip":"localhost"}), 10., &mut plan);
        assert_eq!(plan.len(), 3);
        for task in &plan[..2] {
            let msg = &task.1["message"];
            assert_eq!(task.0, Effect::Direct);
            let id = peer(&task.1["peer"]).unwrap();
            assert_eq!(msg["join_token"], h.tokens[&id]);
            assert!(msg.get("tokens").is_none());
            assert!(msg["snapshot"].get("saved_mods").is_none());
            assert_eq!(msg["snapshot"]["session_mods"]["public"], true);
        }
        assert_eq!(h.snapshot["saved_mods"]["private"], true);
        assert_eq!(plan[2].0, Effect::Probe);
    }
    #[test]
    fn late_packets_cannot_finish_a_newer_attempt() {
        let mut h = Handoff {
            phase: ClientJoining,
            secret: "active".into(),
            ..Handoff::default()
        };
        let mut a = json!({"message":{"action":"handoff_finish","secret":"old"},"from":0,"client":true,"supported":true});
        let mut plan = vec![];
        h.control(&a, 3., &mut plan);
        assert_eq!(h.phase, ClientJoining);
        a["message"]["secret"] = json!("active");
        a["from"] = json!(7);
        h.control(&a, 3., &mut plan);
        assert_eq!(h.phase, ClientJoining);
        a["from"] = json!(0);
        h.control(&a, 3., &mut plan);
        assert_eq!(h.phase, Complete);
        assert!(!h.busy());
        h.update(&J::Null, 3.99, &mut plan);
        assert!(plan.is_empty());
        h.update(&J::Null, 4., &mut plan);
        assert_eq!(h.phase, Idle);
        assert_eq!(plan[0].0, Effect::StopProbes);
    }
    #[test]
    fn original_server_never_dials_itself_after_a_transport_loss() {
        let mut h = Handoff {
            phase: ClientJoining,
            deadline: 60.,
            ..Handoff::default()
        };
        let mut plan = vec![];
        h.stopped(true, 1., &mut plan);
        h.update(&J::Null, 1., &mut plan);
        assert_eq!(
            plan.iter().map(|p| p.0).collect::<Vec<_>>(),
            [Effect::Stop, Effect::StopProbes, Effect::Restore]
        );
        assert!(flag(&plan[2].1["start"]));
        h.stopped(false, 1., &mut plan);
        assert_eq!(h.phase, ClientJoining);
        h.feedback(&plan.pop().unwrap(), &json!({"ok":true}), 1., &mut plan);
        assert_eq!(h.phase, RollbackHosting);
        assert!(h.admitted.contains(&SERVER));
    }
    #[test]
    fn failed_candidate_does_not_block_other_survivors() {
        let mut h = candidate();
        h.phase = RollbackHosting;
        h.origin = SERVER;
        h.admitted = BTreeSet::from([SERVER]);
        let mut plan = vec![];
        h.update(&J::Null, 1., &mut plan);
        assert_eq!(h.phase, RollbackHosting);
        h.admitted.insert(4);
        h.update(&J::Null, 2., &mut plan);
        assert_eq!(h.phase, Idle);
        assert!(h.tokens.is_empty() && h.secret.is_empty());
    }
}
