// SPDX-License-Identifier: Apache-2.0
//! Adapter for the reference harness only. Production calls dispatch directly.
#[path = "../src/online/lobby_migration/protocol.rs"]
mod protocol;
use protocol::Event;
use serde_json::Value as J;
use std::ffi::c_void;
#[repr(C)]
#[derive(Clone, Copy)]
struct Text {
    ptr: *const u8,
    len: usize,
}
impl Text {
    fn bytes(&self) -> &[u8] {
        if self.len == 0 {
            return &[];
        }
        // SAFETY: The native adapter borrows std::string data only for
        // the duration of the call. Any retained result is copied.
        unsafe { std::slice::from_raw_parts(self.ptr, self.len) }
    }
    fn borrow(s: &[u8]) -> Self {
        Self {
            ptr: s.as_ptr(),
            len: s.len(),
        }
    }
}
#[repr(C)]
struct Return {
    ctx: *mut c_void,
    write: extern "C" fn(*mut c_void, Text),
}
type Apply = extern "C" fn(*mut c_void, i32, Text, Return);
extern "C" fn receive(ctx: *mut c_void, value: Text) {
    // SAFETY: Each invocation has a distinct stack result, and the
    // callback below returns synchronously before this slot expires.
    unsafe {
        *ctx.cast::<J>() = serde_json::from_slice(value.bytes()).unwrap_or(J::Null);
    }
}
#[unsafe(no_mangle)]
extern "C" fn lich_transfer_flags() -> u32 {
    protocol::flags()
}
#[unsafe(no_mangle)]
extern "C" fn lich_transfer_origin() -> u32 {
    protocol::origin()
}
#[unsafe(no_mangle)]
extern "C" fn lich_transfer_handshake(token: Text, origin: u8) {
    protocol::handshake(String::from_utf8_lossy(token.bytes()).into_owned(), origin);
}
#[unsafe(no_mangle)]
extern "C" fn lich_transfer_text(token: bool, sink: Return) {
    let value = if token {
        protocol::join_token()
    } else {
        protocol::status()
    };
    (sink.write)(sink.ctx, Text::borrow(value.as_bytes()));
}
#[unsafe(no_mangle)]
extern "C" fn lich_transfer(
    event: i32,
    now: f64,
    request: Text,
    ctx: *mut c_void,
    apply: Apply,
) -> i32 {
    let Ok(a) = serde_json::from_slice::<J>(request.bytes()) else {
        return 0;
    };
    let op = match event {
        0 => Event::Begin,
        1 => Event::Control,
        2 => Event::Update,
        3 => Event::Stopping,
        4 => Event::Admission,
        _ => return 0,
    };
    i32::from(protocol::dispatch(op, now, &a, |effect, args| {
        let encoded = args.to_string();
        let mut result = J::Null;
        let sink = Return {
            ctx: std::ptr::from_mut(&mut result).cast(),
            write: receive,
        };
        apply(ctx, effect as i32, Text::borrow(encoded.as_bytes()), sink);
        result
    }))
}
