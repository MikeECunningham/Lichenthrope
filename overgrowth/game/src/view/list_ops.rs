//! Per-element layout and lifetime bindings for linked lists.
use crate::Ptr;
macro_rules! bind {
    ($name:ident, $layout:path, ($($p:ident:$ty:ty),*) $(-> $ret:ty)? , $op:ident($($arg:expr),*)) => {
        pub(crate) unsafe extern "C" fn $name($($p:$ty),*) $(-> $ret)? {
            unsafe { ($layout).$op($($arg),*) }
        }
    };
}
bind!(editors_map_editor_drop_list, crate::view::records::attachments::SOCKETS, (table:Ptr), list_clear(table));
bind!(ai_navmesh_drop_list, crate::view::records::WIDE, (table:Ptr), list_clear(table));
bind!(gui_dimgui_dimgui_drop_list, crate::view::records::attachments::READERS, (table:Ptr), list_clear(table));
bind!(objects_itemobject_drop_list, crate::view::records::WIDE, (table:Ptr), list_clear(table));
bind!(objects_riggedobject_drop_list, crate::view::records::WIDE, (table:Ptr), list_clear(table));
bind!(online_edit_sync_drop_list, crate::editors::save_state::CHUNKS, (table:Ptr), list_clear(table));
bind!(scripting_angelscript_asmodule_drop_list, crate::view::records::live::REPORTS, (table:Ptr), list_clear(table));
bind!(xml_level_loader_drop_list, crate::view::records::TEXT, (table:Ptr), list_clear(table));
bind!(objects_envobject_list_pop_front, crate::online::message::ownership::REFS, (table:Ptr), list_pop(table));
bind!(ai_navmesh_list_push_back, crate::view::records::WIDE, (table:Ptr,src:Ptr), list_push(table,src,false,false));
bind!(editors_save_state_list_push_back, crate::editors::save_state::CHUNKS, (table:Ptr,src:Ptr), list_push(table,src,false,false));
bind!(graphics_bloodsurface_list_push_back, crate::view::records::geometry::WALKERS, (table:Ptr,src:Ptr), list_push(table,src,false,false));
bind!(graphics_models_list_push_back, crate::graphics::model::life::DATA, (table:Ptr,src:Ptr), list_push(table,src,true,false));
bind!(graphics_particles_list_push_back, crate::view::records::WIDE, (table:Ptr,src:Ptr), list_push(table,src,false,false));
bind!(graphics_simplify_list_push_back, crate::view::records::WIDE, (table:Ptr,src:Ptr), list_push(table,src,false,false));
bind!(graphics_textures_list_push_back, crate::view::records::WORD, (table:Ptr,src:Ptr), list_push(table,src,false,false));
bind!(main_engine_list_push_back, crate::view::records::WIDE, (table:Ptr,src:Ptr), list_push(table,src,false,false));
bind!(main_engine_list_push_back_2, crate::view::records::WORD, (table:Ptr,src:Ptr), list_push(table,src,false,false));
bind!(objects_itemobject_list_push_back, crate::view::records::WIDE, (table:Ptr,src:Ptr), list_push(table,src,false,false));
bind!(online_message_player_input_message_list_push_back, crate::online::message::ownership::REFS, (table:Ptr,src:Ptr), list_push(table,src,false,false));
bind!(physics_bulletworld_list_push_back, crate::view::records::WIDE, (table:Ptr,src:Ptr), list_push(table,src,false,false));
bind!(scripting_angelscript_asmodule_list_push_back, crate::view::records::live::REPORTS, (table:Ptr,src:Ptr), list_push(table,src,true,false));
bind!(xml_level_loader_list_push_back, crate::view::records::TEXT, (table:Ptr,src:Ptr), list_push(table,src,false,false));
bind!(sdk_list_push_back, crate::view::records::TEXT, (table:Ptr,src:Ptr), list_push(table,src,true,false));
bind!(ai_navmesh_init_list, crate::view::records::WIDE, (table:Ptr,src:Ptr), list_copy(table,src));
bind!(gui_dimgui_dimgui_init_list, crate::view::records::attachments::READERS, (table:Ptr,src:Ptr), list_copy(table,src));
bind!(objects_itemobject_init_list_2, crate::view::records::WIDE, (table:Ptr,src:Ptr), list_copy(table,src));
bind!(objects_riggedobject_init_list, crate::view::records::WIDE, (table:Ptr,src:Ptr), list_copy(table,src));
bind!(graphics_bloodsurface_list_clear, crate::view::records::geometry::WALKERS, (table:Ptr), list_clear(table));
bind!(graphics_models_list_clear, crate::graphics::model::life::DATA, (table:Ptr), list_clear(table));
bind!(graphics_terrain_list_clear, crate::graphics::model::life::MODELS, (table:Ptr), list_clear(table));
bind!(graphics_terrain_list_clear_2, crate::view::records::WIDE, (table:Ptr), list_clear(table));
bind!(graphics_textures_list_clear, crate::view::records::WORD, (table:Ptr), list_clear(table));
bind!(objects_envobject_list_clear, crate::online::message::ownership::REFS, (table:Ptr), list_clear(table));
bind!(objects_riggedobject_list_clear, crate::view::records::attachments::EQUIPPED, (table:Ptr), list_clear(table));
bind!(physics_bulletworld_list_clear, crate::view::records::WIDE, (table:Ptr), list_clear(table));
bind!(scripting_scriptfile_list_clear, crate::scripting::scriptfile::includes::RANGES, (table:Ptr), list_clear(table));
bind!(editors_map_editor_list_erase, crate::editors::save_state::CHUNKS, (out:Ptr,table:Ptr,it:Ptr), list_erase(out,table,it));
bind!(graphics_bloodsurface_list_erase, crate::view::records::geometry::WALKERS, (out:Ptr,table:Ptr,it:Ptr), list_erase(out,table,it));
bind!(graphics_models_list_erase, crate::graphics::model::life::DATA, (out:Ptr,table:Ptr,it:Ptr), list_erase(out,table,it));
bind!(main_engine_list_erase, crate::view::records::WIDE, (out:Ptr,table:Ptr,it:Ptr), list_erase(out,table,it));
bind!(objects_itemobject_list_erase, crate::view::records::WIDE, (out:Ptr,table:Ptr,it:Ptr), list_erase(out,table,it));
bind!(objects_movementobject_list_erase_2, crate::view::records::attachments::READERS, (out:Ptr,table:Ptr,it:Ptr), list_erase(out,table,it));
bind!(objects_riggedobject_list_erase, crate::view::records::attachments::EQUIPPED, (out:Ptr,table:Ptr,it:Ptr), list_erase(out,table,it));
pub(crate) unsafe fn retain_messages(queue: Ptr, keep: impl FnMut(Ptr) -> bool) {
    unsafe { crate::online::message::ownership::REFS.retain(queue, keep) }
}
bind!(physics_bulletworld_list_erase, crate::view::records::WIDE, (out:Ptr,table:Ptr,it:Ptr), list_erase(out,table,it));
bind!(graphics_font_renderer_list_resize, crate::view::records::containers::BYTES, (table:Ptr,n:u64), list_resize(table,n));
bind!(graphics_terrain_list_resize, crate::graphics::model::life::MODELS, (table:Ptr,n:u64), list_resize(table,n));
bind!(graphics_terrain_list_resize_2, crate::view::records::WIDE, (table:Ptr,n:u64), list_resize(table,n));
bind!(objects_movementobject_list_resize, crate::view::records::attachments::READERS, (table:Ptr,n:u64), list_resize(table,n));
bind!(objects_riggedobject_list_resize, crate::view::records::attachments::SOCKETS, (table:Ptr,n:u64), list_resize(table,n));
bind!(objects_riggedobject_list_resize_2, crate::view::records::attachments::EQUIPPED, (table:Ptr,n:u64), list_resize(table,n));
bind!(graphics_particles_list_remove, crate::view::records::WIDE, (table:Ptr,src:Ptr), remove_pointer(table,src));
bind!(main_engine_list_assign, crate::view::records::WIDE, (table:Ptr,src:Ptr) -> Ptr, list_assign(table,src));
bind!(main_engine_list_push_front, crate::view::records::WIDE, (table:Ptr,src:Ptr), list_push(table,src,false,true));
bind!(scripting_scriptfile_list_emplace_back, crate::scripting::scriptfile::includes::RANGES, (table:Ptr,start:Ptr,len:Ptr,offset:Ptr,path:Ptr), include_range(table,start,len,offset,path));
