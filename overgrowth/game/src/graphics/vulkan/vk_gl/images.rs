// Copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
//! Image allocation, view ownership and layout tracking. Multiple texture
//! names can refer to a subrange of the same image. Views belong to the
//! name, layout transitions and the allocation belong to the image.
use super::*;
use vk::{ImageAspectFlags as Aspect, ImageLayout as Layout, ImageSubresourceRange as Subrange};

use formats::Format;

pub(super) struct Storage {
    pub image: vk::Image,
    memory: Ptr,
    pub format: Format,
    pub internal: u32,
    pub dimensions: [u32; 3],
    pub volume: bool,
    pub levels: u32,
    pub layers: u32,
    pub samples: u32,
    pub aspect: Aspect,
    pub rest: Layout,
    pub bytes: u64,
    layouts: RefCell<Vec<Layout>>,
}

impl Drop for Storage {
    fn drop(&mut self) {
        if self.image != vk::Image::null() {
            unsafe {
                backend::retire(backend::Release::Image(
                    self.image.as_raw() as Ptr,
                    self.memory,
                ))
            };
        }
    }
}

fn access(layout: Layout) -> (vk::PipelineStageFlags2, vk::AccessFlags2) {
    use vk::{AccessFlags2 as A, PipelineStageFlags2 as S};
    match layout {
        Layout::UNDEFINED => (S::NONE, A::NONE),
        Layout::TRANSFER_DST_OPTIMAL => (S::ALL_TRANSFER, A::TRANSFER_WRITE),
        Layout::TRANSFER_SRC_OPTIMAL => (S::ALL_TRANSFER, A::TRANSFER_READ),
        Layout::SHADER_READ_ONLY_OPTIMAL => {
            (S::ALL_GRAPHICS | S::COMPUTE_SHADER, A::SHADER_SAMPLED_READ)
        }
        Layout::DEPTH_STENCIL_READ_ONLY_OPTIMAL => (
            S::ALL_GRAPHICS | S::COMPUTE_SHADER,
            A::SHADER_SAMPLED_READ | A::DEPTH_STENCIL_ATTACHMENT_READ,
        ),
        Layout::COLOR_ATTACHMENT_OPTIMAL => (
            S::COLOR_ATTACHMENT_OUTPUT,
            A::COLOR_ATTACHMENT_READ | A::COLOR_ATTACHMENT_WRITE,
        ),
        Layout::DEPTH_STENCIL_ATTACHMENT_OPTIMAL => (
            S::EARLY_FRAGMENT_TESTS | S::LATE_FRAGMENT_TESTS | S::COLOR_ATTACHMENT_OUTPUT,
            A::DEPTH_STENCIL_ATTACHMENT_READ
                | A::DEPTH_STENCIL_ATTACHMENT_WRITE
                | A::COLOR_ATTACHMENT_WRITE,
        ),
        _ => (S::ALL_COMMANDS, A::MEMORY_READ | A::MEMORY_WRITE),
    }
}

impl Storage {
    pub fn dimensions_at(&self, level: u32) -> [u32; 3] {
        self.dimensions
            .map(|v| v.checked_shr(level).unwrap_or(0).max(1))
    }
    pub fn attachment(&self) -> Layout {
        if self.format.depth() {
            Layout::DEPTH_STENCIL_ATTACHMENT_OPTIMAL
        } else {
            Layout::COLOR_ATTACHMENT_OPTIMAL
        }
    }
    pub fn range(&self, level: u32, levels: u32, layer: u32, layers: u32) -> Subrange {
        Subrange::default()
            .aspect_mask(self.aspect)
            .base_mip_level(level)
            .level_count(levels)
            .base_array_layer(layer)
            .layer_count(layers)
    }
    pub fn all(&self) -> Subrange {
        self.range(0, self.levels, 0, self.layers)
    }

    /// The caller ends rendering before a transfer. This also runs during
    /// pass setup and teardown, before begin_rendering or after end_rendering.
    pub fn transition(&self, range: Subrange, to: Layout) {
        let mut barriers = smallvec::SmallVec::<[vk::ImageMemoryBarrier2<'_>; 4]>::new();
        let (dst, dst_access) = access(to);
        let mut layouts = self.layouts.borrow_mut();
        for level in range.base_mip_level..range.base_mip_level + range.level_count {
            let mut layer = range.base_array_layer;
            let end = layer + range.layer_count;
            // Adjacent layers in the same layout need just one barrier.
            let slice = &mut layouts[(level * self.layers) as usize..][..self.layers as usize];
            while layer < end {
                let from = slice[layer as usize];
                let first = layer;
                while layer < end && slice[layer as usize] == from {
                    layer += 1;
                }
                if from == to {
                    continue;
                }
                let (src, src_access) = access(from);
                barriers.push(
                    vk::ImageMemoryBarrier2::default()
                        .src_stage_mask(src)
                        .src_access_mask(src_access)
                        .dst_stage_mask(dst)
                        .dst_access_mask(dst_access)
                        .old_layout(from)
                        .new_layout(to)
                        .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
                        .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
                        .image(self.image)
                        .subresource_range(self.range(level, 1, first, layer - first)),
                );
                slice[first as usize..layer as usize].fill(to);
            }
        }
        if !barriers.is_empty() {
            let dependency = vk::DependencyInfo::default().image_memory_barriers(&barriers);
            backend::record_draw(|dev, _, cmd, _| unsafe {
                dev.cmd_pipeline_barrier2(cmd, &dependency)
            });
        }
    }

    fn new(
        target: u32,
        internal: u32,
        levels: i32,
        size: [i32; 3],
        samples: i32,
        writable: bool,
    ) -> Option<Self> {
        use vk::{FormatFeatureFlags as F, ImageUsageFlags as Usage};
        let format = Format::new(internal);
        if format.raw == vk::Format::UNDEFINED || size.iter().any(|&d| d <= 0) {
            return None;
        }
        let [w, h, d] = size.map(|n| n as u32);
        let volume = target == gl::TEXTURE_3D;
        let dimensions = [w, h, if volume { d } else { 1 }];
        let layers = if volume {
            1
        } else if target == gl::TEXTURE_CUBE_MAP {
            6
        } else {
            d
        };
        let levels = levels.max(1) as u32;
        let samples = samples.max(1) as u32;
        if !samples.is_power_of_two()
            || samples > 64
            || levels > 32 - dimensions.into_iter().max()?.leading_zeros()
            || (samples != 1 && (volume || levels != 1))
        {
            warn("invalid sample or mip count");
            return None;
        }
        let (aspect, rest) = if format.depth() {
            (Aspect::DEPTH, Layout::DEPTH_STENCIL_READ_ONLY_OPTIMAL)
        } else {
            (Aspect::COLOR, Layout::SHADER_READ_ONLY_OPTIMAL)
        };
        let features = backend::format_features(format.raw);
        let mut usage = Usage::SAMPLED | Usage::TRANSFER_SRC | Usage::TRANSFER_DST;
        if format.depth() && features.contains(F::DEPTH_STENCIL_ATTACHMENT) {
            usage |= Usage::DEPTH_STENCIL_ATTACHMENT;
        } else if !format.depth() && features.contains(F::COLOR_ATTACHMENT) {
            usage |= Usage::COLOR_ATTACHMENT;
            if writable && !volume && samples == 1 && features.contains(F::STORAGE_IMAGE) {
                usage |= Usage::STORAGE;
            }
        }
        let mut info = vk::ImageCreateInfo::default()
            .image_type(if volume {
                vk::ImageType::TYPE_3D
            } else {
                vk::ImageType::TYPE_2D
            })
            .format(format.raw)
            .extent(vk::Extent3D {
                width: w,
                height: h,
                depth: dimensions[2],
            })
            .mip_levels(levels)
            .array_layers(layers)
            .samples(vk::SampleCountFlags::from_raw(samples))
            .tiling(vk::ImageTiling::OPTIMAL)
            .initial_layout(Layout::UNDEFINED)
            .usage(usage);
        if matches!(target, gl::TEXTURE_CUBE_MAP | gl::TEXTURE_CUBE_MAP_ARRAY)
            && layers % 6 == 0
            && w == h
        {
            info = info.flags(vk::ImageCreateFlags::CUBE_COMPATIBLE);
        }
        let allocation = unsafe { mem::image(backend::vk_backend_allocator(), &info) }
            .map_err(|e| {
                eprintln!(
                    "Vulkan image {w}x{h}x{d} format {} failed ({e})",
                    format.raw.as_raw()
                );
            })
            .ok()?;
        let mut storage = Self {
            image: vk::Image::from_raw(allocation.handle as u64),
            memory: allocation.memory,
            format,
            internal,
            dimensions,
            volume,
            levels,
            layers,
            samples,
            aspect,
            rest,
            bytes: 0,
            layouts: RefCell::new(vec![Layout::UNDEFINED; levels as usize * layers as usize]),
        };
        storage.bytes = (0..levels)
            .map(|level| format.size(storage.dimensions_at(level)) * layers as u64 * samples as u64)
            .sum();
        let all = storage.all();
        if !format.compressed() {
            storage.transition(all, Layout::TRANSFER_DST_OPTIMAL);
            backend::record_draw(|dev, _, cmd, _| unsafe {
                if format.depth() {
                    dev.cmd_clear_depth_stencil_image(
                        cmd,
                        storage.image,
                        Layout::TRANSFER_DST_OPTIMAL,
                        &vk::ClearDepthStencilValue::default(),
                        &[all],
                    );
                } else {
                    dev.cmd_clear_color_image(
                        cmd,
                        storage.image,
                        Layout::TRANSFER_DST_OPTIMAL,
                        &vk::ClearColorValue::default(),
                        &[all],
                    );
                }
            });
        }
        storage.transition(all, rest);
        Some(storage)
    }
}

#[derive(Default)]
pub(super) struct Texture {
    // Rust drops fields in declaration order. Retire the views before
    // this texture can release the final reference to the image.
    views: Views,
    target: u32,
    pub image: Option<Rc<Storage>>,
    pub level: u32,
    pub levels: u32,
    pub layer: u32,
    pub layers: u32,
    view_format: u32,
    buffer: u32,
}
#[derive(Default)]
struct Views {
    view: Cell<vk::ImageView>,
    attachments: RefCell<HashMap<(u32, u32), vk::ImageView>>,
    texels: Cell<Option<(vk::Buffer, vk::BufferView)>>,
}
impl Drop for Views {
    fn drop(&mut self) {
        // Queue all views before dropping the last storage reference.
        for (_, view) in self.attachments.get_mut().drain() {
            unsafe { backend::retire(backend::Release::View(view)) };
        }
        if self.view.get() != vk::ImageView::null() {
            unsafe { backend::retire(backend::Release::View(self.view.get())) };
        }
        if let Some((_, view)) = self.texels.take() {
            unsafe { backend::retire(backend::Release::BufferView(view)) };
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct ImageInfo {
    pub image: vk::Image,
    pub view: vk::ImageView,
    pub format: vk::Format,
    pub layout: Layout,
    pub size: [u32; 2],
    pub levels: u32,
    pub layers: u32,
    pub samples: u32,
}
const _: () = assert!(size_of::<ImageInfo>() == 48);

impl Texture {
    pub fn subresource(&self, level: i32, layer: i32) -> Option<(u32, u32)> {
        let (level, layer) = (level.max(0) as u32, layer.max(0) as u32);
        (level < self.levels && layer < self.layers)
            .then(|| (self.level + level, self.layer + layer))
    }
    fn subview(
        &self,
        target: u32,
        format: u32,
        level: u32,
        levels: u32,
        layer: u32,
        layers: u32,
    ) -> Option<Self> {
        let storage = self.image.as_ref()?;
        if levels == 0
            || layers == 0
            || level.checked_add(levels)? > self.levels
            || layer.checked_add(layers)? > self.layers
        {
            return None;
        }
        if format != storage.internal && Format::new(format).raw != storage.format.raw {
            warn("texture view format reinterpretation is unsupported");
        }
        Some(Self {
            target,
            image: Some(storage.clone()),
            level: self.level + level,
            levels,
            layer: self.layer + layer,
            layers,
            view_format: format,
            ..Default::default()
        })
    }
    fn kind(&self) -> vk::ImageViewType {
        use vk::ImageViewType as Kind;
        match self.target {
            gl::TEXTURE_2D_ARRAY => Kind::TYPE_2D_ARRAY,
            gl::TEXTURE_CUBE_MAP if self.layers == 6 => Kind::CUBE,
            gl::TEXTURE_CUBE_MAP_ARRAY if self.layers % 6 == 0 => Kind::CUBE_ARRAY,
            gl::TEXTURE_3D => Kind::TYPE_3D,
            _ if self.layers > 1 => Kind::TYPE_2D_ARRAY,
            _ => Kind::TYPE_2D,
        }
    }
    fn make_view(s: &Storage, range: Subrange, kind: vk::ImageViewType) -> Option<vk::ImageView> {
        let info = vk::ImageViewCreateInfo::default()
            .image(s.image)
            .format(s.format.raw)
            .view_type(kind)
            .subresource_range(range);
        backend::with_device(|dev, _, _| unsafe { dev.create_image_view(&info, None) }).ok()
    }
    pub fn level_view(&self, s: &Storage, level: u32, layer: u32) -> Option<vk::ImageView> {
        if let Some(v) = self.views.attachments.borrow().get(&(level, layer)) {
            return Some(*v);
        }
        if s.volume {
            return None;
        }
        let view = Self::make_view(s, s.range(level, 1, layer, 1), vk::ImageViewType::TYPE_2D)?;
        self.views
            .attachments
            .borrow_mut()
            .insert((level, layer), view);
        Some(view)
    }
    fn info(&self, s: &Storage, layout: Option<Layout>) -> Option<ImageInfo> {
        let view = if layout.is_some() {
            self.level_view(s, self.level, self.layer)?
        } else {
            let view = self.views.view.get();
            if view != vk::ImageView::null() {
                view
            } else {
                let view = Self::make_view(
                    s,
                    s.range(self.level, self.levels, self.layer, self.layers),
                    self.kind(),
                )?;
                self.views.view.set(view);
                view
            }
        };
        let [width, height, _] = s.dimensions_at(self.level);
        Some(ImageInfo {
            image: s.image,
            view,
            format: s.format.raw,
            layout: layout.unwrap_or(s.rest),
            size: [width, height],
            levels: if layout.is_some() { 1 } else { self.levels },
            layers: if layout.is_some() { 1 } else { self.layers },
            samples: s.samples,
        })
    }
    fn texels(&self) -> Option<vk::BufferView> {
        if self.target != gl::TEXTURE_BUFFER {
            return None;
        }
        let (buffer, bytes) = buffers::lookup(self.buffer)?;
        if let Some((owner, view)) = self.views.texels.get()
            && owner == buffer
        {
            return Some(view);
        }
        if let Some((_, old)) = self.views.texels.take() {
            unsafe { backend::retire(backend::Release::BufferView(old)) };
        }
        let format = Format::new(self.view_format);
        let stride = u64::from(format.stride.max(1));
        if format.raw == vk::Format::UNDEFINED || bytes < stride {
            return None;
        }
        let view = backend::with_device(|dev, p, _| {
            let range = (bytes / stride).min(p.limits.max_texel_buffer_elements as u64) * stride;
            let info = vk::BufferViewCreateInfo::default()
                .buffer(buffer)
                .format(format.raw)
                .range(range);
            unsafe { dev.create_buffer_view(&info, None) }
        })
        .ok()?;
        self.views.texels.set(Some((buffer, view)));
        Some(view)
    }
}

pub(super) fn with_image<T>(
    name: u32,
    apply: impl FnOnce(&Texture, &Storage) -> Option<T>,
) -> Option<T> {
    TEXTURES.with_borrow(|table| {
        let t = table.get(&name)?;
        apply(t, t.image.as_deref()?)
    })
}
pub(in crate::graphics::vulkan) fn image(id: u32) -> Option<ImageInfo> {
    with_image(id, |t, s| t.info(s, None))
}
pub(in crate::graphics::vulkan) fn texel_buffer(id: u32) -> Option<vk::BufferView> {
    TEXTURES.with_borrow(|table| table.get(&id)?.texels())
}
pub(crate) fn vkgl_create_texture(target: u32) -> u32 {
    #[cfg(windows)]
    if crate::globals::direct3d() {
        let id = next_render_id();
        dx::dx_texture(id, target);
        return id;
    }
    create(
        &TEXTURES,
        Texture {
            target,
            ..Default::default()
        },
    )
}
pub(crate) fn vkgl_delete_texture(id: u32) {
    #[cfg(windows)]
    if crate::globals::direct3d() {
        return dx::dx_texture_delete(id);
    }
    if id != 0 && backend::ready() && vk_draw::attached(id) {
        vk_draw::end_pass();
    }
    delete(&TEXTURES, id);
}
pub(crate) fn vkgl_is_texture(texture: u32) -> u8 {
    #[cfg(windows)]
    if crate::globals::direct3d() {
        return u8::from(dx::dx_is_texture(texture));
    }
    u8::from(TEXTURES.with_borrow(|t| t.contains_key(&texture)))
}

fn install(id: u32, texture: Texture) {
    if vk_draw::attached(id) {
        vk_draw::end_pass();
    }
    TEXTURES.with_borrow_mut(|table| {
        if let Some(t) = table.get_mut(&id) {
            *t = texture;
        }
    });
}

fn allocate(
    id: u32,
    default_target: u32,
    levels: i32,
    format: u32,
    dimensions: [i32; 3],
    samples: i32,
) {
    let writable = NEXT_WRITABLE.take();
    #[cfg(windows)]
    if crate::globals::direct3d() {
        if levels > 0 && dimensions.iter().all(|&d| d > 0) {
            let [w, h, d] = dimensions.map(|v| v as u32);
            dx::dx_storage(
                id,
                levels as u32,
                format,
                w,
                h,
                d,
                samples.max(1) as u32,
                writable,
            );
        }
        return;
    }
    let Some(target) = TEXTURES.with_borrow(|t| t.get(&id).map(|t| t.target)) else {
        return;
    };
    let target = if target == 0 { default_target } else { target };
    vk_draw::end_pass();
    let Some(image) = Storage::new(target, format, levels, dimensions, samples, writable) else {
        return;
    };
    install(
        id,
        Texture {
            target,
            levels: image.levels,
            layers: image.layers,
            image: Some(Rc::new(image)),
            ..Default::default()
        },
    );
}
pub(crate) fn vkgl_texture_storage2_d(id: u32, levels: i32, format: u32, width: i32, height: i32) {
    allocate(id, gl::TEXTURE_2D, levels, format, [width, height, 1], 1);
}
pub(crate) fn vkgl_texture_storage3_d(
    id: u32,
    levels: i32,
    format: u32,
    width: i32,
    height: i32,
    depth: i32,
) {
    allocate(
        id,
        gl::TEXTURE_2D_ARRAY,
        levels,
        format,
        [width, height, depth],
        1,
    );
}
pub(crate) fn vkgl_texture_storage2_d_multisample(
    id: u32,
    samples: i32,
    format: u32,
    width: i32,
    height: i32,
    _: u8,
) {
    allocate(
        id,
        gl::TEXTURE_2D_MULTISAMPLE,
        1,
        format,
        [width, height, 1],
        samples,
    );
}
pub(crate) fn vkgl_texture_view(
    id: u32,
    target: u32,
    original: u32,
    internal: u32,
    level: u32,
    levels: u32,
    layer: u32,
    layers: u32,
) {
    #[cfg(windows)]
    if crate::globals::direct3d() {
        return dx::dx_view(id, target, original, internal, level, levels, layer, layers);
    }
    let view = with_image(original, |t, _| {
        t.subview(target, internal, level, levels, layer, layers)
    });
    if let Some(view) = view {
        install(id, view);
    } else {
        warn("texture view outside the original image");
    }
}
pub(crate) fn vkgl_texture_buffer(id: u32, format: u32, buffer: u32) {
    #[cfg(windows)]
    if crate::globals::direct3d() {
        return dx::dx_texture_buffer(id, format, buffer);
    }
    install(
        id,
        Texture {
            target: gl::TEXTURE_BUFFER,
            buffer,
            view_format: format,
            ..Default::default()
        },
    );
}

pub(crate) unsafe fn vkgl_get_texture_level_parameteriv(id: u32, level: i32, pname: u32, out: Ptr) {
    #[cfg(windows)]
    if crate::globals::direct3d() {
        if !out.is_null() {
            unsafe {
                out.cast::<i32>()
                    .write_unaligned(dx::dx_level(id, level as u32, pname) as i32)
            }
        }
        return;
    }
    let value = with_image(id, |t, s| {
        let (mip, _) = t.subresource(level, 0)?;
        let size = s.dimensions_at(mip);
        Some(match pname {
            gl::TEXTURE_WIDTH => size[0],
            gl::TEXTURE_HEIGHT => size[1],
            gl::TEXTURE_DEPTH => {
                if s.volume {
                    size[2]
                } else {
                    t.layers
                }
            }
            gl::TEXTURE_INTERNAL_FORMAT => {
                if t.view_format == 0 {
                    s.internal
                } else {
                    t.view_format
                }
            }
            gl::TEXTURE_COMPRESSED => u32::from(s.format.compressed()),
            gl::TEXTURE_COMPRESSED_IMAGE_SIZE => s.format.size(size) as u32,
            gl::TEXTURE_SAMPLES => s.samples,
            _ => {
                warn("unknown texture level parameter");
                0
            }
        })
    })
    .unwrap_or_default();
    if !out.is_null() {
        unsafe { out.cast::<i32>().write_unaligned(value as i32) };
    }
}

pub(crate) struct AttachmentView {
    pub view: vk::ImageView,
    pub layout: Layout,
    pub width: u32,
    pub height: u32,
    pub samples: u32,
    pub format: u32,
}

pub(crate) fn begin_attachment(
    texture: u32,
    level: i32,
    layer: i32,
    read_only: bool,
) -> Option<AttachmentView> {
    with_image(texture, |t, s| {
        let (l, a) = t.subresource(level, layer)?;
        let view = t.level_view(s, l, a)?;
        let layout = if read_only && s.format.depth() {
            s.rest
        } else {
            s.attachment()
        };
        s.transition(s.range(l, 1, a, 1), layout);
        let [width, height, _] = s.dimensions_at(l);
        Some(AttachmentView {
            view,
            layout,
            width,
            height,
            samples: s.samples,
            format: s.format.raw.as_raw() as u32,
        })
    })
}

pub(crate) fn end_attachment(texture: u32, level: i32, layer: i32) {
    with_image(texture, |t, s| {
        let (l, a) = t.subresource(level, layer)?;
        s.transition(s.range(l, 1, a, 1), s.rest);
        Some(())
    });
}

pub(in crate::graphics::vulkan) fn external(
    texture: u32,
    layout: Layout,
    whole: bool,
) -> Option<ImageInfo> {
    vk_draw::end_pass();
    with_image(texture, |t, s| {
        let view = t.info(s, Some(layout))?;
        s.transition(
            if whole {
                s.all()
            } else {
                s.range(t.level, 1, t.layer, 1)
            },
            layout,
        );
        Some(view)
    })
}
pub(crate) fn vkgl_end_external(texture: u32, whole: bool) {
    vk_draw::end_pass();
    with_image(texture, |t, s| {
        s.transition(
            if whole {
                s.all()
            } else {
                s.range(t.level, 1, t.layer, 1)
            },
            s.rest,
        );
        Some(())
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn detached_views_hold_storage_and_respect_limits() {
        let image = Rc::new(Storage {
            image: vk::Image::null(),
            memory: NULL,
            format: Format::default(),
            internal: gl::RGBA8,
            dimensions: [64, 64, 1],
            volume: false,
            levels: 6,
            layers: 12,
            samples: 1,
            aspect: Aspect::COLOR,
            rest: Layout::SHADER_READ_ONLY_OPTIMAL,
            bytes: 0,
            layouts: RefCell::default(),
        });
        let weak = Rc::downgrade(&image);
        let original = Texture {
            image: Some(image),
            levels: 6,
            layers: 12,
            ..Default::default()
        };
        let view = original
            .subview(gl::TEXTURE_CUBE_MAP, gl::RGBA8, 2, 3, 6, 6)
            .unwrap();
        drop(original);
        assert!(weak.upgrade().is_some());
        assert_eq!(view.subresource(0, -1), Some((2, 6)));
        assert_eq!(view.subresource(2, 5), Some((4, 11)));
        assert_eq!(view.subresource(3, 0), None);
        assert_eq!(view.subresource(0, 6), None);
        assert!(
            view.subview(gl::TEXTURE_2D, gl::RGBA8, u32::MAX, 3, 0, 1)
                .is_none()
        );
        drop(view);
        assert!(weak.upgrade().is_none());
    }
}
