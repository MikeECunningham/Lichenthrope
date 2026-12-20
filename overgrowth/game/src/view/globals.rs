//! Process and thread storage for the engine. Each container stays at its
//! final address from first construction through the registered shutdown
//! callback. The header owns addresses into itself, so it must never be moved.
//!
//! Only publication is synchronized by OnceValue. The caller must still obey
//! the subsystem's lock or thread ownership rules on every access. No Rust
//! reference to mutable engine state escapes these accessors.
use super::nodes::{self, Array, Int, Joined, Profile, Text, Two, Word};
use super::{initial, owners, release};
use crate::{NULL, Ptr, storage::OnceValue, text};

macro_rules! owned_nodes {
    ($name:ident,$bytes:literal,$init:path,$layout:path,$method:ident) => {
        pub(crate) unsafe extern "C" fn $name() -> Ptr {
            unsafe extern "C" fn destroy(dst: Ptr) {
                unsafe { ($layout).$method(dst) }
            }
            static VALUE: OnceValue<$bytes> = OnceValue::new(Some(destroy));
            unsafe { VALUE.get(|dst| $init(dst)) }
        }
    };
}
macro_rules! string {
    ($name:ident) => {
        pub(crate) unsafe extern "C" fn $name() -> Ptr {
            static STORAGE: OnceValue<32> = OnceValue::new(Some(text::destroy));
            unsafe { STORAGE.get(|p| text::from_bytes(p, NULL, 0)) }
        }
    };
}

macro_rules! value {
    ($name:ident,$type:ty,$init:expr) => {
        pub(crate) unsafe extern "C" fn $name() -> Ptr {
            static mut VALUE: $type = $init;
            (&raw mut VALUE).cast()
        }
    };
}
pub(crate) unsafe extern "C" fn owned_actor() -> Ptr {
    thread_local! {static ACTOR:std::cell::Cell<Ptr>=const{std::cell::Cell::new(NULL)};}
    ACTOR.with(|p| p.as_ptr().cast())
}
pub(crate) unsafe extern "C" fn timer_last() -> Ptr {
    static LAST: OnceValue<96> = OnceValue::new(Some(release::timer_snapshot));
    unsafe { LAST.get(|p| initial::timer_snapshot(p)) }
}
pub(crate) unsafe extern "C" fn progression_run() -> Ptr {
    static RUN: OnceValue<576> =
        OnceValue::new(Some(crate::online::friendly_progression::state::destroy));
    unsafe { RUN.get(|p| initial::run(p)) }
}

owned_nodes!(
    timer_cpu_zone_keys,
    56,
    owners::chain,
    nodes::Pair::<Word, Int>::HASH_COPY,
    release
);
owned_nodes!(
    timer_zone_ids,
    56,
    owners::chain,
    nodes::Pair::<Text, Int>::HASH_COPY,
    release
);
owned_nodes!(
    g_gl_debug_problems,
    48,
    owners::tree,
    nodes::Pair::<Text, Int>::COPY,
    free
);
owned_nodes!(
    initialized_appearances,
    48,
    owners::tree,
    nodes::Pair::<Int, Int>::COPY,
    free
);
owned_nodes!(
    integer_limits,
    48,
    owners::tree,
    nodes::Pair::<Text, Int>::COPY,
    free
);
owned_nodes!(
    ivec2_limits,
    48,
    owners::tree,
    nodes::Pair::<Text, Two>::COPY,
    free
);
owned_nodes!(
    joined_devices,
    48,
    owners::tree,
    nodes::Pair::<Int, Joined>::COPY,
    free
);
owned_nodes!(
    joining_buttons_held,
    48,
    owners::tree,
    nodes::Pair::<Int>::COPY,
    free
);
owned_nodes!(
    last_action,
    48,
    owners::tree,
    nodes::Pair::<Int, Int>::COPY,
    free
);
owned_nodes!(
    pending_restores,
    48,
    owners::tree,
    nodes::Pair::<Int, crate::online::friendly_progression::state::Restore>::COPY,
    free
);
owned_nodes!(
    progression_seats,
    48,
    owners::tree,
    nodes::Pair::<Int, crate::gui::progression_ui::panel::Seat>::ACCESS,
    free
);
owned_nodes!(
    progression_spawns,
    48,
    owners::tree,
    nodes::Pair::<Int, crate::online::friendly_progression::state::Spawn>::COPY,
    free
);
owned_nodes!(
    progression_thumbnails,
    48,
    owners::tree,
    crate::asset::assetref::THUMBNAILS,
    free
);
owned_nodes!(
    remembered_slots,
    48,
    owners::tree,
    nodes::Pair::<Text, Array<4>>::COPY,
    free
);
owned_nodes!(
    removed_device_profiles,
    48,
    owners::tree,
    nodes::Pair::<Text, Profile>::COPY,
    free
);
owned_nodes!(
    stats_cache,
    48,
    owners::tree,
    nodes::Pair::<Int, crate::online::friendly_progression::state::Prices>::COPY,
    free
);
owned_nodes!(
    storage_int32,
    48,
    owners::tree,
    nodes::Pair::<Text, Int>::COPY,
    free
);
owned_nodes!(
    storage_string,
    48,
    owners::tree,
    nodes::Pair::<Text, Text>::COPY,
    free
);
owned_nodes!(
    virtual_pads,
    48,
    owners::tree,
    nodes::Pair::<Int, Word>::COPY,
    free
);
string!(appearance_level);
string!(global_g_game_data_dir);
string!(hud_payload);
string!(natural_player_team);
string!(natural_team_level);
string!(null_str);
string!(role_controller_identity);
value!(arena_announcement, [f32; 4], [0.0; 4]);
value!(arena_score, [f32; 4], [0.0; 4]);
value!(asset_detail_list_type, i32, 0);
value!(menu_context, Ptr, NULL);
value!(profiler_buffer, [u8; 256], [0; 256]);
value!(ring_head, usize, 0);
value!(shop_inset, [f32; 2], [0.0; 2]);
value!(socket_id_invalid, u32, u32::MAX);
value!(uint32max, u32, u32::MAX);
value!(upload_busy_bytes, u64, 0);
value!(vk_shut_down, bool, false);
owned_nodes!(
    asset_detail_list,
    24,
    owners::vector,
    crate::view::records::TEXT,
    free
);
owned_nodes!(
    asset_detail_list_load_flags,
    24,
    owners::vector,
    crate::view::records::WORD,
    free
);
owned_nodes!(
    asset_detail_list_ref_count,
    24,
    owners::vector,
    crate::view::records::SHORT,
    free
);
owned_nodes!(
    extensions,
    24,
    owners::vector,
    crate::view::records::TEXT,
    free
);
owned_nodes!(
    grid_cells,
    24,
    owners::vector,
    crate::view::records::live::CELLS,
    free
);
owned_nodes!(
    ring_retired,
    24,
    owners::vector,
    crate::view::records::WORD,
    free
);
owned_nodes!(
    timer_acc,
    24,
    owners::vector,
    crate::view::records::live::TOTALS,
    free
);
owned_nodes!(
    timer_frame_list,
    24,
    owners::vector,
    crate::view::records::WORD,
    free
);
owned_nodes!(
    timer_stack,
    24,
    owners::vector,
    crate::view::records::live::TIMINGS,
    free
);
owned_nodes!(
    timer_zone_depths,
    24,
    owners::vector,
    crate::view::records::WORD,
    free
);
owned_nodes!(
    timer_zone_paths,
    24,
    owners::vector,
    crate::view::records::TEXT,
    free
);
owned_nodes!(
    cached_mesh_shapes,
    48,
    owners::tree,
    crate::view::nodes::Pair::<crate::view::nodes::Int, crate::view::nodes::CachedMesh>::ACCESS,
    free
);
owned_nodes!(
    waypoint_pins,
    24,
    owners::vector,
    crate::view::records::online::PINS,
    free
);

// The two queues carry borrowed GPU handles. The renderer drains fences
// and allocations while the device is alive. At process exit only the
// queue's own CPU storage is released.
macro_rules! queue {
    ($name:ident,$layout:path) => {
        pub(crate) unsafe extern "C" fn $name() -> Ptr {
            unsafe extern "C" fn destroy(p: Ptr) {
                unsafe { ($layout).deque_release(p) }
            }
            static STORAGE: OnceValue<80> = OnceValue::new(Some(destroy));
            unsafe { STORAGE.get(|p| ($layout).deque_init(p)) }
        }
    };
}
queue!(frame_marks, super::records::live::FRAME_MARKS);

#[repr(C)]
struct UniformRing {
    size: i32,
    gl_id: i32,
    start: i32,
    end: i32,
    frame: u64,
}
value!(
    uniform_ring,
    UniformRing,
    UniformRing {
        size: 0,
        gl_id: -1,
        start: 0,
        end: 0,
        frame: u64::MAX
    }
);
value!(last_cluster, [u32; 32], [0; 32]);
owned_nodes!(
    hull_exists,
    48,
    owners::tree,
    nodes::Pair::<Text, nodes::Byte>::COPY,
    clear
);
const CATEGORIES: super::element::Ops = nodes::elements::<nodes::Pair<Word, Array<8>>>();
owned_nodes!(mod_categories, 24, owners::vector, CATEGORIES, free);

pub(crate) unsafe extern "C" fn activation_checks() -> Ptr {
    use super::flat::Kind::Mod;
    unsafe extern "C" fn destroy(p: Ptr) {
        unsafe { Mod.release_cache(p) }
    }
    static STATE: OnceValue<32> = OnceValue::new(Some(destroy));
    unsafe { STATE.get(|p| Mod.new_cache(p)) }
}

pub(crate) unsafe extern "C" fn asset_manifest() -> Ptr {
    use crate::xml::parsers::levelassetspreloadparser::interface::VIRTUALS;
    unsafe extern "C" fn destroy(p: Ptr) {
        unsafe {
            super::records::assets::PRELOAD.free(p.add(56));
            nodes::Pair::<Text, Text>::COPY.clear(p);
        }
    }
    static STATE: OnceValue<80> = OnceValue::new(Some(destroy));
    unsafe {
        STATE.get(|p| {
            owners::tree(p);
            p.add(48).cast::<*const usize>().write(VIRTUALS.cast());
            owners::vector(p.add(56));
        })
    }
}

mod changed {
    use crate::{
        Ptr,
        gui::dimgui::modmenu::im_gui_mod_menu_loading_callback_mod_activation_change as activate,
    };
    crate::class::derived_class!("27ImGuiModMenuLoadingCallback","18ModLoadingCallback"; activate,release,deleting);
    unsafe extern "C" fn release(_p: Ptr) {}
    unsafe extern "C" fn deleting(p: Ptr) {
        unsafe { crate::view::allocations::delete_scalar::<8>(p) }
    }
}
value!(activation_listener, *const (), changed::VIRTUALS);

// Lazy renderer and collision caches. No global constructors are needed
// for a headless game, and all scene objects use the same lookup tables.
owned_nodes!(
    global_hull_cache,
    48,
    owners::tree,
    nodes::Pair::<Text, crate::view::records::Hull>::COPY,
    free
);
string!(global_last_ofr_shader_name);
value!(global_last_ofr_is_valid, u8, 0);
value!(global_last_shader, i32, 0);

owned_nodes!(
    global_texture_cache,
    48,
    owners::tree,
    nodes::Pair::<Text, crate::view::handles::Decal>::COPY,
    free
);
value!(global_k_use_decal_normals, u8, 0);

// AngelScript file scanning and text input state.
owned_nodes!(
    global_file_buf,
    24,
    owners::vector,
    super::records::BYTE,
    free
);
value!(global_file_index, i32, 0);
value!(global_the_scenegraph, Ptr, NULL);
value!(global_imgui_text_input_cursor_pos, i32, 0);
value!(global_imgui_text_input_selection_start, i32, 0);
value!(global_imgui_text_input_selection_end, i32, 0);

owned_nodes!(
    global_error_queue,
    24,
    owners::vector,
    super::records::live::NOTICES,
    free
);

owned_nodes!(
    global_error_return,
    48,
    owners::tree,
    nodes::Pair::<Int, Int>::COPY,
    free
);

owned_nodes!(
    global_error_message_history,
    48,
    owners::tree,
    nodes::Pair::<Text, Int>::COPY,
    free
);

pub(crate) unsafe extern "C" fn global_smoke_texture() -> Ptr {
    static SMOKE: OnceValue<16> = OnceValue::new(Some(crate::asset::assetref::release));
    unsafe { SMOKE.get(|p| crate::asset::assetmanager::sync::texture_asset::init(p)) }
}
pub(crate) unsafe extern "C" fn global_particle_uniform_buffer() -> Ptr {
    static UNIFORMS: OnceValue<24> = OnceValue::new(None);
    unsafe { UNIFORMS.get(|p| initial::uniform_ring_buffer(p)) }
}

// Shared debug geometry. Initialize each reference counter only on use,
// at a stable address that outlives all the draw records holding a copy.
macro_rules! debug_buffer {
    ($($name:ident),+)=>{
        $(pub(crate) unsafe extern "C" fn $name()->Ptr{
            use super::handles::vbo;
            static BUFFER:OnceValue<16>=OnceValue::new(Some(vbo::destroy));
            unsafe{BUFFER.get(|p|vbo::new(p))}
        })+
    }
}
debug_buffer!(
    global_wire_cylinder_vbo,
    global_wire_sphere_vbo,
    global_vbo,
    global_wire_box_vbo,
    global_vbo_2,
    global_circle_vert_vbo
);

owned_nodes!(
    global_asprofiler_active_contexts,
    24,
    owners::vector,
    super::records::WIDE,
    free
);

owned_nodes!(
    global_active_contexts,
    24,
    owners::vector,
    super::records::WIDE,
    free
);

owned_nodes!(
    global_global_breakpoints,
    24,
    owners::vector,
    super::records::containers::TEXT_ID,
    free
);

owned_nodes!(
    global_imevents,
    24,
    owners::vector,
    super::records::WIDE,
    free
);

owned_nodes!(
    global_deletion_schedule,
    24,
    owners::vector,
    super::records::WIDE,
    free
);

owned_nodes!(
    global_spawner_tabs,
    48,
    owners::tree,
    super::records::editor::CATEGORIES,
    free
);

string!(global_preview_script_name);

owned_nodes!(
    global_spawner_tab_filters,
    48,
    owners::tree,
    super::nodes::Pair::<super::nodes::Text, super::nodes::Filter>::COPY,
    free
);

pub(crate) unsafe extern "C" fn global_scenegraph_filter() -> Ptr {
    use super::nodes::{Field, Filter};
    static FILTER: OnceValue<280> = OnceValue::new(Some(crate::gui::imgui::draw::release_filter));
    unsafe { FILTER.get(|p| Filter::init(p)) }
}

pub(crate) unsafe extern "C" fn global_spawner_global_filter() -> Ptr {
    use super::nodes::{Field, Filter};
    static FILTER: OnceValue<280> = OnceValue::new(Some(crate::gui::imgui::draw::release_filter));
    unsafe { FILTER.get(|p| Filter::init(p)) }
}

string!(global_script_dir_path);

queue!(global_queued_events, crate::user_input::input::SDL_EVENTS);

owned_nodes!(
    global_shadow_cache_verts,
    24,
    owners::vector,
    super::records::WORD,
    free
);

owned_nodes!(
    global_shadow_cache_indices,
    24,
    owners::vector,
    super::records::WORD,
    free
);

owned_nodes!(
    global_sphere_points,
    24,
    owners::vector,
    super::records::POSITION,
    free
);

// These four engine buffers are embedded VBOContainer records. The
// debug shapes above use reference-counted handles to the same type.
macro_rules! inline_buffer {
    ($($name:ident),+)=>{
        $(pub(crate) unsafe extern "C" fn $name()->Ptr {
            use crate::graphics::vbocontainer as vbo;
            static STORAGE:OnceValue<20>=OnceValue::new(Some(vbo::destroy_vbo_container_vbo_container));
            unsafe{ STORAGE.get(|p|vbo::initialize_vbo_container_vbo_container(p)) }
        })+
    }
}
inline_buffer!(
    global_quad_vert_vbo,
    global_quad_index_vbo,
    global_shadow_cache_verts_vbo,
    global_shadow_cache_indices_vbo
);

pub(crate) unsafe extern "C" fn global_stress_levels() -> Ptr {
    static mut LEVELS: [Ptr; 122] = [
        c"Data/Levels/og_story/19b_Magma_Arena.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/lukas-test05.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/lukas-test13.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/23a_barracks.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/23b_Rock_Arena_ffa.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/27_Sky_Ark.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/test10.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/lukas-test23.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/test13.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/22c_Waterfall_Arena_1v3.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/lukas-test36.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/test26.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/test25.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/lukas-test09.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/22b_Waterfall_Arena_1v4.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/lukas-test12.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/19_MagmaBarracks_Jill.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/lukas-test33.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/25_Garden_Duel.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/test06.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/11_Rebel_Base.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/test18.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/19c_Magma_Arena_1v1.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/01_Slaver_Camp_Landing.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/lukas-test27.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/23c_Rock_Arena_Wolves.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/cave_artPass.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/lukas-test01.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/14_The_Rats_Cache.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/test02.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/lukas-test32.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/lukas-test10.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/lukas-test03.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/test24.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/19_Magma_Barracks.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/test03.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/18_RudeAwakening_Jill.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/lukas-test02.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/18_RudeAwakening.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/lukas-test24.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/07_Beach_Boat_Assault.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/23_Rock_Arena.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/lukas-test08.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/27_Sky_Ark_David.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/test05.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/test15.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/22_Waterfall_Arena.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/test11.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/16_Tree_Rescue.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/test23.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/lukas-test17.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/12_Canyon_Ambush.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/test37.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/test04.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/lukas-test31.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/lukas-test26.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/20_Volcano_Mine.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/lukas-test16.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/13_Rat_Slavers.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/lukas-test15.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/lukas-test20.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/test14.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/test17.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/test32.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/lukas-test25.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/test09.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/test13_terrain.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/test19.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/21_Waterfall_Barracks.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/02_Slaver_Camp.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/lukas-test11.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/test12.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/test30.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/test16.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/lukas-test35.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/lukas-test04.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/test20.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/test01Stucco.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/test27.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/19e_Magma_Arena_Wolf.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/22b_Waterfall_Barracks_return.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/lukas-test21.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/lukas-test18.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/26_Sky_Ark_Cutscene.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/17_Rat_HQ.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/lukas-test29.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/lukas-test19.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/test35.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/24_Forced_Fight.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/13c_Rat_Slavers.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/test21.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/lukas-test14.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/test08.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/test29.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/09_Dog_Fort_Rescue.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/22_Waterfall_Arena_1v1.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/05_Watchtower_Build_Site_Rebuild.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/19d_Magma_Arena_ffa.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/lukas-test30.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/test22.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/23_Rock_Arena_2v2.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/test28.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/08_Ice_Cliff_Landing.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/13b_Rat_Slavers.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/08_Ice_Cliff_Landing_Crete.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/lukas-test28.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/test33.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/lukas-test07.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/test07.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/lukas-test34.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/test31.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/10_Storm_Troopers.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/test36.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/19b_Magma_Arena_2v2.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/test01.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/06_Occupied_Farm.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/lukas-test06.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/test34.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/04_Main_Slaver_Camp.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/05_Watchtower_Build_Site.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        c"Data/Levels/og_story/15_Bayou.xml"
            .as_ptr()
            .cast_mut()
            .cast(),
        NULL,
    ];
    (&raw mut LEVELS).cast()
}
