//! Host arguments to the AngelScript VM. Scalar addresses must remain
//! stable while the descriptor vector reallocates. Each scalar type has
//! a separate linked list of copies. Objects and strings are borrowed.
//! From Scripting/angelscript/asarglist.h. Copyright 2022 Wolfire Games LLC.
//! SPDX-License-Identifier: Apache-2.0
use crate::{
    Ptr, text,
    view::{list, owners, vector::Ops},
};

const ARGUMENT: usize = 72;
const ARGUMENTS: Ops = Ops::copying(ARGUMENT, init_arg, destroy_arg, copy_arg);
const LOCALS: [(usize, usize); 5] = [(24, 1), (48, 4), (72, 4), (96, 4), (120, 8)];
const OBJECT_VALUE: u32 = 7;

unsafe extern "C" {
    #[link_name = "_ZN4Json5ValueC1ENS_9ValueTypeE"]
    fn json(dst: Ptr, kind: u32);
    #[link_name = "_ZN4Json5ValueC1ERKS0_"]
    fn copy_json(dst: Ptr, src: Ptr);
    #[link_name = "_ZN4Json5ValueD1Ev"]
    fn drop_json(dst: Ptr);
}

pub(crate) unsafe extern "C" fn init_arg(dst: Ptr) {
    unsafe {
        dst.write_bytes(0, 16);
        text::empty(dst.add(16));
        json(dst.add(48), OBJECT_VALUE);
    }
}
unsafe extern "C" fn copy_arg(dst: Ptr, src: Ptr) {
    unsafe {
        dst.copy_from_nonoverlapping(src, 16);
        text::copy(dst.add(16), src.add(16));
        copy_json(dst.add(48), src.add(48));
    }
}
pub(crate) unsafe extern "C" fn destroy_arg(arg: Ptr) {
    unsafe {
        drop_json(arg.add(48));
        text::destroy(arg.add(16));
    }
}
pub(crate) unsafe extern "C" fn init(args: Ptr) {
    unsafe {
        owners::vector(args);
        for (at, _) in LOCALS {
            owners::list(args.add(at));
        }
    }
}
pub(crate) unsafe extern "C" fn clear(args: Ptr) {
    unsafe {
        ARGUMENTS.clear(args);
        for (at, bytes) in LOCALS {
            Ops::plain(bytes).list_clear(args.add(at));
        }
    }
}
pub(crate) unsafe extern "C" fn destroy(args: Ptr) {
    unsafe {
        for (at, bytes) in LOCALS.into_iter().rev() {
            Ops::plain(bytes).list_clear(args.add(at));
        }
        ARGUMENTS.free(args);
    }
}
pub(crate) unsafe extern "C" fn size(args: Ptr) -> u32 {
    unsafe { ARGUMENTS.len(args) as u32 }
}
pub(crate) unsafe extern "C" fn at(args: Ptr, index: i32) -> Ptr {
    unsafe { ARGUMENTS.at(args, index as u64) }
}
unsafe fn append(args: Ptr, tag: u32, value: Ptr) {
    unsafe {
        ARGUMENTS.construct(args, |dst| {
            init_arg(dst);
            dst.cast::<u32>().write(tag);
            dst.add(8).cast::<Ptr>().write(value);
        });
    }
}
unsafe fn scalar(args: Ptr, tag: u32, value: Ptr, slot: usize) {
    unsafe {
        let (at, bytes) = LOCALS[slot];
        let items = args.add(at);
        Ops::plain(bytes).list_push(items, value, false, false);
        append(args, tag, list::back(items));
    }
}

pub(crate) unsafe extern "C" fn boolean(args: Ptr, value: Ptr) {
    unsafe { scalar(args, 7, value, 0) }
}
pub(crate) unsafe extern "C" fn integer(args: Ptr, value: Ptr) {
    unsafe { scalar(args, 1, value, 1) }
}
pub(crate) unsafe extern "C" fn unsigned(args: Ptr, value: Ptr) {
    unsafe { scalar(args, 2, value, 2) }
}
pub(crate) unsafe extern "C" fn float(args: Ptr, value: Ptr) {
    unsafe { scalar(args, 3, value, 3) }
}
pub(crate) unsafe extern "C" fn address(args: Ptr, value: Ptr) {
    unsafe { append(args, 5, value) }
}
pub(crate) unsafe extern "C" fn object(args: Ptr, value: Ptr) {
    unsafe { append(args, 6, value) }
}
pub(crate) unsafe extern "C" fn string(args: Ptr, value: Ptr) {
    unsafe { append(args, 8, value) }
}
