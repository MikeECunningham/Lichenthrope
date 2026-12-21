// SPDX-License-Identifier: Apache-2.0
//! Route owned messages to the window thread. A response belongs to exactly
//! one request, even if the window thread needs to show another dialog first.
#![forbid(unsafe_code)]

use std::collections::{BTreeSet, VecDeque};
use std::sync::{
    Mutex,
    atomic::{AtomicBool, Ordering},
    mpsc,
};
use std::thread::{self, ThreadId};

pub(super) const CONTINUE: u32 = 1;

pub(super) struct Message {
    pub title: String,
    pub contents: String,
    pub kind: u32,
    /// None for a plain notification without a mod report or deduplication.
    pub repeat: Option<bool>,
}

struct Request {
    message: Message,
    answer: Option<mpsc::SyncSender<u32>>,
}

#[derive(Default)]
struct State {
    owner: Option<ThreadId>,
    requests: VecDeque<Request>,
    shown: BTreeSet<String>,
}

#[derive(Default)]
pub(super) struct Dialogs {
    state: Mutex<State>,
    pending: AtomicBool,
}

#[must_use]
pub(crate) struct Session<'a>(&'a Dialogs);

impl Drop for Session<'_> {
    fn drop(&mut self) {
        // Dropping the senders releases waiters even during unwinding.
        let previous = std::mem::take(&mut *self.0.state.lock().unwrap());
        self.0.pending.store(false, Ordering::Release);
        drop(previous);
    }
}

impl Dialogs {
    pub fn start(&self) -> Session<'_> {
        let mut state = self.state.lock().unwrap();
        assert!(state.owner.is_none());
        state.owner = Some(thread::current().id());
        Session(self)
    }

    pub fn on_owner(&self) -> bool {
        self.state.lock().unwrap().owner == Some(thread::current().id())
    }

    pub fn should_show(&self, message: &Message) -> bool {
        let Some(repeat) = message.repeat else {
            return true;
        };
        let mut state = self.state.lock().unwrap();
        if state.shown.contains(&message.contents) {
            return repeat;
        }
        state.shown.insert(message.contents.clone());
        true
    }

    pub fn request(
        &self,
        message: Message,
        wait: bool,
        display: impl FnOnce(Message) -> u32,
    ) -> u32 {
        let mut state = self.state.lock().unwrap();
        let Some(owner) = state.owner else {
            return CONTINUE;
        };
        if owner == thread::current().id() {
            drop(state);
            return display(message);
        }
        // The owner pumps during asynchronous level loading. A scoped job,
        // however, may have the owner waiting at a barrier. It must not wait
        // for the next frame in order to finish this one.
        let (answer, result) = if wait {
            let (tx, rx) = mpsc::sync_channel(1);
            (Some(tx), Some(rx))
        } else {
            (None, None)
        };
        state.requests.push_back(Request { message, answer });
        self.pending.store(true, Ordering::Release);
        drop(state);
        result.and_then(|rx| rx.recv().ok()).unwrap_or(CONTINUE)
    }

    pub fn pump(&self, display: impl FnOnce(Message) -> u32) {
        if !self.pending.load(Ordering::Acquire) {
            return;
        }
        let mut state = self.state.lock().unwrap();
        if state.owner != Some(thread::current().id()) {
            return;
        }
        let request = state.requests.pop_front();
        self.pending
            .store(!state.requests.is_empty(), Ordering::Release);
        drop(state);
        if let Some(Request { message, answer }) = request {
            let response = display(message);
            if let Some(answer) = answer {
                let _ = answer.send(response);
            }
        }
    }
}

pub(super) fn preface(mods: &[String]) -> String {
    let mut message = String::new();
    if !mods.is_empty() {
        message.push_str("Following mods are active\n");
        for (i, name) in mods.iter().enumerate() {
            if i > 0 {
                message.push_str(if i % 5 == 0 { ",\n" } else { ", " });
            }
            message.push_str(name);
        }
        message.push_str(
            "\nBefore reporting, see if disabling mods makes a difference and include this info.\n",
        );
    }
    message.push('\n');
    message
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message(n: u32) -> Message {
        Message {
            title: "Test".into(),
            contents: n.to_string(),
            kind: n,
            repeat: Some(false),
        }
    }

    #[test]
    fn replies_cannot_be_taken_by_another_request_or_nested_dialog() {
        let dialogs = &Dialogs::default();
        let _session = dialogs.start();
        thread::scope(|s| {
            let tasks: Vec<_> = (2..10)
                .map(|i| {
                    s.spawn(move || {
                        assert!(!dialogs.on_owner());
                        dialogs.request(message(i), true, |_| unreachable!())
                    })
                })
                .collect();
            let mut count = 0;
            while count < tasks.len() {
                dialogs.pump(|m| {
                    count += 1;
                    assert!(dialogs.on_owner());
                    assert_eq!(dialogs.request(message(10), true, |n| n.kind), 10);
                    m.kind
                });
                thread::yield_now();
            }
            for (n, task) in tasks.into_iter().enumerate() {
                assert_eq!(task.join().unwrap(), n as u32 + 2);
            }
        });
        dialogs.pump(|_| unreachable!());
    }

    #[test]
    fn teardown_wakes_the_loader_and_clears_the_history() {
        let dialogs = Dialogs::default();
        let session = dialogs.start();
        assert!(dialogs.should_show(&message(0)));
        assert!(!dialogs.should_show(&message(0)));
        thread::scope(|s| {
            let task = s.spawn(|| dialogs.request(message(0), true, |_| unreachable!()));
            while !dialogs.pending.load(Ordering::Acquire) {
                thread::yield_now();
            }
            drop(session);
            assert_eq!(task.join().unwrap(), CONTINUE);
        });
        let _next = dialogs.start();
        dialogs.pump(|_| unreachable!());
        assert!(dialogs.should_show(&message(0)));
    }

    #[test]
    fn scoped_jobs_return_before_the_window_pumps() {
        let dialogs = Dialogs::default();
        let _session = dialogs.start();
        thread::scope(|s| {
            s.spawn(|| {
                assert_eq!(
                    dialogs.request(message(9), false, |_| unreachable!()),
                    CONTINUE
                )
            });
        });
        dialogs.pump(|m| {
            assert_eq!(m.kind, 9);
            0
        });
        assert!(!dialogs.pending.load(Ordering::Acquire));
    }

    #[test]
    fn preface_keeps_five_mods_per_line() {
        assert_eq!(preface(&[]), "\n");
        let mods = (1..=6).map(|n| n.to_string()).collect::<Vec<_>>();
        assert!(preface(&mods).contains("1, 2, 3, 4, 5,\n6\n"));
    }
}
