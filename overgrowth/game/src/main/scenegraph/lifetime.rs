//! Release member storage only after scene disposal has detached the
//! objects and physics worlds. The scene indexes contain borrowed pointers.
//! Source/Main/scenegraph.h, Copyright 2022 Wolfire Games LLC.
//! SPDX-License-Identifier: Apache-2.0
use super::*;
use crate::{
    graphics::{dynamiclightcollection, flares, lightprobecollection, navmeshrenderer},
    view::{
        nodes::{Array, Entries, Field, Int, Ordered, Text},
        records::{SHORT, WIDE, WORD, assets::Reference},
    },
};

pub(super) unsafe fn release(p: Ptr) {
    crate::scripting::angelscript::asfuncs::detach_scene(p);
    unsafe {
        Ordered::<Text, Int>::release(p.add(SCENE_GRAPH_PRELOAD_SHADERS));
        Reference::release(p.add(SCENE_GRAPH_DECAL_CLUSTER_TEXTURE));
        Reference::release(p.add(SCENE_GRAPH_DECAL_DATA_TEXTURE));
        navmeshrenderer::release_1(p.add(SCENE_GRAPH_NAV_MESH_RENDERER));
        WIDE.free(p.add(SCENE_GRAPH_OBJECT_FROM_ID_MAP));
        WIDE.deque_release(p.add(SCENE_GRAPH_DYNAMIC_DECALS));
        WORD.free(p.add(SCENE_GRAPH_OBJECT_IDS_TO_DELETE));
        for at in [
            SCENE_GRAPH_LIGHT_VOLUME_OBJECTS,
            SCENE_GRAPH_PATH_POINTS,
            SCENE_GRAPH_NAVMESH_CONNECTIONS,
            SCENE_GRAPH_NAVMESH_HINTS,
            SCENE_GRAPH_HOTSPOTS,
            SCENE_GRAPH_ITEM_OBJECTS,
            SCENE_GRAPH_TWISTING,
        ] {
            WIDE.free(p.add(at));
        }
        Array::<24>::release(p.add(SCENE_GRAPH_POSING));
        WIDE.free(p.add(SCENE_GRAPH_MOVEMENT_OBJECTS));
        WIDE.free(p.add(SCENE_GRAPH_DECAL_OBJECTS));
        Array::<20>::release(p.add(SCENE_GRAPH_TERRAIN_OBJECTS_SHADOW_CACHE_BOUNDS));
        WIDE.free(p.add(SCENE_GRAPH_TERRAIN_OBJECTS));
        SHORT.free(p.add(SCENE_GRAPH_VISIBLE_STATIC_MESH_INDICES));
        Array::<20>::release(p.add(SCENE_GRAPH_VISIBLE_STATIC_MESHES_SHADOW_CACHE_BOUNDS));
        for at in [
            SCENE_GRAPH_VISIBLE_STATIC_MESHES,
            SCENE_GRAPH_VISIBLE_OBJECTS,
            SCENE_GRAPH_COLLIDE_OBJECTS,
            SCENE_GRAPH_OBJECTS,
        ] {
            WIDE.free(p.add(at));
        }
        for at in [
            SCENE_GRAPH_LEVEL_VISIBLE_DESCRIPTION,
            SCENE_GRAPH_LEVEL_VISIBLE_NAME,
            SCENE_GRAPH_LEVEL_NAME,
        ] {
            Text::release(p.add(at));
        }
        Entries::<Reference>::release(p.add(SCENE_GRAPH_SUB_CUBEMAPS));
        Reference::release(p.add(SCENE_GRAPH_CUBEMAPS));
        Array::<64>::release(p.add(SCENE_GRAPH_REF_CAP_MATRIX_INVERSE));
        Array::<64>::release(p.add(SCENE_GRAPH_REF_CAP_MATRIX));
        dynamiclightcollection::release_1(p.add(SCENE_GRAPH_DYNAMIC_LIGHT_COLLECTION));
        lightprobecollection::release(p.add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION));
        flares::destroy_flares_flares(p.add(SCENE_GRAPH_FLARES));
    }
}
