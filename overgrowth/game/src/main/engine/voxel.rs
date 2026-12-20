//! Rasterizer scratch storage. Each grid column owns its own list of
//! spans. The global display grid persists after a local rasterization.
use super::*;
use crate::view::{list::COLUMNS, owners};

pub(crate) unsafe extern "C" fn init(dst: Ptr) {
    unsafe {
        owners::vector(dst.add(VOXEL_FIELD_SPANS));
        dst.add(VOXEL_FIELD_VOXEL_FIELD_DIMS).write_bytes(0, 12);
        dst.add(VOXEL_FIELD_VOXEL_FIELD_BOUNDS).write_bytes(0, 24);
        dst.add(VOXEL_FIELD_VOXEL_SIZE).cast::<f32>().write(0.5);
    }
}
pub(crate) unsafe extern "C" fn assign(dst: Ptr, src: Ptr) -> Ptr {
    if dst != src {
        unsafe {
            COLUMNS.assign(dst.add(VOXEL_FIELD_SPANS), src.add(VOXEL_FIELD_SPANS));
            dst.add(VOXEL_FIELD_VOXEL_FIELD_DIMS)
                .copy_from_nonoverlapping(src.add(VOXEL_FIELD_VOXEL_FIELD_DIMS), 40);
        }
    }
    dst
}
pub(crate) unsafe extern "C" fn destroy(dst: Ptr) {
    unsafe { COLUMNS.free(dst.add(VOXEL_FIELD_SPANS)) }
}
