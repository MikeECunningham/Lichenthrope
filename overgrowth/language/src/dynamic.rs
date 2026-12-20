//! Virtual destruction releases members through the concrete SDK table.
//! Call the complete destructor, never the deleting one. Pool and temporary
//! storage owners reclaim the allocation independently.
use super::Ptr;

pub(super) unsafe extern "C" fn release<const SLOT: usize>(object: Ptr) {
    unsafe {
        type Drop = unsafe extern "C" fn(Ptr);
        let methods = object.cast::<*const Drop>().read();
        methods.add(SLOT).read()(object);
    }
}

pub(super) use crate::as_scriptfunction::pattern::{new as pattern, typed::new as typed_pattern};

pub(super) unsafe extern "C" fn release_function(object: Ptr) {
    unsafe { release::<37>(object) }
}
pub(super) unsafe extern "C" fn release_enum(object: Ptr) {
    unsafe { release::<40>(object) }
}
pub(super) unsafe extern "C" fn release_object_type(object: Ptr) {
    unsafe { release::<40>(object) }
}
pub(super) unsafe extern "C" fn release_module(object: Ptr) {
    unsafe { release::<45>(object) }
}
pub(super) unsafe extern "C" fn release_engine(object: Ptr) {
    unsafe { release::<85>(object) }
}
pub(super) unsafe extern "C" fn release_generic(object: Ptr) {
    unsafe { release::<26>(object) }
}
pub(super) unsafe extern "C" fn release_pattern(object: Ptr) {
    unsafe { release::<0>(object) }
}
pub(super) unsafe extern "C" fn release_type_info(object: Ptr) {
    unsafe { release::<40>(object) }
}

pub(super) use crate::as_typeinfo::lifetime::{
    alias::new as make_typedef, enumeration::new as make_enum,
};
