// SPDX-License-Identifier: Apache-2.0
//! Typed, synchronous cross-actor calls. A module owns the function cache
//! including misses, so a script reload cannot leave stale dispatch pointers.
use super::*;
use crate::scripting::angelscript::{
    ascontext::{self, Arguments},
    asmodule::as_module_get_function_id,
};
use crate::text;

pub(super) unsafe fn attach(ctx: Ptr) {
    unsafe {
        for (signature, function) in [
            (c"void ReceiveActorEvent(const string &in, const vec3 &in, float, int, int, const string &in)", receive as *const ()),
            (c"bool TryActorAction(const string &in)", action0 as *const ()),
            (c"bool TryActorAction(const string &in, int)", action1 as *const ()),
            (c"bool TryActorAction(const string &in, int, int)", action2 as *const ()),
        ] {
            HostCall::ObjectFirst(function).method(ctx, c"MovementObject", signature, None);
        }
    }
}

// A hotspot on a remote actor is handled by its owner.
pub(super) unsafe fn suppressed(actor: Ptr) -> bool {
    unsafe {
        let online = ffi::online_instance();
        ffi::online_is_active(online)
            && online.add(ONLINE_HOTSPOT_EVENT_DEPTH).cast::<i32>().read() > 0
            && (actor
                .add(MOVEMENT_OBJECT_NETWORK_PROXY)
                .cast::<bool>()
                .read()
                || ffi::online_clock_ms()
                    < actor
                        .add(MOVEMENT_OBJECT_NET_REVIVE_GRACE_MS)
                        .cast::<f64>()
                        .read())
    }
}

// These process-lifetime strings contain declarations only, never references
// to a VM. The two opt-ins allow independent body and mind replacements.
unsafe fn listener(context: Ptr) -> Ptr {
    static ACCEPT: OnceValue<32> = OnceValue::new(Some(text::destroy));
    static TOPIC: OnceValue<32> = OnceValue::new(Some(text::destroy));
    unsafe {
        let module = context.add(AS_CONTEXT_MODULE);
        let accept = ACCEPT.get(|p| text::from_c(p, c_text(c"void AcceptActorEvents()")));
        if as_module_get_function_id(module, accept).is_null() {
            return NULL;
        }
        let signature = TOPIC.get(|p| {
            text::from_c(
                p,
                c_text(c"bool OnActorEvent(const string &in, const vec3 &in, float, int, int)"),
            )
        });
        as_module_get_function_id(module, signature)
    }
}

unsafe extern "C" fn receive(
    actor: Ptr,
    topic: Ptr,
    position: Ptr,
    amount: f32,
    source: i32,
    kind: i32,
    fallback: Ptr,
) {
    unsafe {
        let context = ffi::unique_ptr_get(actor.add(MOVEMENT_OBJECT_AS_CONTEXT));
        if context.is_null() {
            return;
        }
        crate::objects::object::with_message(actor, fallback, || {
            if suppressed(actor) {
                return;
            }
            let handler = listener(context);
            let args = Arguments::Event {
                topic,
                position,
                amount,
                source,
                kind,
            };
            if handler.is_null() || !ascontext::invoke(context, handler, args, NULL) {
                movement_object_receive_message(actor, fallback);
            }
        });
    }
}

fn signature(name: &[u8], arity: usize) -> Option<Vec<u8>> {
    // SetTethered has additional network ownership semantics in Execute.
    if name.is_empty()
        || name.len() > 96
        || name[0].is_ascii_digit()
        || name == b"SetTethered"
        || !name.iter().all(|c| c.is_ascii_alphanumeric() || *c == b'_')
    {
        return None;
    }
    let suffix: &[u8] = match arity {
        0 => b"()",
        1 => b"(int)",
        2 => b"(int,int)",
        _ => return None,
    };
    Some([b"void ", name, suffix].concat())
}

unsafe fn action(actor: Ptr, name: Ptr, ints: &[i32]) -> bool {
    unsafe {
        let context = ffi::unique_ptr_get(actor.add(MOVEMENT_OBJECT_AS_CONTEXT));
        if context.is_null() {
            return false;
        }
        let Some(decl) = signature(text::bytes(name), ints.len()) else {
            return false;
        };
        if suppressed(actor) {
            return true;
        }
        let temp = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
        let declaration =
            temp.create(|p| text::from_bytes(p, decl.as_ptr().cast_mut(), decl.len() as u64));
        let method = as_module_get_function_id(context.add(AS_CONTEXT_MODULE), declaration);
        if method.is_null() {
            return false;
        }
        if crate::view::deque_ops::scripting_angelscript_asfuncs_stack_size(
            ffi::global_active_context_stack(),
        ) >= 32
        {
            unsafe extern "C" {
                fn asGetActiveContext() -> Ptr;
            }
            let caller = asGetActiveContext();
            if !caller.is_null() {
                crate::dispatch::script::context_set_exception(
                    caller,
                    c_text(c"Actor action recursion limit"),
                );
            }
            // Falling through to Execute would immediately hit the same cycle.
            return true;
        }
        ascontext::invoke(context, method, Arguments::Action(ints), NULL)
    }
}
unsafe extern "C" fn action0(actor: Ptr, name: Ptr) -> bool {
    unsafe { action(actor, name, &[]) }
}
unsafe extern "C" fn action1(actor: Ptr, name: Ptr, a: i32) -> bool {
    unsafe { action(actor, name, &[a]) }
}
unsafe extern "C" fn action2(actor: Ptr, name: Ptr, a: i32, b: i32) -> bool {
    unsafe { action(actor, name, &[a, b]) }
}

#[cfg(test)]
mod tests {
    use super::signature;
    #[test]
    fn only_resolve_the_requested_integer_signature() {
        assert_eq!(signature(b"_chase2", 2).unwrap(), b"void _chase2(int,int)");
        for name in [
            b"".as_slice(),
            b"x()",
            b"0x",
            b"F\0",
            b"SetTethered",
            b"Foo(float)",
        ] {
            assert!(signature(name, 0).is_none());
        }
        assert!(signature(b"Foo", 3).is_none());
    }
}
