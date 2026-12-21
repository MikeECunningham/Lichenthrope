//! Live graphics settings shared by the editor, scripts and both render paths.
//! Source/Graphics/graphics.h (Wolfire Games LLC, Apache-2.0), adapted to Rust.
//! The SDK initializes fields separately. Create no reference to the entire
//! struct while some of those fields may still be uninitialized.
use crate::Ptr;

/// Scene shader defines and both instance upload paths must agree on the
/// packing limit. Graphics caches the device limit for its own lifetime.
pub(crate) fn uniform_batch(bytes: i32) -> i32 {
    match bytes {
        131_072.. => 8,
        65_536.. => 4,
        32_768.. => 2,
        _ => 1,
    }
}

#[test]
fn uniform_batch_rounds_down_to_supported_block_sizes() {
    for (limit, multiplier) in [
        (-1, 1), (32_767, 1), (32_768, 2), (65_535, 2),
        (65_536, 4), (131_071, 4), (131_072, 8), (i32::MAX, 8),
    ] {
        assert_eq!(uniform_batch(limit), multiplier);
    }
}

#[repr(C)]
struct Settings {
    dynamic_character_cubemap: bool,
    seamless_cubemaps: bool,
    motion_blur_amount: f32,
    simple_fog: bool,
    depth_of_field: bool,
    depth_of_field_reduced: bool,
    detail_objects: bool,
    detail_object_decals: bool,
    detail_object_lowres: bool,
    detail_object_shadows: bool,
    anisotropy: f32,
    fsaa_setting: i32,
    temporal_aa: i32,
    full_screen: u32,
    target_monitor: i32,
    screen_width: i32,
    screen_height: i32,
    split_screen: bool,
    texture_reduce: i32,
    texture_reduction_factor: i32,
    v_sync: bool,
    limit_fps_in_game: bool,
    max_frame_rate: i32,
    blood: i32,
    blood_color: [f32; 3],
}

macro_rules! property {
    ($read:ident, $ty:ty $(, $set:ident)?) => {
        #[inline]
        pub(crate) unsafe extern "C" fn $read(config: Ptr) -> $ty {
            unsafe { (&raw const (*config.cast::<Settings>()).$read).read() }
        }
        $(
            #[inline]
            pub(crate) unsafe extern "C" fn $set(config: Ptr, value: $ty) {
                unsafe { (&raw mut (*config.cast::<Settings>()).$read).write(value); }
            }
        )?
    };
}

property!(simple_fog, bool, set_simple_fog);
property!(depth_of_field, bool, set_depth_of_field);
property!(depth_of_field_reduced, bool, set_depth_of_field_reduced);
property!(detail_objects, bool, set_detail_objects);
property!(detail_object_decals, bool, set_detail_object_decals);
property!(detail_object_lowres, bool, set_detail_object_lowres);
property!(detail_object_shadows, bool, set_detail_object_shadows);
property!(anisotropy, f32, set_anisotropy);
property!(fsaa_setting, i32, set_fsaa_samples);
property!(temporal_aa, i32, set_temporal_aa);
property!(full_screen, u32, set_fullscreen);
property!(target_monitor, i32, set_target_monitor);
property!(screen_width, i32, set_screen_width);
property!(screen_height, i32, set_screen_height);
property!(split_screen, bool, set_split_screen);
property!(texture_reduce, i32);
property!(texture_reduction_factor, i32);
property!(v_sync, bool, set_v_sync);
property!(limit_fps_in_game, bool, set_limit_fps_in_game);
property!(max_frame_rate, i32, set_max_frame_rate);
property!(blood, i32, set_blood);

/// A temporal pass resolves jittered frames. Leave the configured sample
/// count intact so disabling temporal AA immediately restores it.
pub(crate) unsafe extern "C" fn fsaa_samples(config: Ptr) -> i32 {
    unsafe {
        if temporal_aa(config) != 0 {
            1
        } else {
            fsaa_setting(config)
        }
    }
}
pub(crate) unsafe extern "C" fn set_texture_reduce(config: Ptr, level: i32) {
    unsafe {
        let settings = config.cast::<Settings>();
        (*settings).texture_reduce = level;
        (*settings).texture_reduction_factor = 1i32.wrapping_shl(level as u32);
    }
}
pub(crate) unsafe extern "C" fn blood_color(config: Ptr) -> Ptr {
    unsafe { (&raw mut (*config.cast::<Settings>()).blood_color).cast() }
}
pub(crate) unsafe extern "C" fn set_blood_color(config: Ptr, color: Ptr) {
    unsafe {
        blood_color(config)
            .cast::<[f32; 3]>()
            .write(color.cast::<[f32; 3]>().read());
    }
}

const _: () = {
    assert!(size_of::<Settings>() == 80 && align_of::<Settings>() == 4);
    assert!(std::mem::offset_of!(Settings, dynamic_character_cubemap) == 0);
    assert!(std::mem::offset_of!(Settings, seamless_cubemaps) == 1);
    assert!(std::mem::offset_of!(Settings, motion_blur_amount) == 4);
    assert!(std::mem::offset_of!(Settings, simple_fog) == 8);
    assert!(std::mem::offset_of!(Settings, depth_of_field) == 9);
    assert!(std::mem::offset_of!(Settings, depth_of_field_reduced) == 10);
    assert!(std::mem::offset_of!(Settings, detail_objects) == 11);
    assert!(std::mem::offset_of!(Settings, detail_object_decals) == 12);
    assert!(std::mem::offset_of!(Settings, detail_object_lowres) == 13);
    assert!(std::mem::offset_of!(Settings, detail_object_shadows) == 14);
    assert!(std::mem::offset_of!(Settings, anisotropy) == 16);
    assert!(std::mem::offset_of!(Settings, fsaa_setting) == 20);
    assert!(std::mem::offset_of!(Settings, temporal_aa) == 24);
    assert!(std::mem::offset_of!(Settings, full_screen) == 28);
    assert!(std::mem::offset_of!(Settings, target_monitor) == 32);
    assert!(std::mem::offset_of!(Settings, screen_width) == 36);
    assert!(std::mem::offset_of!(Settings, screen_height) == 40);
    assert!(std::mem::offset_of!(Settings, split_screen) == 44);
    assert!(std::mem::offset_of!(Settings, texture_reduce) == 48);
    assert!(std::mem::offset_of!(Settings, texture_reduction_factor) == 52);
    assert!(std::mem::offset_of!(Settings, v_sync) == 56);
    assert!(std::mem::offset_of!(Settings, limit_fps_in_game) == 57);
    assert!(std::mem::offset_of!(Settings, max_frame_rate) == 60);
    assert!(std::mem::offset_of!(Settings, blood) == 64);
    assert!(std::mem::offset_of!(Settings, blood_color) == 68);
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn temporal_mode_remembers_samples_and_texture_detail() {
        let mut raw = std::mem::MaybeUninit::<Settings>::uninit();
        let settings = raw.as_mut_ptr().cast();
        unsafe {
            set_fsaa_samples(settings, 8);
            for mode in [0, 1, 3, 2, 0] {
                set_temporal_aa(settings, mode);
                assert_eq!(fsaa_samples(settings), if mode == 0 { 8 } else { 1 });
                assert_eq!(fsaa_setting(settings), 8);
            }
            for detail in [0, 1, 3, 5, 0] {
                set_texture_reduce(settings, detail);
                assert_eq!(texture_reduce(settings), detail);
                assert_eq!(texture_reduction_factor(settings), 1 << detail);
            }
        }
    }
}
