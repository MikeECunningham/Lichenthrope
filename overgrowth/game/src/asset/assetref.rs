//! Asset/assetref from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: assetref.cpp
//      Developer: Wolfire Games LLC
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
//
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

use super::{assetbase, assetmanager};
use crate::Ptr;
use std::{cmp::Ordering, ptr::null_mut};

// Every AssetRef<T> is one virtual table pointer followed by the owned
// reference. Balance acquisitions here, including synchronous temporaries.
// A native subtype can still have its own complete destructor in slot zero.
pub(super) use interface::INFO as REF_CLASS;
mod interface {
    crate::class::abstract_interface!("12AssetRefBase"; get_type);
}

#[inline]
pub(crate) unsafe fn get(handle: Ptr) -> Ptr {
    unsafe { handle.cast::<Ptr>().add(1).read() }
}
#[inline]
pub(crate) unsafe fn valid(handle: Ptr) -> bool {
    unsafe { !get(handle).is_null() }
}
#[inline]
pub(crate) unsafe fn equal(lhs: Ptr, rhs: Ptr) -> bool {
    unsafe { get(lhs) == get(rhs) }
}
#[inline]
pub(crate) unsafe fn different(lhs: Ptr, rhs: Ptr) -> bool {
    unsafe { !equal(lhs, rhs) }
}
#[inline]
pub(crate) unsafe fn compare(lhs: Ptr, rhs: Ptr) -> Ordering {
    unsafe { assetmanager::index::compare(get(lhs), get(rhs)) }
}

pub(crate) unsafe fn retain_into_empty(handle: Ptr, value: Ptr) {
    unsafe {
        debug_assert!(!valid(handle));
        handle.cast::<Ptr>().add(1).write(value);
        if !value.is_null() {
            assetbase::asset_increment_ref_count(value);
        }
    }
}

pub(crate) unsafe fn clear(handle: Ptr) {
    unsafe {
        let value = get(handle);
        if !value.is_null() {
            assetbase::asset_decrement_ref_count(value);
            handle.cast::<Ptr>().add(1).write(null_mut());
        }
    }
}

pub(crate) unsafe fn assign(lhs: Ptr, rhs: Ptr) -> Ptr {
    unsafe {
        if lhs != rhs {
            clear(lhs);
            retain_into_empty(lhs, get(rhs));
        }
        lhs
    }
}

pub(crate) unsafe extern "C" fn release(handle: Ptr) {
    unsafe {
        clear(handle);
        crate::view::release::virtual_first(handle);
    }
}

pub(crate) unsafe fn new_texture() -> Ptr {
    unsafe {
        let handle = crate::view::allocations::new_scalar::<16>();
        assetmanager::sync::texture_asset::init(handle);
        handle
    }
}

// AssetRef has no move constructor. The temporary and the new slot
// each retain one reference, even when the call passes an rvalue.
use crate::view::{element::Ops, nodes::Field, tree::mutation::Ops as Tree};
macro_rules! handle {
    ($name:ident,$kind:ident) => {
        #[repr(transparent)]
        pub(crate) struct $name([u64; 2]);
        impl Field for $name {
            const DROP: bool = true;
            unsafe fn init(p: Ptr) {
                unsafe { assetmanager::sync::$kind::init(p) }
            }
            unsafe fn copy(p: Ptr, src: Ptr) {
                unsafe { assetmanager::sync::$kind::copy(p, src) }
            }
            unsafe fn take(p: Ptr, src: Ptr) {
                unsafe { Self::copy(p, src) }
            }
            unsafe fn release(p: Ptr) {
                unsafe { release(p) }
            }
        }
    };
}
handle!(Texture, texture_asset);
handle!(Item, item);
handle!(AverageColor, average_color);
handle!(ImageSampler, image_sampler);
handle!(SoundGroup, sound_group);
handle!(SoundGroupInfo, sound_group_info);
handle!(Skeleton, skeleton_asset);
handle!(Material, material);
handle!(Animation, animation_asset);
handle!(AnimationEffect, animation_effect);
handle!(Attachment, attachment);

const fn handles<T: Field>() -> Ops {
    unsafe extern "C" fn init<T: Field>(p: Ptr) {
        unsafe { T::init(p) }
    }
    unsafe extern "C" fn copy<T: Field>(p: Ptr, src: Ptr) {
        unsafe { T::copy(p, src) }
    }
    unsafe extern "C" fn update(p: Ptr, src: Ptr) {
        unsafe {
            assign(p, src);
        }
    }
    Ops::copying(16, init::<T>, release, copy::<T>).assignments(update, update)
}
pub(crate) const TEXTURES: Ops = handles::<Texture>();
pub(crate) const ITEMS: Ops = handles::<Item>();

pub(crate) const THUMBNAILS: Tree = Tree::owned(80, 32, thumbnail, discard_thumbnail);
unsafe extern "C" fn thumbnail(dst: Ptr, key: Ptr, texture: Ptr) {
    unsafe {
        let s = std::ffi::CStr::from_ptr(key.cast::<Ptr>().read().cast()).to_bytes();
        crate::text::from_bytes(dst, s.as_ptr().cast_mut(), s.len() as u64);
        Texture::copy(dst.add(32), texture);
    }
}
unsafe extern "C" fn discard_thumbnail(p: Ptr) {
    unsafe {
        release(p.add(32));
        crate::text::destroy(p);
    }
}
