// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
//! A pipeline and its descriptor layouts are built together. All handles
//! acquired before a shader or allocation failure are owned by the same
//! device and released by the normal shutdown path.
use super::{device::Context, vk, vk_compile};
use std::ffi::{CStr, CString};
use vk::{DescriptorType as Kind, ShaderStageFlags as Shader};

pub(super) const TEXTURES: u32 = 4096;
const IMAGE: Kind = Kind::STORAGE_IMAGE;
const SAMPLE: Kind = Kind::COMBINED_IMAGE_SAMPLER;
const BUFFER: Kind = Kind::STORAGE_BUFFER;
const ACCEL: Kind = Kind::ACCELERATION_STRUCTURE_KHR;
const DEPTH: [&str; 2] = ["", "MSAA_DEPTH"];

fn source(name: &str) -> Option<String> {
    let file = CString::new(format!("Data/GLSL/{name}.comp")).ok()?;
    let mut path = [0u8; 1024];
    // Use the game's mod-aware data search, just like the raster shaders.
    let result = unsafe {
        crate::calls::find_file_path_3_with_required(
            file.as_ptr().cast_mut().cast(),
            path.as_mut_ptr(),
            path.len() as i32,
            1 | 4,
            false,
        )
    };
    if result < 0 {
        return None;
    }
    let path = CStr::from_bytes_until_nul(&path).ok()?.to_str().ok()?;
    std::fs::read_to_string(path).ok()
}
fn shader(src: &str, variant: &str) -> Option<CString> {
    let mut text = src.to_string();
    if !variant.is_empty() {
        let start = text.find("#version")?;
        let end = start + text[start..].find('\n')? + 1;
        text.insert_str(end, &format!("#define {variant} 1\n"));
    }
    CString::new(text).ok()
}

#[derive(Clone, Copy)]
pub(super) struct Pass<const N: usize = 1> {
    pub layout: vk::PipelineLayout,
    pub pipelines: [vk::Pipeline; N],
}

pub(super) struct Resources {
    dev: ash::Device,
    layouts: Vec<vk::PipelineLayout>,
    shaders: Vec<vk::Pipeline>,
    bindings: Vec<vk::DescriptorSetLayout>,
    samplers: Vec<vk::Sampler>,
    pool: Option<vk::DescriptorPool>,
}

impl Drop for Resources {
    fn drop(&mut self) {
        // Called only on failed init (no submissions) or after device idle.
        unsafe {
            for p in self.shaders.drain(..) {
                self.dev.destroy_pipeline(p, None)
            }
            for p in self.layouts.drain(..) {
                self.dev.destroy_pipeline_layout(p, None)
            }
            if let Some(p) = self.pool.take() {
                self.dev.destroy_descriptor_pool(p, None)
            }
            for d in self.bindings.drain(..) {
                self.dev.destroy_descriptor_set_layout(d, None)
            }
            for s in self.samplers.drain(..) {
                self.dev.destroy_sampler(s, None)
            }
        }
    }
}
impl Resources {
    fn new(ctx: &Context) -> Self {
        Self {
            dev: ctx.device.clone(),
            layouts: vec![],
            shaders: vec![],
            bindings: vec![],
            samplers: vec![],
            pool: None,
        }
    }
    fn sampler(
        &mut self,
        mode: vk::SamplerAddressMode,
        filter: vk::Filter,
        mipmap: vk::SamplerMipmapMode,
    ) -> Option<vk::Sampler> {
        let desc = vk::SamplerCreateInfo::default()
            .min_filter(filter)
            .mag_filter(filter)
            .mipmap_mode(mipmap)
            .address_mode_u(mode)
            .address_mode_v(mode)
            .address_mode_w(mode)
            .max_lod(if filter == vk::Filter::NEAREST {
                0.0
            } else {
                vk::LOD_CLAMP_NONE
            });
        let sampler = unsafe { self.dev.create_sampler(&desc, None) }.ok()?;
        self.samplers.push(sampler);
        Some(sampler)
    }
    fn bindless(&mut self) -> Option<(vk::DescriptorSetLayout, vk::DescriptorSet)> {
        use vk::DescriptorBindingFlags as Flag;
        let flags =
            [Flag::PARTIALLY_BOUND | Flag::UPDATE_AFTER_BIND | Flag::UPDATE_UNUSED_WHILE_PENDING];
        let mut extra =
            vk::DescriptorSetLayoutBindingFlagsCreateInfo::default().binding_flags(&flags);
        let bindings = [vk::DescriptorSetLayoutBinding::default()
            .descriptor_type(SAMPLE)
            .descriptor_count(TEXTURES)
            .stage_flags(Shader::COMPUTE | Shader::FRAGMENT)];
        let layout_info = vk::DescriptorSetLayoutCreateInfo::default()
            .flags(vk::DescriptorSetLayoutCreateFlags::UPDATE_AFTER_BIND_POOL)
            .bindings(&bindings)
            .push_next(&mut extra);
        let layout = unsafe { self.dev.create_descriptor_set_layout(&layout_info, None) }.ok()?;
        self.bindings.push(layout);
        let sizes = [vk::DescriptorPoolSize {
            ty: SAMPLE,
            descriptor_count: TEXTURES,
        }];
        let pool = unsafe {
            self.dev.create_descriptor_pool(
                &vk::DescriptorPoolCreateInfo::default()
                    .flags(vk::DescriptorPoolCreateFlags::UPDATE_AFTER_BIND)
                    .max_sets(1)
                    .pool_sizes(&sizes),
                None,
            )
        }
        .ok()?;
        self.pool = Some(pool);
        let sets = [layout];
        let info = vk::DescriptorSetAllocateInfo::default()
            .descriptor_pool(pool)
            .set_layouts(&sets);
        let set = unsafe { self.dev.allocate_descriptor_sets(&info) }.ok()?[0];
        Some((layout, set))
    }
    fn layout(
        &mut self,
        kinds: &[Kind],
        textures: Option<vk::DescriptorSetLayout>,
        bytes: usize,
    ) -> Option<vk::PipelineLayout> {
        let mut sets = vec![];
        if !kinds.is_empty() {
            let bindings: Vec<_> = kinds
                .iter()
                .enumerate()
                .map(|(i, &ty)| {
                    vk::DescriptorSetLayoutBinding::default()
                        .binding(i as u32)
                        .descriptor_count(1)
                        .stage_flags(Shader::COMPUTE)
                        .descriptor_type(ty)
                })
                .collect();
            let info = vk::DescriptorSetLayoutCreateInfo::default()
                .bindings(&bindings)
                .flags(vk::DescriptorSetLayoutCreateFlags::PUSH_DESCRIPTOR_KHR);
            let set = unsafe { self.dev.create_descriptor_set_layout(&info, None) }.ok()?;
            self.bindings.push(set);
            sets.push(set);
        }
        sets.extend(textures);
        let ranges = [vk::PushConstantRange::default()
            .stage_flags(Shader::COMPUTE)
            .size(bytes as u32)];
        let layout = unsafe {
            self.dev.create_pipeline_layout(
                &vk::PipelineLayoutCreateInfo::default()
                    .set_layouts(&sets)
                    .push_constant_ranges(&ranges),
                None,
            )
        }
        .ok()?;
        self.layouts.push(layout);
        Some(layout)
    }
    fn compile(
        &mut self,
        layout: vk::PipelineLayout,
        name: &str,
        variant: &str,
        source: &str,
    ) -> Option<vk::Pipeline> {
        let spirv = vk_compile::compile_compute(&shader(source, variant)?)
            .map_err(|e| {
                report!(16, "Ray tracing: {name} {variant} compile failed: {e}");
            })
            .ok()?;
        let module = unsafe {
            self.dev
                .create_shader_module(&vk::ShaderModuleCreateInfo::default().code(&spirv), None)
        }
        .ok()?;
        let stage = vk::PipelineShaderStageCreateInfo::default()
            .stage(Shader::COMPUTE)
            .module(module)
            .name(c"main");
        let info = vk::ComputePipelineCreateInfo::default()
            .layout(layout)
            .stage(stage);
        let result = unsafe {
            self.dev
                .create_compute_pipelines(vk::PipelineCache::null(), &[info], None)
        };
        unsafe { self.dev.destroy_shader_module(module, None) };
        match result {
            Ok(output) => {
                self.shaders.push(output[0]);
                Some(output[0])
            }
            Err((partial, error)) => {
                self.shaders
                    .extend(partial.into_iter().filter(|p| *p != vk::Pipeline::null()));
                report!(16, "Ray tracing: cannot create {name} {variant}: {error}");
                None
            }
        }
    }
    fn pass<P, const N: usize>(
        &mut self,
        name: &str,
        variants: [&str; N],
        bindings: &[Kind],
        textures: Option<vk::DescriptorSetLayout>,
    ) -> Option<Pass<N>> {
        let source = source(name)?;
        let layout = self.layout(bindings, textures, size_of::<P>())?;
        let mut pipelines = [vk::Pipeline::null(); N];
        for (out, variant) in pipelines.iter_mut().zip(variants) {
            *out = self.compile(layout, name, variant, &source)?;
        }
        Some(Pass { layout, pipelines })
    }
}

pub(super) struct Programs {
    resources: Resources,
    pub texture_layout: vk::DescriptorSetLayout,
    pub textures: vk::DescriptorSet,
    pub sampler: vk::Sampler,
    pub depth: vk::Sampler,
    pub shadow: Pass<2>,
    pub denoise: Pass<2>,
    pub plant: Option<Pass>,
    pub skin: Option<Pass>,
    nrd: Option<Option<[Pass; 2]>>,
}

pub(super) struct GiPasses {
    pub trace: Pass<2>,
    pub cache: Pass,
    pub sky: vk::Sampler,
    pub filter: Option<vk::Pipeline>,
}
impl Programs {
    pub fn new(ctx: &Context) -> Option<Self> {
        use super::{
            dynamic::{PlantPush, SkinPush},
            lighting::{FilterPush, ShadowPush},
        };
        let mut resources = Resources::new(ctx);
        let (texture_layout, textures) = resources.bindless()?;
        let sampler = resources.sampler(
            vk::SamplerAddressMode::REPEAT,
            vk::Filter::LINEAR,
            vk::SamplerMipmapMode::NEAREST,
        )?;
        let depth = resources.sampler(
            vk::SamplerAddressMode::CLAMP_TO_EDGE,
            vk::Filter::NEAREST,
            vk::SamplerMipmapMode::NEAREST,
        )?;
        let shadow = resources.pass::<ShadowPush, 2>(
            "rt_shadow",
            DEPTH,
            &[ACCEL, SAMPLE, IMAGE, BUFFER, IMAGE, BUFFER],
            Some(texture_layout),
        )?;
        let skin = resources.pass::<SkinPush, 1>("rt_skin", [""], &[], None);
        if skin.is_none() {
            report!(
                8,
                "Ray tracing: no rt_skin.comp, omitting animated characters"
            )
        }
        let plant = resources.pass::<PlantPush, 1>("rt_plant", [""], &[], None);
        if plant.is_none() {
            report!(8, "Ray tracing: no rt_plant.comp, using static plants")
        }
        let denoise = resources.pass::<FilterPush, 2>(
            "rt_denoise",
            ["TEMPORAL", "SPATIAL"],
            &[IMAGE; 6],
            None,
        )?;
        Some(Self {
            resources,
            texture_layout,
            textures,
            sampler,
            depth,
            shadow,
            denoise,
            plant,
            skin,
            nrd: None,
        })
    }
    pub fn nrd(&mut self) -> Option<[Pass; 2]> {
        *self.nrd.get_or_insert_with(|| {
            Some([
                self.resources.pass::<super::lighting::NrdPush, 1>(
                    "rt_nrd",
                    ["PREPARE"],
                    &[IMAGE; 9],
                    None,
                )?,
                self.resources
                    .pass::<[u32; 4], 1>("rt_nrd", ["COMPOSITE"], &[IMAGE; 5], None)?,
            ])
        })
    }
    pub fn gi(&mut self) -> Option<GiPasses> {
        let r = &mut self.resources;
        let trace = r.pass::<super::gi::GiPush, 2>(
            "rt_gi",
            DEPTH,
            &[
                ACCEL, SAMPLE, BUFFER, BUFFER, SAMPLE, IMAGE, BUFFER, BUFFER, BUFFER, IMAGE, BUFFER,
            ],
            Some(self.texture_layout),
        )?;
        let cache = r.pass::<[u32; 4], 1>("rt_cache", [""], &[BUFFER; 4], None)?;
        let sky = r.sampler(
            vk::SamplerAddressMode::CLAMP_TO_EDGE,
            vk::Filter::LINEAR,
            vk::SamplerMipmapMode::LINEAR,
        )?;
        let filter = source("rt_gi_denoise")
            .and_then(|src| r.compile(self.denoise.layout, "rt_gi_denoise", "", &src));
        Some(GiPasses {
            trace,
            cache,
            sky,
            filter,
        })
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn variants_keep_glsl_version_first() {
        let code = "// hello\n#version 460\nvoid main() {}";
        assert_eq!(super::shader(code, "").unwrap().to_str().unwrap(), code);
        assert_eq!(
            super::shader(code, "MSAA_DEPTH").unwrap().to_str().unwrap(),
            "// hello\n#version 460\n#define MSAA_DEPTH 1\nvoid main() {}"
        );
    }
}
