//! Asset/Asset/animationeffect from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: animationeffect.cpp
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


#[rustfmt::skip]
#[path = "bindings/animationeffect.rs"]
mod ffi;
pub(crate) mod playback;

use crate::{Ptr, Storage, asset::assetref, c_text, text, view};
use lichenthrope_storage::OsStrExt;
use playback::Clip;
use std::{
    ffi::{CString, OsStr},
    path::Path,
    sync::Arc,
};

const VIDEO: usize = 56;
const FRAMES: usize = 88;
// The last word formerly held two unused i32 flags on movie assets.
// The lifetime hooks below own one immutable, shared description in its place.
const CLIP: usize = 112;
type Metadata = Option<Arc<Clip>>;
const _: () = assert!(CLIP + size_of::<Metadata>() == 120);

/// The owner holds a particle-type lease while reading its animation asset.
/// Copy the clip description so a reload cannot invalidate a decoder.
pub(crate) unsafe fn clip(handle: Ptr) -> Metadata {
    let asset = unsafe { assetref::get(handle) };
    if asset.is_null() {
        return None;
    }
    unsafe { (&*asset.add(CLIP).cast::<Metadata>()).clone() }
}

/// The caller consumes the frame synchronously on the asset owner thread.
/// A hot reload may have replaced the old sequence or shortened it.
pub(crate) unsafe fn frame(handle: Ptr, index: u64) -> Option<Ptr> {
    let asset = unsafe { assetref::get(handle) };
    if asset.is_null() {
        return None;
    }
    let frames = unsafe { view::elements::<16>(asset.add(FRAMES)) };
    if index >= frames.len() {
        return None;
    }
    let frame = frames.get(index);
    unsafe { assetref::valid(frame) }.then_some(frame)
}

pub(crate) unsafe extern "C" fn animation_effect_load(this: Ptr, path: Ptr, _flags: u32) -> i32 {
    // SAFETY: the factory constructed the path, frame vector and metadata
    // fields before invoking this loader. A reload drops their old contents.
    unsafe {
        clear(this);
        let request = text::bytes(path);
        let Some(stem) = request
            .get(..request.len().saturating_sub(4))
            .filter(|s| !s.is_empty())
        else {
            return 2;
        };
        let Ok(name) = CString::new([stem, b".ogv"].concat()) else {
            return 2;
        };
        let file = crate::internal::filesystem::locate(&name, 1 | 4, false);
        let metadata = if file.valid() {
            let path = Path::new(OsStr::from_bytes(file.resolved()));
            match Clip::open(path) {
                Ok(clip) => {
                    text::assign_c(this.add(VIDEO), name.as_ptr().cast_mut().cast());
                    clip
                }
                Err(reason) => {
                    eprintln!("Could not read particle movie {}: {reason}", path.display());
                    return 2;
                }
            }
        } else {
            let Some(clip) = load_sequence(this, path, stem) else {
                return 2;
            };
            clip
        };
        *this.add(CLIP).cast::<Metadata>() = Some(Arc::new(metadata));
        0
    }
}

unsafe fn load_sequence(this: Ptr, path: Ptr, stem: &[u8]) -> Option<Clip> {
    unsafe {
        let doc_slot = std::pin::pin!(Storage::<160>::new(Some(ffi::drop_ti_xml_document)));
        let doc = doc_slot.create(|dst| {
            ffi::init_ti_xml_document(dst);
        });
        let loaded = crate::calls::with_text(b"Animation Effect", |kind| {
            ffi::load_xml_retryable(doc, path, kind)
        });
        if !loaded {
            return None;
        }
        let handle_slot = std::pin::pin!(Storage::<8>::new(None));
        let root_slot = std::pin::pin!(Storage::<8>::new(None));
        let handle = handle_slot.create(|dst| {
            ffi::init_ti_xml_handle(dst, doc);
        });
        let element = root_slot.create(|dst| {
            ffi::ti_xml_handle_first_child_element(dst, handle);
        });
        let root = ffi::ti_xml_handle_to_element(element);
        if root.is_null() {
            return None;
        }
        let attr = |key, fallback| {
            let mut n = 0i32;
            if ffi::ti_xml_element_query_int_attribute(root, c_text(key), (&raw mut n).cast()) == 0
            {
                n
            } else {
                fallback
            }
        };
        let count = attr(c"frames", 0);
        let rate = attr(c"framerate", 30);
        if !(1..=65536).contains(&count) {
            return None;
        }
        let clip = Clip::sequence(count as u32, rate.try_into().ok()?)?;
        let digits = count.ilog10() as usize + 1;
        let frames = this.add(FRAMES);
        ffi::vector_resize(frames, count as u64);
        let manager = ffi::engine_get_asset_manager(ffi::engine_instance());
        for i in 0..count {
            let name = [stem, format!("{i:0digits$}.tga").as_bytes()].concat();
            let asset = std::pin::pin!(Storage::<16>::new(Some(assetref::release)));
            let loaded = asset.create(|out| {
                crate::calls::with_text(&name, |filename| {
                    ffi::asset_manager_load_sync(out, manager, filename, 1, 0);
                });
            });
            assetref::assign(view::elements::<16>(frames).get(i as u64), loaded);
        }
        Some(clip)
    }
}

unsafe fn clear(this: Ptr) {
    unsafe {
        text::clear(this.add(VIDEO));
        ffi::vector_clear(this.add(FRAMES));
        *this.add(CLIP).cast::<Metadata>() = None;
    }
}

pub(crate) unsafe extern "C" fn animation_effect_get_load_error_string(_this: Ptr) -> Ptr {
    c_text(c"Invalid particle movie or frame sequence")
}

pub(crate) unsafe extern "C" fn animation_effect_unload(this: Ptr) {
    unsafe { clear(this) }
}

extern "C" fn animation_effect_report_load(_this: Ptr) {}

unsafe fn init(this: Ptr, _owner: Ptr, _id: u32) {
    unsafe { this.add(CLIP).cast::<Metadata>().write(None) }
}
unsafe fn finish(this: Ptr) {
    unsafe { this.add(CLIP).cast::<Metadata>().drop_in_place() }
}
unsafe extern "C" fn animation_effect_new_loader(_this: Ptr) -> Ptr {
    unsafe { crate::asset::assetloaderbase::animationeffect() }
}

crate::asset::lifetime::asset!(
    "15AnimationEffect", crate::asset::assetbase::INFO, 120;
    super::animation_effect_report_load, super::animation_effect_new_loader;
    members {
        56 => crate::view::nodes::Text,
        88 => crate::view::nodes::Entries<crate::asset::assetref::Texture>,
    }
    initialize super::init;
    finish super::finish;
);
