//! Scripting/angelscript/ascrashdump from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: ascrashdump.cpp
//      Developer: Wolfire Games LLC
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
//
//   Copyright 2022 Wolfire Games LLC
//
//   Licensed under the Apache License, Version 2.0 (the "License");
//   you may not use this file except in compliance with the License.
//   You may obtain a copy of the License at
//
//       http://www.apache.org/licenses/LICENSE-2.0
//
//   Unless required by applicable law or agreed to in writing, software
//   distributed under the License is distributed on an "AS IS" BASIS,
//   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//   See the License for the specific language governing permissions and
//   limitations under the License.
//
//-----------------------------------------------------------------------------

#[rustfmt::skip]
#[path = "bindings/ascrashdump.rs"]
mod ffi;
use crate::{Ptr, Storage};

use std::sync::{RwLock, atomic::{AtomicPtr, Ordering::Relaxed}};

const INFO: u32 = 4;
const ERROR: u32 = 16;

// The loading thread can install new contexts. Deregistration happens before
// the corresponding VM is released. Hold a shared guard while inspecting it,
// so a dump cannot race its destruction. The UI requests dumps between ticks.
struct Entry {
    name: Box<[u8]>,
    context: AtomicPtr<u8>,
}

#[derive(Default)]
struct Scripts(RwLock<Vec<Entry>>);

impl Scripts {
    fn register(&self, name: &[u8], context: Ptr) {
        let mut list = self.0.write().unwrap_or_else(|p| p.into_inner());
        if let Some(entry) = list.iter_mut().find(|e| e.context.load(Relaxed) == context) {
            entry.name = name.into();
        } else {
            list.push(Entry { name: name.into(), context: AtomicPtr::new(context) });
        }
    }
    fn remove(&self, context: Ptr) {
        self.0.write().unwrap_or_else(|p| p.into_inner())
            .retain(|e| e.context.load(Relaxed) != context);
    }
    fn visit(&self, mut inspect: impl FnMut(&[u8], Ptr)) {
        let list = self.0.read().unwrap_or_else(|p| p.into_inner());
        for e in list.iter() {
            inspect(&e.name, e.context.load(Relaxed));
        }
    }
}

static ACTIVE: Scripts = Scripts(RwLock::new(Vec::new()));

pub(crate) unsafe extern "C" fn register_angelscript_context(name: Ptr, ascontext: Ptr) {
    if !ascontext.is_null() {
        let name = if name.is_null() { &[][..] } else {
            unsafe { std::ffi::CStr::from_ptr(name.cast()).to_bytes() }
        };
        ACTIVE.register(name, ascontext);
    }
}

pub(crate) extern "C" fn deregister_angelscript_context(ascontext: Ptr) {
    ACTIVE.remove(ascontext);
}

pub(crate) unsafe extern "C" fn dump_angelscript_states() {
    unsafe {
        let output_2_storage = std::pin::pin!(Storage::<512>::new(Some(ffi::drop_basic_ofstream)));
        let output_2 = output_2_storage.create(|dst| {
            ffi::init_basic_ofstream(dst);
        });
        let dump_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let dump_path = dump_path_storage.zeroed();
        ffi::get_as_dump_path(dump_path, 2048i32 as u64);
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::my_ofstream_open(
                output_2,
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, dump_path);
                }),
            );
        }
        if ffi::basic_ofstream_is_open(output_2) {
            {
                crate::logging::Line::new(INFO, b"__", b"ascrashdump.cpp", 71)
                    .bytes(b"Dumping angelscript states to: ")
                    .c_string(dump_path)
                    .newline();
            }
            ACTIVE.visit(|name, context| {
                crate::logging::Line::new(INFO, b"__", b"ascrashdump.cpp", 74)
                    .bytes(b"Dumping angelscript state for: ")
                    .bytes(name)
                    .newline();
                if ffi::basic_ios_good(ffi::cast_basic_ios(output_2)) {
                    ffi::as_context_dump_callstack(context, output_2);
                }
            });
        } else {
            {
                crate::logging::Line::new(ERROR, b"__", b"ascrashdump.cpp", 81)
                    .bytes(b"Unable to dump angelscript states to: ")
                    .c_string(dump_path)
                    .newline();
            }
        }
    }
}

#[test]
fn script_listing_replaces_stale_names_and_has_no_sixteen_context_limit() {
    let scripts = Scripts::default();
    let mut contexts = [0u8; 34];
    for p in &mut contexts {
        scripts.register(b"old", p);
    }
    scripts.register(b"reloaded", &mut contexts[21]);
    scripts.remove(&mut contexts[2]);
    let mut count = 0;
    scripts.visit(|name, p| {
        assert_ne!(p, &raw mut contexts[2]);
        assert_eq!(p == &raw mut contexts[21], name == b"reloaded");
        count += 1;
    });
    assert_eq!(count, contexts.len() - 1);
}
