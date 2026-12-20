//! Lifecycle bindings for the engine's non-atomic ReferenceCounter types.
//! Allocation sizes and field order are asserted in checks/contracts.cpp.
use super::{counted, element::delete_bytes};
use crate::{
    Ptr,
    game::scriptablecampaign,
    graphics::vbocontainer,
    sound::{al_audio_buffer, al_audio_source},
};

macro_rules! concrete {
    ($module:ident, $bytes:literal, $init:path, $drop:path) => {
        pub(crate) mod $module {
            use super::*;
            pub(crate) unsafe extern "C" fn new(dst: Ptr) {
                unsafe { counted::construct(dst, $bytes, |p| $init(p)) }
            }
            unsafe extern "C" fn delete(value: Ptr) {
                unsafe {
                    $drop(value);
                    delete_bytes(value, $bytes);
                }
            }
            operations!(delete);
        }
    };
}

macro_rules! operations {
    ($delete:path) => {
        pub(crate) unsafe extern "C" fn destroy(dst: Ptr) {
            unsafe {
                counted::release(dst, $delete);
            }
        }
        pub(crate) unsafe extern "C" fn assign(dst: Ptr, src: Ptr) -> Ptr {
            unsafe { counted::assign(dst, src, $delete) }
        }
        pub(crate) unsafe extern "C" fn set(dst: Ptr, value: Ptr) {
            unsafe {
                counted::set(dst, value, $delete);
            }
        }
    };
}

concrete!(
    buffer,
    4,
    al_audio_buffer::initialize_al_audio_buffer_al_audio_buffer,
    al_audio_buffer::destroy_al_audio_buffer_al_audio_buffer
);
concrete!(
    source,
    72,
    al_audio_source::initialize_al_audio_source_al_audio_source,
    al_audio_source::destroy_al_audio_source_al_audio_source
);
concrete!(
    campaign,
    80,
    scriptablecampaign::initialize_scriptable_campaign_scriptable_campaign,
    scriptablecampaign::destroy_campaign
);
concrete!(
    vbo,
    20,
    vbocontainer::initialize_vbo_container_vbo_container,
    vbocontainer::destroy_vbo_container_vbo_container
);
concrete!(
    decal,
    112,
    crate::graphics::decaltextures::storage::init_decal,
    crate::graphics::decaltextures::destroy_decal_texture_decal_texture
);

pub(crate) mod soundtrack {
    use super::*;
    operations!(counted::delete_interface);
}

pub(crate) unsafe extern "C" fn joystick_drop(dst: Ptr) {
    unsafe extern "C" fn release(value: Ptr) {
        unsafe {
            crate::user_input::input::dispose_joystick(value);
            delete_bytes(value, 440);
        }
    }
    unsafe { counted::release(dst, release) }
}

pub(crate) unsafe extern "C" fn vertex_buffers(dst: Ptr) {
    for i in 0..8 {
        unsafe { vbo::new(dst.add(i * 16)) }
    }
}

// ReferenceCounter has copy but no move. Retain on rvalue insertion,
// release when the caller's temporary goes out of scope. This matters
// when two queues refer to the same playing audio buffer.
use super::{element::Ops, nodes::Field};
macro_rules! shared {
    ($name:ident,$new:path,$drop:path) => {
        #[repr(transparent)]
        pub(crate) struct $name([u64; 2]);
        impl Field for $name {
            const DROP: bool = true;
            unsafe fn init(p: Ptr) {
                unsafe { $new(p) }
            }
            unsafe fn copy(p: Ptr, src: Ptr) {
                unsafe { counted::copy(p, src) }
            }
            unsafe fn take(p: Ptr, src: Ptr) {
                unsafe { counted::copy(p, src) }
            }
            unsafe fn release(p: Ptr) {
                unsafe { $drop(p) }
            }
        }
    };
}
unsafe fn joystick_new(p: Ptr) {
    unsafe {
        counted::construct(p, 440, |p| {
            crate::user_input::input::initialize_joystick_struct_joystick_struct(p)
        })
    }
}
shared!(Joystick, joystick_new, joystick_drop);
shared!(Decal, decal::new, decal::destroy);
shared!(Buffer, buffer::new, buffer::destroy);
shared!(VertexBuffer, vbo::new, vbo::destroy);

unsafe extern "C" fn assign_buffer(p: Ptr, src: Ptr) {
    unsafe {
        buffer::assign(p, src);
    }
}
pub(crate) const BUFFERS: Ops = Ops::copying(16, buffer::new, buffer::destroy, counted::copy)
    .assignments(assign_buffer, assign_buffer);
pub(crate) const SOURCES: Ops = Ops::copying(16, source::new, source::destroy, counted::copy);

pub(crate) unsafe fn release_vbo_ring(dst: Ptr) {
    unsafe { counted::release(dst, super::delete::vbo_ring_container) }
}
