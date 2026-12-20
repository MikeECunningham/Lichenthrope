//! Render target attachments use the TextureRef assignment hook so that
//! changing one mip or layer preserves the texture's lifetime.
use super::{
    ATTACHMENT_LAYER, ATTACHMENT_LEVEL, ATTACHMENT_TEX, GRAPHICS_POST_COLOR_TEX,
    GRAPHICS_SCREEN_COLOR_TEX, RENDER_TARGET_COLOR, RENDER_TARGET_DEPTH, RENDER_TARGET_NUM_COLOR,
};
use crate::{
    Ptr,
    graphics::textureref::{texture_ref_assign, texture_ref_valid},
};

const STRIDE: usize = 12;
const SLOTS: usize = (RENDER_TARGET_NUM_COLOR - RENDER_TARGET_COLOR) / STRIDE;
const _: () = assert!(SLOTS == 8);

pub(crate) unsafe fn upscaling(graphics: Ptr) -> bool {
    unsafe { texture_ref_valid(graphics.add(GRAPHICS_POST_COLOR_TEX)) }
}

pub(crate) unsafe fn post_color(graphics: Ptr) -> Ptr {
    unsafe {
        graphics.add(if upscaling(graphics) {
            GRAPHICS_POST_COLOR_TEX
        } else {
            GRAPHICS_SCREEN_COLOR_TEX
        })
    }
}

pub(crate) unsafe fn window(target: Ptr) -> bool {
    unsafe {
        target.add(RENDER_TARGET_NUM_COLOR).cast::<i32>().read() == 0
            && !texture_ref_valid(target.add(RENDER_TARGET_DEPTH + ATTACHMENT_TEX))
    }
}

unsafe fn attach(attachment: Ptr, texture: Ptr, level: i32, layer: i32) {
    unsafe {
        texture_ref_assign(attachment.add(ATTACHMENT_TEX), texture);
        attachment.add(ATTACHMENT_LEVEL).cast::<i32>().write(level);
        attachment.add(ATTACHMENT_LAYER).cast::<i32>().write(layer);
    }
}

pub(crate) unsafe fn color_layer(target: Ptr, texture: Ptr, level: i32, layer: i32) -> Ptr {
    unsafe {
        let count = target.add(RENDER_TARGET_NUM_COLOR).cast::<i32>();
        let index = count.read() as usize;
        assert!(index < SLOTS, "no free color attachment");
        attach(
            target.add(RENDER_TARGET_COLOR + index * STRIDE),
            texture,
            level,
            layer,
        );
        count.write((index + 1) as i32);
    }
    target
}

pub(crate) unsafe fn color_mip(target: Ptr, texture: Ptr, level: i32) -> Ptr {
    unsafe { color_layer(target, texture, level, -1) }
}

pub(crate) unsafe fn color(target: Ptr, texture: Ptr) -> Ptr {
    unsafe { color_mip(target, texture, 0) }
}

pub(crate) unsafe fn depth_mip(target: Ptr, texture: Ptr, level: i32) -> Ptr {
    unsafe { attach(target.add(RENDER_TARGET_DEPTH), texture, level, -1) }
    target
}
pub(crate) unsafe fn depth(target: Ptr, texture: Ptr) -> Ptr {
    unsafe { depth_mip(target, texture, 0) }
}

// RenderTarget owns all nine references, even when a pass is currently
// bound to the window. TextureRef has a copy constructor and no move
// constructor. Passing a temporary therefore retains the backing texture
// until the caller releases it, including during a rebind.
use crate::graphics::textureref::{
    destroy_texture_ref_texture_ref as drop_ref, initialize_texture_ref_texture_ref as empty_ref,
    initialize_texture_ref_texture_ref_3 as copy_ref,
};

pub(crate) unsafe extern "C" fn init(out: Ptr) {
    unsafe {
        for offset in attachments() {
            let a = out.add(offset);
            empty_ref(a.add(ATTACHMENT_TEX));
            a.add(ATTACHMENT_LEVEL).cast::<i32>().write(0);
            a.add(ATTACHMENT_LAYER).cast::<i32>().write(-1);
        }
        out.add(RENDER_TARGET_NUM_COLOR).cast::<i32>().write(0);
    }
}

pub(crate) unsafe extern "C" fn destroy(target: Ptr) {
    for offset in attachments().rev() {
        unsafe { drop_ref(target.add(offset + ATTACHMENT_TEX)) }
    }
}

fn attachments() -> impl DoubleEndedIterator<Item = usize> {
    (0..SLOTS)
        .map(|i| RENDER_TARGET_COLOR + i * STRIDE)
        .chain(std::iter::once(RENDER_TARGET_DEPTH))
}

unsafe fn transfer<const ASSIGN: bool>(dst: Ptr, src: Ptr) {
    unsafe {
        for offset in attachments() {
            // The count sits between the color array and depth attachment.
            if offset == RENDER_TARGET_DEPTH {
                let n = src.add(RENDER_TARGET_NUM_COLOR).cast::<i32>().read();
                dst.add(RENDER_TARGET_NUM_COLOR).cast::<i32>().write(n);
            }
            let a = dst.add(offset);
            let b = src.add(offset);
            let texture = a.add(ATTACHMENT_TEX);
            let other = b.add(ATTACHMENT_TEX);
            if ASSIGN {
                texture_ref_assign(texture, other);
            } else {
                copy_ref(texture, other);
            }
            for field in [ATTACHMENT_LEVEL, ATTACHMENT_LAYER] {
                a.add(field)
                    .cast::<i32>()
                    .write(b.add(field).cast::<i32>().read());
            }
        }
    }
}

pub(crate) unsafe extern "C" fn copy(dst: Ptr, src: Ptr) {
    unsafe { transfer::<false>(dst, src) }
}
pub(crate) unsafe extern "C" fn assign(dst: Ptr, src: Ptr) -> Ptr {
    unsafe { transfer::<true>(dst, src) }
    dst
}

pub(crate) unsafe extern "C" fn rect(out: Ptr, x: i32, y: i32, w: i32, h: i32) {
    unsafe { out.cast::<[i32; 4]>().write([x, y, w, h]) }
}

// Every push of the render target stack owns a full copy of the nine
// attachment references. The draw buffer count is outside RenderTarget.
use crate::view::element::Ops;

const DRAW_COUNT: usize = super::RENDER_TARGET_STATE_DRAW_COUNT;
const _: () = assert!(DRAW_COUNT == 112);

pub(crate) unsafe extern "C" fn init_state(dst: Ptr) {
    unsafe {
        init(dst);
        dst.add(DRAW_COUNT).cast::<i32>().write(0);
    }
}
pub(crate) unsafe extern "C" fn copy_state(dst: Ptr, src: Ptr) {
    unsafe {
        copy(dst, src);
        dst.add(DRAW_COUNT)
            .copy_from_nonoverlapping(src.add(DRAW_COUNT), 4);
    }
}
unsafe extern "C" fn assign_state(dst: Ptr, src: Ptr) {
    if dst != src {
        unsafe {
            assign(dst, src);
            dst.add(DRAW_COUNT)
                .copy_from_nonoverlapping(src.add(DRAW_COUNT), 4);
        }
    }
}
pub(crate) const STACK: Ops =
    Ops::copying(116, init_state, destroy, copy_state).assignments(assign_state, assign_state);
pub(crate) const VIEWPORTS: Ops = Ops::plain(16);
pub(crate) const TIMINGS: Ops = Ops::plain(8);
pub(crate) const FRAMEBUFFERS: Ops = Ops::plain(116);
