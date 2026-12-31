// Adapted from Wolfire's Graphics/camera.h. SPDX-License-Identifier: Apache-2.0
//! Local views, a menu preview and the virtual cameras requested by scripts.
//! A local Camera must never move after publication. The SDK list owns
//! those objects, and the index is free to move independently. The virtual
//! table follows the original vector's lifetime and LIFO ID reuse rules.
use super::{CAMERA_PREVIOUS_VIEW, CAMERA_SIZE, camera_get_view_matrix, create_camera};
use crate::{
    NULL, Ptr,
    services::active_cameras_instance as instance,
    view::{elements, list, vector::Ops},
};

// Checked against the SDK in graphics_camera.cpp.
const VIRTUALS: usize = 0;
const AVAILABLE: usize = 24;
const LOCALS: usize = 48;
const INDEX: usize = 72;
const PREVIEW: usize = 96;
const ACTIVE: usize = 1344;
const ACTIVE_ID: usize = 1352;
const PREVIEW_ID: i32 = -2;
const VIRTUAL_BASE: i32 = 1 << 30;

const POINTERS: Ops = Ops::plain(size_of::<Ptr>());
const IDS: Ops = Ops::plain(size_of::<i32>());

// The camera's sole pointer borrows its controller. Moving its matrices,
// vectors and arrays requires no fixups, including on virtual table growth.
unsafe extern "C" fn copy_camera(dst: Ptr, src: Ptr) {
    unsafe { dst.copy_from_nonoverlapping(src, CAMERA_SIZE) }
}
unsafe extern "C" fn drop_camera(_: Ptr) {}
const CAMERAS: Ops = Ops::copying(CAMERA_SIZE, create_camera, drop_camera, copy_camera);

#[derive(Debug, PartialEq, Eq)]
enum CameraId {
    Local(u64),
    Virtual(u64),
    Preview,
    Invalid,
}

fn classify(id: i32) -> CameraId {
    match id {
        PREVIEW_ID => CameraId::Preview,
        VIRTUAL_BASE.. => CameraId::Virtual((id - VIRTUAL_BASE) as u64),
        0.. => CameraId::Local(id as u64),
        _ => CameraId::Invalid,
    }
}

pub(crate) unsafe extern "C" fn current() -> Ptr {
    unsafe { instance().add(ACTIVE).cast::<Ptr>().read() }
}
pub(crate) unsafe extern "C" fn current_id() -> i32 {
    unsafe { instance().add(ACTIVE_ID).cast::<i32>().read() }
}
pub(crate) unsafe extern "C" fn count() -> i32 {
    unsafe { elements::<8>(instance().add(INDEX)).len() as i32 }
}
pub(crate) unsafe extern "C" fn virtuals(owner: Ptr) -> Ptr {
    unsafe { owner.add(VIRTUALS) }
}

unsafe fn indexed(owner: Ptr, id: CameraId) -> Ptr {
    unsafe {
        match id {
            CameraId::Preview => owner.add(PREVIEW),
            CameraId::Invalid => NULL,
            CameraId::Virtual(i) => {
                let cameras = elements::<CAMERA_SIZE>(virtuals(owner));
                if i < cameras.len() {
                    cameras.get(i)
                } else {
                    NULL
                }
            }
            CameraId::Local(i) => {
                let index = elements::<8>(owner.add(INDEX));
                if i < index.len() {
                    index.get(i).cast::<Ptr>().read()
                } else {
                    NULL
                }
            }
        }
    }
}

pub(crate) unsafe extern "C" fn get(id: i32) -> Ptr {
    unsafe { indexed(instance(), classify(id)) }
}

unsafe fn select(owner: Ptr, id: i32) {
    let kind = classify(id);
    unsafe {
        match kind {
            CameraId::Local(i) => {
                let index = owner.add(INDEX);
                let existing = elements::<8>(index).len();
                if existing <= i {
                    POINTERS.reserve(index, i + 1);
                    for _ in existing..=i {
                        let locals = owner.add(LOCALS);
                        CAMERAS.list_resize(locals, list::size(locals) + 1);
                        let camera = list::back(locals);
                        POINTERS.construct(index, |p| p.cast::<Ptr>().write(camera));
                    }
                }
            }
            CameraId::Preview => {}
            // Invalid or script-only IDs leave the current view unchanged.
            CameraId::Virtual(_) | CameraId::Invalid => return,
        }
        owner.add(ACTIVE).cast::<Ptr>().write(indexed(owner, kind));
        owner.add(ACTIVE_ID).cast::<i32>().write(id);
    }
}
pub(crate) unsafe fn select_existing(id: i32) -> bool {
    unsafe { restore_focus(instance(), id) }
}

unsafe fn restore_focus(owner: Ptr, id: i32) -> bool {
    unsafe {
        if !matches!(classify(id), CameraId::Local(_) | CameraId::Preview)
            || indexed(owner, classify(id)).is_null()
        {
            return false;
        }
        select(owner, id);
        true
    }
}
pub(crate) unsafe extern "C" fn set(id: i32) {
    unsafe { select(instance(), id) }
}
pub(crate) unsafe extern "C" fn preview() {
    unsafe { set(PREVIEW_ID) }
}

pub(crate) unsafe extern "C" fn create(owner: Ptr) -> i32 {
    unsafe { allocate_id(owner, &CAMERAS) }
}

unsafe fn allocate_id(owner: Ptr, values: &Ops) -> i32 {
    unsafe {
        let free = owner.add(AVAILABLE);
        let ids = elements::<4>(free);
        let i = if ids.is_empty() {
            let storage = virtuals(owner);
            let len = elements::<CAMERA_SIZE>(storage).len();
            if len >= VIRTUAL_BASE as u64 {
                return -1;
            }
            values.emplace(storage);
            len as i32
        } else {
            let id = ids.back().cast::<i32>().read();
            IDS.pop(free);
            id
        };
        VIRTUAL_BASE + i
    }
}

pub(crate) unsafe extern "C" fn release(owner: Ptr, id: i32) {
    let CameraId::Virtual(i) = classify(id) else {
        return;
    };
    unsafe {
        if i >= elements::<CAMERA_SIZE>(virtuals(owner)).len() {
            return;
        }
        let free = owner.add(AVAILABLE);
        let ids = elements::<4>(free);
        if !(0..ids.len()).any(|n| ids.get(n).cast::<i32>().read() == i as i32) {
            IDS.construct(free, |p| p.cast::<i32>().write(i as i32));
        }
    }
}

pub(crate) unsafe extern "C" fn update_previous_views(owner: Ptr) {
    unsafe {
        let local = elements::<8>(owner.add(INDEX));
        let shared = elements::<CAMERA_SIZE>(virtuals(owner));
        let cameras = (0..local.len())
            .map(|i| local.get(i).cast::<Ptr>().read())
            .chain((0..shared.len()).map(|i| shared.get(i)));
        for camera in cameras {
            camera_get_view_matrix(camera.add(CAMERA_PREVIOUS_VIEW), camera);
        }
    }
}

unsafe fn clear(owner: Ptr) {
    unsafe {
        owner.add(ACTIVE).cast::<Ptr>().write(NULL);
        owner.add(ACTIVE_ID).cast::<i32>().write(0);
        POINTERS.clear(owner.add(INDEX));
        CAMERAS.list_clear(owner.add(LOCALS));
    }
}

// A replay can rewind across a join. Only the removed controllers' tail
// cameras are retired. Addresses of cameras owned before the join stay put.
pub(crate) unsafe fn restore_local_count(n: u32) -> Result<(), &'static str> {
    if !(1..=256).contains(&n) {
        return Err("invalid saved view count");
    }
    unsafe {
        let owner = instance();
        let old = count() as u32;
        if n < old {
            if current_id() >= n as i32 {
                select(owner, 0);
            }
            POINTERS.resize(owner.add(INDEX), n.into());
            CAMERAS.list_resize(owner.add(LOCALS), n.into());
        } else if n > old {
            let saved = current_id();
            select(owner, n as i32 - 1);
            select(owner, saved);
        }
        Ok(())
    }
}

pub(crate) unsafe extern "C" fn reset_local(owner: Ptr) {
    unsafe {
        clear(owner);
        create_camera(owner.add(PREVIEW));
        select(owner, 0);
    }
}
pub(crate) unsafe extern "C" fn dispose(owner: Ptr) {
    unsafe {
        CAMERAS.clear(virtuals(owner));
        IDS.clear(owner.add(AVAILABLE));
        clear(owner);
    }
}

pub(crate) unsafe fn virtual_count() -> u64 {
    unsafe { elements::<CAMERA_SIZE>(virtuals(instance())).len() }
}
pub(crate) unsafe fn virtual_camera(index: u64) -> Ptr {
    unsafe { indexed(instance(), CameraId::Virtual(index)) }
}

pub(crate) unsafe extern "C" fn owner() -> Ptr {
    unsafe extern "C" fn release(p: Ptr) {
        unsafe {
            drop_camera(p.add(PREVIEW));
            POINTERS.free(p.add(INDEX));
            CAMERAS.list_clear(p.add(LOCALS));
            IDS.free(p.add(AVAILABLE));
            CAMERAS.free(p.add(VIRTUALS));
        }
    }
    static OWNER: crate::OnceValue<1360> = crate::OnceValue::new(Some(release));
    unsafe {
        OWNER.get(|p| {
            crate::view::owners::list(p.add(LOCALS));
            create_camera(p.add(PREVIEW));
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duplicate_or_invalid_release_cannot_duplicate_a_view() {
        // Use the live camera constructor without requiring a graphics device.
        let mut owner = [NULL; 6];
        let table = owner.as_mut_ptr().cast::<u8>();
        let values = CAMERAS;
        unsafe {
            let allocate = || allocate_id(table, &values);
            let first = allocate();
            let second = allocate();
            let third = allocate();
            let saved = indexed(table, classify(second));
            release(table, first);
            release(table, third);
            release(table, first);
            release(table, PREVIEW_ID);
            release(table, 0);
            release(table, third + 1);
            assert_eq!(allocate(), third);
            assert_eq!(allocate(), first);
            assert_eq!(indexed(table, classify(second)), saved);
            assert_eq!(allocate(), third + 1);
            values.free(virtuals(table));
            IDS.free(table.add(AVAILABLE));
        }
    }

    #[test]
    fn split_views_have_independent_stable_storage_and_clean_resets() {
        let mut bytes = [0u128; 85];
        let owner = bytes.as_mut_ptr().cast::<u8>();
        unsafe {
            crate::view::owners::list(owner.add(LOCALS));
            reset_local(owner);
            let first = indexed(owner, CameraId::Local(0));
            assert!(!first.is_null());
            let preview = indexed(owner, CameraId::Preview);
            let fresh = std::slice::from_raw_parts(first, CAMERA_SIZE).to_vec();
            assert_eq!(std::slice::from_raw_parts(preview, CAMERA_SIZE), fresh);
            let bias = preview.add(super::super::CAMERA_BIAS_MATRIX).cast::<f32>();
            assert_eq!(
                [bias.read(), bias.add(10).read(), bias.add(12).read()],
                [0.5, 1., 0.5]
            );
            first.add(super::super::CAMERA_POS).cast::<f32>().write(77.);
            select(owner, 3);
            assert_eq!(indexed(owner, CameraId::Local(0)), first);
            assert_eq!(
                first.add(super::super::CAMERA_POS).cast::<f32>().read(),
                77.
            );
            assert_eq!(list::size(owner.add(LOCALS)), 4);
            let last = indexed(owner, CameraId::Local(3));
            assert_eq!(std::slice::from_raw_parts(last, CAMERA_SIZE), fresh);
            assert!(restore_focus(owner, PREVIEW_ID));
            assert_eq!(owner.add(ACTIVE).cast::<Ptr>().read(), preview);
            for id in [4, VIRTUAL_BASE - 1, VIRTUAL_BASE, -1] {
                assert!(!restore_focus(owner, id));
                assert_eq!(owner.add(ACTIVE).cast::<Ptr>().read(), preview);
            }
            assert_eq!(list::size(owner.add(LOCALS)), 4);
            assert!(restore_focus(owner, 3));
            assert_eq!(owner.add(ACTIVE).cast::<Ptr>().read(), last);
            preview.write_bytes(0xa5, CAMERA_SIZE);
            reset_local(owner);
            assert_eq!(list::size(owner.add(LOCALS)), 1);
            assert_eq!(std::slice::from_raw_parts(preview, CAMERA_SIZE), fresh);
            let local = indexed(owner, CameraId::Local(0));
            assert_eq!(std::slice::from_raw_parts(local, CAMERA_SIZE), fresh);
            dispose(owner);
            POINTERS.free(owner.add(INDEX));
        }
    }

    #[test]
    fn camera_namespaces_do_not_alias() {
        for id in [i32::MIN, -3, -1] {
            assert_eq!(classify(id), CameraId::Invalid);
        }
        assert_eq!(classify(-2), CameraId::Preview);
        assert_eq!(classify(0), CameraId::Local(0));
        assert_eq!(classify(VIRTUAL_BASE - 1), CameraId::Local((1 << 30) - 1));
        assert_eq!(classify(VIRTUAL_BASE), CameraId::Virtual(0));
        assert_eq!(classify(i32::MAX), CameraId::Virtual((1 << 30) - 1));
    }
}
