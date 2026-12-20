//! Ordered collection adapters. Each descriptor owns the node layout and
//! value lifetime callbacks for one concrete SDK type. Rust owns the tree.
use super::nodes::{
    self, Array, Byte, Injected, Int, Joined, KeyBits, KeyDepth, Ordered, Pair, Point, Profile,
    Text, Two, Word,
};
use super::tree::lookup::Key;
use crate::Ptr;
use std::ptr::null_mut;
pub(crate) unsafe extern "C" fn upper_signed(dst: Ptr, tree: Ptr, key: Ptr) {
    unsafe {
        Key::Signed.upper(dst, tree, key);
    }
}
pub(crate) unsafe extern "C" fn upper_unsigned(dst: Ptr, tree: Ptr, key: Ptr) {
    unsafe {
        Key::Unsigned.upper(dst, tree, key);
    }
}
macro_rules! bind {
    ($name:ident, $layout:path, ($($p:ident),*) $(-> $ret:ty)? , $op:ident($($arg:expr),*)) => {
        pub(crate) unsafe extern "C" fn $name($($p:Ptr),*) $(-> $ret)? {
            unsafe { ($layout).$op($($arg),*) }
        }
    };
}
bind!(online_lobby_map_at, crate::roster::snapshot::LEADERS, (tree, key) -> Ptr, access(Key::Byte, tree, key));
bind!(online_online_map_at_12, nodes::Pair::<Byte, Pair<Word, Int>>::ACCESS, (tree, key) -> Ptr, access(Key::Byte, tree, key));
bind!(online_online_map_at_18, nodes::Pair::<Byte, Text>::ACCESS, (tree, key) -> Ptr, access(Key::Byte, tree, key));
bind!(sdk_map_at_v11, nodes::Pair::<Byte,Int>::ACCESS, (tree, key) -> Ptr, access(Key::Byte, tree, key));
bind!(online_online_map_at_14, crate::view::records::online::REQUESTS, (tree, key) -> Ptr, access(Key::Channel, tree, key));
bind!(graphics_model_map_at, nodes::Pair::<Int, Ordered<Int, Ordered<Int, Ordered<Int, Ordered<Int, Ordered<Int, Array<4>>>>>>>::ACCESS, (tree, key) -> Ptr, access(Key::Float, tree, key));
bind!(graphics_model_map_at_2, nodes::Pair::<Int, Ordered<Int, Ordered<Int, Ordered<Int, Ordered<Int, Array<4>>>>>>::ACCESS, (tree, key) -> Ptr, access(Key::Float, tree, key));
bind!(graphics_model_map_at_3, nodes::Pair::<Int, Ordered<Int, Ordered<Int, Ordered<Int, Array<4>>>>>::ACCESS, (tree, key) -> Ptr, access(Key::Float, tree, key));
bind!(graphics_model_map_at_4, nodes::Pair::<Int, Ordered<Int, Ordered<Int, Array<4>>>>::ACCESS, (tree, key) -> Ptr, access(Key::Float, tree, key));
bind!(graphics_model_map_at_5, nodes::Pair::<Int, Ordered<Int, Array<4>>>::ACCESS, (tree, key) -> Ptr, access(Key::Float, tree, key));
bind!(graphics_model_map_at_6, nodes::Pair::<Int, Array<4>>::ACCESS, (tree, key) -> Ptr, access(Key::Float, tree, key));
bind!(objects_riggedobject_map_at_6, nodes::Pair::<Two, Two>::ACCESS, (tree, key) -> Ptr, access(Key::IntPair, tree, key));
bind!(objects_riggedobject_map_at_7, nodes::Pair::<Two, Ordered<Int>>::ACCESS, (tree, key) -> Ptr, access(Key::IntPair, tree, key));
bind!(online_campaign_difficulty_map_at_4, crate::online::campaign_difficulty::runtime::ENCOUNTERS, (tree, key) -> Ptr, access(Key::IntPair, tree, key));
bind!(online_campaign_difficulty_map_at_7, crate::online::campaign_difficulty::equipment::PURCHASES, (tree, key) -> Ptr, access(Key::NumberText, tree, key));
bind!(graphics_model_map_at_8, nodes::Pair::<Point,nodes::Pair<Array<4>,Point>>::ACCESS, (tree, key) -> Ptr, access(Key::Position, tree, key));
bind!(objects_riggedobject_map_at_4, nodes::Pair::<Point, Array<4>>::ACCESS, (tree, key) -> Ptr, access(Key::Position, tree, key));
bind!(objects_riggedobject_map_at_5, nodes::Pair::<Point, Array<4>>::ACCESS, (tree, key) -> Ptr, access(Key::Position, tree, key));
bind!(editors_actors_editor_map_at_2, nodes::Pair::<Int, Byte>::ACCESS, (tree, key) -> Ptr, access(Key::Signed, tree, key));
bind!(editors_map_editor_map_at, nodes::Pair::<Int, Ordered<Int, Ordered<Int, Word>>>::ACCESS, (tree, key) -> Ptr, access(Key::Signed, tree, key));
bind!(editors_map_editor_map_at_2, nodes::Pair::<Int, Ordered<Int, Word>>::ACCESS, (tree, key) -> Ptr, access(Key::Signed, tree, key));
bind!(editors_map_editor_map_at_3, nodes::Pair::<Int, Word>::ACCESS, (tree, key) -> Ptr, access(Key::Signed, tree, key));
bind!(game_avatar_control_manager_map_at, nodes::Pair::<Int, nodes::Pair<nodes::Unassigned,nodes::Unassigned>>::ACCESS, (tree, key) -> Ptr, access(Key::Signed, tree, key));
bind!(game_paths_map_at, crate::game::paths::POINTS, (tree, key) -> Ptr, access(Key::Signed, tree, key));
bind!(graphics_font_renderer_map_at_3, nodes::Pair::<Int, nodes::Word>::ACCESS, (tree, key) -> Ptr, access(Key::Signed, tree, key));
bind!(graphics_models_map_at_3, nodes::Pair::<Int, Word>::ACCESS, (tree, key) -> Ptr, access(Key::Signed, tree, key));
bind!(graphics_skeleton_map_at_2, nodes::Pair::<Int, Ordered<Int>>::ACCESS, (tree, key) -> Ptr, access(Key::Signed, tree, key));
bind!(internal_error_map_at, nodes::Pair::<Int, Int>::ACCESS, (tree, key) -> Ptr, access(Key::Signed, tree, key));
bind!(objects_riggedobject_map_at_3, nodes::Pair::<Int, crate::view::records::online::Identity>::ACCESS, (tree, key) -> Ptr, access(Key::Signed, tree, key));
bind!(online_campaign_difficulty_map_at, crate::online::campaign_difficulty::runtime::GEAR, (tree, key) -> Ptr, access(Key::Signed, tree, key));
bind!(online_campaign_difficulty_map_at_3, crate::online::campaign_difficulty::runtime::COMBAT, (tree, key) -> Ptr, access(Key::Signed, tree, key));
bind!(online_campaign_difficulty_map_at_6, crate::online::campaign_difficulty::runtime::APPLIED, (tree, key) -> Ptr, access(Key::Signed, tree, key));
bind!(online_edit_sync_map_at, nodes::Pair::<Int, Byte>::ACCESS, (tree, key) -> Ptr, access(Key::Signed, tree, key));
bind!(online_friendly_progression_map_at, nodes::Pair::<Int,crate::online::friendly_progression::state::Team>::ACCESS, (tree, key) -> Ptr, access(Key::Signed, tree, key));
bind!(online_friendly_progression_map_at_10, nodes::Pair::<Int, Array<8>>::ACCESS, (tree, key) -> Ptr, access(Key::Signed, tree, key));
bind!(online_friendly_progression_map_at_3, nodes::Pair::<Int,crate::online::friendly_progression::state::Spawn>::ACCESS, (tree, key) -> Ptr, access(Key::Signed, tree, key));
bind!(online_friendly_progression_map_at_6, nodes::Pair::<Int,crate::online::friendly_progression::state::Team>::ACCESS, (tree, key) -> Ptr, access(Key::Signed, tree, key));
bind!(online_friendly_progression_map_at_7, nodes::Pair::<Int, Text>::ACCESS, (tree, key) -> Ptr, access(Key::Signed, tree, key));
bind!(online_match_score_map_at_3, crate::online::match_score::storage::SEATS, (tree, key) -> Ptr, access(Key::Signed, tree, key));
bind!(online_match_score_map_at_5, crate::online::match_score::storage::SEATS, (tree, key) -> Ptr, access(Key::Signed, tree, key));
bind!(online_online_map_at_10, nodes::Pair::<Int, crate::view::records::online::Changes>::ACCESS, (tree, key) -> Ptr, access(Key::Signed, tree, key));
bind!(online_online_map_at_16, nodes::Pair::<Int, crate::view::records::online::Stream>::ACCESS, (tree, key) -> Ptr, access(Key::Signed, tree, key));
bind!(online_online_map_at_8, nodes::Pair::<Int, crate::view::records::online::Presence>::ACCESS, (tree, key) -> Ptr, access(Key::Signed, tree, key));
bind!(physics_bulletworld_map_at_2, nodes::Pair::<Int,nodes::CachedMesh>::ACCESS, (tree, key) -> Ptr, access(Key::Signed, tree, key));
bind!(scripting_angelscript_lobby_bindings_map_at_4, nodes::Pair::<Int, Joined>::ACCESS, (tree, key) -> Ptr, access(Key::Signed, tree, key));
bind!(sdk_map_at_v4, nodes::Pair::<Int,Int>::ACCESS, (tree, key) -> Ptr, access(Key::Signed, tree, key));
bind!(sdk_map_at_v7, nodes::Pair::<Int,Int>::TAKE_KEY, (tree, key) -> Ptr, access(Key::Signed, tree, key));
bind!(sdk_map_at_v8, nodes::Pair::<Int,Text>::ACCESS, (tree, key) -> Ptr, access(Key::Signed, tree, key));
bind!(sdk_map_at_v9, nodes::Pair::<Int,Ordered<Int>>::ACCESS, (tree, key) -> Ptr, access(Key::Signed, tree, key));
bind!(testing_test_bridge_map_at, nodes::Pair::<Int, Word>::ACCESS, (tree, key) -> Ptr, access(Key::Signed, tree, key));
bind!(user_input_input_map_at, nodes::Pair::<Int,crate::view::handles::Joystick>::ACCESS, (tree, key) -> Ptr, access(Key::Signed, tree, key));
bind!(user_input_input_map_at_4, nodes::Pair::<Int, Ordered<Text, Injected>>::ACCESS, (tree, key) -> Ptr, access(Key::Signed, tree, key));
bind!(user_input_input_map_at_5, nodes::Pair::<Int, Two>::ACCESS, (tree, key) -> Ptr, access(Key::Signed, tree, key));
bind!(user_input_input_map_at_8, nodes::Pair::<Int, nodes::Int>::ACCESS, (tree, key) -> Ptr, access(Key::Signed, tree, key));
bind!(user_input_keyboard_map_at, nodes::Pair::<Int, KeyBits>::ACCESS, (tree, key) -> Ptr, access(Key::Signed, tree, key));
bind!(user_input_keyboard_map_at_2, nodes::Pair::<Int, KeyBits>::ACCESS, (tree, key) -> Ptr, access(Key::Signed, tree, key));
bind!(asset_asset_item_map_at, nodes::Pair::<Text, Byte>::TAKE_KEY, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(asset_asset_item_map_at_4, nodes::Pair::<Text, Point>::ACCESS, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(asset_asset_item_map_at_5, nodes::Pair::<Text, Byte>::ACCESS, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(asset_asset_material_map_at, crate::view::records::effects::GROUPS, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(asset_asset_material_map_at_2, crate::view::records::effects::NEW_EVENT, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(asset_asset_material_map_at_3, crate::view::records::effects::NEW_DECAL, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(asset_asset_material_map_at_4, crate::view::records::effects::NEW_PARTICLE, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(asset_asset_material_map_at_5, crate::view::records::effects::EVENTS, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(asset_asset_material_map_at_6, crate::view::records::effects::NEW_GROUP, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(asset_asset_material_map_at_7, crate::view::records::effects::DECALS, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(asset_asset_material_map_at_8, crate::view::records::effects::PARTICLES, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(game_savefile_map_at_3, crate::view::records::saved::ARRAY_ACCESS, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(graphics_font_renderer_map_at, nodes::Pair::<Text, Word>::ACCESS, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(graphics_model_map_at_7, nodes::Pair::<Text, crate::graphics::graphics::layout::Layout>::TAKE_KEY, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(graphics_pxdebugdraw_map_at, nodes::Pair::<Text,crate::view::handles::VertexBuffer>::ACCESS, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(graphics_retargetfile_map_at_2, crate::graphics::retargetfile::EXCLUSIONS, (tree, key) -> Ptr, access(Key::Text, tree, key));
pub(crate) use crate::scripting::scriptparams::owned::take as gui_dimgui_dimgui_map_at;
bind!(gui_dimgui_dimgui_map_at_2, crate::view::records::editor::CATEGORIES, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(gui_dimgui_dimgui_map_at_3, nodes::Pair::<Text,nodes::Filter>::ACCESS, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(gui_gui_map_at, nodes::Pair::<Text, nodes::Pair<Text,Int>>::ACCESS, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(gui_imui_im_container_map_at, nodes::Pair::<Text, Word>::ACCESS, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(gui_imui_im_element_map_at, nodes::Pair::<Text, Word>::ACCESS, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(gui_imui_im_element_map_at_2, nodes::Pair::<Text, Word>::ACCESS, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(gui_imui_im_element_map_at_3, nodes::Pair::<Text, Word>::ACCESS, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(gui_player_menu_context_map_at_2, crate::internal::config::snapshot::INSERT, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(internal_hardware_specs_map_at_2, nodes::Pair::<Text, Two>::TAKE_KEY, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(internal_locale_map_at, crate::internal::modloading::translations::ACTIVE, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(internal_locale_map_at_2, crate::internal::modloading::translations::ACTIVE_PATHS, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(internal_modloading_map_at, crate::internal::modloading::translations::LANGUAGES, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(internal_modloading_map_at_2, crate::internal::modloading::translations::MOD_PATHS, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(main_engine_map_at, nodes::Pair::<Text, KeyDepth>::ACCESS, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(main_engine_map_at_3, nodes::Pair::<Text, KeyDepth>::TAKE_KEY, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(objects_decalobject_map_at, nodes::Pair::<Text,crate::view::handles::Decal>::ACCESS, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(objects_envobject_map_at, nodes::Pair::<Text, Byte>::ACCESS, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(objects_envobject_map_at_3, nodes::Pair::<Text, crate::view::records::Hull>::ACCESS, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(online_lobby_map_at_10, nodes::Pair::<Text, crate::view::records::online::Variant>::TAKE_KEY, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(online_online_map_at_17, nodes::Pair::<Text, Byte>::ACCESS, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(physics_bulletworld_map_at_3, nodes::Pair::<Text, Word>::ACCESS, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(scripting_angelscript_lobby_bindings_map_at_2, nodes::Pair::<Text, Profile>::ACCESS, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(scripting_angelscript_lobby_bindings_map_at_3, nodes::Pair::<Text, Array<4>>::ACCESS, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(scripting_scriptfile_map_at, nodes::Pair::<Text,crate::scripting::scriptfile::includes::File>::ACCESS, (tree, key) -> Ptr, access(Key::Text, tree, key));
pub(crate) use crate::scripting::scriptparams::owned::index as scripting_scriptparams_map_at;
bind!(sdk_map_at, nodes::Pair::<Text,Int>::TAKE_KEY, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(sdk_map_at_v13, nodes::Pair::<Text,Int>::ACCESS, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(sdk_map_at_v16, nodes::Pair::<Text,Ordered<Text,Int>>::ACCESS, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(sdk_map_at_v17, nodes::Pair::<Text,Word>::ACCESS, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(sdk_map_at_v2, nodes::Pair::<Text,Text>::ACCESS, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(sdk_map_at_v3, nodes::Pair::<Text,Int>::ACCESS, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(sdk_map_at_v5, nodes::Pair::<Text,Text>::TAKE_KEY, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(sdk_map_at_v6, nodes::Pair::<Text,Int>::ACCESS, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(sound_soundtrack_map_at_2, crate::view::records::sound::CURSORS, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(sound_soundtrack_map_at_3, crate::xml::parsers::musicxmlparser::library::LIBRARY, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(testing_test_bridge_map_at_2, nodes::Pair::<Text, Injected>::ACCESS, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(user_input_input_map_at_2, nodes::Pair::<Text, Ordered<Text, Text>>::TAKE_KEY, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(user_input_input_map_at_9, nodes::Pair::<Text, Ordered<Text, Text>>::ACCESS, (tree, key) -> Ptr, access(Key::Text, tree, key));
bind!(sdk_map_at_v14, nodes::Pair::<Pair<Text,Int>,Int>::ACCESS, (tree, key) -> Ptr, access(Key::TextNumber, tree, key));
bind!(graphics_particles_map_at, nodes::Pair::<Int, Word>::ACCESS, (tree, key) -> Ptr, access(Key::Unsigned, tree, key));
bind!(gui_local_player_menus_map_at, nodes::Pair::<Int, Word>::ACCESS, (tree, key) -> Ptr, access(Key::Unsigned, tree, key));
bind!(gui_progression_ui_map_at, nodes::Pair::<Int,crate::gui::progression_ui::panel::Seat>::ACCESS, (tree, key) -> Ptr, access(Key::Unsigned, tree, key));
bind!(online_campaign_difficulty_map_at_2, crate::online::campaign_difficulty::equipment::OPPONENTS, (tree, key) -> Ptr, access(Key::Unsigned, tree, key));
bind!(online_campaign_difficulty_map_at_8, crate::online::campaign_difficulty::runtime::SEATS, (tree, key) -> Ptr, access(Key::Unsigned, tree, key));
bind!(online_friendly_progression_map_at_12, nodes::Pair::<Int,crate::json::jsoncpp::Value>::ACCESS, (tree, key) -> Ptr, access(Key::Unsigned, tree, key));
bind!(online_friendly_progression_map_at_13, nodes::Pair::<Int,crate::online::friendly_progression::state::Account>::ACCESS, (tree, key) -> Ptr, access(Key::Unsigned, tree, key));
bind!(online_friendly_progression_map_at_2, nodes::Pair::<Int,crate::online::friendly_progression::state::Account>::ACCESS, (tree, key) -> Ptr, access(Key::Unsigned, tree, key));
bind!(online_friendly_progression_map_at_4, nodes::Pair::<Int,crate::json::jsoncpp::Value>::ACCESS, (tree, key) -> Ptr, access(Key::Unsigned, tree, key));
bind!(online_friendly_progression_map_at_5, nodes::Pair::<Int,crate::online::friendly_progression::state::Prices>::ACCESS, (tree, key) -> Ptr, access(Key::Unsigned, tree, key));
bind!(online_friendly_progression_map_at_8, nodes::Pair::<Int,crate::online::friendly_progression::state::RewardHand>::ACCESS, (tree, key) -> Ptr, access(Key::Unsigned, tree, key));
bind!(online_lobby_map_at_3, nodes::Pair::<Int, crate::view::records::online::Slot>::ACCESS, (tree, key) -> Ptr, access(Key::Unsigned, tree, key));
bind!(online_lobby_map_at_4, nodes::Pair::<Int, crate::view::records::online::Player>::ACCESS, (tree, key) -> Ptr, access(Key::Unsigned, tree, key));
bind!(online_match_score_map_at_4, crate::online::match_score::storage::LIVES, (tree, key) -> Ptr, access(Key::Unsigned, tree, key));
bind!(online_match_score_map_at_6, crate::online::match_score::storage::COUNTS, (tree, key) -> Ptr, access(Key::Unsigned, tree, key));
bind!(online_match_score_map_at_7, crate::online::match_score::storage::STATS, (tree, key) -> Ptr, access(Key::Unsigned, tree, key));
bind!(online_match_score_map_at_9, crate::online::match_score::storage::STATS, (tree, key) -> Ptr, access(Key::Unsigned, tree, key));
bind!(online_online_map_at_3, nodes::Pair::<Int, Ordered<Text, KeyDepth>>::ACCESS, (tree, key) -> Ptr, access(Key::Unsigned, tree, key));
bind!(sdk_map_at_v10, nodes::Pair::<Int,Int>::ACCESS, (tree, key) -> Ptr, access(Key::Unsigned, tree, key));
bind!(sdk_map_at_v12, nodes::Pair::<Int,Int>::ACCESS, (tree, key) -> Ptr, access(Key::Unsigned, tree, key));
bind!(sdk_map_at_v15, nodes::Pair::<Int,Byte>::ACCESS, (tree, key) -> Ptr, access(Key::Unsigned, tree, key));
bind!(game_level_map_at, nodes::Pair::<Word, Ordered<Word>>::ACCESS, (tree, key) -> Ptr, access(Key::Word, tree, key));
bind!(graphics_skeleton_map_at, nodes::Pair::<Word, Int>::ACCESS, (tree, key) -> Ptr, access(Key::Word, tree, key));
bind!(main_engine_map_at_2, nodes::Pair::<Word, Array<4>>::ACCESS, (tree, key) -> Ptr, access(Key::Word, tree, key));
bind!(physics_bulletworld_map_at, nodes::Pair::<Word, Ordered<Word>>::ACCESS, (tree, key) -> Ptr, access(Key::Word, tree, key));
bind!(sound_threaded_sound_wrapper_map_at, nodes::Pair::<Word, Word>::ACCESS, (tree, key) -> Ptr, access(Key::Word, tree, key));
bind!(sound_threaded_sound_wrapper_map_at_2, crate::sound::threaded_sound_wrapper::bridge::Instances::ACCESS, (tree, key) -> Ptr, access(Key::Word, tree, key));
bind!(online_lobby_map_at_2, crate::roster::snapshot::LEADERS, (tree, key) -> Ptr, at(Key::Byte, tree, key));
bind!(graphics_font_renderer_map_at_4, nodes::Pair::<Int, nodes::Word>::COPY, (tree, key) -> Ptr, at(Key::Signed, tree, key));
bind!(gui_player_menu_context_map_at, crate::internal::config::snapshot::ENTRIES, (tree, key) -> Ptr, at(Key::Text, tree, key));
bind!(online_lobby_map_at_6, nodes::Pair::<Int, crate::view::records::online::Slot>::COPY, (tree, key) -> Ptr, at(Key::Unsigned, tree, key));
bind!(online_lobby_map_at_7, nodes::Pair::<Int, crate::view::records::online::Player>::COPY, (tree, key) -> Ptr, at(Key::Unsigned, tree, key));
bind!(online_weapon_inventory_map_at, nodes::Pair::<Word, nodes::Plain<[u64;4]>>::COPY, (tree, key) -> Ptr, at(Key::Word, tree, key));
bind!(
    asset_asset_item_map_clear,
    nodes::Pair::<Text, Point>::COPY,
    (tree),
    clear(tree)
);
bind!(
    editors_actors_editor_map_clear,
    nodes::Pair::<Int, Byte>::COPY,
    (tree),
    clear(tree)
);
bind!(
    game_level_map_clear,
    nodes::Pair::<Int, Ordered<Int>>::COPY,
    (tree),
    clear(tree)
);
bind!(
    game_savefile_map_clear_2,
    crate::view::records::saved::ARRAY_ACCESS,
    (tree),
    clear(tree)
);
bind!(
    game_savefile_map_clear_3,
    crate::view::records::saved::INTEGERS,
    (tree),
    clear(tree)
);
bind!(
    graphics_font_renderer_map_clear,
    nodes::Pair::<Int, nodes::Word>::COPY,
    (tree),
    clear(tree)
);
bind!(
    graphics_halfedge_set_clear,
    nodes::Pair::<Word>::COPY,
    (tree),
    clear(tree)
);
bind!(
    graphics_model_map_clear,
    nodes::Pair::<
        Int,
        Ordered<Int, Ordered<Int, Ordered<Int, Ordered<Int, Ordered<Int, Array<4>>>>>>,
    >::COPY,
    (tree),
    clear(tree)
);
bind!(
    graphics_model_set_clear,
    nodes::Pair::<crate::asset::assetref::ImageSampler>::COPY,
    (tree),
    clear(tree)
);
bind!(
    graphics_models_map_clear_2,
    nodes::Pair::<Int, Word>::COPY,
    (tree),
    clear(tree)
);
bind!(
    graphics_models_map_clear,
    nodes::Pair::<Text, Int>::COPY,
    (tree),
    clear(tree)
);
bind!(
    graphics_particles_map_clear,
    nodes::Pair::<Int, Word>::COPY,
    (tree),
    clear(tree)
);
bind!(
    graphics_pxdebugdraw_map_clear,
    nodes::Pair::<Int, Word>::COPY,
    (tree),
    clear(tree)
);
bind!(
    graphics_skeleton_map_clear,
    nodes::Pair::<Word, Int>::COPY,
    (tree),
    clear(tree)
);
bind!(
    gui_dimgui_dimgui_map_clear,
    crate::view::records::editor::CATEGORIES,
    (tree),
    clear(tree)
);
pub(crate) use crate::scripting::scriptparams::owned::clear as xml_lobby_layouts_map_clear;
bind!(
    gui_imui_im_container_map_clear,
    nodes::Pair::<Text, Word>::COPY,
    (tree),
    clear(tree)
);
bind!(
    gui_imui_im_element_map_clear,
    nodes::Pair::<Text, Word>::COPY,
    (tree),
    clear(tree)
);
bind!(
    gui_imui_im_element_map_clear_2,
    nodes::Pair::<Text, Word>::COPY,
    (tree),
    clear(tree)
);
bind!(
    gui_imui_im_element_map_clear_3,
    nodes::Pair::<Text, Word>::COPY,
    (tree),
    clear(tree)
);
bind!(
    gui_progression_ui_map_clear_2,
    crate::asset::assetref::THUMBNAILS,
    (tree),
    clear(tree)
);
bind!(
    gui_progression_ui_map_clear,
    nodes::Pair::<Int, crate::gui::progression_ui::panel::Seat>::ACCESS,
    (tree),
    clear(tree)
);
bind!(
    internal_locale_map_clear,
    crate::internal::modloading::translations::ACTIVE,
    (tree),
    clear(tree)
);
bind!(
    sdk_map_clear_v5,
    nodes::Pair::<Byte, Int>::COPY,
    (tree),
    clear(tree)
);
bind!(
    online_campaign_difficulty_map_clear_2,
    crate::online::campaign_difficulty::runtime::ENCOUNTERS,
    (tree),
    clear(tree)
);
bind!(
    online_campaign_difficulty_map_clear,
    crate::online::campaign_difficulty::runtime::GEAR,
    (tree),
    clear(tree)
);
bind!(
    online_campaign_difficulty_map_clear_4,
    crate::online::campaign_difficulty::equipment::OPPONENTS,
    (tree),
    clear(tree)
);
bind!(
    online_campaign_difficulty_map_clear_3,
    crate::online::campaign_difficulty::runtime::APPLIED,
    (tree),
    clear(tree)
);
bind!(
    online_edit_sync_map_clear,
    nodes::Pair::<Int, Byte>::COPY,
    (tree),
    clear(tree)
);
bind!(
    online_friendly_progression_map_clear_8,
    nodes::Pair::<Int, Text>::COPY,
    (tree),
    clear(tree)
);
bind!(
    online_friendly_progression_map_clear_2,
    nodes::Pair::<Int, crate::online::friendly_progression::state::RewardHand>::COPY,
    (tree),
    clear(tree)
);
bind!(
    online_friendly_progression_map_clear_3,
    nodes::Pair::<Int, crate::online::friendly_progression::state::Restore>::COPY,
    (tree),
    clear(tree)
);
bind!(
    online_friendly_progression_map_clear_6,
    nodes::Pair::<Int, crate::json::jsoncpp::Value>::COPY,
    (tree),
    clear(tree)
);
bind!(
    online_friendly_progression_map_clear,
    nodes::Pair::<Int, crate::online::friendly_progression::state::Prices>::COPY,
    (tree),
    clear(tree)
);
bind!(
    online_friendly_progression_map_clear_5,
    nodes::Pair::<Int, Int>::COPY,
    (tree),
    clear(tree)
);
bind!(
    online_friendly_progression_map_clear_4,
    nodes::Pair::<Int, crate::online::friendly_progression::state::Spawn>::COPY,
    (tree),
    clear(tree)
);
bind!(
    online_lobby_map_clear_2,
    nodes::Pair::<Text, Ordered<Text, Int>>::COPY,
    (tree),
    clear(tree)
);
bind!(
    online_lobby_map_clear_3,
    nodes::Pair::<Text, crate::view::records::online::Variant>::COPY,
    (tree),
    clear(tree)
);
bind!(
    online_lobby_map_clear_5,
    nodes::Pair::<Text, KeyDepth>::COPY,
    (tree),
    clear(tree)
);
bind!(
    online_lobby_map_clear_7,
    nodes::Pair::<Int, Ordered<Text, KeyDepth>>::COPY,
    (tree),
    clear(tree)
);
bind!(
    online_online_map_clear,
    nodes::Pair::<Int, crate::view::records::online::Cutscene>::COPY,
    (tree),
    clear(tree)
);
bind!(
    sdk_map_clear_v7,
    nodes::Pair::<Int, Int>::COPY,
    (tree),
    clear(tree)
);
bind!(
    online_online_map_clear_6,
    nodes::Pair::<Int, crate::view::records::online::Slot>::COPY,
    (tree),
    clear(tree)
);
bind!(
    online_match_score_map_clear_3,
    crate::online::match_score::storage::LIVES,
    (tree),
    clear(tree)
);
bind!(
    sdk_map_clear_v2,
    crate::online::match_score::storage::COUNTS,
    (tree),
    clear(tree)
);
bind!(
    online_online_map_clear_9,
    nodes::Pair::<Byte, Pair<Word, Int>>::COPY,
    (tree),
    clear(tree)
);
bind!(
    online_lobby_map_clear_6,
    crate::online::stream_values::CURSORS,
    (tree),
    clear(tree)
);
bind!(
    online_online_map_clear_8,
    nodes::Pair::<Int, crate::view::records::online::Changes>::COPY,
    (tree),
    clear(tree)
);
bind!(
    online_online_map_clear_4,
    crate::view::records::online::REQUESTS,
    (tree),
    clear(tree)
);
bind!(
    sdk_map_clear_v6,
    nodes::Pair::<Int, Word>::COPY,
    (tree),
    clear(tree)
);
bind!(
    online_online_map_clear_3,
    nodes::Pair::<Int, crate::view::records::online::Stream>::COPY,
    (tree),
    clear(tree)
);
bind!(
    online_online_set_clear_2,
    nodes::Pair::<Byte>::COPY,
    (tree),
    clear(tree)
);
bind!(
    physics_bulletworld_map_clear,
    nodes::Pair::<Text, Word>::COPY,
    (tree),
    clear(tree)
);
bind!(
    scripting_angelscript_lobby_bindings_map_clear_2,
    nodes::Pair::<Text, Array<4>>::COPY,
    (tree),
    clear(tree)
);
bind!(
    scripting_angelscript_lobby_bindings_map_clear,
    nodes::Pair::<Int, Joined>::COPY,
    (tree),
    clear(tree)
);
bind!(
    scripting_scriptfile_map_clear,
    nodes::Pair::<Text, crate::scripting::scriptfile::includes::File>::COPY,
    (tree),
    clear(tree)
);
bind!(
    sdk_map_clear,
    nodes::Pair::<Text, Text>::COPY,
    (tree),
    clear(tree)
);
bind!(
    sdk_map_clear_v3,
    nodes::Pair::<Text, Int>::COPY,
    (tree),
    clear(tree)
);
bind!(
    sdk_map_clear_v4,
    nodes::Pair::<Word, Ordered<Word>>::COPY,
    (tree),
    clear(tree)
);
bind!(
    sdk_set_clear_v4,
    nodes::Pair::<Two>::COPY,
    (tree),
    clear(tree)
);
bind!(sdk_set_clear, nodes::Pair::<Int>::COPY, (tree), clear(tree));
bind!(
    sdk_set_clear_v2,
    nodes::Pair::<Int>::COPY,
    (tree),
    clear(tree)
);
bind!(
    sdk_set_clear_v3,
    nodes::Pair::<Text>::COPY,
    (tree),
    clear(tree)
);
bind!(
    sound_al_audio_map_clear,
    nodes::Pair::<nodes::Pair<Text, Text>, crate::view::handles::Buffer>::COPY,
    (tree),
    clear(tree)
);
bind!(
    testing_test_bridge_map_clear,
    nodes::Pair::<Int, Word>::COPY,
    (tree),
    clear(tree)
);
bind!(
    testing_test_bridge_map_clear_2,
    nodes::Pair::<Text, Injected>::COPY,
    (tree),
    clear(tree)
);
bind!(
    user_input_input_map_clear_3,
    nodes::Pair::<Text, Ordered<Text, Text>>::COPY,
    (tree),
    clear(tree)
);
bind!(
    graphics_pxdebugdraw_map_insert,
    nodes::Pair::<Int, Word>::TAKE,
    (out, tree, a),
    insert(Key::Signed, out, tree, a, null_mut(), true)
);
bind!(
    sdk_map_insert,
    nodes::Pair::<Int, Int>::TAKE,
    (out, tree, a),
    insert(Key::Signed, out, tree, a, null_mut(), true)
);
bind!(
    asset_asset_item_map_insert,
    nodes::Pair::<Text, Point>::TAKE,
    (out, tree, a),
    insert(Key::Text, out, tree, a, null_mut(), true)
);
bind!(
    internal_locale_map_insert,
    crate::internal::modloading::translations::STRINGS,
    (out, tree, a),
    insert(Key::Text, out, tree, a, null_mut(), true)
);
bind!(
    scripting_angelscript_asdebugger_map_insert,
    nodes::Pair::<Text, Array<4>>::TAKE,
    (out, tree, a),
    insert(Key::Text, out, tree, a, null_mut(), true)
);
pub(crate) use crate::scripting::scriptparams::owned::insert as scripting_scriptparams_map_insert;
bind!(
    online_friendly_progression_set_emplace_2,
    nodes::Pair::<Int, Int>::MOVE_VALUE,
    (out, tree, a, b),
    insert(Key::IntPair, out, tree, a, b, true)
);
bind!(
    online_friendly_progression_set_emplace,
    nodes::Pair::<Int, Text>::EMPLACE,
    (out, tree, a, b),
    insert(Key::NumberText, out, tree, a, b, true)
);
bind!(
    online_friendly_progression_map_emplace_3,
    nodes::Pair::<Int, Int>::EMPLACE,
    (out, tree, a, b),
    insert(Key::Signed, out, tree, a, b, true)
);
bind!(
    online_friendly_progression_map_emplace_6,
    nodes::Pair::<Int, Text>::MOVE_VALUE,
    (out, tree, a, b),
    insert(Key::Signed, out, tree, a, b, true)
);
bind!(
    online_match_score_map_emplace,
    crate::online::match_score::storage::COUNTS,
    (out, tree, a, b),
    insert(Key::Signed, out, tree, a, b, true)
);
bind!(
    online_match_score_map_emplace_2,
    crate::online::match_score::storage::COUNTS,
    (out, tree, a, b),
    insert(Key::Signed, out, tree, a, b, true)
);
bind!(
    online_online_map_emplace,
    nodes::Pair::<Int, Word>::EMPLACE,
    (out, tree, a, b),
    insert(Key::Signed, out, tree, a, b, true)
);
bind!(
    online_online_map_emplace_2,
    nodes::Pair::<Int, crate::view::records::online::Cutscene>::EMPLACE,
    (out, tree, a, b),
    insert(Key::Signed, out, tree, a, b, true)
);
bind!(
    game_level_map_emplace,
    nodes::Pair::<Text, Word>::EMPLACE,
    (out, tree, a, b),
    insert(Key::Text, out, tree, a, b, true)
);
bind!(
    gui_progression_ui_map_emplace,
    crate::asset::assetref::THUMBNAILS,
    (out, tree, a, b),
    insert(Key::Text, out, tree, a, b, true)
);
bind!(
    online_friendly_progression_map_emplace,
    nodes::Pair::<Text, Int>::EMPLACE,
    (out, tree, a, b),
    insert(Key::Text, out, tree, a, b, true)
);
bind!(
    gui_local_player_menus_map_emplace,
    nodes::Pair::<Int, nodes::Menu>::MOVE_VALUE,
    (out, tree, a, b),
    insert(Key::Unsigned, out, tree, a, b, true)
);
bind!(
    online_friendly_progression_map_emplace_2,
    nodes::Pair::<Int, crate::online::friendly_progression::state::Restore>::EMPLACE,
    (out, tree, a, b),
    insert(Key::Unsigned, out, tree, a, b, true)
);
bind!(
    online_friendly_progression_map_emplace_4,
    nodes::Pair::<Int, crate::online::friendly_progression::state::RewardHand>::MOVE_VALUE,
    (out, tree, a, b),
    insert(Key::Unsigned, out, tree, a, b, true)
);
bind!(
    online_friendly_progression_map_emplace_5,
    nodes::Pair::<Int, crate::online::friendly_progression::state::RewardHand>::MOVE_VALUE,
    (out, tree, a, b),
    insert(Key::Unsigned, out, tree, a, b, true)
);
bind!(
    online_weapon_inventory_map_emplace,
    nodes::Pair::<Word, nodes::Plain<[u64; 4]>>::EMPLACE,
    (out, tree, a, b),
    insert(Key::Word, out, tree, a, b, true)
);
bind!(
    game_paths_map_erase,
    crate::game::paths::POINTS,
    (out, tree, iter),
    erase(out, tree, iter)
);
bind!(
    graphics_models_map_erase,
    nodes::Pair::<Int, Word>::COPY,
    (out, tree, iter),
    erase(out, tree, iter)
);
bind!(
    graphics_models_map_erase_2,
    nodes::Pair::<Text, Int>::COPY,
    (out, tree, iter),
    erase(out, tree, iter)
);
bind!(
    graphics_particles_map_erase,
    nodes::Pair::<Int, Word>::COPY,
    (out, tree, iter),
    erase(out, tree, iter)
);
bind!(
    graphics_pxdebugdraw_map_erase,
    nodes::Pair::<Int, Word>::COPY,
    (out, tree, iter),
    erase(out, tree, iter)
);
bind!(
    gui_dimgui_dimgui_map_erase,
    nodes::Pair::<Text, nodes::Pair<Text, Int>>::COPY,
    (out, tree, iter),
    erase(out, tree, iter)
);
pub(crate) use crate::scripting::scriptparams::owned::erase as gui_dimgui_dimgui_map_erase_2;
bind!(
    gui_imui_im_container_map_erase,
    nodes::Pair::<Text, Word>::COPY,
    (out, tree, iter),
    erase(out, tree, iter)
);
bind!(
    gui_imui_im_element_map_erase,
    nodes::Pair::<Text, Word>::COPY,
    (out, tree, iter),
    erase(out, tree, iter)
);
bind!(
    gui_imui_im_element_map_erase_2,
    nodes::Pair::<Text, Word>::COPY,
    (out, tree, iter),
    erase(out, tree, iter)
);
bind!(
    gui_imui_im_element_map_erase_3,
    nodes::Pair::<Text, Word>::COPY,
    (out, tree, iter),
    erase(out, tree, iter)
);
bind!(
    gui_local_player_menus_map_erase,
    nodes::Pair::<Int, nodes::Menu>::TAKE,
    (out, tree, iter),
    erase(out, tree, iter)
);
bind!(
    gui_local_player_menus_map_erase_2,
    nodes::Pair::<Int, Word>::COPY,
    (out, tree, iter),
    erase(out, tree, iter)
);
bind!(
    gui_progression_ui_map_erase,
    nodes::Pair::<Int, crate::gui::progression_ui::panel::Seat>::ACCESS,
    (out, tree, iter),
    erase(out, tree, iter)
);
bind!(
    internal_config_map_erase,
    crate::internal::config::snapshot::ENTRIES,
    (out, tree, iter),
    erase(out, tree, iter)
);
bind!(
    internal_error_map_erase,
    nodes::Pair::<Int, Int>::COPY,
    (out, tree, iter),
    erase(out, tree, iter)
);
bind!(
    objects_decalobject_map_erase,
    nodes::Pair::<Text, crate::view::handles::Decal>::COPY,
    (out, tree, iter),
    erase(out, tree, iter)
);
bind!(
    online_campaign_difficulty_map_erase,
    crate::online::campaign_difficulty::runtime::GEAR,
    (out, tree, iter),
    erase(out, tree, iter)
);
bind!(
    online_campaign_difficulty_map_erase_3,
    crate::online::campaign_difficulty::equipment::OPPONENTS,
    (out, tree, iter),
    erase(out, tree, iter)
);
bind!(
    online_campaign_difficulty_map_erase_5,
    crate::online::campaign_difficulty::equipment::PURCHASES,
    (out, tree, iter),
    erase(out, tree, iter)
);
bind!(
    online_edit_sync_map_erase,
    nodes::Pair::<Int, Byte>::COPY,
    (out, tree, iter),
    erase(out, tree, iter)
);
bind!(
    online_friendly_progression_map_erase_2,
    nodes::Pair::<Int, crate::online::friendly_progression::state::Restore>::COPY,
    (out, tree, iter),
    erase(out, tree, iter)
);
bind!(
    online_friendly_progression_map_erase_8,
    nodes::Pair::<Int, crate::online::friendly_progression::state::Spawn>::COPY,
    (out, tree, iter),
    erase(out, tree, iter)
);
bind!(
    online_online_map_erase_3,
    crate::online::match_score::storage::COUNTS,
    (out, tree, iter),
    erase(out, tree, iter)
);
bind!(
    online_online_map_erase_2,
    crate::online::stream_values::CURSORS,
    (out, tree, iter),
    erase(out, tree, iter)
);
bind!(
    online_online_map_erase_4,
    nodes::Pair::<Int, crate::view::records::online::Changes>::COPY,
    (out, tree, iter),
    erase(out, tree, iter)
);
bind!(
    online_online_map_erase_5,
    crate::view::records::online::REQUESTS,
    (out, tree, iter),
    erase(out, tree, iter)
);
bind!(
    online_online_map_erase_7,
    nodes::Pair::<Int, crate::view::records::online::Stream>::COPY,
    (out, tree, iter),
    erase(out, tree, iter)
);
bind!(
    online_online_set_erase_2,
    nodes::Pair::<Byte>::COPY,
    (out, tree, iter),
    erase(out, tree, iter)
);
bind!(
    scripting_angelscript_lobby_bindings_map_erase_2,
    nodes::Pair::<Int, Joined>::COPY,
    (out, tree, iter),
    erase(out, tree, iter)
);
bind!(
    sdk_set_erase_v2,
    nodes::Pair::<Int>::COPY,
    (out, tree, iter),
    erase(out, tree, iter)
);
bind!(
    sound_al_audio_map_erase_3,
    nodes::Pair::<Word, Word>::COPY,
    (out, tree, iter),
    erase(out, tree, iter)
);
bind!(
    sound_al_audio_map_erase_2,
    nodes::Pair::<Word, Word>::COPY,
    (out, tree, iter),
    erase(out, tree, iter)
);
bind!(
    sound_soundtrack_map_erase,
    crate::xml::parsers::musicxmlparser::library::LIBRARY,
    (out, tree, iter),
    erase(out, tree, iter)
);
bind!(
    sound_threaded_sound_wrapper_map_erase,
    nodes::Pair::<Word, Word>::COPY,
    (out, tree, iter),
    erase(out, tree, iter)
);
bind!(
    sound_threaded_sound_wrapper_map_erase_2,
    crate::sound::threaded_sound_wrapper::bridge::Instances::COPY,
    (out, tree, iter),
    erase(out, tree, iter)
);
bind!(
    testing_test_bridge_map_erase,
    nodes::Pair::<Int, Word>::COPY,
    (out, tree, iter),
    erase(out, tree, iter)
);
bind!(
    user_input_input_map_erase_2,
    nodes::Pair::<Text, Injected>::COPY,
    (out, tree, iter),
    erase(out, tree, iter)
);
bind!(
    user_input_input_map_erase,
    nodes::Pair::<Int, crate::view::handles::Joystick>::COPY,
    (out, tree, iter),
    erase(out, tree, iter)
);
bind!(
    online_friendly_progression_map_erase,
    nodes::Pair::<Int, crate::online::friendly_progression::state::RewardHand>::COPY,
    (out, tree, first, last),
    erase_range(out, tree, first, last)
);
bind!(
    editors_map_editor_drop_map,
    nodes::Pair::<Int, Ordered<Int, Ordered<Int, Word>>>::COPY,
    (tree),
    free(tree)
);
bind!(
    sdk_drop_map_v5,
    nodes::Pair::<Int, Ordered<Int>>::COPY,
    (tree),
    free(tree)
);
bind!(
    sdk_drop_map_v6,
    crate::view::records::saved::INTEGERS,
    (tree),
    free(tree)
);
bind!(
    graphics_halfedge_drop_set_2,
    nodes::Pair::<Word>::COPY,
    (tree),
    free(tree)
);
bind!(
    graphics_model_drop_map_2,
    nodes::Pair::<Text, crate::graphics::graphics::layout::Layout>::COPY,
    (tree),
    free(tree)
);
bind!(
    graphics_model_drop_map_3,
    nodes::Pair::<Point, nodes::Pair<Array<4>, Point>>::COPY,
    (tree),
    free(tree)
);
bind!(
    graphics_model_drop_map,
    nodes::Pair::<
        Int,
        Ordered<Int, Ordered<Int, Ordered<Int, Ordered<Int, Ordered<Int, Array<4>>>>>>,
    >::COPY,
    (tree),
    free(tree)
);
bind!(
    sdk_drop_map_v2,
    nodes::Pair::<Text, Int>::COPY,
    (tree),
    free(tree)
);

pub(crate) use crate::scripting::scriptparams::owned::free as game_entity_description_drop_map;
bind!(
    gui_imui_im_container_drop_map,
    nodes::Pair::<Text, Word>::COPY,
    (tree),
    free(tree)
);
bind!(
    main_engine_drop_map_2,
    crate::internal::config::snapshot::ENTRIES,
    (tree),
    free(tree)
);
bind!(
    main_engine_drop_map,
    nodes::Pair::<Word, Array<4>>::COPY,
    (tree),
    free(tree)
);

bind!(
    objects_riggedobject_drop_map_4,
    nodes::Pair::<Point, Array<4>>::COPY,
    (tree),
    free(tree)
);
bind!(
    objects_riggedobject_drop_map_5,
    nodes::Pair::<Two, Two>::COPY,
    (tree),
    free(tree)
);
bind!(
    objects_riggedobject_drop_map_7,
    nodes::Pair::<Two, Ordered<Int>>::COPY,
    (tree),
    free(tree)
);
bind!(
    online_friendly_progression_drop_map_2,
    nodes::Pair::<Int, Array<8>>::COPY,
    (tree),
    free(tree)
);
bind!(
    online_friendly_progression_drop_set_2,
    nodes::Pair::<Pair<Int, Text>>::COPY,
    (tree),
    free(tree)
);
bind!(
    online_online_drop_map_3,
    nodes::Pair::<Int, Text>::COPY,
    (tree),
    free(tree)
);
bind!(
    sdk_drop_map_v7,
    nodes::Pair::<Int, Int>::COPY,
    (tree),
    free(tree)
);
bind!(
    online_lobby_drop_map_2,
    nodes::Pair::<Int, crate::view::records::online::Player>::COPY,
    (tree),
    free(tree)
);
bind!(
    online_online_drop_map_5,
    nodes::Pair::<Int, Int>::COPY,
    (tree),
    free(tree)
);
bind!(
    online_lobby_drop_map,
    nodes::Pair::<Int, crate::view::records::online::Slot>::COPY,
    (tree),
    free(tree)
);
bind!(
    online_match_score_drop_map,
    crate::online::match_score::storage::SEATS,
    (tree),
    free(tree)
);
bind!(
    sdk_drop_map,
    crate::online::match_score::storage::COUNTS,
    (tree),
    free(tree)
);
bind!(
    online_online_connection_states_drop_map,
    nodes::Pair::<Text, Byte>::COPY,
    (tree),
    free(tree)
);
bind!(
    online_online_drop_map_4,
    nodes::Pair::<Int, Word>::COPY,
    (tree),
    free(tree)
);
bind!(
    online_online_drop_set_2,
    nodes::Pair::<Byte>::COPY,
    (tree),
    free(tree)
);
bind!(
    online_weapon_inventory_drop_map,
    nodes::Pair::<Word, nodes::Plain<[u64; 4]>>::COPY,
    (tree),
    free(tree)
);
bind!(
    scripting_angelscript_asdebugger_drop_set,
    nodes::Pair::<Word>::COPY,
    (tree),
    free(tree)
);
bind!(
    sdk_drop_map_v4,
    nodes::Pair::<Text, Text>::COPY,
    (tree),
    free(tree)
);
bind!(
    sdk_drop_map_v3,
    nodes::Pair::<Text, Int>::COPY,
    (tree),
    free(tree)
);
bind!(
    main_scenegraph_drop_map,
    nodes::Pair::<Word, Ordered<Word>>::COPY,
    (tree),
    free(tree)
);
bind!(
    main_scenegraph_drop_set,
    nodes::Pair::<Two>::COPY,
    (tree),
    free(tree)
);
bind!(
    sdk_drop_set_v2,
    nodes::Pair::<Int>::COPY,
    (tree),
    free(tree)
);
bind!(
    sdk_drop_set_v3,
    nodes::Pair::<Int>::COPY,
    (tree),
    free(tree)
);
bind!(sdk_drop_set, nodes::Pair::<Text>::COPY, (tree), free(tree));
bind!(
    sdk_drop_map_v8,
    nodes::Pair::<Word, Word>::COPY,
    (tree),
    free(tree)
);
bind!(
    graphics_model_set_insert,
    nodes::Pair::<crate::asset::assetref::ImageSampler>::COPY,
    (out, tree, a),
    insert(Key::Asset, out, tree, a, null_mut(), false)
);
bind!(
    graphics_terrain_set_insert,
    nodes::Pair::<crate::asset::assetref::AverageColor>::COPY,
    (out, tree, a),
    insert(Key::Asset, out, tree, a, null_mut(), false)
);
bind!(
    objects_movementobject_set_insert,
    nodes::Pair::<crate::asset::assetref::SoundGroup>::COPY,
    (out, tree, a),
    insert(Key::Asset, out, tree, a, null_mut(), false)
);
bind!(
    objects_movementobject_set_insert_2,
    nodes::Pair::<crate::asset::assetref::Material>::COPY,
    (out, tree, a),
    insert(Key::Asset, out, tree, a, null_mut(), false)
);
bind!(
    online_online_set_insert_2,
    nodes::Pair::<Byte>::COPY,
    (out, tree, a),
    insert(Key::Byte, out, tree, a, null_mut(), false)
);
bind!(
    sdk_set_insert_v6,
    nodes::Pair::<Two>::TAKE,
    (out, tree, a),
    insert(Key::IntPair, out, tree, a, null_mut(), false)
);
bind!(
    sdk_set_insert_v2,
    nodes::Pair::<Int>::COPY,
    (out, tree, a),
    insert(Key::Signed, out, tree, a, null_mut(), false)
);
bind!(
    sdk_set_insert_v4,
    nodes::Pair::<Int>::TAKE,
    (out, tree, a),
    insert(Key::Signed, out, tree, a, null_mut(), false)
);
bind!(
    sdk_set_insert,
    nodes::Pair::<Text>::TAKE,
    (out, tree, a),
    insert(Key::Text, out, tree, a, null_mut(), false)
);
bind!(
    sdk_set_insert_v3,
    nodes::Pair::<Text>::COPY,
    (out, tree, a),
    insert(Key::Text, out, tree, a, null_mut(), false)
);
bind!(
    sound_al_audio_map_insert_2,
    nodes::Pair::<nodes::Pair<Text, Text>, crate::view::handles::Buffer>::COPY,
    (out, tree, a),
    insert(Key::TextPair, out, tree, a, null_mut(), false)
);

bind!(
    sdk_set_insert_v5,
    nodes::Pair::<Int>::COPY,
    (out, tree, a),
    insert(Key::Unsigned, out, tree, a, null_mut(), false)
);
bind!(
    sdk_set_insert_v8,
    nodes::Pair::<Int>::TAKE,
    (out, tree, a),
    insert(Key::Unsigned, out, tree, a, null_mut(), false)
);
bind!(
    game_level_set_insert,
    nodes::Pair::<Word>::TAKE,
    (out, tree, a),
    insert(Key::Word, out, tree, a, null_mut(), false)
);
bind!(
    graphics_halfedge_set_insert_2,
    nodes::Pair::<Word>::COPY,
    (out, tree, a),
    insert(Key::Word, out, tree, a, null_mut(), false)
);
bind!(
    objects_riggedobject_set_insert,
    nodes::Pair::<Word>::COPY,
    (out, tree, a),
    insert(Key::Word, out, tree, a, null_mut(), false)
);
bind!(
    sdk_set_insert_v9,
    nodes::Pair::<Word>::COPY,
    (out, tree, a),
    insert(Key::Word, out, tree, a, null_mut(), false)
);
bind!(
    sound_al_audio_map_insert,
    nodes::Pair::<Word, Word>::TAKE,
    (out, tree, a),
    insert(Key::Word, out, tree, a, null_mut(), false)
);
bind!(
    sound_al_audio_map_insert_3,
    nodes::Pair::<Word, Word>::TAKE,
    (out, tree, a),
    insert(Key::Word, out, tree, a, null_mut(), false)
);
bind!(
    online_edit_sync_set_insert_3,
    nodes::Pair::<Int>::COPY,
    (tree, first, last),
    integers(tree, first, last, false)
);
bind!(
    objects_riggedobject_set_insert_4,
    nodes::Pair::<Int>::COPY,
    (tree, first, last),
    integers(tree, first, last, true)
);
bind!(online_campaign_difficulty_map_erase_4, crate::online::campaign_difficulty::runtime::APPLIED, (tree, key) -> u64, remove(Key::Signed, tree, key));
bind!(online_friendly_progression_map_erase_7, nodes::Pair::<Int,crate::online::friendly_progression::state::Spawn>::COPY, (tree, key) -> u64, remove(Key::Signed, tree, key));
bind!(online_lobby_map_erase, nodes::Pair::<Int, crate::view::records::online::Cutscene>::COPY, (tree, key) -> u64, remove(Key::Signed, tree, key));
bind!(online_match_score_map_erase, crate::online::match_score::storage::COUNTS, (tree, key) -> u64, remove(Key::Signed, tree, key));
bind!(online_online_map_erase_6, nodes::Pair::<Int, Word>::COPY, (tree, key) -> u64, remove(Key::Signed, tree, key));
bind!(online_online_map_erase_8, nodes::Pair::<Int, crate::view::records::online::Stream>::COPY, (tree, key) -> u64, remove(Key::Signed, tree, key));
bind!(sdk_set_erase, nodes::Pair::<Int>::COPY, (tree, key) -> u64, remove(Key::Signed, tree, key));
bind!(user_input_input_map_erase_5, nodes::Pair::<Int, Ordered<Text, Injected>>::COPY, (tree, key) -> u64, remove(Key::Signed, tree, key));
bind!(user_input_input_map_erase_6, nodes::Pair::<Int, Two>::COPY, (tree, key) -> u64, remove(Key::Signed, tree, key));
pub(crate) use crate::scripting::scriptparams::owned::remove as scripting_scriptparams_map_erase;
bind!(gui_player_menu_context_map_erase, crate::internal::config::snapshot::ENTRIES, (tree, key) -> u64, remove(Key::Text, tree, key));
bind!(sdk_set_erase_v4, nodes::Pair::<Text>::COPY, (tree, key) -> u64, remove(Key::Text, tree, key));
bind!(testing_test_bridge_map_erase_2, nodes::Pair::<Text, Injected>::COPY, (tree, key) -> u64, remove(Key::Text, tree, key));
bind!(user_input_input_map_erase_4, nodes::Pair::<Text, Ordered<Text, Text>>::COPY, (tree, key) -> u64, remove(Key::Text, tree, key));
bind!(online_campaign_difficulty_map_erase_2, crate::online::campaign_difficulty::equipment::OPPONENTS, (tree, key) -> u64, remove(Key::Unsigned, tree, key));
bind!(online_friendly_progression_map_erase_3, nodes::Pair::<Int,crate::online::friendly_progression::state::Account>::COPY, (tree, key) -> u64, remove(Key::Unsigned, tree, key));
bind!(online_friendly_progression_map_erase_4, nodes::Pair::<Int,crate::json::jsoncpp::Value>::COPY, (tree, key) -> u64, remove(Key::Unsigned, tree, key));
bind!(online_friendly_progression_map_erase_5, nodes::Pair::<Int,crate::online::friendly_progression::state::Prices>::COPY, (tree, key) -> u64, remove(Key::Unsigned, tree, key));
bind!(online_friendly_progression_map_erase_6, nodes::Pair::<Int, Int>::COPY, (tree, key) -> u64, remove(Key::Unsigned, tree, key));
bind!(online_lobby_map_erase_2, nodes::Pair::<Int, Int>::COPY, (tree, key) -> u64, remove(Key::Unsigned, tree, key));
bind!(online_lobby_map_erase_3, nodes::Pair::<Int, crate::view::records::online::Slot>::COPY, (tree, key) -> u64, remove(Key::Unsigned, tree, key));
bind!(sdk_set_erase_v3, nodes::Pair::<Int>::COPY, (tree, key) -> u64, remove(Key::Unsigned, tree, key));
bind!(sound_al_audio_map_erase, nodes::Pair::<Word, Word>::COPY, (tree, key) -> u64, remove(Key::Word, tree, key));
pub(crate) use crate::scripting::scriptparams::owned::copy_assign as scripting_scriptparams_map_assign;
bind!(internal_path_set_set_assign, nodes::Pair::<Text>::COPY, (dst, src) -> Ptr, copy_assign(dst, src));
bind!(main_engine_map_assign, crate::internal::config::snapshot::ENTRIES, (dst, src) -> Ptr, copy_assign(dst, src));
bind!(online_edit_sync_set_assign, nodes::Pair::<Int>::COPY, (dst, src) -> Ptr, copy_assign(dst, src));
bind!(online_lobby_map_assign_2, nodes::Pair::<Int, crate::view::records::online::Player>::COPY, (dst, src) -> Ptr, copy_assign(dst, src));
bind!(objects_movementobject_map_assign, nodes::Pair::<Int,Int>::COPY, (dst, src) -> Ptr, copy_assign(dst, src));
bind!(sdk_map_assign, nodes::Pair::<Text,Int>::COPY, (dst, src) -> Ptr, copy_assign(dst, src));
bind!(sound_threaded_sound_wrapper_map_assign, nodes::Pair::<Word, Word>::COPY, (dst, src) -> Ptr, copy_assign(dst, src));
bind!(
    graphics_halfedge_init_set_2,
    nodes::Pair::<Word>::COPY,
    (dst, src),
    copy_init(dst, src)
);
pub(crate) use crate::scripting::scriptparams::owned::copy_init as gui_dimgui_dimgui_init_map;
bind!(
    gui_imui_im_container_init_map,
    nodes::Pair::<Text, Word>::COPY,
    (dst, src),
    copy_init(dst, src)
);

bind!(
    online_online_connection_states_init_map,
    nodes::Pair::<Text, Byte>::COPY,
    (dst, src),
    copy_init(dst, src)
);
bind!(
    sdk_init_map_v2,
    nodes::Pair::<Text, Int>::COPY,
    (dst, src),
    copy_init(dst, src)
);
bind!(
    sdk_init_map_v3,
    nodes::Pair::<Int, Int>::COPY,
    (dst, src),
    copy_init(dst, src)
);
bind!(
    user_input_input_init_map,
    nodes::Pair::<Text, Text>::COPY,
    (dst, src),
    copy_init(dst, src)
);
bind!(
    online_friendly_progression_init_set_5,
    nodes::Pair::<Int>::COPY,
    (dst, src),
    list(dst, src, Key::Signed, 4)
);
bind!(
    online_friendly_progression_init_set_3,
    nodes::Pair::<Int>::COPY,
    (dst, first, last),
    int_range(dst, first, last)
);
bind!(main_engine_map_assign_2, crate::internal::config::snapshot::ENTRIES, (dst, src) -> Ptr, move_assign(dst, src));
bind!(online_lobby_map_assign, nodes::Pair::<Int, crate::view::records::online::Slot>::COPY, (dst, src) -> Ptr, move_assign(dst, src));

bind!(
    release_morphs,
    nodes::Pair::<Pair<Text, Int>, Int>::ACCESS,
    (tree),
    free(tree)
);
bind!(
    release_debug_meshes,
    nodes::Pair::<Text, crate::view::handles::VertexBuffer>::ACCESS,
    (tree),
    free(tree)
);
