// Copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
//! Render-thread attachment state. Transfers can end an in-flight pass
//! while resolving a texture, so no borrow spans a call into image storage.
use super::{backend, ffi, pipeline::ATTACHMENTS, submit, warning};
use crate::{Ptr, graphics::vulkan::vk_gl as images};
use ash::vk;
use std::cell::Cell;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct Attachment {
    pub texture: u32,
    pub level: i32,
    pub layer: i32,
}

impl Attachment {
    const EMPTY: Self = Self {
        texture: 0,
        level: 0,
        layer: -1,
    };

    fn finish(self) {
        images::end_attachment(self.texture, self.level, self.layer);
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Target {
    colors: [Attachment; ATTACHMENTS],
    count: usize,
    depth: Attachment,
}

impl Target {
    const WINDOW: Self = Self {
        colors: [Attachment::EMPTY; ATTACHMENTS],
        count: 0,
        depth: Attachment::EMPTY,
    };

    pub(crate) fn new(
        count: i32,
        mut color: impl FnMut(usize) -> Attachment,
        depth: impl FnOnce() -> Option<Attachment>,
    ) -> Self {
        let mut t = Self {
            count: count.clamp(0, ATTACHMENTS as i32) as usize,
            ..Self::WINDOW
        };
        for (index, dst) in t.colors[..t.count].iter_mut().enumerate() {
            *dst = color(index);
        }
        if let Some(d) = depth() {
            t.depth = d;
        }
        t
    }

    fn resolve(self) -> Self {
        if self.count != 0 || self.depth.texture != 0 {
            return self;
        }
        let window = Window::get();
        let mut target = Self::WINDOW;
        target.count = 1;
        target.colors[0].texture = window.color;
        target.depth.texture = window.depth;
        target
    }

    fn colors(&self) -> &[Attachment] {
        &self.colors[..self.count]
    }

    fn at(&self, index: i32, depth: bool) -> Option<Attachment> {
        let a = if depth {
            self.depth
        } else {
            *self.colors().get(usize::try_from(index).ok()?)?
        };
        (a.texture != 0).then_some(a)
    }

    fn same(&self, other: &Self) -> bool {
        self.depth == other.depth && self.colors() == other.colors()
    }

    fn release(&self) {
        for &a in self.colors() {
            a.finish();
        }
        if self.depth.texture != 0 {
            self.depth.finish();
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Window {
    size: [i32; 2],
    color: u32,
    depth: u32,
}

impl Window {
    fn get() -> Self {
        let mut width = 0i32;
        let mut height = 0i32;
        unsafe {
            backend::vk_backend_window_size((&raw mut width).cast(), (&raw mut height).cast())
        };
        let size = [width, height];
        let current = WINDOW.get();
        if current.color != 0 && current.size == size {
            return current;
        }
        if current.color != 0 || current.depth != 0 {
            // Retire any pass using the old window before freeing its views.
            end();
            ffi::vkgl_delete_texture(current.color);
            ffi::vkgl_delete_texture(current.depth);
        }
        let mut next = Self {
            size,
            ..Default::default()
        };
        if width > 0 && height > 0 {
            let make = |format| {
                let texture = ffi::vkgl_create_texture(0x0de1); // GL_TEXTURE_2D
                ffi::vkgl_texture_storage2_d(texture, 1, format, width, height);
                texture
            };
            next.color = make(0x8058); // GL_RGBA8
            next.depth = make(0x8cac); // GL_DEPTH_COMPONENT32F
        }
        WINDOW.set(next);
        next
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct Surface {
    pub count: usize,
    pub formats: [u32; ATTACHMENTS],
    pub depth: u32,
    pub read_only: bool,
    pub samples: u32,
    pub width: u32,
    pub height: u32,
}

impl Surface {
    fn include(&mut self, image: &images::AttachmentView) {
        self.width = self.width.min(image.width);
        self.height = self.height.min(image.height);
        self.samples = self.samples.max(image.samples);
    }

    pub fn written(self) -> usize {
        self.count
            .min(usize::try_from(DRAW_COUNT.get()).unwrap_or(usize::MAX))
    }
}

// Keep the draw-time subset separate from the full binding list. A draw
// that reuses the pass only needs its extent, formats and sample count.
thread_local! {
    static REQUESTED: Cell<Target> = const { Cell::new(Target::WINDOW) };
    static BOUND: Cell<Option<(vk::Pipeline, submit::Dynamic)>> = const { Cell::new(None) };
    static ACTIVE: Cell<Option<Surface>> = const { Cell::new(None) };
    static ATTACHED: Cell<Target> = const { Cell::new(Target::WINDOW) };
    static DRAW_COUNT: Cell<i32> = const { Cell::new(-1) };
    static WINDOW: Cell<Window> = Cell::default();
}

pub(super) fn reset() {
    REQUESTED.set(Target::WINDOW);
    ATTACHED.set(Target::WINDOW);
    ACTIVE.set(None);
    WINDOW.set(Window::default());
    DRAW_COUNT.set(-1);
    BOUND.set(None);
}

fn hook() {
    backend::hooks::register(
        backend::hooks::Owner::Drawing,
        super::vk_draw_anonymous_namespace_reset_for_shutdown,
        None,
    );
}

pub(crate) fn vk_draw_set_target(target: Target) {
    hook();
    if ACTIVE.get().is_some() && !target.resolve().same(&ATTACHED.get()) {
        end();
    }
    REQUESTED.set(target);
}

pub(crate) fn vk_draw_set_draw_count(count: i32) {
    DRAW_COUNT.set(count);
}

pub(super) fn active() -> Option<Surface> {
    ACTIVE.get()
}

pub(super) fn depth_texture() -> u32 {
    if ACTIVE.get().is_some() {
        ATTACHED.get().depth.texture
    } else {
        REQUESTED.get().resolve().depth.texture
    }
}

/// Every pipeline in this pass uses the same dynamic states (factory::DYNAMIC).
/// Changing a material leaves these states intact. A new pass, including a
/// pass restarted by a transfer, always sends a complete first draw.
pub(super) fn changes(pipeline: vk::Pipeline, dynamic: submit::Dynamic) -> (bool, bool) {
    match BOUND.replace(Some((pipeline, dynamic))) {
        Some((old, state)) => (old != pipeline, state != dynamic),
        None => (true, true),
    }
}

pub(crate) fn end() {
    if ACTIVE.take().is_none() {
        return;
    }
    let target = ATTACHED.replace(Target::WINDOW);
    ffi::vk_queries_on_pass_end();
    backend::record_draw(|dev, _, cmd, _| unsafe { dev.cmd_end_rendering(cmd) });
    target.release();
}

// If an image view fails after other attachments have transitioned, put
// just those already acquired back into their resting layouts.
struct Acquiring(Target);

impl Drop for Acquiring {
    fn drop(&mut self) {
        self.0.release();
    }
}

fn info(view: &images::AttachmentView, read_only: bool) -> vk::RenderingAttachmentInfo<'static> {
    vk::RenderingAttachmentInfo::default()
        .image_view(view.view)
        .image_layout(view.layout)
        .load_op(vk::AttachmentLoadOp::LOAD)
        .store_op(if read_only {
            vk::AttachmentStoreOp::NONE
        } else {
            vk::AttachmentStoreOp::STORE
        })
}

pub(super) fn begin(read_only: bool) -> Option<Surface> {
    if let Some(s) = active() {
        return Some(s);
    }
    hook();
    let target = REQUESTED.get().resolve();
    let mut acquired = Acquiring(Target::WINDOW);
    let mut surface = Surface {
        count: target.count,
        samples: 1,
        width: u32::MAX,
        height: u32::MAX,
        ..Default::default()
    };
    let mut colors = [vk::RenderingAttachmentInfo::default(); ATTACHMENTS];
    for (i, &a) in target.colors().iter().enumerate() {
        let Some(view) = images::begin_attachment(a.texture, a.level, a.layer, false) else {
            warning("a render target whose colour attachment can't be drawn into");
            return None;
        };
        acquired.0.colors[i] = a;
        acquired.0.count += 1;
        surface.include(&view);
        surface.formats[i] = view.format;
        colors[i] = info(&view, false);
    }
    let depth = if let Some(a) = target.at(0, true) {
        let Some(view) = images::begin_attachment(a.texture, a.level, a.layer, read_only) else {
            warning("a render target whose depth attachment can't be drawn into");
            return None;
        };
        acquired.0.depth = a;
        surface.include(&view);
        surface.depth = view.format;
        surface.read_only = read_only;
        Some(info(&view, read_only))
    } else {
        None
    };
    if surface.width == u32::MAX || surface.width == 0 || surface.height == 0 {
        return None;
    }
    let mut rendering = vk::RenderingInfo::default()
        .render_area(submit::scissor(surface.width, surface.height, None))
        .layer_count(1)
        .color_attachments(&colors[..surface.count]);
    if let Some(d) = depth.as_ref() {
        rendering = rendering.depth_attachment(d);
    }
    backend::record_draw(|dev, _, cmd, _| unsafe { dev.cmd_begin_rendering(cmd, &rendering) });
    ATTACHED.set(std::mem::replace(&mut acquired.0, Target::WINDOW));
    ACTIVE.set(Some(surface));
    BOUND.set(None);
    let mut stats = super::STATS.get();
    stats.passes = stats.passes.wrapping_add(1);
    super::STATS.set(stats);
    ffi::vk_queries_on_pass_begin();
    Some(surface)
}

#[cfg(windows)]
pub(super) fn direct_target() -> super::super::dx::Target {
    use super::super::dx;
    let t = REQUESTED.get().resolve();
    let convert = |a: Attachment| dx::Attachment {
        texture: a.texture,
        mip: a.level,
        layer: a.layer,
    };
    dx::Target {
        colors: t.colors.map(convert),
        count: t.count.min(DRAW_COUNT.get() as usize) as u32,
        depth: convert(t.depth),
    }
}

pub(crate) fn vk_draw_clear(color: Option<[f32; 4]>, depth: bool, clip: Option<[i32; 4]>) {
    #[cfg(windows)]
    if crate::globals::direct3d() {
        return super::super::dx::dx_clear(
            &direct_target(),
            color.is_some().into(),
            depth.into(),
            &color.unwrap_or_default(),
            clip.is_some().into(),
            &clip.unwrap_or_default(),
        );
    }
    if depth && active().is_some_and(|s| s.read_only) {
        end();
    }
    let Some(surface) = begin(false) else {
        return;
    };
    let rect = submit::scissor(surface.width, surface.height, clip);
    if rect.extent.width == 0 || rect.extent.height == 0 {
        return;
    }
    let mut clears = [vk::ClearAttachment::default(); ATTACHMENTS + 1];
    let mut count = 0;
    if let Some(rgba) = color {
        count = surface.written();
        for (i, dst) in clears[..count].iter_mut().enumerate() {
            *dst = vk::ClearAttachment::default()
                .aspect_mask(vk::ImageAspectFlags::COLOR)
                .color_attachment(i as u32)
                .clear_value(vk::ClearValue {
                    color: vk::ClearColorValue { float32: rgba },
                });
        }
    }
    if depth && surface.depth != 0 {
        // Reversed Z. Zero is at infinity.
        clears[count] = vk::ClearAttachment::default()
            .aspect_mask(vk::ImageAspectFlags::DEPTH)
            .clear_value(vk::ClearValue {
                depth_stencil: vk::ClearDepthStencilValue {
                    depth: 0.,
                    stencil: 0,
                },
            });
        count += 1;
    }
    if count != 0 {
        let region = vk::ClearRect::default().rect(rect).layer_count(1);
        backend::record_draw(|dev, _, cmd, _| unsafe {
            dev.cmd_clear_attachments(cmd, &clears[..count], &[region]);
        });
    }
}

pub(crate) fn vk_draw_present() -> bool {
    #[cfg(windows)]
    if crate::globals::direct3d() {
        use super::super::dx::{PresentResult, dx_present};
        let mut window = Window::get();
        let result = dx_present(window.color, window.depth);
        if result == PresentResult::Recreate {
            // Retire both names at the next Window::get, even without a resize.
            window.size = [-1; 2];
            WINDOW.set(window);
        }
        return result != PresentResult::Stop;
    }
    unsafe { backend::present(WINDOW.get().color) }
    true
}

pub(crate) unsafe fn vk_draw_read_pixels(
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    format: u32,
    ty: u32,
    dst: Ptr,
    capacity: u64,
    color: i32,
) -> bool {
    end();
    let Ok(size) = i32::try_from(capacity) else {
        return false;
    };
    let target = REQUESTED.get().resolve();
    let Some(a) = target.at(color, format == 0x1902) else {
        // GL_DEPTH_COMPONENT
        if size > 0 {
            unsafe { dst.write_bytes(0, size as usize) };
        }
        return false;
    };
    unsafe {
        ffi::vkgl_get_texture_sub_image(
            a.texture,
            a.level,
            x,
            y,
            a.layer.max(0),
            w,
            h,
            1,
            format,
            ty,
            size,
            dst,
        )
    };
    true
}

pub(crate) fn vk_draw_blit(
    src: Target,
    src_color: i32,
    sr: [i32; 4],
    dst: Target,
    dst_color: i32,
    dr: [i32; 4],
    depth: bool,
    linear: bool,
) {
    end();
    let Some((s, d)) = src
        .resolve()
        .at(src_color, depth)
        .zip(dst.resolve().at(dst_color, depth))
    else {
        warning("a blit with a missing attachment");
        return;
    };
    ffi::vkgl_blit(
        s.texture, s.level, s.layer, sr, d.texture, d.level, d.layer, dr, depth, linear,
    );
}

pub(crate) fn attached(name: u32) -> bool {
    if name == 0 || ACTIVE.get().is_none() {
        return false;
    }
    let t = ATTACHED.get();
    t.depth.texture == name || t.colors().iter().any(|a| a.texture == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_views_do_not_reach_adjacent_attachments() {
        let t = Target::new(
            2,
            |i| Attachment {
                texture: i as u32 + 1,
                ..Attachment::EMPTY
            },
            || {
                Some(Attachment {
                    texture: 5,
                    ..Attachment::EMPTY
                })
            },
        );
        assert_eq!(t.at(-1, false).map(|a| a.texture), None);
        assert_eq!(t.at(2, false).map(|a| a.texture), None);
        assert_eq!(t.at(1, false).unwrap().texture, 2);
        assert_eq!(t.at(-1, true).unwrap().texture, 5);
        let mut copy = t;
        copy.colors[2].texture = 8;
        assert!(copy.same(&t));
        copy.colors[1].level += 1;
        assert!(!copy.same(&t));
    }

    #[test]
    fn sparse_mrt_and_reset() {
        let surface = Surface {
            count: 4,
            ..Default::default()
        };
        for (num, expected) in [(-1, 4), (0, 0), (2, 2), (20, 4)] {
            vk_draw_set_draw_count(num);
            assert_eq!(surface.written(), expected);
        }
        vk_draw_set_draw_count(0);
        reset();
        assert_eq!(surface.written(), 4);
    }
}
