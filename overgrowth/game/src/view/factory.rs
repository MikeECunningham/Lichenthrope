//! Allocation for legacy records used by game scripts and map loading.
//! Script-visible widgets own their factories. Scene objects derive their
//! allocation size and deleting destructor from the same class declaration.
//! Remaining raw constructors take an uninitialized record and borrowed args.
use super::element::new_bytes;
use crate::Ptr;
pub(crate) use {
    crate::gui::imui::factory::fixed_message_on_click as im_fixed_message_on_click,
    crate::gui::imui::factory::fixed_message_on_click_string as click_string,
    crate::gui::imui::factory::image as im_image,
    crate::gui::imui::factory::new_container_named as named_container,
    crate::gui::imui::factory::new_container_unnamed as container,
    crate::gui::imui::factory::new_text_fontsetup as styled_text,
    crate::gui::imui::factory::spacer_dynamic as im_spacer_2,
    crate::gui::imui::factory::spacer_static as im_spacer, crate::objects::create::*,
    crate::xml::new_declaration as ti_xml_declaration, crate::xml::new_element as ti_xml_element,
};
pub(crate) unsafe fn xml_text<const COUNTED: bool>(value: Ptr) -> Ptr {
    unsafe {
        let node = new_bytes(112);
        crate::dispatch::xml::init_text::<COUNTED>(node, value);
        node
    }
}

macro_rules! factory {
    ($name:ident, $bytes:literal, $init:path $(, $arg:ident: $ty:ty)* $(; $default:expr)?) => {
        pub(crate) unsafe fn $name($($arg: $ty),*) -> Ptr {
            let object = new_bytes($bytes);
            unsafe { $init(object, $($arg,)* $($default)?) };
            object
        }
    };
}

factory!(ambient_sound, 88, crate::sound::ambient_sound::initialize_ambient_sound_ambient_sound, a0: f32);
factory!(as_collisions, 64, crate::scripting::angelscript::ascollisions::initialize_as_collisions_as_collisions, a0: Ptr);
factory!(as_context, 16232, crate::scripting::angelscript::ascontext::initialize_as_context_as_context, a0: Ptr, a1: Ptr);
factory!(attack_script_getter, 64, crate::game::attackscript::init);
factory!(bone_transform, 28, crate::graphics::bonetransform::init);
factory!(
    bullet_object,
    232,
    crate::physics::bulletobject::initialize_bullet_object_bullet_object
);
factory!(
    bullet_world,
    440,
    crate::physics::bulletworld::initialize_bullet_world_bullet_world
);
factory!(
    decal_textures,
    40,
    crate::graphics::decaltextures::initialize_decal_textures_decal_textures
);
factory!(hud_images, 24, crate::graphics::hudimage::create_images);
factory!(imgui, 472, crate::gui::imui::imgui::initialize_imgui_imgui);
factory!(imui_context, 18064, crate::gui::imui::imui::create);
factory!(level, 1624, crate::game::level::initialize_level_level);
factory!(local_player_menus, 144, crate::gui::local_player_menus::create, a0: Ptr);
factory!(
    map_editor,
    23392,
    crate::editors::map_editor::initialize_map_editor_map_editor
);
factory!(mat4, 64, crate::math::mat4::initialize_mat4_mat4_4; 1.);
factory!(mod_id, 4, crate::internal::modloading::init_empty_id);
factory!(mod_instance, 9208, crate::internal::modloading::initialize_mod_instance_mod_instance, a0: Ptr);
factory!(particle_system, 16320, crate::graphics::particles::initialize_particle_system_particle_system, a0: Ptr);
factory!(
    plant_component,
    56,
    crate::objects::envobject::initialize_plant_component_plant_component
);
factory!(played_segmented_song, 840, crate::sound::soundtrack::player::load_segmented, a0: Ptr, a1: Ptr);
factory!(played_single_song, 456, crate::sound::soundtrack::player::load_single, a0: Ptr, a1: Ptr);
#[cfg(unix)]
factory!(process_handle, 24, crate::compat::processpool::initialize_process_handle_process_handle, a0: Ptr, a1: Ptr);
#[cfg(unix)]
factory!(process_pool, 272, crate::compat::processpool::initialize_process_pool_process_pool, a0: Ptr; 0);
factory!(
    quaternion,
    16,
    crate::math::quaternions::initialize_quaternion_quaternion
);
factory!(
    rc_mesh_loader_obj,
    72,
    crate::ai::mesh_loader_obj::initialize_rc_mesh_loader_obj_rc_mesh_loader_obj
);
factory!(
    scene_graph,
    33896,
    crate::main::scenegraph::initialize_scene_graph_scene_graph
);
factory!(
    scriptable_campaign,
    80,
    crate::game::scriptablecampaign::initialize_scriptable_campaign_scriptable_campaign
);
factory!(
    shape_disposal_data,
    40,
    crate::physics::bulletobject::initialize_shape_disposal_data_shape_disposal_data
);
factory!(sky, 3008, crate::graphics::sky::initialize_sky_sky);
factory!(sky_editor, 176, crate::editors::sky_editor::initialize_sky_editor_sky_editor, a0: Ptr);
factory!(sound, 66368, crate::sound::sound::initialize_sound_sound, a0: Ptr);
factory!(texture_atlas, 96, crate::graphics::textureatlas::initialize_texture_atlas_texture_atlas, a0: Ptr, a1: u32);
factory!(vbo_ring_container, 64, crate::graphics::vboringcontainer::initialize_vbo_ring_container_vbo_ring_container, a0: u32, a1: i8; false);

factory!(
    floating,
    32,
    crate::gui::imui::im_container::initialize_ah_floating_element_ah_floating_element
);
pub(crate) unsafe extern "C" fn click_text(name: Ptr, value: Ptr) -> Ptr {
    let argument = std::pin::pin!(crate::Storage::<32>::new(Some(crate::text::destroy)));
    unsafe {
        click_string(
            name,
            argument.create(|dst| crate::text::move_to(dst, value)),
        )
    }
}

factory!(layered_song, 472, crate::sound::soundtrack::player::load_layered, owner: Ptr, song: Ptr);
