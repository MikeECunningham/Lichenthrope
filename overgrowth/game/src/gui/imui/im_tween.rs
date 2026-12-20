//! GUI/IMUI/im_tween from Overdone. Modified and translated to Rust.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

use crate::Ptr;
mod instances;

mod curve;

// Stable objects are also used by native IMTween* members. Keep their
// SDK vtable, with a single implementation delegating to the Rust curves.
pub(crate) unsafe extern "C" fn get_tween_instance(kind: u32) -> Ptr {
    instances::lich_im_tween_at(kind)
}
