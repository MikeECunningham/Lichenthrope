// Copyright 2022 Wolfire Games LLC. Modified by Overgrowth Online (crxhvrd).
// SPDX-License-Identifier: Apache-2.0
//! Local module caches. Their pointer values and iteration order never
//! participate in a simulation result. Function misses are bounded.
use super::*;
use crate::{
    text,
    view::{hash, tree},
};
use std::ffi::CStr;

use hash::Key;
use hash::mutation::Ops as Hash;
use tree::lookup::Key as Ordered;
use tree::mutation::Ops as Tree;
const NAMES: Hash = Hash::owned(56, 8, new_name, drop_name);
const FUNCTIONS: Hash = Hash::owned(56, 32, new_signature, text::destroy);
const LITERALS: Tree = Tree::owned(48, 8, new_literal, view::release::trivial);

unsafe extern "C" fn new_name(dst: Ptr, key: Ptr, _: Ptr) {
    unsafe {
        dst.cast::<u64>().write(key.cast::<u64>().read());
        text::empty(dst.add(8));
        dst.add(40).cast::<Ptr>().write(NULL);
    }
}
unsafe extern "C" fn drop_name(dst: Ptr) {
    unsafe {
        text::destroy(dst.add(8));
    }
}
unsafe extern "C" fn new_signature(dst: Ptr, key: Ptr, _: Ptr) {
    unsafe {
        text::copy(dst, key);
        dst.add(32).cast::<Ptr>().write(NULL);
    }
}
unsafe extern "C" fn new_literal(dst: Ptr, key: Ptr, _: Ptr) {
    unsafe {
        dst.cast::<Ptr>().write(key.cast::<Ptr>().read());
        dst.add(8).cast::<Ptr>().write(NULL);
    }
}

pub(super) unsafe fn clear_variables(module: Ptr) {
    unsafe {
        LITERALS.clear(module.add(AS_MODULE_FAST_VAR_PTR_MAP));
        NAMES.clear(module.add(AS_MODULE_VAR_PTR_BY_NAME));
    }
}
pub(super) unsafe fn clear_functions(module: Ptr) {
    unsafe {
        FUNCTIONS.clear(module.add(AS_MODULE_FUNC_MAP));
    }
}

unsafe fn resolve(module: Ptr, name: Ptr) -> Ptr {
    unsafe {
        let script = *module.add(AS_MODULE_MODULE).cast::<Ptr>();
        let index = ffi::as_i_script_module_get_global_var_index_by_name(script, name);
        ffi::as_i_script_module_get_address_of_global_var(script, index as u32)
    }
}
fn hash_name(bytes: &[u8]) -> u64 {
    bytes.iter().fold(14_695_981_039_346_656_037, |state, &c| {
        (state ^ u64::from(c)).wrapping_mul(1_099_511_628_211)
    })
}

unsafe fn named(table: Ptr, name: &[u8], mut hash: u64, find: impl FnOnce() -> Ptr) -> Ptr {
    unsafe {
        let key = (&raw mut hash).cast();
        if let Some(pair) = Key::Word.pair(table, key) {
            let value = pair.add(PAIR_SECOND);
            if text::bytes(value.add(VAR_PTR_BY_NAME_NAME)) == name {
                return *value.add(VAR_PTR_BY_NAME_PTR).cast::<Ptr>();
            }
            // A different variable with this hash never replaces the
            // original and never borrows its cached address.
            return find();
        }
        let address = find();
        let value = NAMES.access(Key::Word, table, key);
        text::assign_n(
            value.add(VAR_PTR_BY_NAME_NAME),
            name.as_ptr().cast_mut(),
            name.len() as u64,
        );
        *value.add(VAR_PTR_BY_NAME_PTR).cast::<Ptr>() = address;
        address
    }
}
pub(super) unsafe fn variable(module: Ptr, name: Ptr) -> Ptr {
    unsafe {
        let bytes = CStr::from_ptr(name.cast()).to_bytes();
        named(
            module.add(AS_MODULE_VAR_PTR_BY_NAME),
            bytes,
            hash_name(bytes),
            || resolve(module, name),
        )
    }
}
pub(super) unsafe fn literal(module: Ptr, mut name: Ptr) -> Ptr {
    unsafe {
        let table = module.add(AS_MODULE_FAST_VAR_PTR_MAP);
        let key = (&raw mut name).cast();
        if let Some(pair) = Ordered::Word.pair(table, key) {
            return *pair.add(PAIR_SECOND_2).cast::<Ptr>();
        }
        let address = resolve(module, name);
        *LITERALS.access(Ordered::Word, table, key).cast::<Ptr>() = address;
        address
    }
}
pub(super) unsafe fn function(module: Ptr, declaration: Ptr) -> Ptr {
    unsafe {
        let table = module.add(AS_MODULE_FUNC_MAP);
        if let Some(pair) = Key::Text.pair(table, declaration) {
            return *pair.add(PAIR_SECOND_3).cast::<Ptr>();
        }
        let function = ffi::as_i_script_module_get_function_by_decl(
            *module.add(AS_MODULE_MODULE).cast::<Ptr>(),
            view::characters(declaration).first,
        );
        // Keep common absent hooks cheap without retaining a new string
        // forever for each failed, dynamically named action.
        if !function.is_null() || hash::size(table) < 256 {
            *FUNCTIONS
                .access(Key::Text, table, declaration)
                .cast::<Ptr>() = function;
        }
        function
    }
}

pub(super) unsafe fn release(module: Ptr) {
    unsafe {
        FUNCTIONS.release(module.add(AS_MODULE_FUNC_MAP));
        NAMES.release(module.add(AS_MODULE_VAR_PTR_BY_NAME));
        LITERALS.free(module.add(AS_MODULE_FAST_VAR_PTR_MAP));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn collisions_absences_and_recompile() {
        assert_eq!(hash_name(b"hello"), 0xa430_d846_80aa_bd0b);
        unsafe {
            let mut map = [0u64; 7];
            let vars = map.as_mut_ptr().cast();
            view::owners::chain(vars);
            let mut slots = [3u32, 4u32];
            let first = slots.as_mut_ptr().cast::<u8>();
            let next = first.add(4);
            let collision = 17;
            assert_eq!(named(vars, b"hp", collision, || first), first);
            assert_eq!(named(vars, b"speed", collision, || next), next);
            assert_eq!(named(vars, b"hp", collision, || panic!("lost hit")), first);
            assert!(named(vars, b"missing", 11, || NULL).is_null());
            assert!(named(vars, b"missing", 11, || panic!("lost miss")).is_null());
            for i in 0..8192u64 {
                let k = format!("large_script_variable_{i}");
                let hash = hash_name(k.as_bytes());
                assert_eq!(named(vars, k.as_bytes(), hash, || next), next);
            }
            for i in (0..8192u64).rev() {
                let k = format!("large_script_variable_{i}");
                assert_eq!(
                    named(vars, k.as_bytes(), hash_name(k.as_bytes()), || panic!(
                        "lost hit on rehash"
                    )),
                    next
                );
            }
            assert_eq!(hash::size(vars), 8194);
            NAMES.clear(vars);
            assert_eq!(named(vars, b"hp", collision, || next), next);
            assert_eq!(named(vars, b"missing", 11, || first), first);
            NAMES.release(vars);
        }
    }
}
