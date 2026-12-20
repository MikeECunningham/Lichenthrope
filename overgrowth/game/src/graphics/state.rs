// Copyright 2022 Wolfire Games LLC
// SPDX-License-Identifier: Apache-2.0
//! The renderer and the existing SDK agree on this GLState layout.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct GlState {
    pub depth_test: bool,
    pub cull_face: bool,
    pub blend: bool,
    pub depth_write: bool,
    pub blend_src: i32,
    pub blend_dst: i32,
    pub blend_alpha_dst: i32,
    pub blend_alpha_src: i32,
}

impl GlState {
    pub const DEFAULT: Self = Self {
        depth_test: false,
        cull_face: false,
        blend: false,
        depth_write: false,
        blend_src: 0x0302, // SRC_ALPHA
        blend_dst: 0x0303, // ONE_MINUS_SRC_ALPHA
        blend_alpha_dst: 0x0303,
        blend_alpha_src: 1,
    };
    pub const HUD: Self = Self {
        blend: true,
        ..Self::DEFAULT
    };
    pub const LINE: Self = Self {
        depth_test: true,
        ..Self::HUD
    };
    pub const ACTOR: Self = Self {
        depth_test: true,
        cull_face: true,
        depth_write: true,
        ..Self::DEFAULT
    };
}

const _: () = {
    assert!(size_of::<GlState>() == 20);
    assert!(std::mem::offset_of!(GlState, blend_src) == 4);
    assert!(std::mem::offset_of!(GlState, blend_alpha_src) == 16);
};

/// Typed state initialization for the remaining untyped object constructors.
pub(crate) unsafe fn init(out: *mut u8) {
    unsafe { out.cast::<GlState>().write_unaligned(GlState::DEFAULT) }
}

/// All classes of Vulkan objects share one table namespace. Only uniqueness
/// matters. Publication of resource data is handled by the owning table.
pub(crate) fn next_render_id() -> u32 {
    use std::sync::atomic::{AtomicU32, Ordering};
    static NEXT: AtomicU32 = AtomicU32::new(1);
    loop {
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        if id != 0 {
            return id;
        }
    }
}
