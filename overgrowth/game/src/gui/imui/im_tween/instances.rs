//! IMTween objects have process lifetime. The base class exposes a single
//! virtual function with non-virtual, inert AddRef and Release. The derived
//! object stores its curve index in the padding after refCount.
use super::curve;
use crate::Ptr;

mod base {
    crate::class::root_class!("7IMTween"; lichenthrope_storage::abstract_method);
}
crate::class::derived_class!("11ScriptTween", "7IMTween"; compute);

#[repr(C)]
#[derive(Copy, Clone)]
struct Tween {
    table: *const (),
    references: i32,
    kind: u32,
}
// Objects are immutable after static construction. Their function pointer
// refers only to the immutable dispatch array in this module.
unsafe impl Sync for Tween {}
const _: () = assert!(size_of::<Tween>() == 16 && curve::COUNT == 33);
static INSTANCES: [Tween; curve::COUNT as usize] = {
    let mut rows = [Tween {
        table: VIRTUALS,
        references: 0,
        kind: 0,
    }; curve::COUNT as usize];
    let mut i = 0;
    while i < rows.len() {
        rows[i].kind = i as u32;
        i += 1
    }
    rows
};

unsafe extern "C" fn compute(this: *const Tween, t: f32, b: f32, c: f32, d: f32) -> f32 {
    curve::lich_im_ease(unsafe { (*this).kind }, t, b, c, d)
}

#[unsafe(no_mangle)]
pub(super) extern "C" fn lich_im_tween_at(kind: u32) -> Ptr {
    INSTANCES
        .get(kind as usize)
        .map_or(std::ptr::null_mut(), |p| {
            std::ptr::from_ref(p).cast_mut().cast()
        })
}
