//! AngelScript 2.32 compiler, virtual machine and bytecode serialization.
//! Altered for Lichenthrope, copyright Andreas Jonsson. See ../LICENSE.
//!
//! The language implementation is Rust. Public SDK vtables, value layouts,
//! plugin exception handling and type-specific template operations retain
//! the C++ ABI. External objects passed to these routines must belong to
//! a live engine. The host owns synchronization and module lifetimes.
//!
//! Keep generated instruction and diagnostic order stable, including the
//! scope of temporaries in branch conditions and short-circuited operands.
// Temporary values in complex branch conditions are destroyed before
// entering the arm. Preserve that scope and the source's assignment order.
#![allow(
    clippy::blocks_in_conditions,
    clippy::assign_op_pattern,
    clippy::collapsible_if
)]
#![allow(
    unused_braces,
    dead_code,
    unused_imports,
    unused_variables,
    unused_mut,
    unused_labels,
    unused_parens,
    unused_assignments,
    unreachable_code
)]
#[allow(unused_macros)] // Shared support also serves abstract game interfaces.
#[path = "../../game/src/class.rs"]
mod class;
mod interfaces;
#[path = "../../game/src/storage.rs"]
mod storage;
#[path = "../../game/src/variadic.rs"]
mod variadic;
#[macro_use]
#[path = "../../game/src/member.rs"]
mod member;
use member::Member;
mod diagnostics;
mod dispatch;
mod execution;
use std::ptr::null_mut;
use storage::*;
const NULL: Ptr = std::ptr::null_mut();
#[inline]
unsafe fn bit(base: Ptr, offset: usize) -> bool {
    unsafe { base.add(offset / 8).read() & (1 << (offset % 8)) != 0 }
}
#[inline]
unsafe fn put_bit(base: Ptr, offset: usize, value: bool) -> bool {
    unsafe {
        let byte = base.add(offset / 8);
        let mask = 1 << (offset % 8);
        byte.write(if value {
            byte.read() | mask
        } else {
            byte.read() & !mask
        });
        value
    }
}
mod arithmetic;
pub mod binary;
pub mod binding;
pub mod image;
pub mod scalar;
pub use arithmetic::{power, power_single, register_simulation_math};
mod array;
mod as_atomic;
mod as_builder;
mod as_bytecode;
mod as_compiler;
mod as_configgroup;
mod as_datatype;
mod as_globalproperty;
mod as_memory;
mod as_module;
mod as_objecttype;
mod as_outputbuffer;
mod as_parser;
mod as_restore;
mod as_scriptcode;
mod as_scriptengine;
mod as_scriptfunction;
mod as_scriptnode;
mod as_string;
mod as_string_util;
mod literal;
pub use literal::decimal as scan_decimal;
mod as_thread;
mod as_tokenizer;
mod as_typeinfo;
mod as_variablescope;
mod behavior;
mod callable;
mod candidate;
mod dynamic;
#[path = "../../src/script_vm/forms.rs"]
mod forms;
#[path = "../../src/script_vm/opcode.rs"]
mod opcode;
#[doc(hidden)]
pub mod native;
mod map;
mod operands;
#[doc(hidden)]
pub mod protect;
mod records;
#[path = "../../src/script_vm/sdk.rs"]
mod sdk;
/// The compiler, interpreter and native tier share types and call one
/// another directly. Only the host scheduling and archive hooks are public.
#[path = "../../src/script_vm/mod.rs"]
pub mod script_vm;
mod symbols;
const DATA_IF_HANDLE_THEN_CONST: usize = 134;
const DATA_IS_AUTO: usize = 132;
const DATA_IS_CONST_HANDLE: usize = 131;
const DATA_IS_HANDLE_TO_AS_HANDLE_TYPE: usize = 133;
const DATA_IS_OBJECT_HANDLE: usize = 130;
const DATA_IS_READ_ONLY: usize = 129;
const DATA_IS_REFERENCE: usize = 128;
const EXPR_IS_CONSTANT: usize = 194;
const EXPR_IS_EXPLICIT_HANDLE: usize = 196;
const EXPR_IS_HANDLE_SAFE: usize = 198;
const EXPR_IS_L_VALUE: usize = 192;
const EXPR_IS_REF_TO_LOCAL: usize = 197;
const EXPR_IS_TEMPORARY: usize = 193;
const EXPR_IS_VARIABLE: usize = 195;

/// Engine entry points shared with embedders. Rust callers use these
/// imports so the compiler also checks signature and unwind conventions.
pub mod host {
    pub use crate::script_vm::active::current;
    pub use crate::as_memory::allocate;
    pub use crate::as_memory::release;
    pub use crate::as_atomic::public_increment;
    pub use crate::as_atomic::public_decrement;
    pub use crate::as_scriptengine::as_get_library_version;
    pub use crate::as_scriptengine::as_get_library_options;
    pub use crate::as_scriptengine::as_create_script_engine;
    pub use crate::as_thread::as_thread_cleanup;
    pub use crate::as_thread::lock_writer;
    pub use crate::as_thread::unlock_writer;
}
