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

unsafe fn init(dst: Ptr, id: Ptr, kind: u32, path: Ptr, pop: bool, take: bool) {
    unsafe {
        dst.add(ENGINE_STATE_TYPE).cast::<u32>().write(kind);
        dst.add(ENGINE_STATE_POP_PAST).cast::<bool>().write(pop);
        if take {
            text::move_to(dst.add(ENGINE_STATE_ID), id);
        } else {
            text::copy(dst.add(ENGINE_STATE_ID), id);
        }
        dst.add(ENGINE_STATE_PATH)
            .copy_from_nonoverlapping(path, PATH_BYTES);
        campaign::new(dst.add(ENGINE_STATE_CAMPAIGN));
    }
}

pub(crate) unsafe extern "C" fn level(dst: Ptr, id: Ptr, kind: u32, path: Ptr) {
    unsafe { init(dst, id, kind, path, false, true) }
}
pub(crate) unsafe extern "C" fn start_campaign(dst: Ptr, id: Ptr, script: Ptr, path: Ptr) {
    unsafe {
        init(dst, id, K_ENGINE_CAMPAIGN_STATE, path, true, true);
        ffi::reference_counter_set(dst.add(ENGINE_STATE_CAMPAIGN), script);
    }
}

// The two by-value constructors are still part of the SDK ABI. Path is
// trivially copyable and may contain uninitialized bytes after the NULs.
#[repr(C, align(4))]
struct PathValue(std::mem::MaybeUninit<[u8; PATH_BYTES]>);
macro_rules! entry_points {
    ($level:ident,$levsym:literal,$campaign:ident,$camsym:literal) => {
        #[unsafe(export_name=$levsym)]
        unsafe extern "C" fn $level(dst: Ptr, id: Ptr, kind: u32, mut path: PathValue) {
            unsafe {
                init(dst, id, kind, path.0.as_mut_ptr().cast(), false, false);
            }
        }
        #[unsafe(export_name=$camsym)]
        unsafe extern "C" fn $campaign(dst: Ptr, id: Ptr, script: Ptr, mut path: PathValue) {
            unsafe {
                init(
                    dst,
                    id,
                    K_ENGINE_CAMPAIGN_STATE,
                    path.0.as_mut_ptr().cast(),
                    true,
                    false,
                );
                ffi::reference_counter_set(dst.add(ENGINE_STATE_CAMPAIGN), script);
            }
        }
    };
}
entry_points!(
    complete_level,
    "_ZN11EngineStateC1ENSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE15EngineStateType4Path",
    complete_campaign,
    "_ZN11EngineStateC1ENSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEP18ScriptableCampaign4Path"
);
entry_points!(
    base_level,
    "_ZN11EngineStateC2ENSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE15EngineStateType4Path",
    base_campaign,
    "_ZN11EngineStateC2ENSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEP18ScriptableCampaign4Path"
);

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
