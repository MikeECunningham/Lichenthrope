// SPDX-License-Identifier: Apache-2.0
//! TerrainObject construction and virtual overrides. See objects/prototype.rs.
use crate::Ptr;

use crate::graphics::state::init as init_state;

pub(crate) unsafe fn create(info: Ptr) -> Ptr {
    let this = lichenthrope_storage::allocate(OBJECT_SIZE);
    unsafe {
        parent::init(this, crate::NULL);
        this.cast::<*const ()>().write(VIRTUALS);
        crate::graphics::terrain::initialize_terrain_terrain(this.add(664));
        init_state(this.add(1216));
        init_state(this.add(1236));
        crate::text::empty(this.add(1264));
        crate::view::initial::terrain_info(this.add(1296));
        super::initialize_terrain_object_terrain_object(this, info);
    }
    this
}

crate::objects::prototype::scene_class!("13TerrainObject", 1512, 11;
    5=>super::terrain_object_get_display_name,
    18=>super::terrain_object_get_material_event,
    19=>super::terrain_object_get_material_event_2,
    20=>super::terrain_object_get_material_decal,
    21=>super::terrain_object_get_material_particle,
    22=>super::terrain_object_get_material,
    23=>super::terrain_object_get_color_at_point,
    24=>super::terrain_object_handle_material_event,
    27=>super::terrain_object_initialize,
    30=>super::terrain_object_line_check,
    40=>super::terrain_object_receive_object_message_va_list,
    52=>super::terrain_object_draw_depth_map,
    53=>super::terrain_object_pre_draw_frame,
    54=>super::terrain_object_pre_draw_camera,
    66=>super::terrain_object_get_shader_names,
    69=>super::terrain_object_draw,
);

unsafe fn cleanup(this: Ptr) {
    unsafe {
        super::destroy_terrain_object_terrain_object(this);
        crate::game::terraininfo::storage::release(this.add(1296));
        crate::text::destroy(this.add(1264));
        crate::graphics::terrain::destroy_terrain_terrain(this.add(664));
    }
}
