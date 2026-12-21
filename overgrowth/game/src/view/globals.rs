//! Process and thread storage for the engine. Each container stays at its
//! final address from first construction through the registered shutdown
//! callback. The header owns addresses into itself, so it must never be moved.
//!
//! Only publication is synchronized by OnceValue. The caller must still obey
//! the subsystem's lock or thread ownership rules on every access. No Rust
//! reference to mutable engine state escapes these accessors.
use super::nodes::{self, Array, Int, Joined, Profile, Text, Two, Word};
use super::{initial, owners};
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

pub(crate) unsafe extern "C" fn owned_actor() -> Ptr {
    thread_local! {static ACTOR:std::cell::Cell<Ptr>=const{std::cell::Cell::new(NULL)};}
    ACTOR.with(|p| p.as_ptr().cast())
}
pub(crate) unsafe extern "C" fn progression_run() -> Ptr {
    static RUN: OnceValue<576> =
        OnceValue::new(Some(crate::online::friendly_progression::state::destroy));
    unsafe { RUN.get(|p| initial::run(p)) }
}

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
pub(crate) fn activation_listener() -> Ptr {
    static LISTENER: lichenthrope_storage::Metadata<1> =
        lichenthrope_storage::Metadata([changed::VIRTUALS]);
    LISTENER.0.as_ptr().cast_mut().cast()
}

// Lazy renderer and collision caches. No global constructors are needed
// for a headless game, and all scene objects use the same lookup tables.
owned_nodes!(
    global_hull_cache,
    48,
    owners::tree,
    nodes::Pair::<Text, crate::view::records::Hull>::COPY,
    free
);

owned_nodes!(
    global_texture_cache,
    48,
    owners::tree,
    nodes::Pair::<Text, crate::view::handles::Decal>::COPY,
    free
);

// Registered UI globals need fixed, writable addresses for the VM.

pub(crate) unsafe extern "C" fn global_smoke_texture() -> Ptr {
    static SMOKE: OnceValue<16> = OnceValue::new(Some(crate::asset::assetref::release));
    unsafe { SMOKE.get(|p| crate::asset::assetmanager::sync::texture_asset::init(p)) }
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
