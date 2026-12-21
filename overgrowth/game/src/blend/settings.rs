// SPDX-License-Identifier: Apache-2.0
//! Runtime pose overrides. The debug UI and pose jobs share typed switches.
#![forbid(unsafe_code)]

use crate::switch::Switch;

pub(crate) static DISABLE_IK: Switch = Switch::new(false);
pub(crate) static DISABLE_MODIFIERS: Switch = Switch::new(false);
pub(crate) static DISABLE_SOFT_ANIMATION: Switch = Switch::new(false);
pub(crate) static DISABLE_INTERPOLATION: Switch = Switch::new(false);
pub(crate) static DISABLE_ANIMATION_LAYERS: Switch = Switch::new(false);
pub(crate) static DISABLE_ANIMATION_MIX: Switch = Switch::new(false);
pub(crate) static DISABLE_ANIMATION_TRANSITION: Switch = Switch::new(false);
pub(crate) static DISABLE_PHYSICS_INTERPOLATION: Switch = Switch::new(false);
pub(crate) static FORCE_IDLE_ANIM: Switch = Switch::new(false);

pub(crate) const OPTIONS: &[(&str, &Switch)] = &[
    ("Disable IK", &DISABLE_IK),
    ("Disable Modifiers", &DISABLE_MODIFIERS),
    ("Disable Soft Animation", &DISABLE_SOFT_ANIMATION),
    ("Disable Interpolation", &DISABLE_INTERPOLATION),
    ("Disable Animation Layers", &DISABLE_ANIMATION_LAYERS),
    ("Disable Animation Mix", &DISABLE_ANIMATION_MIX),
    (
        "Disable Animation Transition",
        &DISABLE_ANIMATION_TRANSITION,
    ),
    (
        "Disable Physics Interpolation",
        &DISABLE_PHYSICS_INTERPOLATION,
    ),
    ("Force Idle Anim", &FORCE_IDLE_ANIM),
];
