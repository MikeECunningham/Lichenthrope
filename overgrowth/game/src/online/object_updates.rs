//! Network transforms, editor operations and updates to the in-flight
//! physics state. Preserve the original virtual setter order and its
//! per-type side effects. From Overgrowth Online, Apache-2.0.
use super::*;
use crate::{
    dispatch::object as setters,
    editors::map_editor::map_editor_create_object_from_host,
    globals::global_game_timer,
    internal::timer::timer_get_wall_time,
    objects::{
        envobject::*,
        itemobject::*,
        object::{id, transform},
    },
    online::edit_sync,
};

pub(crate) unsafe fn lich_network_time() -> f32 {
    unsafe { timer_get_wall_time(global_game_timer()) }
}
pub(crate) unsafe fn lich_host_started(net: Ptr) -> bool {
    unsafe { net.add(ONLINE_HOST_STARTED_LEVEL).cast::<bool>().read() }
}
pub(crate) unsafe fn lich_world_id(object: Ptr) -> i32 {
    unsafe { id(object) }
}
pub(crate) unsafe fn lich_env_matrix(object: Ptr, out: Ptr) {
    unsafe { std::ptr::copy_nonoverlapping(transform(object), out, 64) }
}
pub(crate) unsafe fn lich_item_matrix(object: Ptr, out: Ptr) {
    unsafe {
        item_object_get_network_transform(out, object);
    }
}
pub(crate) unsafe fn lich_item_pose(object: Ptr, time: f32, entries: Ptr) {
    unsafe {
        let matrix = std::pin::pin!(Storage::<64>::new(None));
        let copy = matrix.create(|p| std::ptr::copy_nonoverlapping(entries, p, 64));
        item_object_receive_network_transform(object, time, copy);
    }
}
pub(crate) unsafe fn lich_edit_pose(object: Ptr, position: Ptr, scale: Ptr, orientation: Ptr) {
    unsafe {
        setters::set_translation(object, position);
        setters::set_rotation(object, orientation);
        setters::set_scale(object, scale);
    }
}
pub(crate) unsafe fn lich_env_bounds(object: Ptr) {
    unsafe {
        env_object_update_bounding_sphere(object);
        env_object_update_physics_transform(object);
    }
}
pub(crate) unsafe fn lich_parent(object: Ptr) -> Ptr {
    unsafe { object.add(OBJECT_PARENT).cast::<Ptr>().read() }
}
pub(crate) unsafe fn lich_note_preview(net: Ptr, local_id: i32) {
    unsafe { edit_sync::note_preview(net.add(ONLINE_EDIT_SYNC), local_id) }
}
pub(crate) unsafe fn lich_create_entity(
    graph: Ptr,
    path: Ptr,
    pos: Ptr,
    host_id: i32,
    stripped: bool,
) -> bool {
    unsafe {
        let editor = graph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>().read();
        map_editor_create_object_from_host(editor, path, pos, host_id, stripped)
    }
}
pub(crate) unsafe fn lich_sync_physics(object: Ptr) {
    unsafe {
        let matrix = std::pin::pin!(Storage::<64>::new(None));
        item_object_set_physics_transform(
            object,
            matrix.create(|p| item_object_get_physics_transform(p, object)),
        );
    }
}
