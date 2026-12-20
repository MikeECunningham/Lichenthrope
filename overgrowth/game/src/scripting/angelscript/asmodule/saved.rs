// Copyright 2022 Wolfire Games LLC. Modified by Overgrowth Online (crxhvrd).
// SPDX-License-Identifier: Apache-2.0
//! In-process AngelScript recompile state. A VarStorage copy owns its
//! strings but shares the saved value until it is put on one ownership
//! list. Only destroy_payload() descends into values. Clearing a temporary
//! or moving a list entry never consumes a script handle or payload.

use super::*;
use crate::{
    text,
    view::{
        allocations::{delete_scalar, new_scalar},
        owners, release,
        vector::Ops,
    },
};
use std::ptr;

// Keep script type IDs separate from the tags in VarStorage (notably
// the signed and unsigned 16-bit cases added later to the latter).
const SCALARS: [(u32, u32, usize); 10] = [
    (AS_TYPEID_BOOL, VS_BOOL, 1),
    (AS_TYPEID_INT8, VS_INT8, 1),
    (AS_TYPEID_INT16, VS_INT16, 2),
    (AS_TYPEID_INT32, VS_INT32, 4),
    (AS_TYPEID_INT64, VS_INT64, 8),
    (AS_TYPEID_UINT8, VS_UINT8, 1),
    (AS_TYPEID_UINT16, VS_UINT16, 2),
    (AS_TYPEID_UINT32, VS_UINT32, 4),
    (AS_TYPEID_UINT64, VS_UINT64, 8),
    (AS_TYPEID_FLOAT, VS_FLOAT, 4),
];
fn scalar_size(tag: u32) -> Option<usize> {
    SCALARS.iter().find(|(_, t, _)| *t == tag).map(|x| x.2)
}

pub(super) unsafe fn primitive(record: Ptr, id: i32, value: Ptr) -> bool {
    let Some(&(_, tag, width)) = SCALARS.iter().find(|(t, _, _)| *t == id as u32) else {
        return false;
    };
    unsafe {
        let saved = crate::view::allocations::copy_scalar(value, width);
        *record.add(VAR_STORAGE_TYPE).cast::<u32>() = tag;
        *record.add(VAR_STORAGE_VAR).cast::<Ptr>() = saved;
    }
    true
}
pub(super) unsafe fn restore_primitive(record: Ptr, dst: Ptr) -> bool {
    unsafe {
        let tag = *record.add(VAR_STORAGE_TYPE).cast::<u32>();
        let Some(n) = scalar_size(tag) else {
            return false;
        };
        ptr::copy(*record.add(VAR_STORAGE_VAR).cast::<Ptr>(), dst, n);
    }
    true
}

pub(super) unsafe fn destroy_payload(record: Ptr) {
    unsafe {
        let tag = *record.add(VAR_STORAGE_TYPE).cast::<u32>();
        let value = record.add(VAR_STORAGE_VAR).cast::<Ptr>().replace(NULL);
        if value.is_null() {
            return;
        }
        if let Some(n) = scalar_size(tag) {
            crate::view::allocations::free_scalar(value, n);
            return;
        }
        match tag {
            VS_ENUM => ffi::delete_char_2(value),
            VS_APP_OBJ => {
                app_object_destroy(value);
                delete_scalar::<24>(value);
            }
            VS_APP_OBJ_HANDLE => {
                app_object_handle_destroy(value);
                delete_scalar::<16>(value);
            }
            VS_SCRIPT_OBJ => {
                let fields = value.add(SCRIPT_OBJECT_STORAGE);
                release_records(fields);
                text::destroy(value.add(SCRIPT_OBJECT_NAME_SPACE));
                text::destroy(value.add(SCRIPT_OBJECT_TYPE_NAME));
                delete_scalar::<96>(value);
            }
            VS_TEMPLATE => {
                template_object_destroy(value);
                text::destroy(value.add(TEMPLATE_OBJECT_SUB_TYPE_NAME));
                delete_scalar::<48>(value);
            }
            // Handles use the original address as an identity key.
            VS_SCRIPT_OBJ_HANDLE | VS_TEMPLATE_HANDLE | VS_UNKNOWN => {}
            _ => eprintln!("AngelScript cannot release saved variable type {tag}"),
        }
    }
}

pub(super) const VALUES: Ops = Ops::owned(
    80,
    initialize_var_storage_var_storage,
    release::var_storage,
    copy_record,
    move_record,
);
pub(super) const INSTANCES: Ops = Ops::owned(
    104,
    init_instance,
    release::script_object_instance,
    copy_instance,
    move_instance,
);
pub(super) const REMAPS: Ops = Ops::plain(32);

pub(super) unsafe extern "C" fn copy_record(dst: Ptr, src: Ptr) {
    unsafe {
        ptr::copy_nonoverlapping(src, dst, 8);
        for at in [VAR_STORAGE_NAME, VAR_STORAGE_TYPE_NAME] {
            text::copy(dst.add(at), src.add(at));
        }
        ptr::copy_nonoverlapping(src.add(VAR_STORAGE_VAR), dst.add(VAR_STORAGE_VAR), 8);
    }
}
unsafe extern "C" fn move_record(dst: Ptr, src: Ptr) {
    unsafe {
        ptr::copy_nonoverlapping(src, dst, 8);
        for at in [VAR_STORAGE_NAME, VAR_STORAGE_TYPE_NAME] {
            text::move_to(dst.add(at), src.add(at));
        }
        ptr::copy_nonoverlapping(src.add(VAR_STORAGE_VAR), dst.add(VAR_STORAGE_VAR), 8);
    }
}
unsafe extern "C" fn init_instance(dst: Ptr) {
    unsafe {
        dst.write_bytes(0, SCRIPT_OBJECT_INSTANCE_VAR);
        initialize_var_storage_var_storage(dst.add(SCRIPT_OBJECT_INSTANCE_VAR));
    }
}
unsafe extern "C" fn copy_instance(dst: Ptr, src: Ptr) {
    unsafe {
        ptr::copy_nonoverlapping(src, dst, SCRIPT_OBJECT_INSTANCE_VAR);
        copy_record(
            dst.add(SCRIPT_OBJECT_INSTANCE_VAR),
            src.add(SCRIPT_OBJECT_INSTANCE_VAR),
        );
    }
}
unsafe extern "C" fn move_instance(dst: Ptr, src: Ptr) {
    unsafe {
        ptr::copy_nonoverlapping(src, dst, SCRIPT_OBJECT_INSTANCE_VAR);
        move_record(
            dst.add(SCRIPT_OBJECT_INSTANCE_VAR),
            src.add(SCRIPT_OBJECT_INSTANCE_VAR),
        );
    }
}
pub(super) unsafe fn release_records(list: Ptr) {
    unsafe {
        view::list::visit(list, |v| destroy_payload(v));
        VALUES.list_clear(list);
    }
}
pub(super) unsafe fn release_all(records: Ptr, handles: Ptr) {
    unsafe {
        release_records(records);
        view::list::visit(handles, |instance| script_object_instance_destroy(instance));
        INSTANCES.list_clear(handles);
    }
}

pub(super) unsafe fn script() -> Ptr {
    unsafe {
        let value = new_scalar::<96>();
        text::empty(value.add(SCRIPT_OBJECT_TYPE_NAME));
        text::empty(value.add(SCRIPT_OBJECT_NAME_SPACE));
        owners::list(value.add(SCRIPT_OBJECT_STORAGE));
        value
    }
}
pub(super) unsafe fn template() -> Ptr {
    unsafe {
        let value = new_scalar::<48>();
        text::empty(value.add(TEMPLATE_OBJECT_SUB_TYPE_NAME));
        initialize_template_object_template_object(value);
        value
    }
}
pub(super) unsafe fn native() -> Ptr {
    unsafe {
        let value = new_scalar::<24>();
        initialize_app_object_app_object(value);
        value
    }
}
pub(super) unsafe fn handle() -> Ptr {
    unsafe {
        let value = new_scalar::<16>();
        initialize_app_object_handle_app_object_handle(value);
        value
    }
}
pub(super) unsafe fn label() -> Ptr {
    unsafe {
        let value = new_scalar::<32>();
        text::empty(value);
        value
    }
}
pub(super) unsafe fn delete_label(value: Ptr) {
    if !value.is_null() {
        unsafe {
            text::destroy(value);
            delete_scalar::<32>(value);
        }
    }
}

pub(super) unsafe extern "C" fn clear_2(p: Ptr) {
    unsafe {
        VALUES.list_clear(p);
    }
}

pub(super) unsafe extern "C" fn clear_3(p: Ptr) {
    unsafe {
        INSTANCES.list_clear(p);
    }
}

pub(super) unsafe fn push_3(p: Ptr, v: Ptr) {
    unsafe {
        INSTANCES.list_push(p, v, true, false);
    }
}

pub(super) unsafe extern "C" fn clear_4(p: Ptr) {
    unsafe {
        REMAPS.list_clear(p);
    }
}

pub(super) unsafe fn push_4(p: Ptr, v: Ptr) {
    unsafe {
        REMAPS.list_push(p, v, false, false);
    }
}

#[cfg(test)]
#[path = "saved_test.rs"]
mod tests;
