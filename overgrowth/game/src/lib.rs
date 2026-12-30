//! Lichenthrope game library. The Bevy host owns the frame schedule.
//! The ABI modules interact with existing asset handles, the script VM,
//! platform devices and the renderer. See ../README.md for the contract.
// In translated modules the layout still mirrors the engine SDK. In particular,
// condition blocks scope temporary destructors before entering an arm, explicit
// assignments preserve operand order, and one-pass loops implement early exits.
// Keep source constants and IEEE comparisons byte-identical at the ABI boundary.
#![allow(
    dead_code,
    unused_variables,
    unused_assignments,
    unreachable_code,
    unused_must_use,
    path_statements,
    non_upper_case_globals,
    special_module_name
)]
#![allow(
    clippy::blocks_in_conditions,
    clippy::assign_op_pattern,
    clippy::collapsible_if,
    clippy::never_loop,
    clippy::needless_ifs,
    clippy::collapsible_match,
    clippy::manual_range_contains,
    clippy::approx_constant,
    clippy::needless_bool_assign,
    clippy::module_inception,
    clippy::let_and_return,
    clippy::manual_clamp,
    clippy::neg_multiply,
    clippy::if_same_then_else,
    clippy::only_used_in_recursion,
    clippy::needless_bool,
    clippy::neg_cmp_op_on_partial_ord,
    clippy::manual_c_str_literals,
    clippy::unnecessary_operation
)]

pub use graphics::particles::wind_at;
pub use graphics::raytrace::ProbeBake;
pub use graphics::temporal::ViewTemporal;
pub use gui::controls::Overlay;
pub use main::engine::{CheckpointScene, EngineFrame};
pub use main::engine::render::{RenderFrame, Screen};
pub use main::platform::{Launch, Mode, Runtime, launch, load_config};
pub use version::version::{set_client_build, version};
pub use main::scenegraph::lighting::ViewLighting;
pub use main::scenegraph::meshes::{MeshInput, MeshPage};
mod calls;
mod mod_validity;
pub use mod_validity::ModValidity;
pub mod save_io;
use lichenthrope_physics::collision;
// Compile the simulation kernels in their caller's crate. Each remains a
// standalone source file so the reference drivers can exercise it directly.
#[path = "../../src/assets.rs"]
mod assets;
#[path = "../../src/audio.rs"]
mod audio;
#[path = "../../src/awareness.rs"]
mod awareness;
#[path = "../../src/body.rs"]
mod body;
#[path = "../../src/byte_text.rs"]
mod byte_text;
#[path = "../../src/camera.rs"]
mod camera;
#[path = "../../src/commands.rs"]
mod commands;
#[path = "../../src/connection.rs"]
mod connection;
#[path = "../../src/defense.rs"]
mod defense;
#[path = "../../src/dictionary.rs"]
#[doc(hidden)]
pub mod dictionary;
#[path = "../../src/engine_math.rs"]
mod engine_math;
#[path = "../../src/file_hash.rs"]
mod file_hash;
#[path = "../../src/flags.rs"]
mod flags;
#[path = "../../src/geometry_queries.rs"]
mod geometry_queries;
mod host_abi {
    pub(crate) use crate::EngineText as Text;
    pub(crate) type Handle = *mut std::ffi::c_void;
    pub(crate) type Const = *const std::ffi::c_void;
    pub(crate) use crate::logging::logdata::lich_host_timer;
}
#[path = "../../src/host_time.rs"]
mod host_time;
#[path = "../../src/inventory.rs"]
mod inventory;
#[path = "../../src/keymap.rs"]
mod keymap;
#[path = "../../src/ledge.rs"]
mod ledge;
#[path = "../../src/nav_chunks.rs"]
mod nav_chunks;
#[path = "../../src/nav_input.rs"]
mod nav_input;
#[path = "../../src/navigation.rs"]
mod navigation;
#[path = "../../src/pcg.rs"]
mod pcg;
#[path = "../../src/player.rs"]
mod player;
#[path = "../../src/presentation.rs"]
mod presentation;
#[path = "../../src/registry.rs"]
mod registry;
#[path = "../../src/shop.rs"]
mod shop;
#[cfg(test)]
#[path = "../../src/skeleton_tree.rs"]
mod skeleton_tree;
#[path = "../../src/soundtrack.rs"]
mod soundtrack;

#[doc(hidden)]
pub use awareness::CHECKS as AWARENESS_CHECKS;
#[doc(hidden)]
pub use byte_text::CHECKS as BYTE_TEXT_CHECKS;
#[doc(hidden)]
pub use camera::CHECKS as CAMERA_CHECKS;
#[doc(hidden)]
pub use inventory::CHECKS as INVENTORY_CHECKS;
#[doc(hidden)]
pub use ledge::CHECKS as LEDGE_CHECKS;
#[doc(hidden)]
pub use player::CHECKS as PLAYER_CHECKS;
#[doc(hidden)]
pub use presentation::CHECKS as PRESENTATION_CHECKS;
#[doc(hidden)]
pub use shop::CHECKS as SHOP_CHECKS;

mod blood;
mod objectives;
pub use objectives::CHECKS as OBJECTIVE_CHECKS;
mod detail;
mod spawn;
pub use spawn::CHECKS as SPAWN_CHECKS;
mod mesh;
mod terrain;
pub use gui::imui::message::CHECKS as UI_CHECKS;
pub use terrain::CHECKS as TERRAIN_CHECKS;
pub mod combat;
pub mod contacts;
mod diagnostics;
pub mod director;
pub mod insane;
pub use director::survival::CHECKS as SURVIVAL_CHECKS;
mod dispatch;
pub mod economy;
mod globals;
mod switch;
pub use text::EngineText;
mod host_callbacks;
pub mod job;
pub use graphics::frame_timers::{take_frame_metrics,FrameMetrics};
#[path = "../../src/playback.rs"]
mod playback;
#[path = "math/precision.rs"]
pub mod precision;
#[path = "math/environment.rs"]
mod environment;
pub use environment::{rounding, nearest as with_nearest_rounding};
pub mod random;
mod runtime;
mod services;
// The raw vector layout is also compiled by the standalone SDK comparisons.
mod blend;
#[path = "../../src/movement.rs"]
pub mod movement;
mod movement_blend;
pub use blend::spline;
pub mod item_motion;
pub mod network_rig;
pub mod pose;
#[path = "../../src/quaternions.rs"]
pub mod quaternions;
pub mod ragdoll;
pub mod snapshot;
pub mod traffic;
pub use ai::tilemesh::tiles as nav_tiles;
pub use game::scriptablecampaign::CHECKS as CAMPAIGN_CHECKS;
pub use internal::timer::{CHECKS as TIMER_CHECKS, ClockState, Layer as SlowMotionLayer};
pub use online::campaign_factions::CHECKS as FACTION_CHECKS;
pub use online::clock_sync::CHECKS as CLOCK_CHECKS;
mod class;
pub mod rig;
pub mod roster;
pub mod script_state;
mod sdk;
pub mod stream {
    pub use crate::sdk::streams::{end_line, write_bytes, write_integer, write_unsigned};
}
mod storage;
pub mod streaming;
pub mod tactics;
mod text;
pub mod traversal;
mod view;
mod wall;
mod workers;
use storage::*;
const NULL: Ptr = std::ptr::null_mut();

pub(crate) mod ai;
pub(crate) mod asset;
pub use asset::kinds as asset_kinds;
pub(crate) mod compat;
pub(crate) mod editors;
pub(crate) mod game;
mod generated;
pub(crate) mod graphics;
pub(crate) mod gui;
pub(crate) mod images;
pub(crate) mod internal;
#[doc(hidden)]
pub use internal::config::rules as config;
pub(crate) mod json;
pub(crate) mod logging;
pub(crate) mod main;
pub(crate) mod math;
pub(crate) mod memory;
pub(crate) mod network;
pub(crate) mod objects;
pub(crate) mod online;
pub mod profiles;
#[doc(hidden)]
pub use online::online_utility::discovery;
pub(crate) mod physics;
pub(crate) mod scripting;
pub(crate) mod sound;
pub use sound::al_audio::pass::CHECKS as AUDIO_BUFFER_CHECKS;
pub(crate) mod steam;
pub(crate) mod testing;
pub(crate) mod user_input;
#[doc(hidden)]
pub use user_input::{actions, devices};
pub(crate) mod utility;
mod variadic;
pub(crate) mod version;
pub(crate) mod xml;
pub use graphics::camera::spectator;
pub use internal::path::AssetPath;
use lichenthrope_physics::physics::abi_bool;
pub use main::perception::Perception;
pub use user_input::controls::{Controls, KeyState};
pub use main::reports::Reports;
pub use main::scenegraph::scene_navigation;
pub use main::steps::{
    ActorMotion, ActorSample, BodySample, Driver, EngineCall, EngineOp, Measurements, Transition, WorldAction,
};
pub use objects::movementobject::equipment::embedded_joints;
pub use online::message::CHECKS as WIRE_CHECKS;
pub use online::message::kind::PacketKind;
pub use online::online::screening;
#[doc(hidden)]
pub use online::session_mods::registry as mod_store;
pub use online::session_saves::archive as session_saves;
pub use online::session_saves::timeline;
pub use physics::{bulletobject::resize_transform_history, resize_joint_pairs, restore_membership};

pub use main::scenegraph::placements::{
    SceneryCache, changed as placements_changed, scenery_colliders,
};
pub use main::scenegraph::removals::Removals;
pub use main::scenegraph::roster::Roster;
pub use main::scenegraph::tick::SceneWork;
pub use main::scenegraph::script_reference::SceneReference;
pub use online::checkpoint as rules;
pub use scripting::scriptfile::source::install as install_script_processor;
pub use scripting::scriptparams::checkpoint as parameters;

/// Stable scene ID for actor random streams and checkpoint references.
///
/// # Safety
/// The pointer must name a live Object or a subclass with its Object base
/// at offset zero, on the owning scene thread.
#[inline]
pub unsafe fn object_id(object: *mut std::ffi::c_void) -> i32 {
    unsafe { objects::object::id(object.cast()) }
}

/// Access the same online service as the live game.
///
/// # Safety
/// Only during the engine lifetime, on the thread owning the scene.
/// Never retain the pointer across session teardown.
#[inline]
pub unsafe fn online_service() -> *mut std::ffi::c_void {
    unsafe { services::online_instance().cast() }
}

#[doc(hidden)]
pub use graphics::animationclient::layers;

#[doc(hidden)]
pub use graphics::bonetransform::CHECKS as POSE_MATH;

pub use asset::asset::animation::file as clip_cache;
#[doc(hidden)]
pub use graphics::animationreader::timeline as clip_events;

#[doc(hidden)]
pub use game::avatar_control_manager::CHECKS as AVATAR_CHECKS;

pub use game::savefile::codec as campaign_saves;

pub use asset::assetmanager::sync::checks::CHECKS as ASSET_CHECKS;

#[doc(hidden)]
pub use sound::soundtrack::player::verify::CHECKS as SOUNDTRACK_CHECKS;

// Only the standalone comparison executables need their native calling
// conventions. Normal builds and the exported workspace omit these fixtures.
#[cfg(lich_reference)]
#[rustfmt::skip]
#[path = "../checks/wave_driver.rs"]
mod wave_driver;

#[cfg(lich_reference)]
#[rustfmt::skip]
#[path = "../checks/graphics_driver.rs"]
mod graphics_driver;

#[cfg(lich_reference)]
#[path = "../checks/contacts_driver.rs"]
mod contacts_driver;
