// Copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
//! Materialize descriptor resources first, then borrow them for a single
//! push. Common programs use only stack storage. A larger shader can spill
//! without invalidating a pointer in a previously prepared descriptor.
use super::super::vk_programs::Binding;
use super::*;
use ash::vk;
use smallvec::SmallVec;

pub(super) use super::super::vk_rt::DrawScene as Scene;

enum Resource<'a> {
    Image(vk::DescriptorImageInfo),
    Buffer(vk::DescriptorBufferInfo),
    Texel(vk::BufferView),
    Scene(vk::WriteDescriptorSetAccelerationStructureKHR<'a>),
}

pub(super) struct Descriptors<'a> {
    slots: SmallVec<[Resource<'a>; 16]>,
    pub reads_depth: bool,
}

impl Scene {
    pub(super) fn resolve(needed: bool) -> Option<Self> {
        if !needed {
            return Some(Self::default());
        }
        super::super::vk_rt::draw_scene().or_else(|| {
            warning("a draw that traces rays with no scene traced");
            None
        })
    }
}

fn target_depth() -> vk::Image {
    let id = pass::depth_texture();
    gpu::image(id).map_or(vk::Image::null(), |i| i.image)
}
pub(super) unsafe fn unit(textures: Ptr, b: &Binding, kind: u32) -> (u32, u32) {
    let (mut tex, mut sampler) = (0u32, 0u32);
    unsafe {
        ffi::textures_unit_binding(
            textures,
            b.unit as i32,
            kind,
            (&raw mut tex).cast(),
            (&raw mut sampler).cast(),
        );
    }
    (tex, sampler)
}

fn uniform(b: &Binding, max: u64) -> vk::DescriptorBufferInfo {
    let fallback::Uniform {
        name,
        offset,
        range,
    } = fallback::uniform(b.unit as u32);
    let Some((buffer, size)) = gpu::lookup(name).filter(|(_, size)| offset < *size) else {
        return vk::DescriptorBufferInfo {
            buffer: buffer_handle(fallback::get().uniform),
            offset: 0,
            range: u64::from(b.bytes).clamp(16, 65536).min(max),
        };
    };
    vk::DescriptorBufferInfo {
        buffer,
        offset,
        range: range.max(u64::from(b.bytes)).min(size - offset).min(max),
    }
}

unsafe fn texel(textures: Ptr, b: &Binding) -> vk::BufferView {
    let (tex, _) = unsafe { unit(textures, b, K_UNIT_BUFFER) };
    gpu::texel_buffer(tex)
        .or_else(|| {
            let f = fallback::get();
            gpu::texel_buffer(if b.integer { f.integer } else { f.float })
        })
        .unwrap_or_default()
}

fn sampler_kind(b: &Binding) -> (u32, u32) {
    let f = fallback::get();
    match vk::ImageViewType::from_raw(b.view as i32) {
        vk::ImageViewType::CUBE => (K_UNIT_CUBE, f.cube),
        vk::ImageViewType::TYPE_2D_ARRAY => (K_UNIT2_D_ARRAY, f.array),
        vk::ImageViewType::TYPE_3D => (K_UNIT3_D, f.volume),
        vk::ImageViewType::CUBE_ARRAY => (K_UNIT_CUBE_ARRAY, f.cube_array),
        _ => (
            if b.multisample {
                K_UNIT2_D_MULTISAMPLE
            } else {
                K_UNIT2_D
            },
            if b.depth { f.depth } else { f.flat },
        ),
    }
}

fn log_fallback(info: &Info, b: &Binding, id: u32) {
    thread_local! {
        static DEBUG:bool=std::env::var_os("OGMP_VK_DEBUG_STANDINS").is_some();
        static LOGGED:std::cell::RefCell<std::collections::BTreeSet<(u64,u32)>>=const{std::cell::RefCell::new(std::collections::BTreeSet::new())};
    }
    if DEBUG.with(|enabled| *enabled)
        && LOGGED.with_borrow_mut(|logged| logged.insert((info.program.id, b.unit)))
    {
        crate::logging::Line::new(INFO, b"__", b"vk_draw.rs", line!() as i32)
            .bytes(
                format!(
                    "Vulkan stand-in: {} unit {} view {} texture {id}",
                    String::from_utf8_lossy(&info.name),
                    b.unit,
                    b.view
                )
                .as_bytes(),
            )
            .newline();
    }
}

impl<'a> Descriptors<'a> {
    unsafe fn sampled(
        &mut self,
        info: &Info,
        textures: Ptr,
        b: &Binding,
        depth: vk::Image,
    ) -> Option<vk::DescriptorImageInfo> {
        unsafe {
            let (kind, fallback) = sampler_kind(b);
            let (tex, mut smp) = unit(textures, b, kind);
            let bound = gpu::image(tex).filter(|i| {
                !b.depth || i.layout == vk::ImageLayout::DEPTH_STENCIL_READ_ONLY_OPTIMAL
            });
            let image = if let Some(i) = bound {
                self.reads_depth |= b.used && depth != vk::Image::null() && i.image == depth;
                i
            } else {
                if b.multisample {
                    warning("a multisample sampler with nothing bound (no stand-in)");
                    return None;
                }
                log_fallback(info, b, tex);
                smp = 0;
                gpu::image(fallback)?
            };
            let mut sampler = gpu::sampler(smp);
            if sampler == vk::Sampler::null() {
                let f = fallback::get();
                sampler = gpu::sampler(if b.depth { f.compare } else { f.sampler });
            }
            Some(vk::DescriptorImageInfo {
                sampler,
                image_view: image.view,
                image_layout: image.layout,
            })
        }
    }
    pub(super) unsafe fn collect(info: &Info, scene: &'a Scene) -> Option<Self> {
        use vk::DescriptorType as Ty;
        let mut descriptors = Self {
            slots: SmallVec::with_capacity(info.bindings.len()),
            reads_depth: false,
        };
        if info.bindings.is_empty() {
            return Some(descriptors);
        }
        unsafe {
            let textures = ffi::textures_instance();
            let max = backend::uniform_limit();
            let depth = target_depth();
            for b in &info.bindings {
                let slot = match Ty::from_raw(b.ty as i32) {
                    Ty::ACCELERATION_STRUCTURE_KHR => Resource::Scene(
                        vk::WriteDescriptorSetAccelerationStructureKHR::default()
                            .acceleration_structures(std::slice::from_ref(&scene.tlas)),
                    ),
                    Ty::STORAGE_BUFFER => Resource::Buffer(vk::DescriptorBufferInfo {
                        buffer: scene.materials,
                        offset: 0,
                        range: vk::WHOLE_SIZE,
                    }),
                    Ty::UNIFORM_BUFFER => Resource::Buffer(uniform(b, max)),
                    Ty::UNIFORM_TEXEL_BUFFER => Resource::Texel(texel(textures, b)),
                    _ => Resource::Image(descriptors.sampled(info, textures, b, depth)?),
                };
                descriptors.slots.push(slot);
            }
        }
        Some(descriptors)
    }

    pub(super) unsafe fn push(
        &mut self,
        api: &ash::khr::push_descriptor::Device,
        cmd: vk::CommandBuffer,
        info: &Info,
    ) {
        if self.slots.is_empty() {
            return;
        }
        let mut writes: SmallVec<[vk::WriteDescriptorSet<'_>; 16]> =
            SmallVec::with_capacity(self.slots.len());
        for (b, slot) in info.bindings.iter().zip(&mut self.slots) {
            let write = vk::WriteDescriptorSet::default()
                .dst_binding(b.binding)
                .descriptor_type(vk::DescriptorType::from_raw(b.ty as i32));
            let write = match slot {
                Resource::Buffer(buffer) => write.buffer_info(std::slice::from_ref(buffer)),
                Resource::Image(image) => write.image_info(std::slice::from_ref(image)),
                Resource::Texel(texel) => write.texel_buffer_view(std::slice::from_ref(texel)),
                Resource::Scene(scene) => write.descriptor_count(1).push_next(scene),
            };
            writes.push(write);
        }
        unsafe {
            api.cmd_push_descriptor_set(
                cmd,
                vk::PipelineBindPoint::GRAPHICS,
                info.program.layout,
                0,
                &writes,
            );
        }
    }
}
