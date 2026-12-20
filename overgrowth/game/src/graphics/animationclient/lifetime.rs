// SPDX-License-Identifier: Apache-2.0
//! Own all six angular and linear work buffers for a rig. Releasing a layer
//! also releases the outstanding events and animations of each fading reader.
use super::*;
use crate::view::{
    initial,
    nodes::{Array, Field, Int, Ordered, Text},
    records::{
        animation::{FADES, LAYERS, Reader},
        online::Identity,
    },
};
const OUTPUT: usize = 376;
const WORK: usize = 6;
const _: () = assert!(WORK * OUTPUT == ANIMATION_CLIENT_FADE_OUT);
type Weights = Ordered<Text, Int>;

pub(crate) unsafe extern "C" fn init(p: Ptr) {
    unsafe {
        p.write_bytes(0, 2792);
        for i in 0..WORK {
            initial::anim_output(p.add(i * OUTPUT));
        }
        Reader::init(p.add(ANIMATION_CLIENT_READER));
        Weights::init(p.add(ANIMATION_CLIENT_BLENDMAP));
        text::empty(p.add(ANIMATION_CLIENT_CURRENT_ANIM));
        Identity::init(p.add(ANIMATION_CLIENT_ROTATION_MATRIX));
        text::empty(p.add(ANIMATION_CLIENT_RETARGET_NEW));
        animation_client_reset(p);
    }
}

pub(crate) unsafe extern "C" fn release(p: Ptr) {
    unsafe {
        text::destroy(p.add(ANIMATION_CLIENT_RETARGET_NEW));
        Array::<4>::release(p.add(ANIMATION_CLIENT_BONE_MASSES));
        text::destroy(p.add(ANIMATION_CLIENT_CURRENT_ANIM));
        Weights::release(p.add(ANIMATION_CLIENT_BLENDMAP));
        Reader::release(p.add(ANIMATION_CLIENT_READER));
        LAYERS.free(p.add(ANIMATION_CLIENT_LAYERS));
        FADES.free(p.add(ANIMATION_CLIENT_FADE_OUT));
        for i in (0..WORK).rev() {
            crate::blend::output::destroy(p.add(i * OUTPUT));
        }
    }
}
