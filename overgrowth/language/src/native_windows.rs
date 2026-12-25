//! Run the native evaluator tests with the real Windows ABI and executable
//! memory policy. MinGW retains the full library's exported SDK functions
//! even in unit tests, but their game host is only present in the client.
//! Compile the exact same leaf modules here without stubbing any host calls.
#![cfg(all(windows, target_arch = "x86_64"))]
#![allow(dead_code, unused_imports)]

type Ptr = *mut u8;
mod binary;
#[path = "../../src/script_vm/forms.rs"]
mod forms;
mod native;
#[path = "../../src/script_vm/opcode.rs"]
mod opcode;
mod scalar;
#[path = "../../src/script_vm/sdk.rs"]
mod sdk;
