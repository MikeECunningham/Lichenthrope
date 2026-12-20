//! Level editor palette records. A category owns a list of spawner items,
//! each of which owns the four strings in its definition.
use crate::{
    Ptr, text,
    view::{
        counted, element::Ops, handles, owners, release, strings::Record,
        tree::mutation::Ops as Map,
    },
};

const FIELDS: Record = Record::new(128, &[0, 32, 64, 96]);
pub(crate) const SPAWNERS: Ops =
    Ops::owned(128, empty, release::spawner_item, copy, take).assignments(assign, shift);
pub(crate) const CATEGORIES: Map = Map::owned(88, 32, category, release_category);

pub(crate) unsafe extern "C" fn from_parts(
    dst: Ptr,
    title: Ptr,
    name: Ptr,
    path: Ptr,
    thumbnail: Ptr,
) {
    for (index, src) in [title, name, path, thumbnail].into_iter().enumerate() {
        unsafe {
            text::move_to(dst.add(index * 32), src);
        }
    }
}
/// A label for the source mod can change without changing a recent
/// spawner's identity. Compare its name, asset path and thumbnail.
pub(crate) unsafe fn same_spawner(a: Ptr, b: Ptr) -> bool {
    let a = unsafe { &*a.cast::<[crate::EngineText; 4]>() };
    let b = unsafe { &*b.cast::<[crate::EngineText; 4]>() };
    a[1..]
        .iter()
        .zip(&b[1..])
        .all(|(x, y)| x.bytes() == y.bytes())
}

pub(crate) unsafe extern "C" fn empty(dst: Ptr) {
    for i in 0..4 {
        unsafe { text::empty(dst.add(i * 32)) }
    }
}
unsafe extern "C" fn copy(dst: Ptr, src: Ptr) {
    unsafe { FIELDS.copy(dst, src) }
}
unsafe extern "C" fn take(dst: Ptr, src: Ptr) {
    unsafe { FIELDS.take(dst, src) }
}
unsafe extern "C" fn assign(dst: Ptr, src: Ptr) {
    unsafe {
        FIELDS.assign(dst, src);
    }
}
unsafe extern "C" fn shift(dst: Ptr, src: Ptr) {
    if dst != src {
        for i in 0..4 {
            unsafe {
                text::replace(dst.add(i * 32), src.add(i * 32));
            }
        }
    }
}
unsafe extern "C" fn category(dst: Ptr, key: Ptr, _: Ptr) {
    unsafe {
        text::move_to(dst, key);
        owners::vector(dst.add(32));
    }
}
unsafe extern "C" fn release_category(pair: Ptr) {
    unsafe {
        SPAWNERS.free(pair.add(32));
        text::destroy(pair)
    }
}

pub(crate) unsafe extern "C" fn copy_controller(dst: Ptr, src: Ptr) {
    unsafe {
        dst.copy_from_nonoverlapping(src, 4);
        counted::copy(dst.add(8), src.add(8));
    }
}
pub(crate) unsafe extern "C" fn drop_controller(dst: Ptr) {
    unsafe { handles::joystick_drop(dst.add(8)) }
}
