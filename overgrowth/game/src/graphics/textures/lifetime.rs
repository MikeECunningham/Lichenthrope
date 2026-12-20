//! Ownership of the texture service. Mip views retain texture references,
//! so release them before destroying the array their IDs index.
use super::*;
use crate::{
    asset::{assetmanager::sync::texture_asset, assetref},
    text,
    view::{
        nodes::Field,
        owners,
        records::assets::{MIPS, Mip, Reference, TEXTURE_RECORDS},
    },
};

const SIZE: usize = 1464;

pub(super) unsafe extern "C" fn init_mip_view(p: Ptr) {
    unsafe { Mip::init(p) }
}
pub(super) unsafe extern "C" fn drop_mip_view(p: Ptr) {
    unsafe { Mip::release(p) }
}

pub(crate) unsafe extern "C" fn instance() -> Ptr {
    static TEXTURES: OnceValue<SIZE> = OnceValue::new(Some(shutdown));
    unsafe {
        TEXTURES.get(|p| {
            init_fields(p);
            initialize_textures_textures(p);
        })
    }
}

// OnceValue supplies static zero initialization, including the unlocked
// mutex, empty vectors, sampler and unit arrays, and both LOD biases.
unsafe fn init_fields(p: Ptr) {
    unsafe {
        texture_asset::init(p.add(TEXTURES_BLANK_TEXTURE_REF));
        texture_asset::init(p.add(TEXTURES_BLANK_NORMAL_TEXTURE_REF));
        Reference::init(p.add(TEXTURES_DETAIL_COLOR_TEXTURE_REF));
        Reference::init(p.add(TEXTURES_DETAIL_NORMAL_TEXTURE_REF));
        owners::list(p.add(TEXTURES_DEFERRED_DELETE_TEXTURES));
        text::empty(p.add(TEXTURES_CONVERT_FILE_TYPE));
        p.add(TEXTURES_FRAME_RING_TEXEL_UNIT)
            .cast::<i32>()
            .write(-1);
    }
}

unsafe extern "C" fn shutdown(p: Ptr) {
    unsafe {
        // Finish background conversion jobs before releasing their storage.
        destroy_textures_textures(p);
        release_fields(p);
    }
}
unsafe fn release_fields(p: Ptr) {
    unsafe {
        MIPS.free(p.add(TEXTURES_MIP_VIEWS));
        owners::free(p.add(TEXTURES_SAMPLER_CACHE));
        text::destroy(p.add(TEXTURES_CONVERT_FILE_TYPE));
        ffi::list_clear(p.add(TEXTURES_DEFERRED_DELETE_TEXTURES));
        Reference::release(p.add(TEXTURES_DETAIL_NORMAL_TEXTURE_REF));
        Reference::release(p.add(TEXTURES_DETAIL_COLOR_TEXTURE_REF));
        assetref::release(p.add(TEXTURES_BLANK_NORMAL_TEXTURE_REF));
        assetref::release(p.add(TEXTURES_BLANK_TEXTURE_REF));
        owners::free(p.add(TEXTURES_FREE_SPACES));
        TEXTURE_RECORDS.free(p.add(TEXTURES_TEXTURES));
    }
}

/// Linked self-test. Runs without launching a conversion process.
pub(crate) fn cold_texture_service_has_no_live_ids_or_deletions() {
    unsafe {
        let mut service = [0u64; SIZE / 8];
        let p = service.as_mut_ptr().cast::<u8>();
        init_fields(p);
        for at in [
            TEXTURES_DETAIL_COLOR_TEXTURE_REF,
            TEXTURES_DETAIL_NORMAL_TEXTURE_REF,
            TEXTURES_FRAME_RING_TEXEL_UNIT,
        ] {
            assert_eq!(p.add(at).cast::<i32>().read(), -1);
        }
        assert!(text::bytes(p.add(TEXTURES_CONVERT_FILE_TYPE)).is_empty());
        let deferred = p.add(TEXTURES_DEFERRED_DELETE_TEXTURES);
        assert!(ffi::list_empty(deferred));
        let mut entry = [u32::MAX; 5];
        let mip = entry.as_mut_ptr().cast::<u8>();
        init_mip_view(mip);
        assert_eq!(entry, [0, 0, 0, 0, u32::MAX]);
        MIPS.push(p.add(TEXTURES_MIP_VIEWS), mip);
        drop_mip_view(mip);
        release_fields(p);
    }
}
