// Derived from Overdone's Internal/settings_changes.h. SPDX-License-Identifier: Apache-2.0
//! Classify script settings independently of the SDK string representation.
//! A runtime edit can still be shared (for example, the output volume).
use std::sync::Mutex;

pub(crate) fn scaling_setting(key: &[u8]) -> bool {
    matches!(
        key,
        b"campaign_ai_scaling"
            | b"campaign_ai_scaling_rate"
            | b"campaign_armor_scaling"
            | b"campaign_mp_nightmare"
            | b"campaign_mp_scaling"
            | b"campaign_weapon_scaling"
            | b"difficulty_scaling"
    )
}
pub(crate) fn match_setting(key: &[u8]) -> bool {
    crate::insane::contains(key)
        || scaling_setting(key)
        || matches!(
            key,
            b"armor_localized"
                | b"difficulty_preset"
                | b"game_difficulty"
                | b"global_time_scale_mult"
                | b"oo_arena_random"
                | b"tutorials"
        )
}
pub(in crate::scripting::angelscript::asfuncs) fn shared(key: &[u8]) -> bool {
    crate::insane::contains(key)
        || key.starts_with(b"rt_")
        || scaling_setting(key)
        || matches!(
            key,
            b"anisotropy"
                | b"armor_localized"
                | b"auto_camera"
                | b"auto_ledge_grab"
                | b"blood"
                | b"blood_color"
                | b"brightness"
                | b"custom_level_shaders"
                | b"custom_resolution"
                | b"depth_of_field"
                | b"depth_of_field_reduced"
                | b"detail_object_decals"
                | b"detail_object_disable_shadows"
                | b"detail_object_lowres"
                | b"detail_objects"
                | b"detail_objects_reduced"
                | b"difficulty_preset"
                | b"dlss_sharpness"
                | b"fps_label"
                | b"fsr_sharpness"
                | b"fullscreen"
                | b"game_difficulty"
                | b"global_time_scale_mult"
                | b"language"
                | b"limit_fps_in_game"
                | b"master_volume"
                | b"max_frame_rate"
                | b"motion_blur_amount"
                | b"multisample"
                | b"music_volume"
                | b"no_reflection_capture"
                | b"overall"
                | b"particle_field"
                | b"particle_field_simple"
                | b"renderer"
                | b"replay_checks"
                | b"screenheight"
                | b"screenwidth"
                | b"simple_fog"
                | b"simple_shadows"
                | b"simple_water"
                | b"split_screen"
                | b"steam_workshop_mods"
                | b"target_monitor"
                | b"temporal_aa"
                | b"temporal_aa_sharpness"
                | b"texture_reduce"
                | b"tutorials"
                | b"upscaler"
                | b"upscaler_quality"
                | b"vsync"
        )
}
fn graphics_reload(key: &[u8]) -> bool {
    if crate::insane::contains(key) {
        return false;
    }
    const RUNTIME_PREFIXES: &[&[u8]] = &[
        b"gamepad",
        b"key[",
        b"menu_",
        b"controller_",
        b"test_",
        b"rt_",
        b"oo_",
    ];
    // Unknown mod keys retain full reload semantics.
    !match_setting(key)
        && !RUNTIME_PREFIXES.iter().any(|p| key.starts_with(p))
        && !matches!(
            key,
            b"auto_camera"
                | b"auto_ledge_grab"
                | b"brightness"
                | b"custom_resolution"
                | b"difficulty_preset_value"
                | b"dlss_sharpness"
                | b"fps_label"
                | b"fsr_sharpness"
                | b"invert_x_mouse_look"
                | b"invert_y_mouse_look"
                | b"language"
                | b"last_ip"
                | b"replay_checks"
                | b"master_volume"
                | b"motion_blur_amount"
                | b"mouse_sensitivity"
                | b"music_volume"
                | b"show_difficulty_readout"
                | b"show_stats_readout"
                | b"steam_workshop_mods"
                | b"temporal_aa_sharpness"
                | b"use_raw_input"
        )
}

#[derive(Default)]
struct Pending {
    revision: u32,
    graphics: bool,
}

impl Pending {
    fn changed(&mut self, key: &[u8]) {
        self.revision = self.revision.wrapping_add(1);
        self.graphics |= graphics_reload(key);
    }
    fn take_graphics(&mut self) -> bool {
        std::mem::take(&mut self.graphics)
    }
}

static PENDING: Mutex<Pending> = Mutex::new(Pending {
    revision: 0,
    graphics: false,
});
pub(in crate::scripting::angelscript::asfuncs) fn changed(key: &[u8]) {
    PENDING.lock().unwrap().changed(key);
}
pub(in crate::scripting::angelscript::asfuncs) fn revision() -> u32 {
    PENDING.lock().unwrap().revision
}
pub(in crate::scripting::angelscript::asfuncs) fn take_graphics() -> bool {
    PENDING.lock().unwrap().take_graphics()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_personal_and_match_settings_are_independent() {
        assert!(match_setting(b"oo_arena_random"));
        assert!(match_setting(b"game_difficulty"));
        assert!(!match_setting(b"auto_ledge_grab"));
        assert!(shared(b"auto_ledge_grab"));
        assert!(!graphics_reload(b"auto_ledge_grab"));
        assert!(shared(b"replay_checks"));
        assert!(!match_setting(b"replay_checks"));
        assert!(!graphics_reload(b"replay_checks"));
        assert!(!match_setting(b"steam_workshop_mods"));
        assert!(shared(b"steam_workshop_mods"));
        assert!(!graphics_reload(b"steam_workshop_mods"));
        assert!(!shared(b"invert_x_mouse_look"));
        assert!(shared(b"rt_bounces"));
        assert!(shared(b"renderer"));
        assert!(!graphics_reload(b"rt_bounces"));
        assert!(!graphics_reload(b"controller_3"));
        assert!(graphics_reload(b"renderer"));
        assert!(graphics_reload(b"renderer\0"));
        assert!(graphics_reload(b"custom_mod_pref"));
    }

    #[test]
    fn pending_reload_survives_runtime_edits_and_wraparound() {
        let mut edits = Pending {
            revision: u32::MAX,
            graphics: false,
        };
        edits.changed(b"screenwidth");
        edits.changed(b"key[jump]");
        edits.changed(b"campaign_ai_scaling_rate");
        assert_eq!(edits.revision, 2);
        assert!(edits.take_graphics());
        assert!(!edits.take_graphics());
        edits.changed(b"auto_camera");
        assert!(!edits.take_graphics());
    }
}
