//! Version/version from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: version.cpp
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

use super::semantic;
use crate::{Ptr, c_text, text};
use std::ffi::{CStr, CString};
use std::mem::MaybeUninit;
use std::sync::OnceLock;

// Overdone gameplay baseline for this port, independent of the client version.
const FORK: &CStr = c"0.42.0-alpha.25";
const REVISION: &CStr = c"0f55fe4c191613ba87e4ffc61f38c1f5e33bb889";
const ASSETS: &CStr = c"0.41.36";
// The existing Overdone wire protocol is independent of Command Link.
const PROTOCOL: i32 = 21;

fn with_metadata(metadata: &str) -> String {
    let fork = FORK.to_str().unwrap();
    let separator = if fork.contains('+') { '.' } else { '+' };
    format!("{fork}{separator}{metadata}")
}

// Return a stable reference to an immutable SDK string. Construct in place
// because short strings can point inside themselves. The SDK borrows these
// objects for the entire process, including during shutdown.
type StaticText = OnceLock<Box<[MaybeUninit<u64>; 4]>>;

fn reference(cache: &'static StaticText, make: impl FnOnce() -> Vec<u8>) -> Ptr {
    cache
        .get_or_init(|| {
            let mut storage = Box::new([MaybeUninit::uninit(); 4]);
            unsafe {
                initialize(storage.as_mut_ptr().cast(), &make());
            }
            storage
        })
        .as_ptr()
        .cast_mut()
        .cast()
}

// The caller provides uninitialized storage for a std::string return value.
unsafe fn initialize(out: Ptr, bytes: &[u8]) -> Ptr {
    unsafe {
        text::from_bytes(out, bytes.as_ptr().cast_mut(), bytes.len() as u64);
    }
    out
}

fn component(index: usize) -> &'static [u8] {
    ASSETS
        .to_bytes()
        .split(|&b| b == b'.')
        .nth(index)
        .unwrap_or_default()
}

// Source builds have no build-server number. The Bevy host supplies its
// package name once before startup. Never expose mutable global pointers to it.
const BUILD_ID: i32 = -1;
const ARCH: &CStr = c"amd64";
const PLATFORM: &CStr = if cfg!(windows) { c"Windows" } else { c"Linux" };
const TIMESTAMP: &CStr = c"source build";
static CLIENT: OnceLock<&CStr> = OnceLock::new();

pub fn set_client_build(name: &'static CStr) {
    CLIENT.set(name).expect("client build is only set once");
}

fn client_build() -> &'static CStr {
    CLIENT.get().copied().unwrap_or(c"Lichenthrope")
}

fn display() -> &'static CStr {
    static DISPLAY: OnceLock<CString> = OnceLock::new();
    DISPLAY.get_or_init(|| {
        let short = &REVISION.to_str().unwrap()[..12];
        CString::new(with_metadata(&format!("git.{short}"))).unwrap()
    })
}

pub fn version() -> String {
    display().to_string_lossy().into_owned()
}

pub(crate) fn get_build_id() -> i32 {
    BUILD_ID
}

pub(crate) fn get_arch() -> Ptr {
    c_text(ARCH)
}

pub(crate) fn get_platform() -> Ptr {
    c_text(PLATFORM)
}

pub(crate) fn get_build_timestamp() -> Ptr {
    c_text(TIMESTAMP)
}

pub(crate) fn get_upstream_build_version() -> Ptr {
    c_text(client_build())
}

pub(crate) fn get_build_id_string() -> Ptr {
    c_text(c"none")
}

pub(crate) fn get_build_version() -> Ptr {
    c_text(display())
}

pub(crate) fn get_fork_version() -> Ptr {
    c_text(FORK)
}

pub(crate) fn get_network_version() -> Ptr {
    static NETWORK: StaticText = OnceLock::new();
    reference(&NETWORK, || {
        with_metadata(&format!("local-lobby{PROTOCOL}")).into_bytes()
    })
}

pub(crate) unsafe extern "C" fn compare_semantic_versions(a: Ptr, b: Ptr) -> i32 {
    unsafe { semantic::compare(text::bytes(a), text::bytes(b)) as i32 }
}

pub(crate) fn get_full_build_string() -> Ptr {
    static FULL: StaticText = OnceLock::new();
    reference(&FULL, || {
        [
            display().to_bytes(),
            b"_source-",
            REVISION.to_bytes(),
            b"_git-describe-",
            client_build().to_bytes(),
            b"_asset-api-",
            ASSETS.to_bytes(),
            b"_",
            ARCH.to_bytes(),
            b"_",
            PLATFORM.to_bytes(),
            b"_",
            get_build_id().to_string().as_bytes(),
            b"_",
            TIMESTAMP.to_bytes(),
        ]
        .concat()
    })
}

/// Manifest compatibility, distinct from semantic ordering or network identity.
pub(crate) fn supports(entry: &[u8]) -> bool {
    if entry == ASSETS.to_bytes() || entry == display().to_bytes() {
        return true;
    }
    // std::getline doesn't emit an empty component after the last dot.
    // Two fields describe a patch series. Four or more still test the first three.
    let mut parts = entry
        .strip_suffix(b".")
        .unwrap_or(entry)
        .split(|&x| x == b'.');
    parts.next() == Some(component(0))
        && parts.next() == Some(component(1))
        && parts.next().is_none_or(|patch| patch == component(2))
}
#[cfg(test)]
mod compatibility_tests {
    use super::*;
    #[test]
    fn legacy_manifest_matching() {
        for yes in [
            "0.41",
            "0.41.",
            "0.41.36",
            "0.41.36.19",
            "0.42.0-alpha.25+git.0f55fe4c1916",
        ] {
            assert!(supports(yes.as_bytes()), "{yes}");
        }
        for no in [
            "",
            "0",
            "0.",
            "0.41..",
            "0.41.036",
            "0.41.35",
            "0.41.36-alpha",
            "0.42.0-alpha.25",
        ] {
            assert!(!supports(no.as_bytes()), "{no}");
        }
    }
}
