// SPDX-License-Identifier: Apache-2.0
//! EnvObject construction and virtual overrides. See objects/prototype.rs.
use crate::Ptr;
use crate::{
    asset::{assetmanager::sync, assetref},
    graphics::textureref,
    view::nodes::{Array, Field, Ordered},
};
crate::objects::prototype::default_object!("9EnvObject", 1328, 20;
    5=>super::env_object_get_display_name,
    12=>super::env_object_set_enabled,
    13=>super::env_object_set_collision_enabled,
    15=>super::env_object_update_parent_hierarchy,
    18=>super::env_object_get_material_event,
    19=>super::env_object_get_material_event_2,
    20=>super::env_object_get_material_decal,
    21=>super::env_object_get_material_particle,
    22=>super::env_object_get_material,
    24=>super::env_object_handle_material_event,
    25=>super::env_object_update,
    27=>super::env_object_initialize,
    30=>super::env_object_line_check,
    38=>super::env_object_get_desc,
    40=>super::env_object_receive_object_message_va_list,
    47=>super::env_object_receive_as_vec3_message,
    49=>super::env_object_set_from_desc,
    52=>super::env_object_draw_depth_map,
    54=>super::env_object_pre_draw_camera,
    66=>super::env_object_get_shader_names,
    68=>super::env_object_moved,
    69=>super::env_object_draw,
    72=>super::env_object_reload,
);

unsafe fn setup(this: Ptr) {
    unsafe {
        this.add(648).write_bytes(0, 1328 - 648);
        sync::object_file::init(this.add(664));
        for i in 0..6 {
            sync::texture_asset::init(this.add(704 + 16 * i));
        }
        this.add(804).cast::<i32>().write(-1);
        sync::texture_asset::init(this.add(880));
        textureref::initialize_texture_ref_texture_ref(this.add(1064));
        crate::view::owners::list(this.add(1096));
        crate::game::color_tint_component::lifetime::init(this.add(1144));
        this.add(1176).cast::<[f32; 3]>().write([1.; 3]);
        Ordered::<assetref::AverageColor>::init(this.add(1216));
        sync::material::init(this.add(1264));
        // Static props have no pose stream. Keep the old timestamp
        // interpolator's ABI storage empty without allocating per mesh.
        this.add(1280).write_bytes(0, 48);
        super::initialize_env_object_env_object(this);
    }
}
unsafe fn cleanup(this: Ptr) {
    unsafe {
        super::destroy_env_object_env_object(this);
        assetref::release(this.add(1264));
        Ordered::<assetref::AverageColor>::release(this.add(1216));
        Array::<8>::release(this.add(1120));
        super::ffi::list_clear(this.add(1096));
        textureref::destroy_texture_ref_texture_ref(this.add(1064));
        Array::<4>::release(this.add(1040));
        Array::<16>::release(this.add(1016));
        Array::<12>::release(this.add(992));
        Array::<16>::release(this.add(968));
        Array::<16>::release(this.add(944));
        Array::<4>::release(this.add(920));
        Array::<4>::release(this.add(896));
        assetref::release(this.add(880));
        for offset in [856, 832, 808] {
            assetref::TEXTURES.free(this.add(offset));
        }
        for i in (0..6).rev() {
            assetref::release(this.add(704 + 16 * i));
        }
        assetref::release(this.add(664));
        crate::view::allocations::plant::destroy(this.add(656));
    }
}
