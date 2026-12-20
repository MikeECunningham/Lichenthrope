//! The map XML parser, level variants and AngelScript LevelInfoReader all
//! construct the same object. SetDefaults is a separate, explicit operation.
use super::*;
use crate::{
    ai::navmeshparameters,
    game::terraininfo,
    scripting::scriptparams,
    text,
    view::{initial, owners, records},
};

const LOADING_SCREEN: usize = 344;
const SCRIPT_PARAMETERS: usize = 680;
const RECENT_ITEMS: usize = 752;
const SIZE: usize = 784;

pub(crate) unsafe extern "C" fn init(dst: Ptr) {
    unsafe {
        dst.write_bytes(0, SIZE);
        // Nine adjacent names and paths, including both script overrides.
        for offset in (LEVEL_INFO_XML_VERSION..LEVEL_INFO_AMBIENT_SOUNDS).step_by(32) {
            text::empty(dst.add(offset));
        }
        navmeshparameters::initialize_nav_mesh_parameters_nav_mesh_parameters(
            dst.add(LEVEL_INFO_NAV_MESH_PARAMETERS),
        );
        text::empty(dst.add(LOADING_SCREEN));
        initial::terrain_info(dst.add(LEVEL_INFO_TERRAIN_INFO));
        text::empty(dst.add(LEVEL_INFO_SKY_INFO));
        owners::tree(dst.add(SCRIPT_PARAMETERS));
    }
}
pub(crate) unsafe extern "C" fn destroy(dst: Ptr) {
    unsafe {
        records::editor::SPAWNERS.free(dst.add(RECENT_ITEMS));
        records::TEXT_PAIRS.free(dst.add(LEVEL_INFO_SCRIPT_PATHS));
        scriptparams::owned::free(dst.add(SCRIPT_PARAMETERS));
        records::ENTITY.free(dst.add(LEVEL_INFO_DESC_LIST));
        text::destroy(dst.add(LEVEL_INFO_SKY_INFO));
        terraininfo::storage::release(dst.add(LEVEL_INFO_TERRAIN_INFO));
        text::destroy(dst.add(LOADING_SCREEN));
        records::TEXT.free(dst.add(LEVEL_INFO_AMBIENT_SOUNDS));
        for offset in (LEVEL_INFO_XML_VERSION..LEVEL_INFO_AMBIENT_SOUNDS)
            .step_by(32)
            .rev()
        {
            text::destroy(dst.add(offset));
        }
    }
}
