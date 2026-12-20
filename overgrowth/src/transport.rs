// Standalone ABI entry points for the Overdone network comparison only.
// The playable client imports the wire module directly through the game crate.
#[path = "../game/src/online/message/delivery.rs"]
mod delivery;
#[path = "../game/src/online/message/kind.rs"]
mod kind;
#[path = "../game/src/online/message/wire.rs"]
mod wire;
#[path = "../tests/support/packet_receivers.rs"]
mod receivers;

#[unsafe(no_mangle)]
pub extern "C" fn lich_host_only(tag: u16) -> i32 {
    i32::from(delivery::host_only(tag))
}
#[unsafe(no_mangle)]
pub extern "C" fn lich_message_route(tag: u16, reliable: bool, last: bool) -> delivery::Route {
    delivery::route(tag, reliable, last)
}

// The reference fixtures still have the original C++ caller. Link-time
// wrapping lets it inspect a Rust writer without exposing these symbols
// in the shipping client or sharing an allocator with the C oracle.
#[path="../tests/support/binn.rs"] mod bridge;
mod trace {
    use super::bridge;
    use std::ffi::c_char;
    type P = *mut u8;
    macro_rules! forward {
        ($f:ident ($($arg:ident: $t:ty),*) -> $r:ty) => {
            #[unsafe(export_name=concat!("__wrap_",stringify!($f)))]
            unsafe extern "C" fn $f($($arg:$t),*)->$r {
                unsafe {bridge::$f($($arg),*)}
            }
        };
    }
    forward!(binn_object()->P);
    forward!(binn_list()->P);
    forward!(binn_free(item: P) -> ());
    forward!(binn_count(item: P) -> i32);
    forward!(binn_ptr(item: P) -> P);
    forward!(binn_size(item: P) -> i32);
    forward!(binn_object_set(item: P, key: *const c_char, kind: i32, v: *const u8, n: i32) -> i32);
    forward!(binn_list_add(item: P, kind: i32, v: *const u8, n: i32) -> i32);
    forward!(binn_object_get(item: P, key: *const c_char, kind: i32, v: P, n: *mut i32) -> i32);
    forward!(binn_list_get(item: P, pos: i32, kind: i32, v: P, n: *mut i32) -> i32);
}
