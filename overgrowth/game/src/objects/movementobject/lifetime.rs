// SPDX-License-Identifier: Apache-2.0
//! MovementObject construction and virtual overrides. See objects/prototype.rs.
use super::*;
use crate::Ptr;
use crate::{
    asset::{assetmanager::sync, assetref},
    snapshot::buffer,
    text,
    view::{
        allocations,
        nodes::{Array, Field, Int, Ordered, Strings, Text},
        owners, records,
    },
};

// Actor state codes are also exposed to scripts and the snapshot reader.
#[unsafe(export_name = "_ZN14MovementObject6_awakeE")]
static AWAKE: i32 = 0;
static UNCONSCIOUS: i32 = 1;
static DEAD: i32 = 2;

const REACTION_PATH: usize = MOVEMENT_OBJECT_REACTION_SCRIPT_GETTER + 24;
const REACTION_ITEMS: usize = MOVEMENT_OBJECT_REACTION_SCRIPT_GETTER + 56;
const CHARACTER_ITEMS: usize = MOVEMENT_OBJECT_CHARACTER_SCRIPT_GETTER + 16;
const OVERRIDES: usize = MOVEMENT_OBJECT_CHARACTER_SCRIPT_GETTER + 40;
type Overrides = Ordered<Text, Text>;
type Remap = Ordered<Int, Int>;
type Sounds = Ordered<assetref::SoundGroup>;
type Clothing = Ordered<assetref::Material>;

crate::objects::prototype::scene_class!("14MovementObject", 2592, 21, "6Object", crate::objects::object::lifetime, 76, 77;
    5=>super::movement_object_get_display_name,
    11=>super::movement_object_collided,
    12=>super::movement_object_set_enabled,
    25=>super::movement_object_update,
    27=>super::movement_object_initialize,
    31=>super::movement_object_accept_connections_from,
    32=>super::movement_object_connect_to,
    33=>super::movement_object_disconnect,
    36=>super::movement_object_dispose,
    38=>super::movement_object_get_desc,
    39=>super::movement_object_notify_deleted,
    40=>super::movement_object_receive_object_message_va_list,
    41=>super::movement_object_get_children,
    42=>super::movement_object_get_bottom_up_complete_children,
    44=>super::movement_object_set_script_params,
    45=>super::movement_object_apply_palette,
    46=>super::movement_object_get_palette,
    49=>super::movement_object_set_from_desc,
    50=>super::movement_object_update_script_params,
    51=>super::movement_object_child_lost,
    52=>super::movement_object_draw_depth_map,
    53=>super::movement_object_pre_draw_frame,
    54=>super::movement_object_pre_draw_camera,
    57=>super::movement_object_get_connection_i_ds,
    58=>super::movement_object_remap_references,
    66=>super::movement_object_get_shader_names,
    67=>super::movement_object_is_multiplayer_supported,
    68=>super::movement_object_moved,
    69=>super::movement_object_draw,
    72=>super::movement_object_reload,
    73=>super::movement_object_finalize_loaded_connections,
    74=>super::movement_object_reset,
    76=>super::movement_object_handle_transformation_occured,
);
crate::objects::prototype::constructor!();

unsafe fn setup(this: Ptr) {
    unsafe {
        // Cover all value fields including the AS callbacks and network state.
        // Queue and set sentinels below are relative to the final actor address.
        this.add(648).write_bytes(0, 2592 - 648);
        records::TEXT.deque_init(this.add(MOVEMENT_OBJECT_MESSAGE_QUEUE));
        owners::list(this.add(MOVEMENT_OBJECT_VOICE_QUEUE));
        text::empty(this.add(MOVEMENT_OBJECT_CHARACTER_PATH));
        sync::reaction::init(this.add(MOVEMENT_OBJECT_REACTION_SCRIPT_GETTER));
        text::empty(this.add(REACTION_PATH));
        sync::character::init(this.add(MOVEMENT_OBJECT_CHARACTER_SCRIPT_GETTER));
        Overrides::init(this.add(OVERRIDES));
        Remap::init(this.add(MOVEMENT_OBJECT_CONNECTION_FINALIZATION_REMAP));
        owners::list(this.add(MOVEMENT_OBJECT_ITEM_CONNECTIONS));
        text::empty(this.add(MOVEMENT_OBJECT_OBJECT_NPC_SCRIPT_PATH));
        text::empty(this.add(MOVEMENT_OBJECT_OBJECT_PC_SCRIPT_PATH));
        text::empty(this.add(MOVEMENT_OBJECT_NAMETAG_STRING));
        sync::actor_file::init(this.add(MOVEMENT_OBJECT_ACTOR_FILE_REF));
        Sounds::init(this.add(MOVEMENT_OBJECT_TOUCHED_SURFACE_REFS));
        Clothing::init(this.add(MOVEMENT_OBJECT_CLOTHING_REFS));
        owners::list(this.add(MOVEMENT_OBJECT_INCOMING_MATERIAL_SOUND_EVENTS));
        owners::list(this.add(MOVEMENT_OBJECT_INCOMING_CUT_LINES));
        buffer::init(this.add(MOVEMENT_OBJECT_NET_BUFFER));
        this.add(MOVEMENT_OBJECT_NET_RESTORE_FRACTION)
            .cast::<f32>()
            .write(1.);
        text::empty(this.add(MOVEMENT_OBJECT_PROFILE_OUTFIT));
        text::empty(this.add(MOVEMENT_OBJECT_RIG_CHARACTER_PATH));
        this.add(MOVEMENT_OBJECT_NET_DROP_ORDER_MS)
            .cast::<f64>()
            .write(-1e9);
        this.add(MOVEMENT_OBJECT_NET_VITALS_SUPPORT)
            .cast::<i32>()
            .write(-1);
        text::empty(this.add(MOVEMENT_OBJECT_CURRENT_CONTROL_SCRIPT_PATH));
        text::empty(this.add(MOVEMENT_OBJECT_ACTOR_SCRIPT_PATH));
        // The transition data lives in attack memory. Preserve the two empty
        // containers required by the legacy script accessor.
        owners::list(this.add(MOVEMENT_OBJECT_ATTACK_HISTORY));
        owners::tree(this.add(MOVEMENT_OBJECT_ATTACK_HISTORY + 24));
        text::empty(this.add(MOVEMENT_OBJECT_TEAMS_SOURCE));
        super::initialize_movement_object_movement_object(this);
    }
}
unsafe fn cleanup(this: Ptr) {
    unsafe {
        super::destroy_movement_object_movement_object(this);
        Strings::release(this.add(MOVEMENT_OBJECT_TEAMS));
        text::destroy(this.add(MOVEMENT_OBJECT_TEAMS_SOURCE));
        text::destroy(this.add(MOVEMENT_OBJECT_ACTOR_SCRIPT_PATH));
        text::destroy(this.add(MOVEMENT_OBJECT_CURRENT_CONTROL_SCRIPT_PATH));
        allocations::object::destroy(this.add(MOVEMENT_OBJECT_RIGGED_OBJECT));
        records::containers::INDICES.free(this.add(MOVEMENT_OBJECT_ANGELSCRIPT_UPDATE));
        text::destroy(this.add(MOVEMENT_OBJECT_RIG_CHARACTER_PATH));
        text::destroy(this.add(MOVEMENT_OBJECT_PROFILE_OUTFIT));
        buffer::release(this.add(MOVEMENT_OBJECT_NET_BUFFER));
        crate::online::message::ownership::REFS
            .list_clear(this.add(MOVEMENT_OBJECT_INCOMING_CUT_LINES));
        crate::online::message::ownership::REFS
            .list_clear(this.add(MOVEMENT_OBJECT_INCOMING_MATERIAL_SOUND_EVENTS));
        Array::<1>::release(this.add(MOVEMENT_OBJECT_ENV_OBJECT_ATTACH_DATA));
        Clothing::release(this.add(MOVEMENT_OBJECT_CLOTHING_REFS));
        Sounds::release(this.add(MOVEMENT_OBJECT_TOUCHED_SURFACE_REFS));
        assetref::release(this.add(MOVEMENT_OBJECT_ACTOR_FILE_REF));
        allocations::collisions::destroy(this.add(MOVEMENT_OBJECT_AS_COLLISIONS));
        text::destroy(this.add(MOVEMENT_OBJECT_NAMETAG_STRING));
        text::destroy(this.add(MOVEMENT_OBJECT_OBJECT_PC_SCRIPT_PATH));
        text::destroy(this.add(MOVEMENT_OBJECT_OBJECT_NPC_SCRIPT_PATH));
        records::attachments::READERS.list_clear(this.add(MOVEMENT_OBJECT_ITEM_CONNECTIONS));
        Remap::release(this.add(MOVEMENT_OBJECT_CONNECTION_FINALIZATION_REMAP));
        records::connections::LIVE.free(this.add(MOVEMENT_OBJECT_ITEM_CONNECTION_VEC));
        records::live::COLORS.free(this.add(MOVEMENT_OBJECT_PALETTE));
        allocations::context::destroy(this.add(MOVEMENT_OBJECT_AS_CONTEXT));
        Overrides::release(this.add(OVERRIDES));
        assetref::ITEMS.free(this.add(CHARACTER_ITEMS));
        assetref::release(this.add(MOVEMENT_OBJECT_CHARACTER_SCRIPT_GETTER));
        assetref::ITEMS.free(this.add(REACTION_ITEMS));
        text::destroy(this.add(REACTION_PATH));
        assetref::release(this.add(MOVEMENT_OBJECT_REACTION_SCRIPT_GETTER));
        text::destroy(this.add(MOVEMENT_OBJECT_CHARACTER_PATH));
        Array::<8>::release(this.add(MOVEMENT_OBJECT_ATTACHED_SOUNDS));
        step::voice::clear(this);
        Array::<12>::release(this.add(MOVEMENT_OBJECT_OCCLUSION_QUERIES));
        Array::<8>::release(this.add(MOVEMENT_OBJECT_OCCLUSION_STATES));
        records::TEXT.deque_release(this.add(MOVEMENT_OBJECT_MESSAGE_QUEUE));
    }
}
