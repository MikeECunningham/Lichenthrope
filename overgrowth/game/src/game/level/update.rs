//! Game/level.cpp, copyright 2022 Wolfire Games LLC and Overgrowth Online
//! contributors. Apache-2.0. A level may implement either Update signature.
//! One network payload is shared by all contexts that can handle it.
use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Queue {
    Update,
    State,
}

trait Hooks {
    fn count(&self) -> u64;
    fn run(&mut self, index: u64, legacy: bool) -> bool;
    fn active(&self) -> bool;
    fn pending(&self, queue: Queue) -> bool;
    fn deliver(&mut self, queue: Queue) -> bool;
    fn advance(&mut self, queue: Queue);
}

fn broadcast(count: u64, mut call: impl FnMut(u64) -> bool) -> bool {
    let mut handled = false;
    // No short circuit. Later scripts still receive the packet.
    for i in 0..count {
        handled |= call(i);
    }
    handled
}

fn run(scripts: &mut impl Hooks, paused: bool) {
    for i in 0..scripts.count() {
        if !scripts.run(i, false) && !paused {
            scripts.run(i, true);
        }
    }
    for queue in [Queue::Update, Queue::State] {
        if !scripts.active() {
            break;
        }
        if scripts.pending(queue) && scripts.deliver(queue) && scripts.active() {
            scripts.advance(queue);
        }
    }
}

struct Tick {
    level: Ptr,
    online: Ptr,
    args: Ptr,
    empty: Ptr,
}

impl Hooks for Tick {
    fn count(&self) -> u64 {
        unsafe { hook_count(self.level) }
    }
    fn run(&mut self, i: u64, legacy: bool) -> bool {
        unsafe {
            let Some(hook) = script_hook(self.level, i) else {
                return false;
            };
            let (id, args) = if legacy {
                (UPDATE_DEPRECATED, self.empty)
            } else {
                (UPDATE, self.args)
            };
            ffi::as_context_call_script_function_2(hook.context, hook.function(id), args)
        }
    }
    fn active(&self) -> bool {
        unsafe { ffi::online_is_active(self.online) }
    }
    fn pending(&self, queue: Queue) -> bool {
        unsafe {
            match queue {
                Queue::Update => ffi::online_get_if_pending_angel_script_updates(self.online),
                Queue::State => ffi::online_get_if_pending_angel_script_states(self.online),
            }
        }
    }
    fn deliver(&mut self, queue: Queue) -> bool {
        unsafe {
            // The accessor returns a snapshot of the queue front. Keep it
            // alive as callbacks run, even if one disconnects the session.
            let owner = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_angel_script_update)));
            let payload = owner.create(|dst| {
                match queue {
                    Queue::State => ffi::online_get_angel_script_states(dst, self.online),
                    Queue::Update => ffi::online_get_angel_script_update(dst, self.online),
                };
            });
            let state = payload.add(ANGEL_SCRIPT_UPDATE_STATE).cast::<u32>().read();
            broadcast(self.count(), |i| {
                let Some(hook) = script_hook(self.level, i) else {
                    return false;
                };
                ffi::as_context_call_mp_call_back(
                    hook.context,
                    state,
                    payload.add(ANGEL_SCRIPT_UPDATE_DATA),
                )
            })
        }
    }
    fn advance(&mut self, queue: Queue) {
        unsafe {
            match queue {
                Queue::State => ffi::online_move_angel_state_queue_forward(self.online),
                Queue::Update => ffi::online_move_angel_script_queue_forward(self.online),
            }
        }
    }
}

pub(super) unsafe fn tick(level: Ptr, paused: bool) {
    unsafe {
        let args_storage = std::pin::pin!(Storage::<144>::new(Some(ffi::drop_as_arglist)));
        let args = args_storage.create(|dst| ffi::init_as_arglist(dst));
        let empty_storage = std::pin::pin!(Storage::<144>::new(Some(ffi::drop_as_arglist)));
        let empty = empty_storage.create(|dst| ffi::init_as_arglist(dst));
        let mut pause = i32::from(paused);
        ffi::as_arglist_add(args, (&raw mut pause).cast());
        let mut scripts = Tick {
            level,
            online: ffi::online_instance(),
            args,
            empty,
        };
        run(&mut scripts, paused);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Trace {
        log: Vec<u64>,
        disconnected: bool,
        disconnect_on_update: bool,
    }

    impl Hooks for Trace {
        fn count(&self) -> u64 {
            3
        }
        fn run(&mut self, i: u64, legacy: bool) -> bool {
            self.log.push(i + if legacy { 10 } else { 0 });
            i != 1
        }
        fn active(&self) -> bool {
            !self.disconnected
        }
        fn pending(&self, _: Queue) -> bool {
            true
        }
        fn deliver(&mut self, q: Queue) -> bool {
            self.log.push(100 + q as u64);
            broadcast(self.count(), |i| {
                self.log.push(20 + i);
                if self.disconnect_on_update && i == 0 {
                    self.disconnected = true;
                }
                i == 0 && q == Queue::Update
            })
        }
        fn advance(&mut self, q: Queue) {
            self.log.push(200 + q as u64);
        }
    }
    #[test]
    fn paused_updates_skip_legacy_fallback_and_only_handled_packets_advance() {
        for paused in [true, false] {
            let mut calls = Trace::default();
            run(&mut calls, paused);
            let mut expected = if paused {
                vec![0, 1, 2]
            } else {
                vec![0, 1, 11, 2]
            };
            expected.extend([100, 20, 21, 22, 200, 101, 20, 21, 22]);
            assert_eq!(calls.log, expected);
        }
    }
    #[test]
    fn disconnect_keeps_the_copied_packet_but_never_touches_the_destroyed_queue() {
        let mut calls = Trace {
            disconnect_on_update: true,
            ..Trace::default()
        };
        run(&mut calls, true);
        assert_eq!(calls.log, [0, 1, 2, 100, 20, 21, 22]);
    }
}
