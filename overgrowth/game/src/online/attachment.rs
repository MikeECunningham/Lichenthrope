//! An attachment slot owns a single attachment handle. Editor, gear and
//! inventory queries all use the same initialization and reference counts.
use crate::{
    Ptr,
    asset::{assetmanager::sync::attachment, assetref},
};
const REFERENCE: usize = 16;
const MIRRORED: usize = 32;

pub(crate) unsafe fn init(slot: Ptr) {
    unsafe {
        slot.write_bytes(0, 40);
        attachment::init(slot.add(REFERENCE));
    }
}

pub(crate) unsafe extern "C" fn destroy(slot: Ptr) {
    unsafe {
        assetref::release(slot.add(REFERENCE));
    }
}

pub(crate) unsafe fn assign(dst: Ptr, src: Ptr) -> Ptr {
    if dst != src {
        unsafe {
            dst.copy_from_nonoverlapping(src, REFERENCE);
            assetref::assign(dst.add(REFERENCE), src.add(REFERENCE));
            dst.add(MIRRORED).write(src.add(MIRRORED).read());
        }
    }
    dst
}
