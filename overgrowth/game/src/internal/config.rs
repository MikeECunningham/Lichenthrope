//! Internal/config from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: config.cpp
//      Developer: Wolfire Games LLC
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
//
//   Copyright 2022 Wolfire Games LLC
//
//   Licensed under the Apache License, Version 2.0 (the "License");
//   you may not use this file except in compliance with the License.
//   You may obtain a copy of the License at
//
//       http://www.apache.org/licenses/LICENSE-2.0
//
//   Unless required by applicable law or agreed to in writing, software
//   distributed under the License is distributed on an "AS IS" BASIS,
//   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//   See the License for the specific language governing permissions and
//   limitations under the License.
//
//-----------------------------------------------------------------------------

#[rustfmt::skip]
#[path = "bindings/config.rs"]
mod ffi;
mod documents;
pub(crate) mod lookup;

static USER: OnceValue<168> = OnceValue::new(Some(snapshot::destroy));
static DEFAULTS: OnceValue<168> = OnceValue::new(Some(snapshot::destroy));

pub(crate) unsafe extern "C" fn global_config() -> Ptr {
    unsafe { USER.get(|p| initialize_config_config(p)) }
}
pub(crate) unsafe extern "C" fn global_default_config() -> Ptr {
    unsafe { DEFAULTS.get(|p| initialize_config_config(p)) }
}
pub(crate) unsafe extern "C" fn debug_load_level(dst: Ptr) {
    unsafe { text::copy(dst, lookup::global_value("debug_load_level")) }
}
pub mod rules;
pub(crate) mod snapshot;
pub(crate) mod variant;
use crate::{OnceValue, Ptr, Storage, c_text, copy_bytes, view, zero_bytes};
use crate::{calls::with_text, text};

const CONFIG_MAP: usize = 0;
const CONFIG_SHADOW_MAP: usize = 48;
const CONFIG_HAS_CHANGED_SINCE_SAVE: usize = 96;
const CONFIG_PRIMARY_PATH: usize = 104;
const CONFIG_COMMON_RESOLUTIONS: usize = 144;
const CONFIG_DATE_MODIFIED: usize = 136;
const PAIR_FIRST: usize = 0;
const PAIR_SECOND: usize = 32;
const CONFIG_VAL_DATA: usize = 0;
const CONFIG_VAL_ORDER: usize = 32;
const RESOLUTION_W: usize = 0;
const RESOLUTION_H: usize = 4;
const SDL_DISPLAY_MODE_W: usize = 4;
const SDL_DISPLAY_MODE_H: usize = 8;
const GRAPHICS_CONFIG: usize = 100;
const GRAPHICS_CONFIG_MOTION_BLUR_AMOUNT: usize = 4;
const STRING_VARIANT_DATA: usize = 0;
const INFO: u32 = 4u32;
const K_FULLSCREEN: u32 = 1u32;

// Config::Config
pub(crate) unsafe extern "C" fn initialize_config_config(this: Ptr) {
    // Preserve the engine's preference order. A new configuration has no
    // previous modification time until the first successful load or save.
    const COMMON: [[i32; 2]; 14] = [
        [1920, 1080],
        [2560, 1440],
        [1366, 768],
        [3840, 2160],
        [1680, 1050],
        [1600, 900],
        [1440, 900],
        [1920, 1200],
        [2560, 1080],
        [1360, 768],
        [1280, 800],
        [1536, 864],
        [2736, 1824],
        [1280, 720],
    ];
    unsafe {
        ffi::init_map(this.add(CONFIG_MAP));
        ffi::init_map(this.add(CONFIG_SHADOW_MAP));
        this.add(CONFIG_HAS_CHANGED_SINCE_SAVE).write(0);
        ffi::init_basic_string(this.add(CONFIG_PRIMARY_PATH));
        this.add(CONFIG_DATE_MODIFIED).cast::<i64>().write(0);
        let resolutions = this.add(CONFIG_COMMON_RESOLUTIONS);
        ffi::init_vector(resolutions);
        for mut size in COMMON {
            view::records::WIDE.push(resolutions, size.as_mut_ptr().cast());
        }
    }
}

// Config::Load
pub(crate) unsafe extern "C" fn config_load(
    this: Ptr,
    filename: Ptr,
    just_filling_blanks: bool,
    shadow_variables: bool,
) -> bool {
    unsafe {
        let config_file: Ptr = filename;
        let Ok(data) = std::fs::read(documents::path(config_file)) else {
            return false;
        };
        if shadow_variables {
            log_shadow();
        }
        documents::apply(this, &data, just_filling_blanks, shadow_variables);
        if ((just_filling_blanks as i32) == (false as i32))
            && ((shadow_variables as i32) == (false as i32))
        {
            *this.add(CONFIG_DATE_MODIFIED).cast::<i64>() =
                ffi::get_date_modified_int64(view::characters(config_file).first);
            ffi::basic_string_assign(this.add(CONFIG_PRIMARY_PATH), config_file);
        }
        true
    }
}

// (anonymous namespace)::ConfigText::ConfigText

// SDK strings stay pinned while the legacy map or stream borrows them.
unsafe fn output_text(dst: Ptr, value: &[u8]) -> Ptr {
    unsafe {
        text::from_bytes(dst, value.as_ptr().cast_mut(), value.len() as u64);
    }
    dst
}
unsafe fn set(cfg: Ptr, key: &[u8], value: &[u8]) {
    unsafe {
        with_text(key, |name| {
            let row = ffi::config_get_ref(cfg, name);
            text::assign_n(row, value.as_ptr().cast_mut(), value.len() as u64);
        });
    }
}

/// Snapshot the persistent folder slots. Neither profile names nor paths
/// belong in the session's synchronized rule set.
pub(crate) unsafe fn mod_folders() -> Vec<(String, String)> {
    let mut rows = Vec::new();
    unsafe {
        let cfg = global_config();
        view::tree::visit(cfg.add(CONFIG_MAP), |entry| {
            let key = text::bytes(entry.add(PAIR_FIRST));
            let Some(index) = key.strip_prefix(b"mod_path") else {
                return;
            };
            if index.is_empty() || !index.iter().all(u8::is_ascii_digit) {
                return;
            }
            if let Ok(folder) = std::str::from_utf8(text::bytes(lookup::get(cfg, key))) {
                rows.push((String::from_utf8_lossy(key).into_owned(), folder.to_owned()));
            }
        });
    }
    rows.sort_by(|(a, _), (b, _)| a.len().cmp(&b.len()).then(a.cmp(b)));
    rows
}

pub(crate) unsafe fn change_mod_folder(key: &str, folder: Option<&str>) {
    unsafe {
        let cfg = global_config();
        if let Some(folder) = folder {
            set(cfg, key.as_bytes(), folder.as_bytes());
        } else {
            with_text(key.as_bytes(), |name| config_remove_config(cfg, name));
        }
        cfg.add(CONFIG_HAS_CHANGED_SINCE_SAVE).write(1);
    }
}

unsafe fn names(output: Ptr, difficulty: bool) -> Ptr {
    unsafe {
        ffi::init_vector_2(output);
        rules::names(difficulty, |name| {
            with_text(name.as_bytes(), |item| {
                ffi::vector_push_back_2(output, item);
            })
        });
    }
    output
}
unsafe fn graphics<R>(read: impl FnOnce(&[rules::Setting<'_>]) -> R) -> R {
    unsafe {
        let mut rows = Vec::new();
        let presets = config_get_presets();
        for preset in 0..4 {
            let map = presets.add(168 * preset + CONFIG_MAP);
            view::tree::visit(map, |entry| {
                let key = entry.add(PAIR_FIRST);
                let expected = entry.add(PAIR_SECOND + CONFIG_VAL_DATA);
                let current = ffi::config_at(ffi::global_config(), key);
                rows.push(rules::Setting {
                    key: text::bytes(key),
                    expected: text::bytes(variant::raw(expected)),
                    current: text::bytes(variant::raw(current)),
                    preset: preset as i32,
                });
            });
        }
        read(&rows)
    }
}
unsafe fn difficulty(cfg: Ptr, ledge: bool, floor: bool) -> &'static str {
    unsafe {
        let number = |key| with_text(key, |name| variant::float(ffi::config_at(cfg, name)));
        let flag = |key| with_text(key, |name| variant::boolean(ffi::config_at(cfg, name)));
        let d = rules::Difficulty {
            level: number(b"game_difficulty"),
            time_scale: number(b"global_time_scale_mult"),
            tutorials: !floor && flag(b"tutorials"),
            insane: flag(b"insane_ai"),
            ledge: !floor && ledge && flag(b"auto_ledge_grab"),
        };
        d.label(ledge, floor)
    }
}

pub(crate) unsafe fn lobby_difficulty() -> &'static str {
    unsafe { difficulty(ffi::global_config(), false, true) }
}

/// The lobby and campaign menu share a one-based selection. Derive it
/// locally so that a saved ruleset never depends on the menu order.
pub(crate) unsafe fn sync_lobby_difficulty() {
    unsafe {
        if let Some(index) = rules::preset_number(lobby_difficulty()) {
            set(
                ffi::global_config(),
                b"difficulty_preset_value",
                index.to_string().as_bytes(),
            );
        }
    }
}

unsafe fn log_shadow() {
    {
        crate::logging::Line::new(INFO, b"__", b"config.rs", 149)
            .bytes(b"Shadow loading")
            .newline();
    }
}

// Config::Save
pub(crate) unsafe extern "C" fn config_save(this: Ptr, filename: Ptr) -> bool {
    if crate::timeline::access() != crate::timeline::Access::Live {
        return true;
    }
    unsafe {
        {
            crate::logging::Line::new(INFO, b"__", b"config.rs", 171)
                .bytes(b"Saving config to: ")
                .text(filename)
                .newline();
        }
        ffi::create_parent_dirs(view::characters(filename).first);
        let data = documents::encoded(this);
        if std::fs::write(documents::path(filename), &data).is_err() {
            return false;
        }
        *this.add(CONFIG_HAS_CHANGED_SINCE_SAVE).cast::<bool>() = false;
        if ffi::are_same(
            view::characters(filename).first,
            view::characters(this.add(CONFIG_PRIMARY_PATH)).first,
        ) {
            *this.add(CONFIG_DATE_MODIFIED).cast::<i64>() =
                ffi::get_date_modified_int64(view::characters(this.add(CONFIG_PRIMARY_PATH)).first);
        }
        true
    }
}
// Config::GetPresets
pub(crate) unsafe extern "C" fn config_get_presets() -> Ptr {
    unsafe {
        static ONCE_PRESETS: OnceValue<672> = OnceValue::new({
            unsafe extern "C" fn destroy_values(base: Ptr) {
                for i in (0..4).rev() {
                    unsafe { ffi::drop_config(base.add(i * 168)) }
                }
            }
            Some(destroy_values)
        });
        let presets = ONCE_PRESETS.get(|dst| {
            for slot in 0..4 {
                initialize_config_config(dst.add(168 * slot));
            }
        });

        if view::tree::empty(presets.add(CONFIG_MAP)) {
            rules::defaults(|slot, key, val| set(presets.add(slot * 168), key, val));
        }
        presets
    }
}

// Config::GetSettingsPresets
pub(crate) unsafe extern "C" fn config_get_settings_presets(output: Ptr, _this: Ptr) -> Ptr {
    unsafe { names(output, false) }
}

// Config::SetSettingsToPreset
pub(crate) unsafe extern "C" fn config_set_settings_to_preset(_this: Ptr, name: Ptr) {
    unsafe {
        // Do not keep any borrow into current settings while assigning replacements.
        let edits = graphics(|rows| {
            rules::changes(rows, text::bytes(name))
                .into_iter()
                .map(|(k, v)| (k.to_vec(), v.to_vec()))
                .collect::<Vec<_>>()
        });
        for (key, value) in edits {
            set(ffi::global_config(), &key, &value);
        }
    }
}

// Config::GetSettingsPreset
pub(crate) unsafe extern "C" fn config_get_settings_preset(output: Ptr, _this: Ptr) -> Ptr {
    unsafe { output_text(output, graphics(rules::graphics).as_bytes()) }
}

// Config::GetDifficultyPresets
pub(crate) unsafe extern "C" fn config_get_difficulty_presets(output: Ptr, _this: Ptr) -> Ptr {
    unsafe { names(output, true) }
}

// Config::GetDifficultyPreset
pub(crate) unsafe extern "C" fn config_get_difficulty_preset(
    output: Ptr,
    this: Ptr,
    ledge: bool,
) -> Ptr {
    unsafe { output_text(output, difficulty(this, ledge, false).as_bytes()) }
}

// Config::GetClosestDifficulty
pub(crate) unsafe extern "C" fn config_get_closest_difficulty(output: Ptr, this: Ptr) -> Ptr {
    unsafe { output_text(output, difficulty(this, false, true).as_bytes()) }
}

// Config::SetDifficultyPreset
pub(crate) unsafe extern "C" fn config_set_difficulty_preset(this: Ptr, name: Ptr, ledge: bool) {
    unsafe {
        rules::assign(text::bytes(name), ledge, |key, val| {
            set(this, key.as_bytes(), val.as_bytes())
        });
    }
}

// AddResolution
pub(crate) unsafe extern "C" fn add_resolution(resolutions: Ptr, w: i32, h: i32) {
    unsafe {
        // Check if resolution is already there
        let num_res: i32 = view::elements::<8>(resolutions).len() as i32;
        {
            let mut i: i32 = 0i32;
            while i < num_res {
                {
                    if (*((view::elements::<8>(resolutions).get(i as u64)).add(RESOLUTION_W))
                        .cast::<i32>()
                        == w)
                        && (*((view::elements::<8>(resolutions).get(i as u64)).add(RESOLUTION_H))
                            .cast::<i32>()
                            == h)
                    {
                        return;
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        {
            let mut size = [w, h];
            view::records::WIDE.push(resolutions, size.as_mut_ptr().cast());
        }
    }
}

// Resolution::Resolution
pub(crate) unsafe extern "C" fn initialize_resolution_resolution(this: Ptr, w: i32, h: i32) {
    unsafe {
        *this.add(RESOLUTION_W).cast::<i32>() = w;
        *this.add(RESOLUTION_H).cast::<i32>() = h;
    }
}

// Config::GetMonitorCount
pub(crate) unsafe extern "C" fn config_get_monitor_count(_this: Ptr) -> i32 {
    ffi::sdl_get_num_video_displays()
}

// Config::GetPossibleResolutions
pub(crate) unsafe extern "C" fn config_get_possible_resolutions(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let target_monitor: i32 = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::string_variant_to_number_2(ffi::config_at(
                this,
                tmp.create(|dst| {
                    ffi::init_basic_string_2(dst, c_text(c"target_monitor"));
                }),
            ))
        };
        let display_mode_count: i32 = ffi::sdl_get_num_display_modes(target_monitor);
        // Populate resolution list
        let resolutions_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
        let resolutions = resolutions_storage.create(|dst| {
            ffi::init_vector(dst);
        });
        view::records::WIDE.reserve(resolutions, display_mode_count as u64);
        let desktop_display_mode_storage = std::pin::pin!(Storage::<24>::new(None));
        let desktop_display_mode = desktop_display_mode_storage.create(|dst| {
            zero_bytes(dst, 24);
        });
        ffi::sdl_get_desktop_display_mode(target_monitor, desktop_display_mode);
        let desktop_aspect: f32 = (*desktop_display_mode.add(SDL_DISPLAY_MODE_W).cast::<i32>()
            as f32)
            / (*desktop_display_mode.add(SDL_DISPLAY_MODE_H).cast::<i32>() as f32);
        {
            let mut i: i32 = 0i32;
            while i < display_mode_count {
                'body_1: {
                    let mode_storage = std::pin::pin!(Storage::<24>::new(None));
                    let mode = mode_storage.create(|dst| {
                        zero_bytes(dst, 24);
                    });
                    ffi::sdl_get_display_mode(target_monitor, i, mode);
                    let resolution_aspect: f32 = (*mode.add(SDL_DISPLAY_MODE_W).cast::<i32>()
                        as f32)
                        / (*mode.add(SDL_DISPLAY_MODE_H).cast::<i32>() as f32);
                    if {
                        (((*mode.add(SDL_DISPLAY_MODE_H).cast::<i32>()
                            <= *desktop_display_mode.add(SDL_DISPLAY_MODE_H).cast::<i32>())
                            && (*mode.add(SDL_DISPLAY_MODE_W).cast::<i32>()
                                <= *desktop_display_mode.add(SDL_DISPLAY_MODE_W).cast::<i32>()))
                            && (ffi::std_fabs(resolution_aspect - desktop_aspect) < 0.01_f32))
                            || (((crate::internal::config::lookup::integer("fullscreen") as u32)
                                as i32)
                                == (K_FULLSCREEN as i32))
                    } {
                        let mut resolution_found: bool = false;
                        {
                            let range3: Ptr = this.add(CONFIG_COMMON_RESOLUTIONS);
                            let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin3 = begin3_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<8>(range3).first);
                            });
                            let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end3 = end3_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<8>(range3).last);
                            });
                            'cycle_2: while view::cursor(begin3) != view::cursor(end3) {
                                {
                                    let common_resolution: Ptr = view::cursor(begin3);
                                    {
                                        if (*common_resolution.add(RESOLUTION_W).cast::<i32>()
                                            == *mode.add(SDL_DISPLAY_MODE_W).cast::<i32>())
                                            && (*common_resolution.add(RESOLUTION_H).cast::<i32>()
                                                == *mode.add(SDL_DISPLAY_MODE_H).cast::<i32>())
                                        {
                                            resolution_found = true;
                                            break 'cycle_2;
                                        }
                                    }
                                }
                                view::advance_cursor(begin3, 8);
                            }
                        }
                        if !resolution_found {
                            break 'body_1;
                        }
                        ffi::add_resolution(
                            resolutions,
                            *mode.add(SDL_DISPLAY_MODE_W).cast::<i32>(),
                            *mode.add(SDL_DISPLAY_MODE_H).cast::<i32>(),
                        );
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        // Add at least this many resolutions to the list in case some user has some weird monitor
        let min_resolution_count: i32 = 5i32;
        {
            let mut i_2: i32 = view::elements::<8>(resolutions).len() as i32;
            while (view::elements::<8>(resolutions).len() < (min_resolution_count as u64))
                && (i_2 < display_mode_count)
            {
                {
                    let mode_2_storage = std::pin::pin!(Storage::<24>::new(None));
                    let mode_2 = mode_2_storage.create(|dst| {
                        zero_bytes(dst, 24);
                    });
                    ffi::sdl_get_display_mode(
                        target_monitor,
                        (i_2 as u64).wrapping_sub(view::elements::<8>(resolutions).len()) as i32,
                        mode_2,
                    );
                    if (*mode_2.add(SDL_DISPLAY_MODE_H).cast::<i32>()
                        <= *desktop_display_mode.add(SDL_DISPLAY_MODE_H).cast::<i32>())
                        && (*mode_2.add(SDL_DISPLAY_MODE_W).cast::<i32>()
                            <= *desktop_display_mode.add(SDL_DISPLAY_MODE_W).cast::<i32>())
                    {
                        ffi::add_resolution(
                            resolutions,
                            *mode_2.add(SDL_DISPLAY_MODE_W).cast::<i32>(),
                            *mode_2.add(SDL_DISPLAY_MODE_H).cast::<i32>(),
                        );
                    }
                }
                i_2 = i_2.wrapping_add(1i32);
            }
        }
        // Sort resolutions
        {
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_5 = std::pin::pin!(Storage::<1>::new(None));
            ffi::std_sort_2(
                tmp_3.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(resolutions).first);
                }),
                tmp_4.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(resolutions).last);
                }),
                tmp_5.create(|dst| {
                    zero_bytes(dst, 1);
                }),
            );
        }
        ffi::init_vector_7(output, resolutions);
        output
    }
}

// Config::ReloadDynamicSettings
pub(crate) unsafe extern "C" fn config_reload_dynamic_settings(_this: Ptr) {
    unsafe {
        {
            ffi::engine_set_game_speed(
                ffi::engine_instance(),
                crate::internal::config::lookup::float("global_time_scale_mult"),
                true,
            );
        }
        {
            ffi::threaded_sound_set_music_volume(
                ffi::engine_get_sound(ffi::engine_instance()),
                crate::internal::config::lookup::float("music_volume"),
            );
        }
        {
            ffi::threaded_sound_set_master_volume(
                ffi::engine_get_sound(ffi::engine_instance()),
                crate::internal::config::lookup::float("master_volume"),
            );
        }
        {
            *ffi::graphics_instance()
                .add(GRAPHICS_CONFIG)
                .add(GRAPHICS_CONFIG_MOTION_BLUR_AMOUNT)
                .cast::<f32>() =
                crate::internal::config::lookup::integer("motion_blur_amount") as f32;
        }
        {
            ffi::input_set_mouse_sensitivity(
                ffi::input_instance(),
                crate::internal::config::lookup::float("mouse_sensitivity"),
            );
        }
        ffi::input_update_gamepad_look_sensitivity(ffi::input_instance());
        ffi::input_update_gamepad_deadzone(ffi::input_instance());
    }
}

// Config::ReloadStaticSettings
pub(crate) unsafe extern "C" fn config_reload_static_settings(_this: Ptr) {
    unsafe {
        ffi::input_set_from_config(ffi::input_instance(), ffi::global_config());
        ffi::graphics_set_from_config(ffi::graphics_instance(), ffi::global_config(), true);
        {
            ffi::graphics_set_target_monitor(
                ffi::graphics_instance(),
                crate::internal::config::lookup::integer("target_monitor"),
            );
        }
        {
            ffi::graphics_set_resolution(
                ffi::graphics_instance(),
                crate::internal::config::lookup::integer("screenwidth"),
                crate::internal::config::lookup::integer("screenheight"),
                false,
            );
        }
        {
            ffi::graphics_set_fsaa(
                ffi::graphics_instance(),
                crate::internal::config::lookup::integer("multisample"),
            );
        }
        ffi::graphics_set_temporal_aa(
            ffi::graphics_instance(),
            ffi::graphics_temporal_mode_from_config(ffi::global_config()),
        );
        {
            ffi::graphics_set_limit_fps_in_game(
                ffi::graphics_instance(),
                crate::internal::config::lookup::boolean("limit_fps_in_game"),
            );
        }
        {
            ffi::graphics_set_max_frame_rate(
                ffi::graphics_instance(),
                crate::internal::config::lookup::integer("max_frame_rate"),
            );
        }
        if {
            (crate::internal::config::lookup::integer("anisotropy") as f32)
                != ffi::graphics_config_anisotropy(ffi::graphics_instance().add(GRAPHICS_CONFIG))
        } {
            {
                ffi::graphics_set_anisotropy(
                    ffi::graphics_instance(),
                    crate::internal::config::lookup::integer("anisotropy") as f32,
                );
            }
            ffi::textures_apply_anisotropy(ffi::textures_instance());
        }
        {
            ffi::graphics_set_simple_fog(
                ffi::graphics_instance(),
                crate::internal::config::lookup::boolean("simple_fog"),
            );
        }
        {
            ffi::graphics_set_depth_of_field(
                ffi::graphics_instance(),
                crate::internal::config::lookup::boolean("depth_of_field"),
            );
        }
        {
            ffi::graphics_set_depth_of_field_reduced(
                ffi::graphics_instance(),
                crate::internal::config::lookup::boolean("depth_of_field_reduced"),
            );
        }
        {
            ffi::graphics_set_detail_objects(
                ffi::graphics_instance(),
                crate::internal::config::lookup::boolean("detail_objects"),
            );
        }
        {
            ffi::graphics_set_detail_object_decals(
                ffi::graphics_instance(),
                crate::internal::config::lookup::boolean("detail_object_decals"),
            );
        }
        {
            ffi::graphics_set_detail_object_lowres(
                ffi::graphics_instance(),
                crate::internal::config::lookup::boolean("detail_object_lowres"),
            );
        }
        {
            ffi::graphics_set_detail_object_shadows(
                ffi::graphics_instance(),
                !(crate::internal::config::lookup::boolean("detail_object_disable_shadows")),
            );
        }
        {
            ffi::graphics_set_detail_objects_reduced(
                ffi::graphics_instance(),
                crate::internal::config::lookup::boolean("detail_objects_reduced"),
            );
        }
        {
            ffi::graphics_set_attrib_env_obj_instancing(
                ffi::graphics_instance(),
                crate::internal::config::lookup::boolean("attrib_envobj_instancing"),
            );
        }
        {
            ffi::graphics_set_fullscreen(
                ffi::graphics_instance(),
                crate::internal::config::lookup::integer("fullscreen") as u32,
            );
        }
        {
            ffi::graphics_set_vsync(
                ffi::graphics_instance(),
                crate::internal::config::lookup::boolean("vsync"),
            );
        }
        {
            ffi::graphics_config_set_blood(
                ffi::graphics_instance().add(GRAPHICS_CONFIG),
                crate::internal::config::lookup::integer("blood"),
            );
        }
        {
            let tmp_22 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_23 = std::pin::pin!(Storage::<12>::new(None));
            ffi::graphics_config_set_blood_color(
                ffi::graphics_instance().add(GRAPHICS_CONFIG),
                tmp_23.create(|dst| {
                    ffi::graphics_config_blood_color_from_string(tmp_22.create(|dst| {
                        ffi::string_variant_str(
                            dst,
                            crate::internal::config::lookup::global_value("blood_color"),
                        );
                    }))
                    .store(dst);
                }),
            );
        }
        {
            ffi::graphics_config_set_split_screen(
                ffi::graphics_instance().add(GRAPHICS_CONFIG),
                crate::internal::config::lookup::boolean("split_screen"),
            );
        }
        {
            ffi::graphics_set_seamless_cubemaps(
                ffi::graphics_instance(),
                crate::internal::config::lookup::boolean("seamless_cubemaps"),
            );
        }
        {
            crate::globals::NO_REFLECTION_CAPTURE.set(crate::internal::config::lookup::boolean(
                "no_reflection_capture",
            ));
        }
        {
            ffi::input_set_invert_x_mouse_look(
                ffi::input_instance(),
                crate::internal::config::lookup::boolean("invert_x_mouse_look"),
            );
        }
        {
            ffi::input_set_invert_y_mouse_look(
                ffi::input_instance(),
                crate::internal::config::lookup::boolean("invert_y_mouse_look"),
            );
        }
        {
            ffi::input_use_raw_input(
                ffi::input_instance(),
                crate::internal::config::lookup::boolean("use_raw_input"),
            );
        }
        let num_cameras: i32 = ffi::active_cameras_num_cameras();
        let curr_id: i32 = ffi::active_cameras_get_id();
        {
            let mut i: i32 = 0i32;
            while i < num_cameras {
                {
                    ffi::active_cameras_set(i);
                    {
                        ffi::camera_set_auto_camera(
                            ffi::active_cameras_get(),
                            crate::internal::config::lookup::boolean("auto_camera"),
                        );
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        ffi::active_cameras_set(curr_id);
        let scene_graph: Ptr = ffi::engine_get_scene_graph(ffi::engine_instance());
        if !scene_graph.is_null() {
            ffi::scene_graph_preload_shaders(scene_graph);
        }
    }
}

// Config::operator[]
pub(crate) unsafe extern "C" fn config_at(this: Ptr, key_name: Ptr) -> Ptr {
    unsafe { lookup::get(this, text::bytes(key_name)) }
}

// Config::HasKey
pub(crate) unsafe extern "C" fn config_has_key(this: Ptr, key_value: Ptr) -> bool {
    unsafe { lookup::find(this, std::ffi::CStr::from_ptr(key_value.cast()).to_bytes()).is_some() }
}

// Config::HasKey
pub(crate) unsafe extern "C" fn config_has_key_2(this: Ptr, key_value: Ptr) -> bool {
    unsafe { lookup::find(this, text::bytes(key_value)).is_some() }
}

// Config::RemoveConfig
pub(crate) unsafe extern "C" fn config_remove_config(this: Ptr, key_value: Ptr) {
    unsafe {
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::map_find_2(dst, this.add(CONFIG_SHADOW_MAP), key_value);
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different(
                iter,
                tmp.create(|dst| {
                    ffi::map_end(dst, this.add(CONFIG_SHADOW_MAP));
                }),
            )
        } {
            {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                tmp_3.create(|dst| {
                    ffi::map_erase(
                        dst,
                        this.add(CONFIG_SHADOW_MAP),
                        tmp_2.create(|dst| {
                            copy_bytes(iter, dst, 8);
                        }),
                    );
                });
            }
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            ffi::rb_tree_iterator_assign(
                iter,
                tmp_4.create(|dst| {
                    ffi::map_find_2(dst, this.add(CONFIG_MAP), key_value);
                }),
            );
        }
        if {
            let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different(
                iter,
                tmp_5.create(|dst| {
                    ffi::map_end(dst, this.add(CONFIG_MAP));
                }),
            )
        } {
            {
                let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                tmp_7.create(|dst| {
                    ffi::map_erase(
                        dst,
                        this.add(CONFIG_MAP),
                        tmp_6.create(|dst| {
                            copy_bytes(iter, dst, 8);
                        }),
                    );
                });
            }
        }
    }
}

// Config::HasChangedSinceLastSave
pub(crate) unsafe extern "C" fn config_has_changed_since_last_save(this: Ptr) -> bool {
    unsafe { *this.add(CONFIG_HAS_CHANGED_SINCE_SAVE).cast::<bool>() }
}

// Config::operator!=
pub(crate) unsafe extern "C" fn config_different(this: Ptr, other: Ptr) -> bool {
    unsafe { !ffi::config_equal(this, other) }
}

// Config::operator==
pub(crate) unsafe extern "C" fn config_equal(this: Ptr, other: Ptr) -> bool {
    unsafe {
        view::tree::same_by(this.add(CONFIG_MAP), other.add(CONFIG_MAP), |a, b| {
            crate::text::bytes(a) == crate::text::bytes(b)
                && config_val_equal(a.add(PAIR_SECOND), b.add(PAIR_SECOND))
        })
    }
}

// Config::PrimarySourceModified
pub(crate) unsafe extern "C" fn config_primary_source_modified(this: Ptr) -> bool {
    unsafe {
        if (view::characters(this.add(CONFIG_PRIMARY_PATH)).is_empty() as i32) == (false as i32) {
            ffi::get_date_modified_int64(view::characters(this.add(CONFIG_PRIMARY_PATH)).first)
                != *this.add(CONFIG_DATE_MODIFIED).cast::<i64>()
        } else {
            false
        }
    }
}

// ConfigVal::operator==
pub(crate) unsafe extern "C" fn config_val_equal(this: Ptr, other: Ptr) -> bool {
    unsafe { ffi::string_variant_equal(this.add(CONFIG_VAL_DATA), other.add(CONFIG_VAL_DATA)) }
}

// StringVariant::operator==
pub(crate) unsafe extern "C" fn string_variant_equal(this: Ptr, other: Ptr) -> bool {
    unsafe {
        ffi::std_equal_2(
            this.add(STRING_VARIANT_DATA),
            other.add(STRING_VARIANT_DATA),
        )
    }
}

// StringVariant::operator!=
pub(crate) unsafe extern "C" fn string_variant_different(this: Ptr, other: Ptr) -> bool {
    unsafe { !ffi::string_variant_equal(this, other) }
}

// Parse command-line configuration with the same parser as disk files.
// Shadow entries affect this launch without changing persisted values.
pub(crate) unsafe fn apply_launch_config(this: Ptr, bytes: &[u8]) {
    unsafe {
        log_shadow();
        documents::apply(this, bytes, false, true);
    }
}
