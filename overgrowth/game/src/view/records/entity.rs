//! A map entity owns child entities and a list of byte fields. Each
//! transfer must keep their allocations independent of the source.
use crate::{
    Ptr,
    view::{element::Ops, owners},
};

const BYTE: Ops = Ops::plain(1);
pub(crate) const FIELD: Ops = Ops {
    assign: Some(assign_field),
    shift: Some(shift_field),
    ..Ops::owned(32, init_field, drop_field, copy_field, take_field)
};
const DATA: usize = 8;

unsafe extern "C" fn init_field(dst: Ptr) {
    unsafe {
        dst.cast::<i32>().write(0);
        owners::vector(dst.add(DATA));
    }
}
unsafe extern "C" fn drop_field(dst: Ptr) {
    unsafe { BYTE.free(dst.add(DATA)) }
}

macro_rules! field {
    ($op:ident,$method:ident) => {
        unsafe extern "C" fn $op(dst: Ptr, src: Ptr) {
            unsafe {
                std::ptr::copy(src, dst, 4);
                BYTE.$method(dst.add(DATA), src.add(DATA));
            }
        }
    };
}
field!(copy_field, init_copy);
field!(assign_field, assign);
field!(shift_field, assign_move);
unsafe extern "C" fn take_field(dst: Ptr, src: Ptr) {
    unsafe {
        std::ptr::copy(src, dst, 4);
        owners::take(dst.add(DATA), src.add(DATA));
    }
}

pub(crate) const ENTITY: Ops = Ops {
    assign: Some(assign_element),
    shift: Some(shift_element),
    ..Ops::owned(48, init, release, copy, take)
};
const FIELDS: usize = 24;
pub(crate) unsafe extern "C" fn init(dst: Ptr) {
    unsafe {
        owners::vector(dst);
        owners::vector(dst.add(FIELDS));
    }
}
pub(crate) unsafe extern "C" fn release(dst: Ptr) {
    unsafe {
        FIELD.free(dst.add(FIELDS));
        ENTITY.free(dst);
    }
}
pub(crate) unsafe extern "C" fn copy(dst: Ptr, src: Ptr) {
    unsafe {
        ENTITY.init_copy(dst, src);
        FIELD.init_copy(dst.add(FIELDS), src.add(FIELDS));
    }
}
unsafe extern "C" fn take(dst: Ptr, src: Ptr) {
    unsafe {
        owners::take(dst, src);
        owners::take(dst.add(FIELDS), src.add(FIELDS));
    }
}
unsafe extern "C" fn assign_element(dst: Ptr, src: Ptr) {
    unsafe {
        assign(dst, src);
    }
}
unsafe extern "C" fn shift_element(dst: Ptr, src: Ptr) {
    unsafe {
        shift(dst, src);
    }
}
pub(crate) unsafe extern "C" fn assign(dst: Ptr, src: Ptr) -> Ptr {
    unsafe {
        ENTITY.assign(dst, src);
        FIELD.assign(dst.add(FIELDS), src.add(FIELDS));
        dst
    }
}
pub(crate) unsafe extern "C" fn shift(dst: Ptr, src: Ptr) -> Ptr {
    unsafe {
        ENTITY.assign_move(dst, src);
        FIELD.assign_move(dst.add(FIELDS), src.add(FIELDS));
        dst
    }
}
