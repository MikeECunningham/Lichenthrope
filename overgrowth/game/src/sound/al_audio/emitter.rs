//! Sound subscribers. Source position and presence are distinct virtual
//! operations. In particular an ambient bed has no point to attenuate.
use super::{audio_emitter_unsubscribe, destroy_audio_emitter_audio_emitter};
use crate::{Ptr, text};
use std::sync::atomic::{AtomicI32, Ordering};

static NEXT_UID: AtomicI32 = AtomicI32::new(1);

pub(crate) unsafe extern "C" fn zero(_: Ptr) -> f32 {
    0.0
}
pub(crate) unsafe extern "C" fn one(_: Ptr) -> f32 {
    1.0
}
pub(crate) unsafe extern "C" fn ignore_scalar(_: Ptr, _: f32) {}
pub(crate) unsafe extern "C" fn ignore_position(_: Ptr, _: Ptr) {}
pub(crate) unsafe extern "C" fn set_flags(p: Ptr, flags: u8) {
    unsafe { p.add(super::AUDIO_EMITTER_FLAGS).write(flags) }
}
pub(crate) unsafe extern "C" fn transient(_: Ptr) -> bool {
    true
}

crate::class::root_class!("12AudioEmitter";std::ptr::null::<()>(),std::ptr::null::<()>(),
lichenthrope_storage::abstract_method,lichenthrope_storage::abstract_method,lichenthrope_storage::abstract_method,lichenthrope_storage::abstract_method,lichenthrope_storage::abstract_method,lichenthrope_storage::abstract_method,
zero,one,one,audio_emitter_unsubscribe,lichenthrope_storage::abstract_method,ignore_scalar,ignore_scalar,ignore_scalar,
ignore_position,ignore_position,ignore_position,set_flags,transient);

pub(crate) unsafe fn init(p: Ptr, table: *const ()) {
    unsafe {
        p.write_bytes(0, 64);
        p.cast::<*const ()>().write(table);
        p.add(8)
            .cast::<i32>()
            .write(NEXT_UID.fetch_add(1, Ordering::Relaxed).wrapping_add(1));
        text::empty(p.add(super::AUDIO_EMITTER_DISPLAY_NAME));
    }
}

pub(crate) unsafe extern "C" fn release(p: Ptr) {
    unsafe {
        p.cast::<*const ()>().write(VIRTUALS);
        destroy_audio_emitter_audio_emitter(p);
        text::destroy(p.add(super::AUDIO_EMITTER_DISPLAY_NAME));
    }
}

pub(crate) mod streamed {
    use super::{
        Ptr, audio_emitter_unsubscribe, ignore_position, ignore_scalar, one, set_flags, transient,
        zero,
    };
    crate::class::derived_class!("13audioStreamer", crate::sound::al_audio::emitter::INFO;
    std::ptr::null::<()>(),std::ptr::null::<()>(),
    lichenthrope_storage::abstract_method,lichenthrope_storage::abstract_method,lichenthrope_storage::abstract_method,lichenthrope_storage::abstract_method,lichenthrope_storage::abstract_method,lichenthrope_storage::abstract_method,
    zero,one,one,audio_emitter_unsubscribe,lichenthrope_storage::abstract_method,ignore_scalar,ignore_scalar,ignore_scalar,
    ignore_position,ignore_position,ignore_position,set_flags,transient,
    lichenthrope_storage::abstract_method,lichenthrope_storage::abstract_method,lichenthrope_storage::abstract_method);
    pub(crate) unsafe extern "C" fn create(p: Ptr) {
        unsafe { super::init(p, VIRTUALS) }
    }
    pub(crate) unsafe extern "C" fn release(p: Ptr) {
        unsafe { super::release(p) }
    }
}

pub(crate) mod fixed {
    use super::super::*;
    use super::{set_flags, transient};
    crate::class::derived_class!("13StaticEmitter", crate::sound::al_audio::emitter::INFO;
        super::release,delete,
        static_emitter_keep_playing,static_emitter_get_position,static_emitter_get_direction,static_emitter_get_velocity,
        position,occlusion,static_emitter_get_max_distance,static_emitter_get_pitch_multiplier,static_emitter_get_volume,
        static_emitter_unsubscribe,static_emitter_get_priority,static_emitter_set_pitch_multiplier,static_emitter_set_volume,
        static_emitter_set_volume_mult,static_emitter_set_velocity,static_emitter_set_position,static_emitter_set_occlusion_position,
        set_flags,transient);

    unsafe extern "C" fn position(p: Ptr) -> view::Components<3> {
        unsafe { view::Components::load(p.add(STATIC_EMITTER_M_POSITION)) }
    }
    unsafe extern "C" fn occlusion(p: Ptr) -> view::Components<3> {
        unsafe { view::Components::load(p.add(STATIC_EMITTER_M_OCCLUSION_POSITION)) }
    }

    pub(crate) unsafe fn create(
        looping: bool,
        position: Ptr,
        volume: f32,
        pitch: f32,
        flags: u8,
        distance: f32,
        priority: u8,
    ) -> Ptr {
        unsafe {
            let dst = view::allocations::new_scalar::<128>();
            super::init(dst, VIRTUALS);
            initialize_static_emitter_static_emitter(
                dst, looping, position, volume, pitch, flags, distance, priority,
            );
            dst
        }
    }
    unsafe extern "C" fn delete(p: Ptr) {
        unsafe {
            super::release(p);
            view::allocations::delete_scalar::<128>(p)
        }
    }
}

#[test]
fn a_new_point_sound_starts_at_the_impact_with_zero_velocity() {
    use super::*;
    let mut storage = [u64::MAX; 16];
    let emitter = storage.as_mut_ptr().cast();
    let mut position = [47.75_f32, 4.625, -134.];
    let mut observed = [0.0_f32; 3];
    unsafe {
        initialize_static_emitter_static_emitter(
            emitter,
            false,
            position.as_mut_ptr().cast(),
            1.,
            1.,
            0,
            100.,
            1,
        );
        assert!(!static_emitter_get_position(
            emitter,
            observed.as_mut_ptr().cast()
        ));
        assert_eq!(observed, position);
        assert_eq!(
            view::Components::<3>::load(emitter.add(STATIC_EMITTER_M_OCCLUSION_POSITION)).0,
            position
        );
        assert_eq!(
            view::Components::<3>::load(static_emitter_get_velocity(emitter)).0,
            [0.; 3]
        );
    }
}
