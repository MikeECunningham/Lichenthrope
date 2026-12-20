//! Flush queued character resets at the fixed tick boundary. A draw can be
//! skipped or repeated for different cameras, and must not advance a fighter.
//! Snapshot eligible IDs first. A reset may itself remove or create actors,
//! so do not keep pointers into the original scene list across callbacks.
use super::*;

unsafe fn pending(graph: Ptr) -> Vec<i32> {
    unsafe {
        let actors = view::elements::<8>(graph.add(SCENE_GRAPH_MOVEMENT_OBJECTS));
        let mut ids = Vec::new();
        for i in 0..actors.len() {
            let actor = actors.get(i).cast::<Ptr>().read();
            let context = ffi::unique_ptr_get_2(actor.add(MOVEMENT_OBJECT_AS_CONTEXT));
            if context.is_null() {
                continue;
            }
            // A custom script need not define the reset flag. Read it once,
            // avoiding two temporary SDK strings and two lookups per actor.
            if super::observe::reset_queued(context) {
                ids.push(ffi::object_get_id(actor));
            }
        }
        ids
    }
}

pub(super) unsafe fn flush(graph: Ptr) {
    unsafe {
        let ids = pending(graph);
        if ids.is_empty() {
            return;
        }
        let storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let function = storage.create(|out| {
            ffi::init_basic_string(out, c_text(c"void LichFlushDiscontinuity()"));
        });
        let previous = ffi::active_cameras_get_id();
        for id in ids {
            if !ffi::scene_graph_does_object_with_id_exist(graph, id) {
                continue;
            }
            let actor = ffi::scene_graph_get_object_from_id(graph, id);
            if actor.is_null() || ffi::object_get_type(actor) != MOVEMENT_OBJECT {
                continue;
            }
            let context = ffi::unique_ptr_get_2(actor.add(MOVEMENT_OBJECT_AS_CONTEXT));
            if context.is_null() || !ffi::as_context_has_function(context, function) {
                continue;
            }
            if actor.add(MOVEMENT_OBJECT_CONTROLLED).read() != 0 {
                let id = actor.add(MOVEMENT_OBJECT_CAMERA_ID).cast::<i32>().read();
                if (0..ffi::active_cameras_num_cameras()).contains(&id) {
                    ffi::active_cameras_set(id);
                }
            }
            ffi::as_context_call_script_function(context, function);
            ffi::active_cameras_set(previous);
        }
    }
}
