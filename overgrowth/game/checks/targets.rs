//! Standalone texture ownership test. Call into the same mock backend
//! from the Rust client and the two reference classes.
#![allow(dead_code, unused_imports)]
type Ptr = *mut u8;
#[path = "../src/view/element.rs"]
pub(crate) mod element;
mod view {
    pub(crate) use crate::element;
}
const RENDER_TARGET_STATE_DRAW_COUNT: usize = 112;
#[path = "../src/graphics/graphics/targets.rs"]
mod targets;
#[path = "../src/graphics/textureref.rs"]
pub(crate) mod textureref;
const GRAPHICS_POST_COLOR_TEX: usize = 1456;
const GRAPHICS_SCREEN_COLOR_TEX: usize = 1404;
const RENDER_TARGET_NUM_COLOR: usize = 96;
const RENDER_TARGET_COLOR: usize = 0;
const RENDER_TARGET_DEPTH: usize = 100;
const TARGET_ATTACHMENT_LAYER: usize = 8;
const TARGET_ATTACHMENT_LEVEL: usize = 4;
const TARGET_ATTACHMENT_TEXTURE: usize = 0;

mod services {
    pub(crate) fn textures_instance() -> crate::Ptr {
        std::ptr::null_mut()
    }
}
mod graphics {
    pub(crate) use crate::textureref;
    pub(crate) mod textures {
        unsafe extern "C" {
            fn report(reference: bool, id: u32, delta: i32);
        }
        pub(crate) unsafe fn textures_increment_ref_count(_: crate::Ptr, id: u32) {
            unsafe { report(false, id, 1) }
        }
        pub(crate) unsafe fn textures_decrement_ref_count(_: crate::Ptr, id: u32) {
            unsafe { report(false, id, -1) }
        }
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn step(op: u32, dst: Ptr, src: Ptr, id: u32, level: i32, layer: i32) -> bool {
    unsafe {
        let mut id = id;
        let tex = (&raw mut id).cast();
        match op {
            0 => targets::init(dst),
            1 => {
                targets::color_layer(dst, tex, level, layer);
            }
            2 => {
                targets::depth_mip(dst, tex, level);
            }
            3 => {
                targets::assign(dst, src);
            }
            4 => {
                targets::destroy(dst);
                targets::copy(dst, src);
            }
            5 => {
                targets::destroy(dst);
                targets::init(dst);
            }
            6 => {
                targets::destroy(dst);
                return false;
            }
            7 => {
                // Emulate an SDK stack push, copy, assignment and pop.
                let mut a = [0u32; 29];
                let mut b = [0u32; 29];
                let p = a.as_mut_ptr().cast();
                let q = b.as_mut_ptr().cast();
                let ops = &targets::STACK;
                (ops.init.unwrap())(p);
                targets::assign(p, src);
                a[28] = id;
                (ops.copy.unwrap())(q, p);
                assert_eq!(a, b);
                a[28] = 0;
                (ops.assign.unwrap())(p, q);
                assert_eq!(a, b);
                (ops.destroy.unwrap())(q);
                (ops.destroy.unwrap())(p);
                return true;
            }
            _ => unreachable!(),
        }
        targets::window(dst)
    }
}
