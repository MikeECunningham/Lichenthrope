// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
//! Host bookmarks, asynchronous DNS, and status probes. Only this adapter
//! uses borrowed engine handles. Workers operate on owned addresses.
#[rustfmt::skip]
#[path = "bindings/host_directory.rs"]
mod ffi;
pub(super) mod directory;
use super::host_values::{output_bytes, write_path};
use crate::{
    OnceValue, Ptr,
    online::message::wire::host_greeting::{self, Status},
    text,
};
use directory::{Browser, Network};
use serde_json::Value as J;

struct Probes(Ptr);
impl Network for Probes {
    fn init(&mut self) {
        unsafe { ffi::transport_initialize(self.0) }
    }
    fn update(&mut self) {
        unsafe { ffi::transport_update(self.0) }
    }
    fn dispose(&mut self) {
        unsafe { ffi::transport_dispose(self.0) }
    }
    fn begin(&mut self, address: &str) -> u32 {
        unsafe { ffi::transport_begin_host_probe(self.0, address) }
    }
    fn poll(&mut self, id: u32, reply: &mut J) -> i32 {
        let (packet, ping) = match unsafe { ffi::transport_poll_host_probe(self.0, id) } {
            Ok(Some(info)) => info,
            Ok(None) => return 0,
            Err(()) => return -1,
        };
        *reply = if let Some(s) = host_greeting::decode(&packet, CHALLENGE) {
            serde_json::json!({"state":"online","players":s.players,"open":s.open,"automatic":s.automatic,"late":s.late,"waiting":s.waiting,"ping":ping})
        } else {
            serde_json::json!({"state":"unknown","ping":ping})
        };
        1
    }
    fn close(&mut self, id: u32) {
        unsafe { ffi::transport_close_host_probe(self.0, id) }
    }
}

// The same process lifetime as the engine. Dropping Browser at exit closes
// the resolver queue before joining its workers.
unsafe fn browser() -> &'static Browser {
    unsafe extern "C" fn dispose(p: Ptr) {
        unsafe { p.cast::<Browser>().drop_in_place() }
    }
    static OWNER: OnceValue<{ size_of::<Browser>() }> = OnceValue::new(Some(dispose));
    unsafe {
        &*OWNER
            .get(|dst| {
                dst.cast::<Browser>()
                    .write(Browser::open(&write_path(), ffi::transport_default_port()));
            })
            .cast::<Browser>()
    }
}

pub(super) unsafe fn start(owner: usize, address: Ptr) {
    unsafe {
        browser().resolve(
            owner,
            std::str::from_utf8(text::bytes(address)).unwrap_or_default(),
        );
    }
}

const CHALLENGE: i32 = crate::PacketKind::PCSBuildVersionRequestMessage as i32;

pub(crate) unsafe extern "C" fn host_directory_save(
    output: Ptr,
    previous_value: Ptr,
    label: Ptr,
    address: Ptr,
) -> Ptr {
    unsafe {
        let (Ok(old), Ok(name), Ok(addr)) = (
            std::str::from_utf8(text::bytes(previous_value)),
            std::str::from_utf8(text::bytes(label)),
            std::str::from_utf8(text::bytes(address)),
        ) else {
            return output_bytes(output, b"Invalid host information.");
        };
        let result = browser().save(old, name, addr, false);
        output_bytes(output, result.err().unwrap_or_default().as_bytes())
    }
}

pub(crate) unsafe extern "C" fn host_directory_remove(address: Ptr) -> bool {
    unsafe { std::str::from_utf8(text::bytes(address)).is_ok_and(|addr| browser().remove(addr)) }
}

pub(crate) unsafe extern "C" fn host_directory_remember(address: Ptr) {
    unsafe {
        if let Ok(addr) = std::str::from_utf8(text::bytes(address)) {
            let _ = browser().save("", "", addr, true);
        }
    }
}

pub(crate) unsafe extern "C" fn host_directory_view(output: Ptr) -> Ptr {
    unsafe { output_bytes(output, &browser().view()) }
}

pub(crate) unsafe extern "C" fn host_directory_refresh() {
    unsafe {
        browser().refresh();
    }
}

pub(crate) unsafe extern "C" fn host_directory_close(net: Ptr) {
    unsafe {
        browser().close(&mut Probes(net));
    }
}

pub(crate) unsafe extern "C" fn host_directory_update(net: Ptr) {
    unsafe {
        browser().update(&mut Probes(net));
    }
}

pub(crate) unsafe extern "C" fn host_directory_publish(
    players: u32,
    openings: u32,
    automatic: bool,
    late: bool,
    waiting: bool,
) {
    host_greeting::publish(
        CHALLENGE,
        Status {
            players,
            open: openings,
            automatic,
            late,
            waiting,
        },
    );
}
