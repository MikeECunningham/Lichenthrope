//! Deletion of heap objects handed to the engine and script VM.
//!
//! There are two mutually exclusive ownership paths. A virtual deleting
//! destructor releases the allocation itself and can adjust the base pointer.
//! A non-polymorphic complete destructor only releases members, so the
//! allocation goes back to operator delete here. Both forms accept null.
use super::{element::delete_bytes, release};
use crate::Ptr;

macro_rules! dynamic {
    ($name:ident, $slot:literal) => {
        pub(crate) unsafe extern "C" fn $name(object: Ptr) {
            if !object.is_null() {
                unsafe { release::dispatch(object, $slot) }
            }
        }
    };
}
macro_rules! owned {
    ($name:ident, $size:literal, $symbol:literal) => {
        pub(crate) unsafe extern "C" fn $name(object: Ptr) {
            unsafe extern "C" {
                #[link_name=$symbol]
                fn complete(object: Ptr);
            }
            if !object.is_null() {
                unsafe {
                    complete(object);
                    delete_bytes(object, $size);
                }
            }
        }
    };
    ($name:ident, $size:literal, $offset:literal, $drop:path) => {
        pub(crate) unsafe extern "C" fn $name(object: Ptr) {
            if !object.is_null() {
                unsafe {
                    $drop(object.add($offset));
                    delete_bytes(object, $size);
                }
            }
        }
    };
}

dynamic!(ah_floating_element, 1);
dynamic!(al_audio_basic_link, 1);
dynamic!(asset, 4);
dynamic!(pending_state, 4);
dynamic!(asset_loader_base, 1);
dynamic!(asset_ref_texture_asset, 1);
dynamic!(decal_object, 8);
dynamic!(engine, 2);
dynamic!(group, 8);
dynamic!(im_update, 5);
dynamic!(im_mouse, 6);
dynamic!(im_element, 94);
dynamic!(imgui, 4);
dynamic!(imui_image, 1);
dynamic!(imui_renderable, 1);
dynamic!(imui_text, 1);
dynamic!(level, 2);
dynamic!(prefab, 8);
dynamic!(sample_tool, 1);
dynamic!(sample_tool_state, 1);
dynamic!(static_emitter, 1);
dynamic!(terrain_object, 8);
owned!(as_collisions, 64, "_ZN12ASCollisionsD1Ev");
owned!(atlas_node_tree, 24, "_ZN13AtlasNodeTreeD1Ev");
owned!(bullet_object, 232, "_ZN12BulletObjectD1Ev");
owned!(bullet_world, 440, "_ZN11BulletWorldD1Ev");
owned!(
    decal_textures,
    40,
    0,
    crate::graphics::decaltextures::destroy_decal_textures_decal_textures
);
owned!(imui_context, 18064, "_ZN11IMUIContextD1Ev");
owned!(map_editor, 23392, "_ZN9MapEditorD1Ev");
owned!(mat4, 64, 0, release::trivial);
owned!(nav_path, 56, 0, release::nav_path);
owned!(
    particle_system,
    16320,
    0,
    crate::graphics::particles::destroy_particle_system_particle_system
);
#[cfg(unix)]
owned!(
    process_handle,
    24,
    4,
    crate::compat::processpool::destroy_os_process_os_process
);
#[cfg(unix)]
owned!(process_pool, 272, "_ZN11ProcessPoolD1Ev");
owned!(rc_mesh_loader_obj, 72, "_ZN15rcMeshLoaderObjD1Ev");
owned!(scene_graph, 33896, "_ZN10SceneGraphD1Ev");
owned!(simple_json_wrapper, 24, "_ZN4Json5ValueD1Ev");
owned!(sky_editor, 176, 0, release::trivial);
owned!(vbo_ring_container, 64, "_ZN16VBORingContainerD1Ev");

dynamic!(scene_object, 8);

#[cfg(test)]
mod tests {
    use super::*;
    type Method = unsafe extern "C" fn(Ptr);
    #[repr(C)]
    struct Object {
        table: *const Method,
        calls: usize,
    }
    unsafe extern "C" fn complete(p: Ptr) {
        unsafe { (*p.cast::<Object>()).calls += 1 }
    }
    unsafe extern "C" fn deleting(p: Ptr) {
        unsafe { (*p.cast::<Object>()).calls += 10 }
    }
    unsafe extern "C" fn unused(p: Ptr) {
        unsafe { (*p.cast::<Object>()).calls += 100 }
    }

    #[test]
    fn virtual_storage_and_heap_lifetimes_are_distinct() {
        let table = [complete as Method, deleting, unused];
        let mut stack = Object {
            table: table.as_ptr(),
            calls: 0,
        };
        let mut heap = Object {
            table: table.as_ptr(),
            calls: 0,
        };
        unsafe {
            release::virtual_first((&raw mut stack).cast());
            imui_text((&raw mut heap).cast());
            imui_text(crate::NULL);
        }
        assert_eq!((stack.calls, heap.calls), (1, 10));
    }

    #[test]
    fn dispatch_uses_the_declaring_interfaces_position() {
        let mut table = [unused as Method; 95];
        table[2] = complete;
        table[94] = deleting;
        let mut stream = Object {
            table: table.as_ptr(),
            calls: 0,
        };
        let mut element = Object {
            table: table.as_ptr(),
            calls: 0,
        };
        unsafe {
            release::virtual_third((&raw mut stream).cast());
            im_element((&raw mut element).cast());
            im_element(crate::NULL);
        }
        assert_eq!((stream.calls, element.calls), (1, 10));
    }
}
