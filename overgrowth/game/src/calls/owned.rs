//! Arguments passed by value to translated engine methods.
//!
//! An owned argument belongs to the call frame, even if the method returns
//! early or takes its allocation. Create each value at its final address and
//! release the remainder exactly once after the call. A C++ `const` argument
//! passed through `std::move` still needs a copy. Pointers without an explicit
//! transfer remain borrowed. The checked layouts are the same at both ends.
use crate::{Ptr, Storage, text, view};
#[cfg(test)]
use view::callback;
use view::owners;

macro_rules! take {
    ($name:ident, $size:literal, $drop:expr, $init:path) => {
        let slot = std::pin::pin!(Storage::<$size>::new($drop));
        let $name = slot.create(|dst| $init(dst, $name));
    };
    ($name:ident, string) => {
        take!($name, 32, Some(text::destroy), text::move_to);
    };
    ($name:ident, duplicate) => {
        take!($name, 32, Some(text::destroy), text::copy);
    };
    ($name:ident, id_map) => {
        take!(
            $name,
            48,
            Some(view::tree_ops::sdk_drop_map),
            view::tree::mutation::move_init
        );
    };
    // The original AssetRef has a copy constructor and no move constructor.
    // Copying retains a live asset, even for an rvalue.
    ($name:ident, animation) => {
        take!(
            $name,
            16,
            Some(crate::asset::assetref::release),
            crate::asset::assetmanager::sync::animation_asset::copy
        );
    };
    ($name:ident, attachment) => {
        take!(
            $name,
            16,
            Some(crate::asset::assetref::release),
            crate::asset::assetmanager::sync::attachment::copy
        );
    };
    ($name:ident, array) => {
        take!($name, 24, Some(owners::free), owners::take);
    };
    ($name:ident, strings) => {
        take!($name, 24, Some(crate::sdk::drop_vector), owners::take);
    };
    ($name:ident, function) => {
        take!($name, 32, Some(callback::destroy), callback::take);
    };
    ($name:ident, matrix) => {
        take!($name, 64, None, crate::math::mat4::initialize_mat4_mat4_2);
    };
    ($name:ident, point) => {
        let $name = view::Components::<3>::load($name);
    };
    ($name:ident, identifier) => {
        let $name = $name.cast::<i32>().read();
    };
    ($name:ident, path) => {
        let $name = $name.cast::<crate::AssetPath>().read();
    };
}

// The form with a trailing default supplies exactly the omitted argument.
// Some original methods use the pointer to caller-supplied return storage as
// an ABI result. That pointer is redundant for callers passing the storage.
macro_rules! forward {
    ($($name:ident($($arg:ident: $ty:ty $(=> $action:ident)?),*) $(-> $ret:ty)?
        => $target:path $(, $default:expr)?;)*) => {$(
        #[inline]
        #[allow(clippy::too_many_arguments)]
        pub(crate) unsafe extern "C" fn $name($($arg: $ty),*) $(-> $ret)? {
            unsafe {
                $($(take!($arg, $action);)?)*
                result!([$($ret)?] $target($($arg),* $(, $default)?))
            }
        }
    )*}
}
macro_rules! result {
    ([] $call:expr) => {{
        $call;
    }};
    ([$ret:ty] $call:expr) => {
        $call
    };
}

forward! {
    synced_animation_group_add_animation(this: Ptr, animation: Ptr => animation, blend: f32, speed: f32, bounce: f32, label: Ptr)
        => crate::asset::asset::syncedanimation::synced_animation_group_add_animation;
    object_remap_references(this: Ptr, ids: Ptr => id_map)
        => crate::dispatch::object::remap_references;
    animation_reader_set_blend_anim(this: Ptr, animation: Ptr => animation)
        => crate::graphics::animationreader::animation_reader_set_blend_anim;
    engine_load_level(this: Ptr, level: Ptr => path)
        => crate::main::engine::engine_load_level;
    draw_available_attachment(attachment: Ptr => attachment, skeleton: Ptr, mirrored: bool, list: Ptr)
        => crate::objects::riggedobject::draw_available_attachment;
    rigged_object_set_item_attachment(this: Ptr, item: Ptr, attachment: Ptr => attachment, mirrored: bool)
        => crate::objects::riggedobject::rigged_object_set_item_attachment;
    voice_file_get_voice_path(this: Ptr, voice: Ptr => duplicate) -> Ptr
        => crate::asset::asset::voicefile::voice_file_get_voice_path;
    abs_path_from_rel(output: Ptr, path: Ptr => string)
        => crate::compat::unix::unix_filepath::abs_path_from_rel;
    map_editor_contains_prefabs_recursively(this: Ptr, objects: Ptr => array) -> bool
        => crate::editors::map_editor::map_editor_contains_prefabs_recursively;
    ribbon_flash(_gui: Ptr, _which: Ptr => string)
        => crate::editors::map_editor::ribbon_flash;
    attack_script_getter_load(object: Ptr, path: Ptr => string) -> bool
        => crate::game::attackscript::load;
    level_execute(this: Ptr, code: Ptr => string)
        => crate::game::level::level_execute;
    save_file_get_save(this: Ptr, campaign_id: Ptr => duplicate, save_category: Ptr => duplicate, level_name: Ptr => duplicate) -> Ptr
        => crate::game::savefile::save_file_get_save;
    scriptable_campaign_initialize(this: Ptr, script_path: Ptr => path, id: Ptr => string)
        => crate::game::scriptablecampaign::scriptable_campaign_initialize;
    scriptable_campaign_receive_message(this: Ptr, message: Ptr => string)
        => crate::game::scriptablecampaign::scriptable_campaign_receive_message;
    shadow_viewpoint_default(this: Ptr, direction: Ptr => point, center: Ptr => point, scale: f32, proj_matrix: Ptr, view_matrix: Ptr)
        => crate::graphics::camera::camera_apply_shadow_viewpoint, 1000.0;
    convert_image(src_value: Ptr => string, dst_value: Ptr => string, temp_conversion_path: Ptr => string, quality: u32) -> bool
        => crate::graphics::converttexture::convert_image;
    get_temp_dds_path(output: Ptr, dst_value: Ptr => string, write_path: bool, concurrent_id: i32)
        => crate::graphics::converttexture::get_temp_dds_path;
    decal_textures_allocate_texture(output: Ptr, this: Ptr, color: Ptr => string, norm: Ptr => string)
        => crate::graphics::decaltextures::decal_textures_allocate_texture;
    detail_object_surface_attach_to(this: Ptr, model: Ptr, transform: Ptr => matrix)
        => crate::graphics::detailobjectsurface::detail_object_surface_attach_to;
    detail_object_surface_get_tris_in_patches(this: Ptr, transform: Ptr => matrix)
        => crate::graphics::detailobjectsurface::detail_object_surface_get_tris_in_patches;
    draw_batch_add_uniform_float(this: Ptr, name: Ptr => string, data: f32)
        => crate::graphics::drawbatch::draw_batch_add_uniform_float;
    draw_batch_add_uniform_vec3(this: Ptr, name: Ptr => string, data: Ptr)
        => crate::graphics::drawbatch::draw_batch_add_uniform_vec3;
    draw_batch_add_uniform_vec3_2(this: Ptr, name: Ptr => string, data: Ptr)
        => crate::graphics::drawbatch::draw_batch_add_uniform_vec3_2;
    draw_batch_set_uniform_vec3(this: Ptr, name: Ptr => string, data: Ptr)
        => crate::graphics::drawbatch::draw_batch_set_uniform_vec3;
    get_obj_file_stats(rel_path: Ptr => string, stats: Ptr, file_necessary: bool) -> bool
        => crate::graphics::model::get_obj_file_stats;
    load_temp_model(rel_path: Ptr => string, temp_2: Ptr, obj_stats: Ptr)
        => crate::graphics::model::load_temp_model;
    model_save_obj(this: Ptr, name: Ptr => string)
        => crate::graphics::model::model_save_obj;
    simplify_model(name: Ptr => string, model: Ptr, edge_target: i32)
        => crate::graphics::models::simplify_model;
    imui_context_get_text_atlas(this: Ptr, font_name: Ptr => string, size: i32, flags: i32) -> Ptr
        => crate::gui::imui::imui::imui_context_get_text_atlas;
    imui_image_load_image(this: Ptr, filename: Ptr => string) -> bool
        => crate::gui::imui::imui::imui_image_load_image;
    config_remove_config(this: Ptr, key_value: Ptr => string)
        => crate::internal::config::config_remove_config;
    set_preset_with_ledge_grab(this: Ptr, name: Ptr => string)
        => crate::internal::config::config_set_difficulty_preset, true;
    config_set_difficulty_preset(this: Ptr, name: Ptr => string, ledge: bool)
        => crate::internal::config::config_set_difficulty_preset;
    config_set_settings_to_preset(_this: Ptr, name: Ptr => string)
        => crate::internal::config::config_set_settings_to_preset;
    generate_parallel_path(output: Ptr, base: Ptr, target: Ptr, postfix: Ptr, asset: Ptr => path)
        => crate::internal::filesystem::generate_parallel_path;
    mod_loading_get_mod_id(output: Ptr, this: Ptr, sid: Ptr => identifier)
        => crate::internal::modloading::mod_loading_get_mod_id;
    mod_loading_get_mod_name(output: Ptr, this: Ptr, sid: Ptr => identifier)
        => crate::internal::modloading::mod_loading_get_mod_name;
    mod_loading_set_mods(this: Ptr, modpaths: Ptr => strings)
        => crate::internal::modloading::mod_loading_set_mods;
    initialize_engine_state_engine_state_2(this: Ptr, id: Ptr => string, type_value: u32)
        => crate::main::engine::initialize_engine_state_engine_state_2;
    as_network_create_socket_tcp(this: Ptr, host: Ptr => string, port: u16) -> u32
        => crate::network::asnetwork::as_network_create_socket_tcp;
    item_object_script_reader_set_physics_transform(this: Ptr, transform: Ptr => matrix)
        => crate::objects::itemobjectscriptreader::item_object_script_reader_set_physics_transform;
    movement_object_as_was_hit(this: Ptr, type_value: Ptr, attack_path: Ptr, dir: Ptr => point, pos: Ptr => point, attacker_id: i32, attack_damage_mult: f32, attack_knockback_mult: f32) -> i32
        => crate::objects::movementobject::movement_object_as_was_hit;
    material_event_default_gain(this: Ptr, the_event: Ptr => string, event_pos: Ptr => point)
        => crate::objects::movementobject::movement_object_handle_movement_object_material_event, 1.0;
    movement_object_receive_message(this: Ptr, msg: Ptr => string)
        => crate::objects::movementobject::movement_object_receive_message;
    movement_object_recreate_rigged_object(this: Ptr, char_path: Ptr => string)
        => crate::objects::movementobject::movement_object_recreate_rigged_object;
    movement_object_start_pose_animation(this: Ptr, path: Ptr => string)
        => crate::objects::movementobject::movement_object_start_pose_animation;
    attached_items_add(this: Ptr, io: Ptr, bone: i32, rel_mat: Ptr => matrix, char_id: i32, _bw: Ptr, _skeleton: Ptr)
        => crate::objects::riggedobject::attached_items_add;
    rigged_object_mp_cut_plane(this: Ptr, normal: Ptr, pos: Ptr, dir: Ptr, type_value: i32, depth: i32, mp_hit_list: Ptr => array, mp_points: Ptr)
        => crate::objects::riggedobject::rigged_object_mp_cut_plane;
    online_add_local_chat_message(this: Ptr, chat_message: Ptr => string)
        => crate::online::online::online_add_local_chat_message;
    online_assign_bind_id(this: Ptr, binding_name: Ptr => string)
        => crate::online::online::online_assign_bind_id;
    create_convex_model_default(this: Ptr, pos: Ptr => point, path: Ptr => string, offset: Ptr) -> Ptr
        => crate::physics::bulletworld::bullet_world_create_convex_model, 0;
    bullet_world_create_convex_model(this: Ptr, pos: Ptr => point, path: Ptr => string, offset: Ptr, flags: u8) -> Ptr
        => crate::physics::bulletworld::bullet_world_create_convex_model;
    threaded_sound_data_bridge_set_available_devices(this: Ptr, devices: Ptr => strings)
        => crate::sound::threaded_sound_wrapper::threaded_sound_data_bridge_set_available_devices;
    input_set_controller_binding_value(this: Ptr, binding_category: Ptr => string, binding: Ptr => string, input: u32)
        => crate::user_input::input::input_set_controller_binding_value;
    input_set_mouse_binding_value(this: Ptr, binding_category: Ptr => string, binding: Ptr => string, button: u32)
        => crate::user_input::input::input_set_mouse_binding_value;
    input_set_mouse_binding_value_2(this: Ptr, binding_category: Ptr => string, binding: Ptr => string, text: Ptr => string)
        => crate::user_input::input::input_set_mouse_binding_value_2;
    initialize_generator_result_generator_result(this: Ptr, dest: Ptr => string, dest_hash: Ptr => string, generator: Ptr => string, generator_version: Ptr => string, type_value: Ptr => string, success: bool, fresh_built: bool)
        => crate::xml::parsers::manifestparser::initialize_generator_result_generator_result;
    initialize_item_item(this: Ptr, path: Ptr => string, type_value: Ptr => string, hash: Ptr => string)
        => crate::xml::parsers::manifestparser::initialize_item_item;
    load_xml(doc: Ptr, path: Ptr, _type_value: Ptr => duplicate) -> bool
        => crate::xml::xml_helper::load_xml;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calls::with_text;
    use std::sync::atomic::{AtomicU32, Ordering};

    static CALLS: AtomicU32 = AtomicU32::new(0);

    unsafe extern "C" fn add(delta: Ptr) {
        CALLS.fetch_add(unsafe { delta.cast::<u32>().read() }, Ordering::Relaxed);
    }
    unsafe fn consume(name: Ptr, original: Ptr, ids: Ptr, notify: Ptr, accept: bool) -> u64 {
        unsafe {
            let values = view::elements::<4>(ids);
            if !accept || name == original || !text::equal(name, original) || values.len() != 3 {
                return 0;
            }
            text::clear(name);
            callback::invoke(notify);
            u64::from(values.get(1).cast::<u32>().read()) + text::bytes(original).len() as u64
        }
    }

    forward! {
        submit(name: Ptr => string, original: Ptr => duplicate, ids: Ptr => array, notify: Ptr => function, accept: bool) -> u64
            => consume;
    }

    #[test]
    fn synchronous_transfer_handles_early_exit_heap_and_inline_arguments() {
        for n in [0, 1, 15, 16, 4096] {
            for accept in [false, true] {
                let mut name = vec![42; n];
                if n != 0 {
                    name[n / 2] = 0;
                }
                let mut delta = 5_u32;
                CALLS.store(0, Ordering::Relaxed);
                unsafe {
                    let notify = std::pin::pin!(Storage::<32>::new(Some(callback::destroy)));
                    let notify =
                        notify.create(|p| callback::deferred::<4>(add, p, (&raw mut delta).cast()));
                    let ids = std::pin::pin!(Storage::<24>::new(Some(owners::free)));
                    let ids =
                        ids.create(|p| view::vector::collect_copy::<4, _>(p, &[7_u32, 23, 99]));
                    with_text(&name, |original| {
                        with_text(&name, |moved| {
                            let out = submit(moved, original, ids, notify, accept);
                            assert_eq!(out, if accept { 23 + n as u64 } else { 0 });
                            assert!(text::bytes(moved).is_empty());
                            assert_eq!(text::bytes(original), name);
                        });
                    });
                    assert!(view::elements::<4>(ids).is_empty());
                    assert!(!callback::present(notify));
                }
                assert_eq!(CALLS.load(Ordering::Relaxed), if accept { 5 } else { 0 });
            }
        }
    }
}
