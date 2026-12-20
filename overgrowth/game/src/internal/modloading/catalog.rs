// Copyright 2022 Wolfire Games LLC
// SPDX-License-Identifier: Apache-2.0
//! A mod level owns a recursive parameter tree. Each node's fixed strings
//! are inline and its children are a separate vector. Preserve their source
//! order, including entries with duplicate names.
use super::*;
use crate::view::{
    allocations::{delete_scalar, new_scalar},
    owners,
    vector::Ops,
};
use std::ptr;

const CHILDREN: usize = PARAMETER_PARAMETERS;
const LEVEL_CHILDREN: usize = LEVEL_PARAMETER + CHILDREN;
pub(crate) const ITEMS: Ops = Ops::plain(772);
pub(crate) const PARAMETERS: Ops = Ops::owned(
    208,
    initialize_parameter_parameter,
    drop_parameter,
    copy_parameter,
    move_parameter,
)
.assignments(set_parameter, take_parameter);
pub(crate) const LEVELS: Ops =
    Ops::owned(824, level, drop_level, copy_level, move_level).assignments(set_level, take_level);

pub(crate) unsafe extern "C" fn level(dst: Ptr) {
    unsafe {
        dst.write_bytes(0, 824);
        initialize_parameter_parameter(dst.add(LEVEL_PARAMETER));
    }
}
pub(crate) unsafe fn new_level() -> Ptr {
    unsafe {
        let dst = new_scalar::<824>();
        level(dst);
        dst
    }
}
pub(crate) unsafe fn delete_level(level: Ptr) {
    if !level.is_null() {
        unsafe {
            drop_level(level);
            delete_scalar::<824>(level);
        }
    }
}

macro_rules! node {
    ($at:expr, $copy:ident, $move:ident, $set:ident, $take:ident, $assign:ident, $drop:ident) => {
        pub(crate) unsafe extern "C" fn $copy(dst: Ptr, src: Ptr) {
            unsafe {
                ptr::copy_nonoverlapping(src, dst, $at);
                PARAMETERS.init_copy(dst.add($at), src.add($at));
            }
        }
        unsafe extern "C" fn $move(dst: Ptr, src: Ptr) {
            unsafe {
                ptr::copy_nonoverlapping(src, dst, $at);
                owners::take(dst.add($at), src.add($at));
            }
        }
        unsafe extern "C" fn $set(dst: Ptr, src: Ptr) {
            unsafe {
                if dst != src {
                    ptr::copy(src, dst, $at);
                    PARAMETERS.assign(dst.add($at), src.add($at));
                }
            }
        }
        unsafe extern "C" fn $take(dst: Ptr, src: Ptr) {
            unsafe {
                ptr::copy(src, dst, $at);
                PARAMETERS.assign_move(dst.add($at), src.add($at));
            }
        }
        pub(crate) unsafe fn $assign(dst: Ptr, src: Ptr) -> Ptr {
            unsafe {
                $set(dst, src);
            }
            dst
        }
        pub(crate) unsafe extern "C" fn $drop(value: Ptr) {
            unsafe {
                PARAMETERS.free(value.add($at));
            }
        }
    };
}
node!(
    CHILDREN,
    copy_parameter,
    move_parameter,
    set_parameter,
    take_parameter,
    assign_parameter,
    drop_parameter
);
node!(
    LEVEL_CHILDREN,
    copy_level,
    move_level,
    set_level,
    take_level,
    assign_level,
    drop_level
);

#[path = "campaign.rs"]
pub(crate) mod campaign;

#[cfg(test)]
#[path = "catalog_test.rs"]
mod tests;
