//! Images/nv_image from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: nv_image.cpp
//      Developer: Wolfire Games LLC
//    Description: This is a file from an Nvidia image library, with some
//                 modification made by Wolfire.
//        License: Read below
//-----------------------------------------------------------------------------
//
// nvImage.cpp - Image support class
//
// The nvImage class implements an interface for a multipurpose image
// object. This class is useful for loading and formating images
// for use as textures. The class supports dds, png, and hdr formats.
//
// This file implements the format independent interface.
//
// Author: Evan Hart
// Email: sdkfeedback@nvidia.com
//
// Copyright (c) NVIDIA Corporation. All rights reserved.
////////////////////////////////////////////////////////////////////////////////

#[rustfmt::skip]
#[path = "bindings/nv_image.rs"]
mod ffi;
use crate::{Ptr, view};

const IMAGE_WIDTH: usize = 8;
const IMAGE_HEIGHT: usize = 12;
const IMAGE_DEPTH: usize = 16;
const IMAGE_LEVEL_COUNT: usize = 20;
const IMAGE_FACES: usize = 24;
const IMAGE_FORMAT: usize = 28;
const IMAGE_INTERNAL_FORMAT: usize = 32;
const IMAGE_TYPE: usize = 36;
const IMAGE_ELEMENT_SIZE: usize = 40;
const IMAGE_DATA: usize = 48;
// nv2::Image has a single virtual destructor and one vector of owned
// surface arrays. Texture data may have multiple faces and mip levels.
crate::class::root_class!("N3nv25ImageE";destroy_image_image,delete_image);

// nv2::Image::Image
pub(crate) unsafe extern "C" fn initialize_image_image(this: Ptr) {
    unsafe {
        this.cast::<*const ()>().write(VIRTUALS);
        view::owners::vector(this.add(IMAGE_DATA));
        *this.add(IMAGE_WIDTH).cast::<i32>() = 0i32;
        *this.add(IMAGE_HEIGHT).cast::<i32>() = 0i32;
        *this.add(IMAGE_DEPTH).cast::<i32>() = 0i32;
        *this.add(IMAGE_LEVEL_COUNT).cast::<i32>() = 0i32;
        *this.add(IMAGE_FACES).cast::<i32>() = 0i32;
        *this.add(IMAGE_FORMAT).cast::<u32>() = 6408i32 as u32;
        *this.add(IMAGE_INTERNAL_FORMAT).cast::<u32>() = 32856i32 as u32;
        *this.add(IMAGE_TYPE).cast::<u32>() = 5121i32 as u32;
        *this.add(IMAGE_ELEMENT_SIZE).cast::<i32>() = 0i32;
    }
}

// nv2::Image::~Image
pub(crate) unsafe extern "C" fn destroy_image_image(this: Ptr) {
    unsafe {
        this.cast::<*const ()>().write(VIRTUALS);
        image_free_data(this);
        view::owners::free(this.add(IMAGE_DATA));
    }
}

unsafe extern "C" fn delete_image(p: Ptr) {
    unsafe {
        destroy_image_image(p);
        view::allocations::delete_scalar::<72>(p);
    }
}

// nv2::Image::freeData
pub(crate) unsafe extern "C" fn image_free_data(this: Ptr) {
    unsafe {
        let surfaces = this.add(IMAGE_DATA);
        for slot in view::elements::<8>(surfaces).iter() {
            ffi::delete_unsigned_char(slot.cast::<Ptr>().read());
        }
        ffi::vector_clear(surfaces);
    }
}

pub(crate) unsafe fn is_cube(this: Ptr) -> bool {
    unsafe { this.add(IMAGE_FACES).cast::<i32>().read() > 0 }
}

pub(crate) unsafe fn is_compressed(this: Ptr) -> bool {
    let format = unsafe { this.add(IMAGE_FORMAT).cast::<u32>().read() };
    // S3TC DXT1/3/5 and the signed and unsigned LATC formats.
    matches!(format, 0x83f0..=0x83f3 | 0x8c70..=0x8c73)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn surfaces_release_before_header_storage() {
        unsafe {
            let mut storage = [u64::MAX; 9];
            let p = storage.as_mut_ptr().cast::<u8>();
            initialize_image_image(p);
            assert_eq!(p.add(IMAGE_TYPE).cast::<u32>().read(), 5121);
            assert!(!is_compressed(p) && !is_cube(p));
            let entries = p.add(IMAGE_DATA);
            for n in [16, 8, 4] {
                let mut data = view::allocations::new_array::<1>(n);
                view::records::WIDE.push(entries, (&raw mut data).cast());
            }
            assert_eq!(view::elements::<8>(entries).len(), 3);
            image_free_data(p);
            assert!(view::elements::<8>(entries).is_empty());
            destroy_image_image(p);
        }
    }
}
