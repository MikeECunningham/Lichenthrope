//! Restore temporary hulls used by script queries. The archive looks
//! up the old shape first. Remove exactly that association from the cache.
use super::*;
use crate::{
    text,
    view::tree::{lookup::Key, mutation::Ops},
};

unsafe extern "C" fn copy_entry(dst: Ptr, src: Ptr, _: Ptr) {
    unsafe {
        text::copy(dst, src);
        dst.add(32)
            .cast::<Ptr>()
            .write(src.add(32).cast::<Ptr>().read());
    }
}

const CACHE: Ops = Ops::owned(72, 32, copy_entry, text::destroy);

pub(crate) unsafe fn create(world: Ptr, key: &[u8], points: &[[f32; 3]]) {
    let vertices = points.as_ptr().cast::<u8>().cast_mut();
    unsafe {
        let name = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
        let path = name.create(|p| text::from_bytes(p, key.as_ptr().cast_mut(), key.len() as u64));
        // The translated routine borrows a const vector until it has
        // copied every point into Bullet's aligned, owned array.
        let end = vertices.wrapping_add(std::mem::size_of_val(points));
        let mut points = [vertices, end, end];
        bullet_world_create_custom_hull_shape(world, path, points.as_mut_ptr().cast());
    }
}

pub(crate) unsafe fn remove(world: Ptr, key: &[u8], shape: Ptr) {
    unsafe {
        let name = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
        let path = name.create(|p| text::from_bytes(p, key.as_ptr().cast_mut(), key.len() as u64));
        let cache = world.add(BULLET_WORLD_HULL_SHAPE_CACHE);
        let value = CACHE.at(Key::Text, cache, path);
        assert_eq!(value.cast::<Ptr>().read(), shape);
        CACHE.remove(Key::Text, cache, path);
        ffi::delete_bt_convex_hull_shape(shape);
    }
}
