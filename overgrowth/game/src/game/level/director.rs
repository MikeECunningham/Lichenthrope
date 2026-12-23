//! Director calls are short-lived. Level hooks can reload scripts in a callback,
//! so reacquire the context by path before each dispatch.
// SPDX-License-Identifier: Apache-2.0
use super::*;
use crate::json::jsoncpp::{Value, api};
use std::{cell::Cell, collections::BTreeSet, ffi::CStr, pin::pin};

pub(super) unsafe extern "C" fn scaling() -> bool {
    unsafe {
        crate::online::challenge_runtime::online_difficulty_scaling_enabled(ffi::online_instance())
    }
}

pub(super) unsafe extern "C" fn hooks(level: Ptr, request: Ptr, replies: Ptr) {
    thread_local! { static ACTIVE: Cell<bool> = const { Cell::new(false) }; }
    struct Dispatch;
    impl Drop for Dispatch {
        fn drop(&mut self) {
            ACTIVE.set(false);
        }
    }
    unsafe {
        // AngelScript can place either JSONValue on an odd 32-bit word.
        // Its JSON binding stores a pointer in those slots.
        let request = api::clone_slot(request);
        let mut output = Value::array();
        if ffi::online_is_hosting(ffi::online_instance())
            && request.is_object()
            && !ACTIVE.replace(true)
        {
            let _active = Dispatch;
            let paths = {
                let hooks = view::elements::<4280>(level.add(LEVEL_AS_CONTEXTS));
                let mut paths = BTreeSet::new();
                for i in 0..hooks.len() {
                    let item = hooks.get(i);
                    if ffi::std_equal(
                        item.add(HOOKED_AS_CONTEXT_CONTEXT_NAME),
                        c_text(c"mod_level_hook"),
                    ) {
                        let path = ffi::path_get_original_path(item.add(HOOKED_AS_CONTEXT_PATH));
                        paths.insert(CStr::from_ptr(path.cast()).to_bytes().to_vec());
                    }
                }
                paths
            };
            let name = pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let name = name.create(|dst| {
                ffi::init_basic_string(
                    dst,
                    c_text(c"void OnDirector(const JSONValue &in, JSONValue &out)"),
                )
            });
            for mut path in paths {
                let path_string = pin!(Storage::<32>::new(Some(crate::text::destroy)));
                let key = path_string.create(|dst| {
                    crate::text::from_bytes(dst, path.as_mut_ptr(), path.len() as u64)
                });
                let hook = super::anonymous_namespace_find_level_hook(level, key);
                if hook.is_null() {
                    continue;
                }
                let ctx = hook.add(HOOKED_AS_CONTEXT_CTX).cast::<Ptr>().read();
                if ctx.is_null()
                    || ffi::as_i_script_context_get_state(
                        ctx.add(AS_CONTEXT_CTX).cast::<Ptr>().read(),
                    ) as u32
                        == AS_EXECUTION_ACTIVE
                    || !ffi::as_context_has_function_2(ctx, name)
                {
                    continue;
                }
                let mut copy = request.clone();
                let mut reply = Value::default();
                let storage = pin!(Storage::<144>::new(Some(ffi::drop_as_arglist)));
                let args = storage.create(|dst| ffi::init_as_arglist(dst));
                ffi::as_arglist_add_address(args, (&raw mut copy).cast());
                ffi::as_arglist_add_address(args, (&raw mut reply).cast());
                if ffi::as_context_call_script_function_4(ctx, name, args, NULL, false)
                    && reply.is_object()
                {
                    output.push(reply);
                }
            }
        }
        api::replace_slot(replies, output);
    }
}
