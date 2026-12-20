//! Editor connections, imported skeletal attachments, and live item
//! handles. The serialized record names an attachment. A live connection
//! holds an AssetRef instead and must participate in asset retention.
use crate::{
    Ptr,
    asset::{assetmanager::sync, assetref},
    text,
    view::{element::Ops, initial, records::matrix, release, strings::Record},
};

const BONES: usize = 20;
const BONE_BYTES: usize = 72;
const CONNECTION: Record = Record::new(48, &[8]);
pub(crate) const CHILDREN: Ops = Ops::initialized(48, child);
pub(crate) const ATTACHED: Ops = Ops::initialized(312, attached);
pub(crate) const DATA: Ops = Ops::owned(
    48,
    initial::item_connection_data,
    release::item_connection_data,
    copy_data,
    take_data,
)
.assignments(assign_data, shift_data);
pub(crate) const LIVE: Ops =
    Ops::copying(32, init_item, drop_item, copy_item).assignments(assign_item, assign_item);

pub(crate) unsafe extern "C" fn child(dst: Ptr) {
    unsafe {
        dst.write_bytes(0, 48);
        // Group::Child stores its relative quaternion as x,y,z,w.
        dst.add(32).cast::<f32>().write(1.);
    }
}
pub(crate) unsafe extern "C" fn bone(dst: Ptr) {
    unsafe {
        dst.write_bytes(0, 8);
        matrix(dst.add(8))
    }
}
pub(crate) unsafe extern "C" fn attached(dst: Ptr) {
    unsafe {
        dst.write_bytes(0, BONES);
        for i in 0..4 {
            bone(dst.add(BONES + i * BONE_BYTES));
        }
    }
}
pub(crate) unsafe extern "C" fn copy_attachment(dst: Ptr, src: Ptr) {
    unsafe { dst.copy_from_nonoverlapping(src, 312) }
}
pub(crate) unsafe extern "C" fn copy_data(dst: Ptr, src: Ptr) {
    unsafe { CONNECTION.copy(dst, src) }
}
unsafe extern "C" fn take_data(dst: Ptr, src: Ptr) {
    unsafe { CONNECTION.take(dst, src) }
}
unsafe extern "C" fn assign_data(dst: Ptr, src: Ptr) {
    unsafe {
        CONNECTION.assign(dst, src);
    }
}
unsafe extern "C" fn shift_data(dst: Ptr, src: Ptr) {
    if dst != src {
        unsafe {
            dst.copy_from_nonoverlapping(src, 8);
            text::replace(dst.add(8), src.add(8));
            dst.add(40).copy_from_nonoverlapping(src.add(40), 4);
        }
    }
}
pub(crate) unsafe extern "C" fn init_item(dst: Ptr) {
    unsafe {
        dst.write_bytes(0, 32);
        sync::attachment::init(dst.add(8));
    }
}
pub(crate) unsafe extern "C" fn drop_item(dst: Ptr) {
    unsafe { assetref::release(dst.add(8)) }
}
unsafe extern "C" fn copy_item(dst: Ptr, src: Ptr) {
    unsafe {
        dst.copy_from_nonoverlapping(src, 8);
        sync::attachment::copy(dst.add(8), src.add(8));
        dst.add(24).write(src.add(24).read());
    }
}
unsafe extern "C" fn assign_item(dst: Ptr, src: Ptr) {
    if dst != src {
        unsafe {
            dst.copy_from_nonoverlapping(src, 8);
            assetref::assign(dst.add(8), src.add(8));
            dst.add(24).write(src.add(24).read());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn new_attachment_and_group_transforms_start_unrotated() {
        let mut record = [u64::MAX; 39];
        let p = record.as_mut_ptr().cast();
        unsafe {
            attached(p);
            for i in 0..4 {
                let c = p.add(BONES + i * BONE_BYTES);
                assert_eq!(*c.cast::<[i32; 2]>(), [0; 2]);
                assert_eq!(
                    *c.add(8).cast::<[f32; 16]>(),
                    std::array::from_fn(|j| if j % 5 == 0 { 1. } else { 0. })
                );
            }
            child(p);
            assert_eq!(*p.add(20).cast::<[f32; 4]>(), [0., 0., 0., 1.]);
        }
    }
}
