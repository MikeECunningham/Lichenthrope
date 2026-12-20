//! Graphics owns both stacks and their attachments. Keep in-place
//! construction and reverse release order, including the default detached
//! depth texture of each window target.
use super::*;
use crate::{
    asset::{assetmanager::sync::texture_asset, assetref},
    math::glm,
    text,
    view::{nodes::Field, owners, records::assets::Reference},
};

const SIZE: usize = 1808;
const POST_SHADER_NAME: usize = 1464;
const SHADOW_MATRICES: usize = 652;

const POST: [usize; 3] = [
    GRAPHICS_POST_EFFECTS + POST_EFFECTS_TEMP_SCREEN_TEX,
    GRAPHICS_POST_EFFECTS + POST_EFFECTS_TONE_MAPPED_TEX,
    GRAPHICS_POST_EFFECTS + POST_EFFECTS_MOTION_BLUR_TEX,
];
const SHADOW: [usize; 3] = [
    GRAPHICS_STATIC_SHADOW_DEPTH_REF,
    GRAPHICS_CASCADE_SHADOW_DEPTH_REF,
    GRAPHICS_CASCADE_SHADOW_COLOR_REF,
];
const SHADOW_TARGETS: [usize; 3] = [
    GRAPHICS_CASCADE_SHADOW_TARGET,
    GRAPHICS_STATIC_SHADOW_TARGET,
    GRAPHICS_CASCADE_SHADOW_COLOR_TARGET,
];
const MULTISAMPLE: [usize; 3] = [
    GRAPHICS_MULTISAMPLE_COLOR_TEX,
    GRAPHICS_MULTISAMPLE_VEL_TEX,
    GRAPHICS_MULTISAMPLE_DEPTH_TEX,
];
const SCREEN: [usize; 8] = [
    GRAPHICS_SCREEN_COLOR_TEX,
    GRAPHICS_SCREEN_VEL_TEX,
    GRAPHICS_SCREEN_DEPTH_TEX,
    GRAPHICS_SCREEN_MV_TEX,
    GRAPHICS_SCREEN_RR_ALBEDO_TEX,
    GRAPHICS_SCREEN_RR_SPECULAR_TEX,
    GRAPHICS_SCREEN_RR_NORMAL_TEX,
    GRAPHICS_POST_COLOR_TEX,
];

pub(crate) unsafe extern "C" fn instance() -> Ptr {
    static GRAPHICS: OnceValue<SIZE> = OnceValue::new(Some(shutdown));
    unsafe { GRAPHICS.get(|p| initialize(p)) }
}

// Called with zero-filled, suitably aligned static storage.
unsafe fn initialize(p: Ptr) {
    unsafe {
        let shadow = p.add(GRAPHICS_SHADOW_STATE);
        ffi::init_gl_state(shadow.add(GRAPHICS_SHADOW_STATE_GL_STATE));
        shadow.add(GRAPHICS_SHADOW_STATE_COLOR_MASK).write(0x0f);
        for i in POST {
            Reference::init(p.add(i))
        }
        texture_asset::init(p.add(GRAPHICS_NOISE_REF));
        texture_asset::init(p.add(GRAPHICS_PURE_NOISE_REF));
        text::empty(p.add(GRAPHICS_QUEUED_SCREENSHOT_PATH));
        for i in SHADOW {
            Reference::init(p.add(i))
        }
        for i in SHADOW_TARGETS {
            targets::init(p.add(i))
        }
        // Four cascades followed by simple_shadow_mat.
        for i in 0..5 {
            glm::identity(p.add(SHADOW_MATRICES + i * 64))
        }
        targets::VIEWPORTS.deque_init(p.add(GRAPHICS_VIEWPORT_DIMS_STACK));
        targets::init(p.add(GRAPHICS_MULTISAMPLE_TARGET));
        for i in MULTISAMPLE {
            Reference::init(p.add(i))
        }
        targets::init(p.add(GRAPHICS_SCENE_TARGET));
        for i in SCREEN {
            Reference::init(p.add(i))
        }
        text::empty(p.add(POST_SHADER_NAME));
        targets::STACK.deque_init(p.add(GRAPHICS_RENDER_TARGET_STACK));
        targets::init(p.add(GRAPHICS_CURRENT_TARGET));
        initialize_graphics_graphics(p);
    }
}

unsafe extern "C" fn shutdown(p: Ptr) {
    unsafe {
        owners::free(p.add(GRAPHICS_RENDER_TARGETS));
        targets::destroy(p.add(GRAPHICS_CURRENT_TARGET));
        targets::STACK.deque_release(p.add(GRAPHICS_RENDER_TARGET_STACK));
        text::destroy(p.add(POST_SHADER_NAME));
        for i in SCREEN.into_iter().rev() {
            Reference::release(p.add(i))
        }
        targets::destroy(p.add(GRAPHICS_SCENE_TARGET));
        for i in MULTISAMPLE.into_iter().rev() {
            Reference::release(p.add(i))
        }
        targets::destroy(p.add(GRAPHICS_MULTISAMPLE_TARGET));
        targets::VIEWPORTS.deque_release(p.add(GRAPHICS_VIEWPORT_DIMS_STACK));
        for i in SHADOW_TARGETS.into_iter().rev() {
            targets::destroy(p.add(i))
        }
        for i in SHADOW.into_iter().rev() {
            Reference::release(p.add(i))
        }
        text::destroy(p.add(GRAPHICS_QUEUED_SCREENSHOT_PATH));
        assetref::release(p.add(GRAPHICS_PURE_NOISE_REF));
        assetref::release(p.add(GRAPHICS_NOISE_REF));
        for i in POST.into_iter().rev() {
            Reference::release(p.add(i))
        }
    }
}

pub(crate) fn graphics_targets_begin_detached() {
    let mut memory = [0u64; SIZE / 8];
    let p = memory.as_mut_ptr().cast::<u8>();
    unsafe {
        initialize(p);
        for i in SHADOW_TARGETS.into_iter().chain([
            GRAPHICS_MULTISAMPLE_TARGET,
            GRAPHICS_SCENE_TARGET,
            GRAPHICS_CURRENT_TARGET,
        ]) {
            assert!(targets::window(p.add(i)));
        }
        for i in POST
            .into_iter()
            .chain(SHADOW)
            .chain(MULTISAMPLE)
            .chain(SCREEN)
        {
            assert_eq!(p.add(i).cast::<i32>().read(), -1);
        }
        assert_eq!(
            p.add(GRAPHICS_SHADOW_STATE + GRAPHICS_SHADOW_STATE_COLOR_MASK)
                .read(),
            15
        );
        assert_eq!(
            targets::STACK.deque_size(p.add(GRAPHICS_RENDER_TARGET_STACK)),
            0
        );
        assert_eq!(
            targets::VIEWPORTS.deque_size(p.add(GRAPHICS_VIEWPORT_DIMS_STACK)),
            0
        );
        shutdown(p);
    }
}
