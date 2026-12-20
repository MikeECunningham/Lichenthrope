//! Values returned by the asset build manifest. Builder output owns the
//! list of source items. A copied manifest needs independent item buffers.
use super::*;
use crate::{
    text,
    view::{element::Ops, owners, release, strings::Record},
};

const ITEM: Record = Record::new(96, &[ITEM_PATH, ITEM_TYPE, ITEM_HASH]);
const RESULT: Record = Record::new(
    168,
    &[
        GENERATOR_RESULT_DEST,
        GENERATOR_RESULT_DEST_HASH,
        GENERATOR_RESULT_GENERATOR,
        GENERATOR_RESULT_GENERATOR_VERSION,
        GENERATOR_RESULT_TYPE,
    ],
);
pub(super) const ITEMS: Ops =
    Ops::owned(96, empty_item, release::manifest_item, copy_item, take_item);
pub(super) const GENERATED: Ops = Ops::owned(
    168,
    empty_result,
    release::generator_result,
    copy_result,
    take_result,
);
pub(super) const BUILT: Ops =
    Ops::owned(192, empty_builder, drop_builder, copy_builder, take_builder);

unsafe extern "C" fn empty_item(dst: Ptr) {
    for i in 0..3 {
        unsafe { text::empty(dst.add(32 * i)) }
    }
}
unsafe extern "C" fn copy_item(dst: Ptr, src: Ptr) {
    unsafe { ITEM.copy(dst, src) }
}
unsafe extern "C" fn take_item(dst: Ptr, src: Ptr) {
    unsafe { ITEM.take(dst, src) }
}
unsafe extern "C" fn empty_result(dst: Ptr) {
    unsafe {
        for i in 0..5 {
            text::empty(dst.add(32 * i))
        }
        dst.add(GENERATOR_RESULT_SUCCESS).write_bytes(0, 2);
    }
}
unsafe extern "C" fn copy_result(dst: Ptr, src: Ptr) {
    unsafe { RESULT.copy(dst, src) }
}
unsafe extern "C" fn take_result(dst: Ptr, src: Ptr) {
    unsafe { RESULT.take(dst, src) }
}

unsafe extern "C" fn empty_builder(dst: Ptr) {
    unsafe {
        empty_result(dst);
        owners::vector(dst.add(BUILDER_RESULT_ITEMS));
    }
}
unsafe extern "C" fn copy_builder(dst: Ptr, src: Ptr) {
    unsafe {
        RESULT.copy(dst, src);
        ITEMS.init_copy(dst.add(BUILDER_RESULT_ITEMS), src.add(BUILDER_RESULT_ITEMS));
    }
}
unsafe extern "C" fn take_builder(dst: Ptr, src: Ptr) {
    unsafe {
        RESULT.take(dst, src);
        owners::take(dst.add(BUILDER_RESULT_ITEMS), src.add(BUILDER_RESULT_ITEMS));
    }
}
pub(super) unsafe extern "C" fn drop_builder(dst: Ptr) {
    unsafe {
        ITEMS.free(dst.add(BUILDER_RESULT_ITEMS));
        RESULT.destroy(dst);
    }
}
pub(super) unsafe extern "C" fn builder(
    dst: Ptr,
    dest: Ptr,
    hash: Ptr,
    name: Ptr,
    version: Ptr,
    kind: Ptr,
    success: bool,
    new: bool,
    sources: Ptr,
) {
    unsafe {
        for (i, value) in [dest, hash, name, version, kind].into_iter().enumerate() {
            text::move_to(dst.add(32 * i), value);
        }
        dst.add(BUILDER_RESULT_SUCCESS)
            .cast::<bool>()
            .write(success);
        dst.add(BUILDER_RESULT_FRESH_BUILT)
            .cast::<bool>()
            .write(new);
        owners::take(dst.add(BUILDER_RESULT_ITEMS), sources);
    }
}
pub(super) unsafe extern "C" fn empty(dst: Ptr) {
    unsafe {
        owners::vector(dst.add(MANIFEST_BUILDER_RESULTS));
        owners::vector(dst.add(MANIFEST_GENERATOR_RESULTS));
    }
}

pub(super) unsafe extern "C" fn manifest(dst: Ptr, built: Ptr, generated: Ptr) {
    unsafe {
        owners::take(dst.add(MANIFEST_BUILDER_RESULTS), built);
        owners::take(dst.add(MANIFEST_GENERATOR_RESULTS), generated);
    }
}
pub(super) unsafe extern "C" fn assign(dst: Ptr, src: Ptr) -> Ptr {
    if dst != src {
        unsafe {
            BUILT.assign_move(
                dst.add(MANIFEST_BUILDER_RESULTS),
                src.add(MANIFEST_BUILDER_RESULTS),
            );
            GENERATED.assign_move(
                dst.add(MANIFEST_GENERATOR_RESULTS),
                src.add(MANIFEST_GENERATOR_RESULTS),
            );
        }
    }
    dst
}
pub(super) unsafe extern "C" fn destroy(dst: Ptr) {
    unsafe {
        GENERATED.free(dst.add(MANIFEST_GENERATOR_RESULTS));
        BUILT.free(dst.add(MANIFEST_BUILDER_RESULTS));
    }
}
pub(crate) unsafe extern "C" fn destroy_parser(dst: Ptr) {
    unsafe { destroy(dst.add(MANIFEST_XML_PARSER_MANIFEST)) }
}
