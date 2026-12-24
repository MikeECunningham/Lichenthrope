// SPDX-License-Identifier: Apache-2.0
//! RiggedObject construction and virtual overrides. See objects/prototype.rs.
use super::*;
use crate::Ptr;
use crate::{
    asset::{assetmanager::sync, assetref},
    blend::output,
    graphics::{animationclient, bloodsurface, model, skeleton, textureref, vboringcontainer},
    snapshot::frame,
    text,
    view::{
        initial,
        nodes::{Array, Field, Int, Ordered, Plain, Text, Word, elements, record},
        owners,
        records::{self, online::Identity},
    },
};

const SOFT_IK: usize = 2712;
const LAST_DECAL: usize = 6512;
const VERTEX_SOURCE: usize = 7176;
const SKINS: [usize; 5] = [
    RIGGED_OBJECT_STAB_TEXTURE,
    RIGGED_OBJECT_TEXTURE_REF,
    RIGGED_OBJECT_NORMAL_TEXTURE_REF,
    RIGGED_OBJECT_PALETTE_TEXTURE_REF,
    RIGGED_OBJECT_FUR_TEX,
];
const STREAMS: [usize; 5] = [
    RIGGED_OBJECT_VEL_VBO,
    RIGGED_OBJECT_FUR_TRANSFORM_VEC_VBO0,
    RIGGED_OBJECT_FUR_TRANSFORM_VEC_VBO1,
    RIGGED_OBJECT_FUR_TRANSFORM_VEC_VBO2,
    RIGGED_OBJECT_FUR_TEX_TRANSFORM_VBO,
];
type Weapons = Ordered<Int, Plain<[u32; 26]>>;
type Offsets = Ordered<Int, Identity>;
type Weights = Ordered<Text, Int>;
type Decals = Ordered<Text, Array<8>>;
record!(Spring,104,{label:Text,params:Plain<[u32;11]>,extra:Array<4>});

unsafe fn init_lips(p: Ptr) {
    unsafe {
        sync::lip_sync_file::init(p.add(8));
        Ordered::<Int, Text>::init(p.add(56));
        Weights::init(p.add(104));
    }
}
unsafe fn release_lips(p: Ptr) {
    unsafe {
        Weights::release(p.add(104));
        Ordered::<Int, Text>::release(p.add(56));
        Array::<8>::release(p.add(32));
        assetref::release(p.add(8));
    }
}

crate::objects::prototype::default_object!("12RiggedObject", skin::PREFIX + size_of::<skin::Layers>(), 30;
    25=>super::rigged_object_update,
    27=>super::rigged_object_initialize,
    45=>super::rigged_object_apply_palette,
    53=>super::rigged_object_pre_draw_frame,
    54=>super::rigged_object_pre_draw_camera,
    66=>super::rigged_object_get_shader_names,
);

unsafe fn setup(this: Ptr) {
    unsafe {
        // Mirrors the owner order in Objects/riggedobject.h. In particular a
        // hash table's single bucket must point back inside the live rig.
        this.add(648).write_bytes(0, skin::PREFIX - 648);
        skin::layers(this).write(Default::default());
        Identity::init(this.add(RIGGED_OBJECT_OLD_ROOT_BONE));
        owners::chain(this.add(RIGGED_OBJECT_INCOMING_NETWORK_MORPHS));
        for slot in SKINS {
            sync::texture_asset::init(this.add(slot));
        }
        textureref::initialize_texture_ref_texture_ref(this.add(RIGGED_OBJECT_CUBE_MAP));
        model::initialize_model_model(this.add(RIGGED_OBJECT_FUR_MODEL));
        for slot in STREAMS {
            vboringcontainer::initialize_vbo_ring_container_vbo_ring_container(
                this.add(slot),
                1024 * 1024,
                (K_VBO_FLOAT | K_VBO_DYNAMIC) as i8,
                false,
            );
        }
        this.add(RIGGED_OBJECT_TAA_BONES_FRAME)
            .cast::<u64>()
            .write(u64::MAX);
        owners::list(this.add(RIGGED_OBJECT_ATTACHED_ITEMS));
        owners::list(this.add(RIGGED_OBJECT_STUCK_ITEMS));
        Weapons::init(this.add(RIGGED_OBJECT_WEAP_ANIM_INFO_MAP));
        Offsets::init(this.add(RIGGED_OBJECT_WEAPON_OFFSET));
        Offsets::init(this.add(RIGGED_OBJECT_WEAPON_OFFSET_RETARGET));
        skeleton::lifetime::init(this.add(RIGGED_OBJECT_SKELETON));
        animationclient::lifetime::init(this.add(RIGGED_OBJECT_ANIM_CLIENT));
        Ordered::<Word>::init(this.add(RIGGED_OBJECT_HEAD_CHAIN));
        Weights::init(this.add(RIGGED_OBJECT_STATUS_KEYS));
        text::empty(this.add(RIGGED_OBJECT_CHAR_ANIM_OVERRIDE));
        text::empty(this.add(RIGGED_OBJECT_CHAR_ANIM));
        init_lips(this.add(RIGGED_OBJECT_LIPSYNC_READER));
        Decals::init(this.add(LAST_DECAL));
        let source = this.add(VERTEX_SOURCE);
        vertex_source::init(source, this);
        bloodsurface::initialize_blood_surface_blood_surface(
            this.add(RIGGED_OBJECT_BLOOD_SURFACE),
            source,
        );
        initial::anim_output(this.add(RIGGED_OBJECT_POSE_OUTPUT));
        sync::object_file::init(this.add(RIGGED_OBJECT_OFC));
        super::initialize_rigged_object_rigged_object(this);
    }
}
unsafe fn cleanup(this: Ptr) {
    unsafe {
        super::destroy_rigged_object_rigged_object(this);
        // The rig destructor has already detached the item joints and released the
        // referenced model IDs. Animation events must go before the skeleton.
        assetref::release(this.add(RIGGED_OBJECT_OFC));
        output::destroy(this.add(RIGGED_OBJECT_POSE_OUTPUT));
        bloodsurface::destroy_blood_surface_blood_surface(this.add(RIGGED_OBJECT_BLOOD_SURFACE));
        Decals::release(this.add(LAST_DECAL));
        Array::<12>::release(this.add(RIGGED_OBJECT_PALETTE_COLORS_SRGB));
        Array::<12>::release(this.add(RIGGED_OBJECT_PALETTE_COLORS));
        release_lips(this.add(RIGGED_OBJECT_LIPSYNC_READER));
        text::destroy(this.add(RIGGED_OBJECT_CHAR_ANIM));
        text::destroy(this.add(RIGGED_OBJECT_CHAR_ANIM_OVERRIDE));
        Weights::release(this.add(RIGGED_OBJECT_STATUS_KEYS));
        records::connections::ATTACHED.free(this.add(RIGGED_OBJECT_CHILDREN));
        records::animation::MORPHS.free(this.add(RIGGED_OBJECT_MORPH_TARGETS));
        output::PATHS.free(this.add(RIGGED_OBJECT_BLENDED_BONE_PATHS));
        Array::<4>::release(this.add(RIGGED_OBJECT_IK_OFFSET));
        Ordered::<Word>::release(this.add(RIGGED_OBJECT_HEAD_CHAIN));
        output::BONES.free(this.add(RIGGED_OBJECT_UNMODIFIED_TRANSFORMS));
        output::BONES.free(this.add(RIGGED_OBJECT_CACHED_ANIMATION_FRAME_BONE_MATRICES));
        output::BONES.free(this.add(RIGGED_OBJECT_ANIMATION_FRAME_BONE_MATRICES));
        animationclient::lifetime::release(this.add(RIGGED_OBJECT_ANIM_CLIENT));
        skeleton::destroy_skeleton_skeleton(this.add(RIGGED_OBJECT_SKELETON));
        elements::<Spring>().free(this.add(SOFT_IK));
        Offsets::release(this.add(RIGGED_OBJECT_WEAPON_OFFSET_RETARGET));
        Offsets::release(this.add(RIGGED_OBJECT_WEAPON_OFFSET));
        Weapons::release(this.add(RIGGED_OBJECT_WEAP_ANIM_INFO_MAP));
        output::BONES.free(this.add(RIGGED_OBJECT_DISPLAY_BONE_TRANSFORMS));
        records::MATRIX.free(this.add(RIGGED_OBJECT_TAA_BONES + 24));
        records::MATRIX.free(this.add(RIGGED_OBJECT_TAA_BONES));
        records::MATRIX.free(this.add(RIGGED_OBJECT_DISPLAY_BONE_MATRICES));
        Array::<4>::release(this.add(RIGGED_OBJECT_NETWORK_RIG + 24));
        frame::LINKS.free(this.add(RIGGED_OBJECT_NETWORK_RIG));
        records::MATRIX.free(this.add(RIGGED_OBJECT_NETWORK_DISPLAY_BONE_MATRICES));
        for slot in STREAMS.into_iter().rev() {
            vboringcontainer::destroy_vbo_ring_container_vbo_ring_container(this.add(slot));
        }
        model::destroy_model_model(this.add(RIGGED_OBJECT_FUR_MODEL));
        Array::<4>::release(this.add(RIGGED_OBJECT_FUR_BASE_VERTEX_IDS));
        textureref::destroy_texture_ref_texture_ref(this.add(RIGGED_OBJECT_CUBE_MAP));
        for slot in SKINS.into_iter().rev() {
            assetref::release(this.add(slot));
        }
        output::BONES.free(this.add(RIGGED_OBJECT_CACHED_SKELETON_INFO));
        morph_packets::MORPHS.release(this.add(RIGGED_OBJECT_INCOMING_NETWORK_MORPHS));
        morph_packets::PACKETS.free(this.add(RIGGED_OBJECT_NETWORK_MORPHS));
        Array::<64>::release(this.add(RIGGED_OBJECT_NETWORK_BONES));
    }
}
