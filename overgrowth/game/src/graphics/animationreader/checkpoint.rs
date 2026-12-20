//! The timeline must use the same asset manager and AttachTo as normal
//! playback. The primary clip and optional blend track have different roles.
use super::*;
use crate::{
    asset::{asset::animation::return_animation_asset_ref, assetref},
    text,
};

pub(crate) unsafe fn path<'a>(reference: Ptr) -> &'a [u8] {
    unsafe {
        let asset = assetref::get(reference);
        if asset.is_null() {
            &[]
        } else {
            text::bytes(asset.add(ASSET_PATH))
        }
    }
}

pub(crate) unsafe fn load(reader: Ptr, data: &[u8], secondary: bool) -> bool {
    unsafe {
        let name = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
        let path =
            name.create(|p| text::from_bytes(p, data.as_ptr().cast_mut(), data.len() as u64));
        let reference = std::pin::pin!(Storage::<16>::new(Some(assetref::release)));
        let clip = reference.create(|dst| return_animation_asset_ref(dst, path));
        if !assetref::valid(clip) {
            return false;
        }
        if secondary {
            assetref::assign(reader.add(ANIMATION_READER_BLEND_ANIM), clip);
        } else {
            animation_reader_attach_to(reader, clip);
        }
        true
    }
}
