//! Contact event maps from the material assets. operator[] moves rvalue
//! keys only on insertion. Lookup never consumes a borrowed event name.
use crate::{
    Ptr, text,
    view::{initial, owners, release, strings::Record, tree::mutation::Ops},
};

pub(crate) const GROUPS: Ops = Ops::owned(112, 32, add::<0, false>, drop_group);
pub(crate) const NEW_GROUP: Ops = Ops::owned(112, 32, add::<0, true>, drop_group);
pub(crate) const NEW_EVENT: Ops = Ops::owned(112, 32, add::<1, true>, drop_event);
pub(crate) const NEW_DECAL: Ops = Ops::owned(160, 32, add::<2, true>, drop_decal);
pub(crate) const NEW_PARTICLE: Ops = Ops::owned(96, 32, add::<3, true>, drop_particle);
pub(crate) const EVENTS: Ops = Ops::owned(112, 32, add::<1, false>, drop_event);
pub(crate) const DECALS: Ops = Ops::owned(160, 32, add::<2, false>, drop_decal);
pub(crate) const PARTICLES: Ops = Ops::owned(96, 32, add::<3, false>, drop_particle);

unsafe extern "C" fn add<const KIND: u8, const TAKE: bool>(dst: Ptr, key: Ptr, _: Ptr) {
    unsafe {
        if TAKE {
            text::move_to(dst, key)
        } else {
            text::copy(dst, key)
        }
        let value = dst.add(32);
        match KIND {
            0 => owners::tree(value),
            1 => initial::material_event(value),
            2 => initial::material_decal(value),
            3 => initial::material_particle(value),
            _ => unreachable!(),
        }
    }
}
unsafe extern "C" fn drop_group(dst: Ptr) {
    unsafe {
        EVENTS.free(dst.add(32));
        text::destroy(dst);
    }
}
unsafe extern "C" fn drop_event(dst: Ptr) {
    unsafe {
        release::material_event(dst.add(32));
        text::destroy(dst);
    }
}
unsafe extern "C" fn drop_decal(dst: Ptr) {
    unsafe {
        release::material_decal(dst.add(32));
        text::destroy(dst);
    }
}
unsafe extern "C" fn drop_particle(dst: Ptr) {
    unsafe {
        text::destroy(dst.add(32));
        text::destroy(dst);
    }
}

pub(crate) unsafe extern "C" fn event(dst: Ptr, src: Ptr) -> Ptr {
    unsafe { Record::new(48, &[8]).assign(dst, src) }
}
pub(crate) unsafe extern "C" fn decal(dst: Ptr, src: Ptr) -> Ptr {
    unsafe { Record::new(96, &[0, 32, 64]).assign(dst, src) }
}
