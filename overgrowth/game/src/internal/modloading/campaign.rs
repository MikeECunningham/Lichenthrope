//! Campaign metadata crosses mod scope, menu scripts, the lobby, and save
//! loading. Paths are fixed buffers. The two vectors and the parameter
//! subtree must have independent storage in every script-visible copy.
use super::*;
use crate::{
    text,
    view::{initial, records::TEXT, release},
};

pub(crate) const ATTRIBUTES: Ops = Ops::plain(290);
pub(crate) const POSES: Ops = Ops::plain(323);
pub(crate) const MENU_ITEMS: Ops = Ops::plain(612);
pub(crate) const DEPENDENCIES: Ops = Ops::owned(
    56,
    initial::mod_dependency,
    release::mod_dependency,
    copy_dependency,
    move_dependency,
);
pub(crate) const CAMPAIGNS: Ops =
    Ops::owned(1168, empty, destroy, copy, relocate).assignments(set_campaign, take_campaign);
unsafe extern "C" fn take_campaign(dst: Ptr, src: Ptr) {
    if dst != src {
        unsafe {
            inline_fields(dst, src);
            ATTRIBUTES.assign_move(dst.add(CAMPAIGN_ATTRIBUTES), src.add(CAMPAIGN_ATTRIBUTES));
            LEVELS.assign_move(dst.add(CAMPAIGN_LEVELS), src.add(CAMPAIGN_LEVELS));
            take_parameter(dst.add(CAMPAIGN_PARAMETER), src.add(CAMPAIGN_PARAMETER));
        }
    }
}

unsafe extern "C" fn copy_dependency(dst: Ptr, src: Ptr) {
    unsafe {
        text::copy(dst, src);
        TEXT.init_copy(
            dst.add(MOD_DEPENDENCY_VERSIONS),
            src.add(MOD_DEPENDENCY_VERSIONS),
        );
    }
}
unsafe extern "C" fn move_dependency(dst: Ptr, src: Ptr) {
    unsafe {
        text::move_to(dst, src);
        owners::take(
            dst.add(MOD_DEPENDENCY_VERSIONS),
            src.add(MOD_DEPENDENCY_VERSIONS),
        );
    }
}

pub(crate) unsafe extern "C" fn empty(dst: Ptr) {
    unsafe {
        dst.write_bytes(0, 1168);
        initialize_parameter_parameter(dst.add(CAMPAIGN_PARAMETER));
    }
}
pub(crate) unsafe extern "C" fn destroy(value: Ptr) {
    unsafe {
        drop_parameter(value.add(CAMPAIGN_PARAMETER));
        LEVELS.free(value.add(CAMPAIGN_LEVELS));
        ATTRIBUTES.free(value.add(CAMPAIGN_ATTRIBUTES));
    }
}

unsafe fn inline_fields(dst: Ptr, src: Ptr) {
    unsafe {
        ptr::copy_nonoverlapping(src, dst, CAMPAIGN_ATTRIBUTES);
        ptr::copy_nonoverlapping(
            src.add(CAMPAIGN_SUPPORTS_ONLINE),
            dst.add(CAMPAIGN_SUPPORTS_ONLINE),
            2,
        );
    }
}
pub(crate) unsafe extern "C" fn copy(dst: Ptr, src: Ptr) {
    unsafe {
        inline_fields(dst, src);
        ATTRIBUTES.init_copy(dst.add(CAMPAIGN_ATTRIBUTES), src.add(CAMPAIGN_ATTRIBUTES));
        LEVELS.init_copy(dst.add(CAMPAIGN_LEVELS), src.add(CAMPAIGN_LEVELS));
        copy_parameter(dst.add(CAMPAIGN_PARAMETER), src.add(CAMPAIGN_PARAMETER));
    }
}
unsafe extern "C" fn relocate(dst: Ptr, src: Ptr) {
    unsafe {
        inline_fields(dst, src);
        owners::take(dst.add(CAMPAIGN_ATTRIBUTES), src.add(CAMPAIGN_ATTRIBUTES));
        owners::take(dst.add(CAMPAIGN_LEVELS), src.add(CAMPAIGN_LEVELS));
        move_parameter(dst.add(CAMPAIGN_PARAMETER), src.add(CAMPAIGN_PARAMETER));
    }
}
unsafe extern "C" fn set_campaign(dst: Ptr, src: Ptr) {
    if dst != src {
        unsafe {
            inline_fields(dst, src);
            ATTRIBUTES.assign(dst.add(CAMPAIGN_ATTRIBUTES), src.add(CAMPAIGN_ATTRIBUTES));
            LEVELS.assign(dst.add(CAMPAIGN_LEVELS), src.add(CAMPAIGN_LEVELS));
            set_parameter(dst.add(CAMPAIGN_PARAMETER), src.add(CAMPAIGN_PARAMETER));
        }
    }
}
pub(crate) unsafe fn assign(dst: Ptr, src: Ptr) -> Ptr {
    unsafe { set_campaign(dst, src) };
    dst
}
