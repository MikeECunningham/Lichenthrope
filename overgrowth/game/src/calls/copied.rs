#![allow(clippy::too_many_arguments)]
//! Frame-local arguments for methods taking small records by value.
//! Other pointers keep their original aliasing. In particular callbacks
//! that change a vector parameter must never write to the caller's vector.
//! Payloads can contain padding (notably SDL_Keysym). These inline types
//! have no destructor or ownership, and their sizes are checked in the ABI.
use crate::Ptr;
use std::mem::MaybeUninit;

#[repr(C, align(16))]
struct Value<const SIZE: usize>(MaybeUninit<[u8; SIZE]>);

impl<const SIZE: usize> Value<SIZE> {
    unsafe fn copy(src: Ptr) -> Self {
        unsafe { Self(src.cast::<MaybeUninit<[u8; SIZE]>>().read()) }
    }

    fn data(&mut self) -> Ptr {
        self.0.as_mut_ptr().cast()
    }
}

// Each annotated argument has a distinct address, even when the caller
// supplies the same vector twice. The stack slots live through the call.
macro_rules! copied {
    ($($module:ident $(:: $child:ident)* => $name:ident ($($arg:ident : $kind:ty $(=> $size:literal)?),*) $(-> $result:ty)?;)*) => {$(
        #[inline]
        #[allow(clippy::too_many_arguments)]
        pub(crate) unsafe extern "C" fn $name($($arg : $kind),*) $(-> $result)? {
            unsafe {
                $($(let mut $arg = Value::<$size>::copy($arg);
                    let $arg = $arg.data();)? )*
                crate::$module $(::$child)* ::$name($($arg),*)
            }
        }
    )*}
}

copied! {
    editors::map_editor => draw_controlled_face(box_value: Ptr, object: Ptr, face_selected: i32, face_display: Ptr => 2);
    editors::map_editor => get_closest(mouseray: Ptr => 24, obj: Ptr, highlit_obj: Ptr, highlit_obj_dist: Ptr);
    editors::map_editor => get_rotation_basis(clicked_point: Ptr => 12, clicked_normal: Ptr => 12, basis: Ptr, p: Ptr, around: Ptr, object: Ptr, box_value: Ptr) -> bool;
    editors::map_editor => get_scale_basis(clicked_point: Ptr => 12, clicked_normal: Ptr => 12, basis: Ptr, p: Ptr, object: Ptr, box_value: Ptr, tool_mode: u32) -> bool;
    editors::map_editor => get_translation_basis(clicked_point: Ptr => 12, clicked_normal: Ptr => 12, basis: Ptr, object: Ptr, box_value: Ptr, tool_mode: u32) -> bool;
    gui::progression_ui => box_contains(this: Ptr, p: Ptr => 8) -> bool;
    gui::progression_ui => progression_ui_anonymous_namespace_balance(draw: Ptr, wallet: Ptr, box_value: Ptr => 16, now: f64, scale: f32);
    gui::progression_ui => progression_ui_anonymous_namespace_draw_tier_bar(draw: Ptr, track: Ptr => 16, owned: i32, total: i32, accent: u32);
    gui::progression_ui => progression_ui_anonymous_namespace_shop(draw: Ptr, player: Ptr, view: Ptr, area: Ptr => 16, seat: Ptr, input: Ptr, mouse_owner: bool, now: f64, audit: Ptr);
    gui::progression_ui => progression_ui_anonymous_namespace_stats_column(draw: Ptr, box_value: Ptr => 16, stats: Ptr, scale: f32, armor_details: bool);
    main::engine => clip_poly_to_plane(poly_verts: Ptr, plane_normal: Ptr => 12, plane_distance: f32);
    objects::movementobject => anonymous_namespace_c_set_eye_look_dir_impl(rigged_object: Ptr, eye_dir: Ptr => 12);
    objects::movementobject => anonymous_namespace_c_update_eye_look_impl(mo: Ptr, time: Ptr, eye_dir: Ptr, eye_look_target: Ptr => 12, eye_offset: Ptr, eye_offset_time: Ptr, species: u32, knocked_out: i32, ik_chain_elements: Ptr, ik_chain_start_index: Ptr, skeleton_bind_transforms: Ptr);
    online::match_score => match_score_anonymous_namespace_order_bot(seat: Ptr, dest: Ptr => 12, rush: bool);
    online::match_score => match_score_draw_round_scores(draw: Ptr, screen: Ptr => 8);
    online::match_score => objective_sites_project(this: Ptr, p: Ptr => 12, height: f32);
    online::match_score => objective_sites_reachable(this: Ptr, point: Ptr => 12, ground: Ptr) -> bool;
    user_input::keycommands => key_command_handle_key_down_event(keyboard: Ptr, key_value: Ptr => 16);
}

// Return slots belong to the caller. The method constructs the result in
// place and may return its address as a convenience to internal callers.
#[inline]
pub(crate) unsafe fn actors_editor_add_entities_at_position_default(
    output: Ptr,
    source: Ptr,
    scenegraph: Ptr,
    desc_list: Ptr,
    spawn_pos: Ptr,
    in_new_prefab: bool,
) {
    unsafe {
        let spawn_pos = crate::view::Components::load(spawn_pos);
        crate::editors::actors_editor::actors_editor_add_entities_at_position(
            output,
            source,
            scenegraph,
            desc_list,
            spawn_pos,
            in_new_prefab,
            0,
        );
    }
}

#[inline]
pub(crate) unsafe fn actors_editor_add_entities_at_mouse(
    output: Ptr,
    source: Ptr,
    scenegraph: Ptr,
    desc_list: Ptr,
    mouseray: Ptr,
    in_new_prefab: bool,
) {
    unsafe {
        let mouseray = mouseray.cast::<crate::view::LineSegment>().read_unaligned();
        crate::editors::actors_editor::actors_editor_add_entities_at_mouse(
            output,
            source,
            scenegraph,
            desc_list,
            mouseray,
            in_new_prefab,
        );
    }
}

#[inline]
pub(crate) unsafe fn actors_editor_add_entities_at_position(
    output: Ptr,
    source: Ptr,
    scenegraph: Ptr,
    desc_list: Ptr,
    spawn_pos: Ptr,
    in_new_prefab: bool,
    hostid: i32,
) {
    unsafe {
        let spawn_pos = crate::view::Components::load(spawn_pos);
        crate::editors::actors_editor::actors_editor_add_entities_at_position(
            output,
            source,
            scenegraph,
            desc_list,
            spawn_pos,
            in_new_prefab,
            hostid,
        );
    }
}

#[inline]
pub(crate) unsafe fn texture_atlas_set_texture_to_node(
    output: Ptr,
    this: Ptr,
    rel_path: Ptr,
    ref_value: Ptr,
) {
    unsafe {
        let ref_value = ref_value
            .cast::<crate::view::AtlasNodeRef>()
            .read_unaligned();
        crate::graphics::textureatlas::texture_atlas_set_texture_to_node(
            output, this, rel_path, ref_value,
        );
    }
}

#[inline]
pub(crate) unsafe fn progression_ui_anonymous_namespace_gameplay_viewport(
    output: Ptr,
    index: u32,
    count: u32,
    display: Ptr,
) {
    unsafe {
        let mut display = Value::<8>::copy(display);
        crate::gui::progression_ui::progression_ui_anonymous_namespace_gameplay_viewport(
            output,
            index,
            count,
            display.data(),
        );
    }
}

#[inline]
pub(crate) unsafe fn progression_ui_anonymous_namespace_stats_column_default(
    draw: Ptr,
    box_value: Ptr,
    stats: Ptr,
    scale: f32,
) {
    unsafe {
        let mut box_value = Value::<16>::copy(box_value);
        crate::gui::progression_ui::progression_ui_anonymous_namespace_stats_column(
            draw,
            box_value.data(),
            stats,
            scale,
            true,
        )
    }
}

#[inline]
pub(crate) unsafe fn quaternion_from_axis_angle(output: Ptr, axis: Ptr, angle: f32) {
    unsafe {
        let mut axis = Value::<12>::copy(axis);
        crate::math::quaternions::quaternion_from_axis_angle(output, axis.data(), angle);
    }
}

#[inline]
pub(crate) unsafe fn detail_object_surface_draw_default(
    this: Ptr,
    transform: Ptr,
    shader_type: u32,
    color_tint: Ptr,
    light_cube: Ptr,
    light_probe_collection: Ptr,
    scenegraph: Ptr,
) {
    unsafe {
        let color_tint = crate::view::Components::<3>::load(color_tint);
        crate::graphics::detailobjectsurface::detail_object_surface_draw(
            this,
            transform,
            shader_type,
            color_tint,
            light_cube,
            light_probe_collection,
            scenegraph,
            false,
        )
    }
}

#[inline]
pub(crate) unsafe fn match_score_anonymous_namespace_order_bot_default(seat: Ptr, dest: Ptr) {
    unsafe {
        let mut dest = Value::<12>::copy(dest);
        crate::online::match_score::match_score_anonymous_namespace_order_bot(
            seat,
            dest.data(),
            false,
        )
    }
}

#[inline]
pub(crate) unsafe fn as_collisions_get_scaled_sphere_collision_default(
    this: Ptr,
    pos: Ptr,
    radius: f32,
    scale: Ptr,
    col: Ptr,
) {
    unsafe {
        let pos = crate::view::Components::<3>::load(pos);
        let scale = crate::view::Components::<3>::load(scale);
        crate::scripting::angelscript::ascollisions::as_collisions_get_scaled_sphere_collision(
            this, pos, radius, scale, col, false,
        )
    }
}

#[inline]
pub(crate) unsafe fn as_get_path2(
    output: Ptr,
    start: Ptr,
    end: Ptr,
    inclusive_poly_flags: u16,
    exclusive_poly_flags: u16,
) {
    unsafe {
        let mut start = Value::<12>::copy(start);
        let mut end = Value::<12>::copy(end);
        crate::scripting::angelscript::asfuncs::as_get_path2(
            output,
            start.data(),
            end.data(),
            inclusive_poly_flags,
            exclusive_poly_flags,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod sink {
        use super::Ptr;
        pub(super) unsafe fn update(first: Ptr, reference: Ptr, second: Ptr) -> bool {
            unsafe {
                let value = first.cast::<[u32; 3]>().read();
                first.cast::<[u32; 3]>().write([9; 3]);
                let independent = second.cast::<[u32; 3]>().read() == value
                    && reference.cast::<[u32; 3]>().read() == value;
                second.cast::<[u32; 3]>().write([7; 3]);
                reference.cast::<u32>().write(4);
                independent
                    && first.cast::<[u32; 3]>().read() == [9; 3]
                    && second.cast::<[u32; 3]>().read() == [7; 3]
            }
        }
    }

    copied! {
        calls::copied::tests::sink => update(first: Ptr => 12, reference: Ptr, second: Ptr => 12) -> bool;
    }

    #[test]
    fn passed_twice_by_value_and_once_by_reference() {
        let mut v = [1u32, 2, 3];
        let p = v.as_mut_ptr().cast();
        assert!(unsafe { update(p, p, p) });
        assert_eq!(v, [4, 2, 3]);
    }
}
