//! Shader storage is published only after initialization. The
//! graphics thread is still responsible for creating and deleting GL
//! objects. Teardown here touches CPU data only, after the context is gone.
use super::catalog::Catalog;
use crate::{
    OnceValue, Ptr,
    internal::path::AssetPath,
    text,
    view::nodes::{Field, Strings},
};

/// The stage catalog occupies a separate slot, disjoint from program state.
/// Only the thread holding the graphics context may load or change stages.
pub(super) unsafe fn catalog<'a>(this: Ptr) -> &'a Catalog {
    unsafe { &**this.cast::<Box<Catalog>>() }
}
pub(super) unsafe fn catalog_mut<'a>(this: Ptr) -> &'a mut Catalog {
    unsafe { &mut **this.cast::<Box<Catalog>>() }
}

use super::program::{Program, Programs};

// This is the sole bridge between the legacy manager and its Rust program
// table. Only the context owner accesses this slot. No references survive a
// call that can add, reload or destroy a program.
const TABLE: usize = 24;

unsafe fn slot(this: Ptr) -> *mut Box<Programs> {
    unsafe { this.add(TABLE).cast() }
}

/// # Safety
/// The shader manager is initialized, exclusively owned by this thread,
/// and no mutable borrow of its table overlaps the returned borrow.
pub(super) unsafe fn programs<'a>(this: Ptr) -> &'a Programs {
    unsafe { &**slot(this) }
}

/// # Safety
/// Same as programs, with exclusive access for the full borrow.
pub(super) unsafe fn programs_mut<'a>(this: Ptr) -> &'a mut Programs {
    unsafe { &mut **slot(this) }
}

pub(crate) unsafe fn bound<'a>(this: Ptr) -> Option<&'a Program> {
    unsafe { programs(this).get(this.add(super::SHADERS_BOUND_PROGRAM).cast::<i32>().read()) }
}

pub(super) unsafe fn bound_mut<'a>(this: Ptr) -> Option<&'a mut Program> {
    unsafe {
        programs_mut(this).get_mut(this.add(super::SHADERS_BOUND_PROGRAM).cast::<i32>().read())
    }
}

unsafe extern "C" fn release(p: Ptr) {
    unsafe {
        Strings::release(p.add(4200));
        text::destroy(p.add(56));
        slot(p).drop_in_place();
        p.cast::<Box<Catalog>>().drop_in_place();
    }
}

pub(crate) unsafe extern "C" fn instance() -> Ptr {
    static STATE: OnceValue<4224> = OnceValue::new(Some(release));
    unsafe {
        STATE.get(|p| {
            p.write_bytes(0, 4224);
            p.add(48).cast::<i32>().write(-1);
            text::empty(p.add(56));
            AssetPath::init(p.add(88));
            slot(p).write(Box::default());
            p.cast::<Box<Catalog>>().write(Box::default());
        })
    }
}
