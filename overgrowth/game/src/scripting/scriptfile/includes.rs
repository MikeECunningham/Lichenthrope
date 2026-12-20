//! Script source ownership. The cache keeps the original contents as
//! well as expanded contents, all dependent paths and line ranges used
//! to map diagnostics back to their defining file.
use crate::{
    AssetPath, Ptr,
    view::{
        element::Ops,
        list,
        nodes::{Array, Field, Text, Word, record},
        owners,
    },
};
pub(crate) const RANGES: Ops = Ops::plain(4120);
pub(crate) const DEPENDENCIES: Ops = Ops::plain(4120);

impl Field for AssetPath {
    const DROP: bool = false;
    unsafe fn init(p: Ptr) {
        unsafe { p.cast::<Self>().write(Self::default()) }
    }
    unsafe fn copy(p: Ptr, src: Ptr) {
        unsafe { p.copy_from_nonoverlapping(src, size_of::<Self>()) }
    }
    unsafe fn take(p: Ptr, src: Ptr) {
        unsafe { Self::copy(p, src) }
    }
    unsafe fn release(_: Ptr) {}
}

#[repr(transparent)]
struct Ranges([u64; 3]);
impl Field for Ranges {
    const DROP: bool = true;
    unsafe fn init(p: Ptr) {
        unsafe { owners::list(p) }
    }
    unsafe fn copy(p: Ptr, src: Ptr) {
        unsafe {
            owners::list(p);
            list::visit(src, |entry| RANGES.list_push(p, entry, false, false));
        }
    }
    unsafe fn take(p: Ptr, src: Ptr) {
        unsafe {
            owners::list(p);
            list::splice(p, p, src);
        }
    }
    unsafe fn release(p: Ptr) {
        unsafe { RANGES.list_clear(p) }
    }
}
record!(File,4248,{
    parent:Word,raw:Text,contents:Text,path:AssetPath,
    dependencies:Array<4120>,ranges:Ranges,modified:Word,hash:Word,
});
const _: () = assert!(
    std::mem::offset_of!(File, path) == 72
        && std::mem::offset_of!(File, dependencies) == 4184
        && std::mem::offset_of!(File, ranges) == 4208
);
