//! Access to function-local services. Both languages must use the same
//! construction guard and destruction order, even across threads.
use crate::Ptr;
pub(crate) use crate::graphics::camera::active::current as active_cameras_get;

pub(crate) use crate::graphics::graphics::lifetime::instance as graphics_instance;
pub(crate) use crate::graphics::textures::lifetime::instance as textures_instance;
pub(crate) use crate::online::online::lifetime::instance as online_instance;

use crate::{OnceValue, graphics::pxdebugdraw, view::owners};
use std::sync::atomic::{AtomicPtr, Ordering};

pub(crate) use crate::{
    game::paths::instance as ai_paths_instance,
    graphics::{
        camera::active::owner as active_cameras_instance, models::instance as models_instance,
        retargetfile::instance as animation_retargeter_instance,
    },
    user_input::input::lifetime::instance as input_instance,
};

// FontRenderer is owned by Engine. The getter borrows the last published
// pointer and passing nullptr has always been a query.
static FONT: AtomicPtr<u8> = AtomicPtr::new(std::ptr::null_mut());
pub(crate) unsafe fn publish_font(font: Ptr) -> Ptr {
    if !font.is_null() {
        FONT.store(font, Ordering::Release);
    }
    FONT.load(Ordering::Acquire)
}
pub(crate) unsafe fn font_renderer_instance() -> Ptr {
    FONT.load(Ordering::Acquire)
}

pub(crate) unsafe extern "C" fn debug_draw_aux_instance() -> Ptr {
    static STORAGE: OnceValue<1> = OnceValue::new(None);
    unsafe { STORAGE.get(|_| {}) }
}
pub(crate) unsafe extern "C" fn physics_instance() -> Ptr {
    static STORAGE: OnceValue<16> = OnceValue::new(None);
    // Physics::Physics initializes gravity. Wind retains static zero.
    unsafe { STORAGE.get(|p| p.cast::<[f32; 4]>().write([0., -9.8, 0., 0.])) }
}
pub(crate) unsafe extern "C" fn script_file_cache_instance() -> Ptr {
    static STORAGE: OnceValue<48> = OnceValue::new(Some(
        crate::scripting::scriptfile::script_file_cache_dispose,
    ));
    unsafe { STORAGE.get(|p| owners::tree(p)) }
}
pub(crate) unsafe extern "C" fn debug_draw_instance() -> Ptr {
    static STORAGE: OnceValue<360> =
        OnceValue::new(Some(pxdebugdraw::destroy_debug_draw_debug_draw));
    unsafe { STORAGE.get(|p| pxdebugdraw::initialize_debug_draw_debug_draw(p)) }
}

pub(crate) use crate::graphics::shaders::data::instance as shaders_instance;
