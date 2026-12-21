// SPDX-License-Identifier: Apache-2.0
//! The renderer and the debug menu share one definition of each pass.
//! The render owner changes the mask between frames. Each worker can test
//! its bit with one load, without taking a reference into the UI.
#![forbid(unsafe_code)]

use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

static DISABLED: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy)]
pub(crate) enum Pass {
    SceneGraphDraw,
    SceneGraphDrawDepthMap,
    SceneGraphPrepareLightsAndDecals,
    DebugDraw,
    DebugRibbonDraw,
    DecalObjectDraw,
    DetailObjectSurfaceDraw,
    DynamicLightObjectDraw,
    EnvObjectDraw,
    EnvObjectDrawDepthMap,
    EnvObjectDrawDetailObjectInstances,
    EnvObjectDrawInstances,
    EnvObjectDrawInstancesTransparent,
    FlaresDraw,
    GpuParticleFieldDraw,
    HotspotDraw,
    ItemObjectDraw,
    ItemObjectDrawDepthMap,
    MovementObjectDraw,
    MovementObjectDrawDepthMap,
    NavmeshConnectionObjectDraw,
    NavmeshHintObjectDraw,
    ParticleDraw,
    ParticleSystemDraw,
    PathpointObjectDraw,
    PlaceholderObjectDraw,
    ReflectionCaptureObjectDraw,
    RiggedObjectDraw,
    SkyDraw,
    TerrainObjectDrawDepthMap,
    TerrainObjectDrawTerrain,
    BloodSurfacePreDraw,
    DecalObjectPreDrawFrame,
    DetailObjectSurfacePreDraw,
    EnvObjectPreDrawCamera,
    GroupPreDrawCamera,
    GroupPreDrawFrame,
    HotspotPreDrawFrame,
    ItemObjectPreDrawFrame,
    MorphTargetPreDrawCamera,
    MovementObjectPreDrawCamera,
    MovementObjectPreDrawFrame,
    RiggedObjectPreDrawCamera,
    RiggedObjectPreDrawFrame,
    TerrainObjectPreDrawCamera,
}

impl Pass {
    const fn bit(self) -> u64 {
        1 << self as u8
    }

    #[inline]
    pub(crate) fn disabled(self) -> bool {
        DISABLED.load(Relaxed) & self.bit() != 0
    }
}

const SCENE: &[(Pass, &str)] = &[
    (Pass::SceneGraphDraw, "Disable Scene Graph Draw"),
    (
        Pass::SceneGraphDrawDepthMap,
        "Disable Scene Graph Draw Depth Map",
    ),
    (
        Pass::SceneGraphPrepareLightsAndDecals,
        "Disable Scene Graph Prepare Lights And Decals",
    ),
];

const OBJECTS: &[(Pass, &str)] = &[
    (Pass::DebugDraw, "Disable Debug Draw"),
    (Pass::DebugRibbonDraw, "Disable Debug Ribbon Draw"),
    (Pass::DecalObjectDraw, "Disable Decal Object Draw"),
    (
        Pass::DetailObjectSurfaceDraw,
        "Disable Detail Object Surface Draw",
    ),
    (
        Pass::DynamicLightObjectDraw,
        "Disable Dynamic Light Object Draw",
    ),
    (Pass::EnvObjectDraw, "Disable Env Object Draw"),
    (
        Pass::EnvObjectDrawDepthMap,
        "Disable Env Object Draw Depth Map",
    ),
    (
        Pass::EnvObjectDrawDetailObjectInstances,
        "Disable Env Object Draw Detail Object Instances",
    ),
    (
        Pass::EnvObjectDrawInstances,
        "Disable Env Object Draw Instances",
    ),
    (
        Pass::EnvObjectDrawInstancesTransparent,
        "Disable Env Object Draw Instances Transparent",
    ),
    (Pass::FlaresDraw, "Disable Flares Draw"),
    (
        Pass::GpuParticleFieldDraw,
        "Disable Gpu Particle Field Draw",
    ),
    (Pass::HotspotDraw, "Disable Hotspot Draw"),
    (Pass::ItemObjectDraw, "Disable Item Object Draw"),
    (
        Pass::ItemObjectDrawDepthMap,
        "Disable Item Object Draw Depth Map",
    ),
    (Pass::MovementObjectDraw, "Disable Movement Object Draw"),
    (
        Pass::MovementObjectDrawDepthMap,
        "Disable Movement Object Draw Depth Map",
    ),
    (
        Pass::NavmeshConnectionObjectDraw,
        "Disable Navmesh Connection Object Draw",
    ),
    (
        Pass::NavmeshHintObjectDraw,
        "Disable Navmesh Hint Object Draw",
    ),
    (Pass::ParticleDraw, "Disable Particle Draw"),
    (Pass::ParticleSystemDraw, "Disable Particle System Draw"),
    (Pass::PathpointObjectDraw, "Disable Pathpoint Object Draw"),
    (
        Pass::PlaceholderObjectDraw,
        "Disable Placeholder Object Draw",
    ),
    (
        Pass::ReflectionCaptureObjectDraw,
        "Disable Reflection Capture Object Draw",
    ),
    (Pass::RiggedObjectDraw, "Disable Rigged Object Draw"),
    (Pass::SkyDraw, "Disable Sky Draw"),
    (
        Pass::TerrainObjectDrawDepthMap,
        "Disable Terrain Object Draw Depth Map",
    ),
    (
        Pass::TerrainObjectDrawTerrain,
        "Disable Terrain Object Draw Terrain",
    ),
];

const PREPARE: &[(Pass, &str)] = &[
    (Pass::BloodSurfacePreDraw, "Disable Blood Surface Pre-Draw"),
    (
        Pass::DecalObjectPreDrawFrame,
        "Disable Decal Object Pre-Draw Frame",
    ),
    (
        Pass::DetailObjectSurfacePreDraw,
        "Disable Detail Object Surface Pre-Draw",
    ),
    (
        Pass::EnvObjectPreDrawCamera,
        "Disable Env Object Pre-Draw Camera",
    ),
    (Pass::GroupPreDrawCamera, "Disable Group Pre-Draw Camera"),
    (Pass::GroupPreDrawFrame, "Disable Group Pre-Draw Frame"),
    (Pass::HotspotPreDrawFrame, "Disable Hotspot Pre-Draw Frame"),
    (
        Pass::ItemObjectPreDrawFrame,
        "Disable Item Object Pre-Draw Frame",
    ),
    (
        Pass::MorphTargetPreDrawCamera,
        "Disable Morph Target Pre-Draw Camera",
    ),
    (
        Pass::MovementObjectPreDrawCamera,
        "Disable Movement Object Pre-Draw Camera",
    ),
    (
        Pass::MovementObjectPreDrawFrame,
        "Disable Movement Object Pre-Draw Frame",
    ),
    (
        Pass::RiggedObjectPreDrawCamera,
        "Disable Rigged Object Pre-Draw Camera",
    ),
    (
        Pass::RiggedObjectPreDrawFrame,
        "Disable Rigged Object Pre-Draw Frame",
    ),
    (
        Pass::TerrainObjectPreDrawCamera,
        "Disable Terrain Object Pre-Draw Camera",
    ),
];

const GROUPS: [&[(Pass, &str)]; 3] = [SCENE, OBJECTS, PREPARE];

const fn mask(passes: &[(Pass, &str)]) -> u64 {
    let mut i = 0;
    let mut bits = 0;
    while i < passes.len() {
        bits |= passes[i].0.bit();
        i += 1;
    }
    bits
}

const OBJECT_BITS: u64 = mask(OBJECTS);
const ALL: u64 = mask(SCENE) | OBJECT_BITS | mask(PREPARE);

pub(crate) fn enable_all() {
    DISABLED.store(0, Relaxed);
}

pub(crate) fn disable_objects() {
    DISABLED.fetch_or(OBJECT_BITS, Relaxed);
}

pub(crate) fn disable_all() {
    DISABLED.store(ALL, Relaxed);
}

pub(crate) fn individual_options(ui: &mut lichenthrope_interface::Interface) {
    let mut disabled = DISABLED.load(Relaxed);
    for (index, group) in GROUPS.iter().enumerate() {
        if index > 0 {
            ui.separator();
        }
        for &(pass, label) in *group {
            if ui.check(label, disabled & pass.bit() != 0, false) {
                disabled ^= pass.bit();
                DISABLED.store(disabled, Relaxed);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_pass_has_one_checkbox_and_the_object_preset_skips_preparation() {
        assert_eq!(
            ALL.count_ones() as usize,
            GROUPS.iter().map(|g| g.len()).sum::<usize>()
        );
        assert_eq!(OBJECT_BITS.count_ones(), 28);
        assert_ne!(OBJECT_BITS & Pass::RiggedObjectDraw.bit(), 0);
        assert_eq!(OBJECT_BITS & Pass::RiggedObjectPreDrawCamera.bit(), 0);
        assert_eq!(OBJECT_BITS & Pass::SceneGraphDraw.bit(), 0);
    }
}
