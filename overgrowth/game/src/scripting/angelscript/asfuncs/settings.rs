// SPDX-License-Identifier: Apache-2.0
//! Script-driven settings edits. Match options go through lobby authority.
//! Device preferences are local, but the local input owner still has to
//! authorize the edit. Equal and denied requests must not bump the revision.
pub(super) mod policy;
use super::{
    anonymous_namespace_can_edit_client_setting, anonymous_namespace_script_settings_actor, ffi,
};
use crate::{
    Ptr, Storage,
    graphics::camera::camera_set_auto_camera,
    internal::config::variant,
    online::lobby::online_set_campaign_match_setting,
    text,
    user_input::input::{
        input_set_invert_x_mouse_look, input_set_invert_y_mouse_look, input_use_raw_input,
    },
};

pub(super) unsafe fn number(key: Ptr, value: &str) {
    let converted = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
    unsafe {
        change(key, converted.create(|out| variant::create(out, value)));
    }
}

pub(super) unsafe fn change(key: Ptr, value: Ptr) -> bool {
    unsafe {
        let online = ffi::online_instance();
        if ffi::online_is_active(online) && policy::match_setting(crate::text::bytes(key)) {
            let accepted = online_set_campaign_match_setting(
                online,
                key,
                value,
                anonymous_namespace_script_settings_actor(),
            );
            if accepted {
                policy::changed(crate::text::bytes(key));
            }
            return accepted;
        }

        let config = ffi::global_config();
        if !anonymous_namespace_can_edit_client_setting(key)
            || text::equal(ffi::config_at(config, key), value)
        {
            return false;
        }
        text::assign(variant::get_ref(config, key), value);
        policy::changed(crate::text::bytes(key));
        ffi::config_reload_dynamic_settings(config);

        // Re-read the effective preference. A shadow value can mask the
        // stored one. Input and cameras must update without renderer restart.
        let enabled = || variant::boolean(ffi::config_at(config, key));
        match text::bytes(key) {
            b"invert_x_mouse_look" => {
                input_set_invert_x_mouse_look(ffi::input_instance(), enabled())
            }
            b"invert_y_mouse_look" => {
                input_set_invert_y_mouse_look(ffi::input_instance(), enabled())
            }
            b"use_raw_input" => input_use_raw_input(ffi::input_instance(), enabled()),
            b"auto_camera" => {
                for id in 0..ffi::active_cameras_num_cameras() {
                    camera_set_auto_camera(ffi::active_cameras_get_camera(id), enabled());
                }
            }
            _ => {}
        }
        true
    }
}
