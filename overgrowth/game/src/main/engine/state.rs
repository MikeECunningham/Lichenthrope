//! State history owns the name and pathname, but shares campaign script
//! objects. The SDK's ReferenceCounter doesn't have a move constructor.
//! Moving a state therefore consumes only its string.
use super::*;
use crate::{
    text,
    view::{counted, element::Ops, handles::campaign},
};

const PATH_BYTES: usize = 4108;
pub(crate) const HISTORY: Ops =
    Ops::copying(4168, initialize_engine_state_engine_state_4, destroy, copy);
pub(crate) const PENDING: Ops = Ops::copying(4184, action, destroy_action, copy_action);

/// Inspect the history without moving any entries. In particular a failed
/// pop-by-ID must leave every transient menu in place. Check just the field
/// required by this action and stop at the first eligible entry.
pub(super) unsafe fn destination(history: Ptr, action: Ptr) -> Option<u64> {
    unsafe {
        let mode = action.add(ENGINE_STATE_ACTION_TYPE).cast::<u32>().read();
        let target = action.add(ENGINE_STATE_ACTION_STATE);
        (0..HISTORY.deque_size(history)).find(|&i| {
            let item = HISTORY.deque_at(history, i);
            if item.add(ENGINE_STATE_POP_PAST).cast::<bool>().read() {
                return false;
            }
            match mode {
                K_ENGINE_STATE_ACTION_POP_STATE => true,
                K_ENGINE_STATE_ACTION_POP_UNTIL_TYPE => {
                    item.add(ENGINE_STATE_TYPE).cast::<u32>().read()
                        == target.add(ENGINE_STATE_TYPE).cast::<u32>().read()
                }
                K_ENGINE_STATE_ACTION_POP_UNTIL_ID => text::equal(
                    item.add(ENGINE_STATE_ID),
                    target.add(ENGINE_STATE_ID),
                ),
                _ => false,
            }
        })
    }
}

unsafe fn init(dst: Ptr, id: Ptr, kind: u32, path: Ptr, pop: bool) {
    unsafe {
        dst.add(ENGINE_STATE_TYPE).cast::<u32>().write(kind);
        dst.add(ENGINE_STATE_POP_PAST).cast::<bool>().write(pop);
        text::move_to(dst.add(ENGINE_STATE_ID), id);
        dst.add(ENGINE_STATE_PATH)
            .copy_from_nonoverlapping(path, PATH_BYTES);
        campaign::new(dst.add(ENGINE_STATE_CAMPAIGN));
    }
}

pub(crate) unsafe extern "C" fn level(dst: Ptr, id: Ptr, kind: u32, path: Ptr) {
    unsafe { init(dst, id, kind, path, false) }
}
pub(crate) unsafe extern "C" fn start_campaign(dst: Ptr, id: Ptr, script: Ptr, path: Ptr) {
    unsafe {
        init(dst, id, K_ENGINE_CAMPAIGN_STATE, path, true);
        ffi::reference_counter_set(dst.add(ENGINE_STATE_CAMPAIGN), script);
    }
}

pub(crate) unsafe extern "C" fn destroy(dst: Ptr) {
    unsafe {
        campaign::destroy(dst.add(ENGINE_STATE_CAMPAIGN));
        text::destroy(dst.add(ENGINE_STATE_ID));
    }
}
pub(crate) unsafe extern "C" fn copy(dst: Ptr, src: Ptr) {
    unsafe {
        dst.copy_from_nonoverlapping(src, ENGINE_STATE_ID);
        text::copy(dst.add(ENGINE_STATE_ID), src.add(ENGINE_STATE_ID));
        dst.add(ENGINE_STATE_PATH)
            .copy_from_nonoverlapping(src.add(ENGINE_STATE_PATH), PATH_BYTES);
        counted::copy(
            dst.add(ENGINE_STATE_CAMPAIGN),
            src.add(ENGINE_STATE_CAMPAIGN),
        );
    }
}
unsafe fn update(dst: Ptr, src: Ptr, take: bool) -> Ptr {
    if dst != src {
        unsafe {
            dst.copy_from_nonoverlapping(src, ENGINE_STATE_ID);
            let name = dst.add(ENGINE_STATE_ID);
            let source = src.add(ENGINE_STATE_ID);
            if take {
                text::replace(name, source);
            } else {
                text::assign(name, source);
            }
            dst.add(ENGINE_STATE_PATH)
                .copy_from_nonoverlapping(src.add(ENGINE_STATE_PATH), PATH_BYTES);
            campaign::assign(
                dst.add(ENGINE_STATE_CAMPAIGN),
                src.add(ENGINE_STATE_CAMPAIGN),
            );
        }
    }
    dst
}
pub(crate) unsafe extern "C" fn assign(dst: Ptr, src: Ptr) -> Ptr {
    unsafe { update(dst, src, false) }
}
pub(crate) unsafe extern "C" fn take(dst: Ptr, src: Ptr) -> Ptr {
    unsafe { update(dst, src, true) }
}

pub(crate) unsafe extern "C" fn action(dst: Ptr) {
    unsafe {
        dst.add(ENGINE_STATE_ACTION_ALLOW_GAME_EXIT).write(0);
        initialize_engine_state_engine_state_4(dst.add(ENGINE_STATE_ACTION_STATE));
        dst.add(ENGINE_STATE_ACTION_TYPE)
            .cast::<u32>()
            .write(K_ENGINE_STATE_ACTION_PUSH_STATE);
    }
}
pub(crate) unsafe extern "C" fn copy_action(dst: Ptr, src: Ptr) {
    unsafe {
        dst.copy_from_nonoverlapping(src, ENGINE_STATE_ACTION_STATE);
        copy(
            dst.add(ENGINE_STATE_ACTION_STATE),
            src.add(ENGINE_STATE_ACTION_STATE),
        );
        dst.add(ENGINE_STATE_ACTION_TYPE)
            .copy_from_nonoverlapping(src.add(ENGINE_STATE_ACTION_TYPE), 4);
    }
}
pub(crate) unsafe extern "C" fn destroy_action(dst: Ptr) {
    unsafe { destroy(dst.add(ENGINE_STATE_ACTION_STATE)) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_search_skips_transient_menus_and_never_pops_on_failure() {
        let mut queue = [0u64; 10];
        let history = queue.as_mut_ptr().cast();
        let storage = std::pin::pin!(Storage::<4184>::new(Some(destroy_action)));
        unsafe {
            HISTORY.deque_init(history);
            let request = storage.create(|p| action(p));
            let mode = request.add(ENGINE_STATE_ACTION_TYPE).cast::<u32>();
            let target = request.add(ENGINE_STATE_ACTION_STATE);
            mode.write(K_ENGINE_STATE_ACTION_POP_STATE);
            assert_eq!(destination(history, request), None);
            for (skip, kind, name) in [(true, 8, b'x'), (false, 6, b'y'), (false, 8, b'z')] {
                HISTORY.deque_emplace(history, false, |dst| {
                    copy(dst, target);
                    dst.add(ENGINE_STATE_POP_PAST).cast::<bool>().write(skip);
                    dst.add(ENGINE_STATE_TYPE).cast::<u32>().write(kind);
                    text::assign_n(dst.add(ENGINE_STATE_ID), (&raw const name).cast_mut(), 1);
                });
            }
            assert_eq!(destination(history, request), Some(1));
            mode.write(K_ENGINE_STATE_ACTION_POP_UNTIL_TYPE);
            target.add(ENGINE_STATE_TYPE).cast::<u32>().write(8);
            assert_eq!(destination(history, request), Some(2));
            mode.write(K_ENGINE_STATE_ACTION_POP_UNTIL_ID);
            text::assign_n(target.add(ENGINE_STATE_ID), c"x".as_ptr().cast_mut().cast(), 1);
            assert_eq!(destination(history, request), None);
            text::assign_n(target.add(ENGINE_STATE_ID), c"y".as_ptr().cast_mut().cast(), 1);
            assert_eq!(destination(history, request), Some(1));
            mode.write(K_ENGINE_STATE_ACTION_PUSH_STATE);
            assert_eq!(destination(history, request), None);
            assert_eq!(HISTORY.deque_size(history), 3);
            HISTORY.deque_release(history);
        }
    }

    #[test]
    fn history_owns_paths_and_keeps_the_campaign_alive_across_a_pop() {
        for length in [0, 3, 15, 16, 256] {
            let mut data = vec![b'A'; length];
            let mut path = [31u32; 1027];
            let id = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
            let first = std::pin::pin!(Storage::<4168>::new(Some(destroy)));
            unsafe {
                let id = id.create(|p| text::from_bytes(p, data.as_mut_ptr(), length as u64));
                let first = first.create(|p| level(p, id, 2, path.as_mut_ptr().cast()));
                let shared = first.add(ENGINE_STATE_CAMPAIGN);
                assert!(text::bytes(id).is_empty());
                path[1026] = 0;
                assert_eq!(*first.add(ENGINE_STATE_PATH + 4104).cast::<u32>(), 31);
                {
                    let second = std::pin::pin!(Storage::<4168>::new(Some(destroy)));
                    let next = std::pin::pin!(Storage::<4184>::new(Some(destroy_action)));
                    let pending = std::pin::pin!(Storage::<4184>::new(Some(destroy_action)));
                    let second = second.create(|p| copy(p, first));
                    let next = next.create(|p| action(p));
                    take(next.add(ENGINE_STATE_ACTION_STATE), second);
                    assert!(text::bytes(second.add(ENGINE_STATE_ID)).is_empty());
                    assert_eq!(counted::count(shared), 3);
                    let pending = pending.create(|p| copy_action(p, next));
                    assert_eq!(counted::count(shared), 4);
                    let value = pending.add(ENGINE_STATE_ACTION_STATE);
                    assign(first, value);
                    assign(first, first);
                    assert_eq!(text::bytes(value.add(ENGINE_STATE_ID)), data);
                }
                assert_eq!(counted::count(shared), 1);
                assert_eq!(text::bytes(first.add(ENGINE_STATE_ID)), data);
            }
        }
    }
}
