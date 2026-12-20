//! Vulkan program state is owned by the render thread. Pipeline workers
//! share just the immutable module handles and vertex input description.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
mod reflect;
use super::{vk_backend as backend, vk_draw, vk_mem_alloc, vk_rt};
use crate::{OnceValue, Ptr, text};
use ash::vk;
pub(super) use reflect::Binding;
use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
    ffi::CStr,
    rc::Rc,
    sync::Arc,
};

#[derive(Default)]
pub(super) struct Program {
    pub id: u64,
    pub inputs: Vec<(u32, vk::Format)>,
    pub stages: Vec<(vk::ShaderStageFlags, vk::ShaderModule)>,
    pub tessellation: bool,
    pub layout: vk::PipelineLayout,
}

// Independent of the GL compatibility object used by Shaders.
#[derive(Default)]
pub(super) struct Info {
    pub name: Vec<u8>,
    pub flags: u32,
    pub program: Arc<Program>,
    pub bindings: Vec<Binding>,
    pub outputs: u32,
    pub traces: bool,
    pub needs_scene: bool,
    set: vk::DescriptorSetLayout,
    blocks: Vec<Block>,
}

struct Block {
    name: String,
    bytes: u32,
    unit: u32,
    members: Vec<(String, u32)>,
}

impl Info {
    fn finish(&mut self, layout: reflect::Layout) {
        let program = Arc::get_mut(&mut self.program).expect("unpublished Vulkan program");
        program.inputs = layout
            .inputs
            .into_values()
            .map(|(loc, fmt)| (loc, vk::Format::from_raw(fmt as i32)))
            .collect();
        program.tessellation = layout.tessellation;
        self.outputs = layout.colors;
        self.traces = layout.traces;
        self.bindings = layout.bindings.into_values().map(|(b, _)| b).collect();
        self.needs_scene = self.traces
            || self.bindings.iter().any(|b| {
                matches!(
                    vk::DescriptorType::from_raw(b.ty as i32),
                    vk::DescriptorType::ACCELERATION_STRUCTURE_KHR
                        | vk::DescriptorType::STORAGE_BUFFER
                )
            });
        for (unit, block) in layout.blocks {
            let mut members = Vec::with_capacity(block.members.len() * 2);
            for (name, m) in block.members {
                let suffix = if block.arrays.contains(&name) {
                    "[0]"
                } else {
                    ""
                };
                members.push((format!("{name}{suffix}"), m.offset));
                members.push((format!("{}.{name}{suffix}", block.name), m.offset));
            }
            self.blocks.push(Block {
                name: block.name,
                bytes: block.bytes,
                unit,
                members,
            });
        }
    }

    fn member_index(&self, name: &[u8]) -> i32 {
        // The default block at unit 3 is handled by the uniform shadow.
        for (b, block) in self.blocks.iter().enumerate() {
            if block.unit != 3
                && let Some(m) = block.members.iter().position(|(s, _)| s.as_bytes() == name)
            {
                return (b * 4096 + m) as i32;
            }
        }
        -1
    }

    fn member_offset(&self, index: i32) -> i32 {
        let Ok(i) = usize::try_from(index) else {
            return -1;
        };
        self.blocks
            .get(i / 4096)
            .and_then(|b| b.members.get(i % 4096))
            .map_or(-1, |(_, x)| *x as i32)
    }

    /// Called after the final recording using this layout has completed.
    unsafe fn release(&self) {
        unsafe {
            let device = vk_mem_alloc::device(backend::vk_backend_allocator());
            for &(_, shader) in &self.program.stages {
                device.destroy_shader_module(shader, None);
            }
            device.destroy_pipeline_layout(self.program.layout, None);
            device.destroy_descriptor_set_layout(self.set, None);
        }
    }
}

thread_local! {
    static PROGRAMS: RefCell<BTreeMap<u32,Rc<Info>>> = const {RefCell::new(BTreeMap::new())};
    static NEXT_ID: Cell<u64> = const {Cell::new(1)};
}

pub(super) fn get(name: u32) -> Option<Rc<Info>> {
    PROGRAMS.with_borrow(|table| table.get(&name).cloned())
}
pub(super) fn for_each(mut visit: impl FnMut(&Info)) {
    PROGRAMS.with_borrow(|table| {
        for info in table.values() {
            visit(info);
        }
    });
}

pub(crate) unsafe extern "C" fn vk_programs_destroy_all() {
    let programs = PROGRAMS.with_borrow_mut(std::mem::take);
    if !programs.is_empty() {
        unsafe {
            vk_draw::stop_warm();
            backend::defer(move || {
                for info in programs.into_values() {
                    info.release();
                }
            });
        }
    }
}
pub(crate) unsafe fn vk_programs_destroy(name: u32) {
    if let Some(old) = PROGRAMS.with_borrow_mut(|table| table.remove(&name)) {
        unsafe {
            vk_draw::stop_warm();
            backend::defer(move || old.release());
        }
    }
}
pub(crate) unsafe fn vk_programs_create(name: u32, dir: Ptr, program: Ptr) -> bool {
    unsafe {
        backend::hooks::register(
            backend::hooks::Owner::Programs,
            vk_programs_destroy_all,
            None,
        );
        vk_programs_destroy(name);
        let mut info = Info {
            name: text::bytes(program.add(PROGRAM_NAME)).to_vec(),
            flags: program.add(PROGRAM_OPTIONAL_SHADERS).cast::<u32>().read(),
            ..Default::default()
        };
        if let Err(error) = link(&mut info, program, dir) {
            eprintln!(
                "Vulkan shader {} ({error})",
                String::from_utf8_lossy(&info.name)
            );
            // No submission or worker has seen this partially linked program.
            info.release();
            return false;
        }
        PROGRAMS.with_borrow_mut(|table| table.insert(name, Rc::new(info)));
        true
    }
}

pub(crate) unsafe fn vk_programs_block_index(program: u32, block: Ptr) -> i32 {
    if block.is_null() {
        return -1;
    }
    let name = unsafe { CStr::from_ptr(block.cast()) }.to_bytes();
    get(program)
        .and_then(|p| p.blocks.iter().position(|b| b.name.as_bytes() == name))
        .map_or(-1, |index| index as i32)
}
pub(crate) fn vk_programs_block_size(program: u32, index: i32) -> i32 {
    get(program)
        .and_then(|p| p.blocks.get(index as usize).map(|b| b.bytes as i32))
        .unwrap_or(0)
}
pub(crate) unsafe fn vk_programs_member_index(program: u32, member: Ptr) -> i32 {
    if member.is_null() {
        return -1;
    }
    get(program).map_or(-1, |p| p.member_index(unsafe { text::bytes(member) }))
}
pub(crate) fn vk_programs_member_offset(program: u32, index: i32) -> i32 {
    get(program).map_or(-1, |p| p.member_offset(index))
}

#[test]
fn indexed_members_match_qualified_array_names_and_skip_default_block() {
    let mut reflected = reflect::Layout::default();
    for (unit, name) in [(3, "Uniforms"), (5, "Bones")] {
        let mut block = reflect::Block {
            name: name.into(),
            bytes: 128,
            ..Default::default()
        };
        let mut member = reflect::Member::default();
        member.offset = 32;
        block.members.insert("matrices".into(), member);
        block.arrays.insert("matrices".into());
        reflected.blocks.insert(unit, block);
    }
    let mut info = Info::default();
    info.finish(reflected);
    assert_eq!(info.member_index(b"matrices[0]"), 4096);
    assert_eq!(info.member_index(b"Bones.matrices[0]"), 4097);
    assert_eq!(info.member_index(b"Uniforms.matrices[0]"), -1);
    assert_eq!(info.member_offset(4097), 32);
    assert_eq!(info.member_offset(4098), -1);
    assert_eq!(info.member_offset(-1), -1);
}

const PROGRAM_NAME: usize = 8;
const PROGRAM_OPTIONAL_SHADERS: usize = 112;
const PROGRAM_SHADOW_DATA: usize = 120;
const PROGRAM_SHADOW_MEMBERS: usize = 144;
const PROGRAM_SHADOW_MEMBER_IDS: usize = 168;
const PROGRAM_SHADOW_DIRTY: usize = 200;
const PROGRAM_SHADOW_SENT_FRAME: usize = 208;
const PROGRAM_TEX_UNIFORM: usize = 64;
const PROGRAM_SAMPLER_UNITS: usize = 88;
const PROGRAM_ATTRIB_ADDRESS_CACHE: usize = 312;
unsafe fn link(info: &mut Info, program: Ptr, dir: Ptr) -> Result<(), String> {
    use lichenthrope_storage::OsStrExt;
    use std::{ffi::OsStr, path::Path};
    let root = Path::new(OsStr::from_bytes(unsafe { text::bytes(dir) }));
    let dev = unsafe { vk_mem_alloc::device(backend::vk_backend_allocator()) };
    let mut layout = reflect::Layout::default();
    let parts = Arc::get_mut(&mut info.program).unwrap();
    parts.id = NEXT_ID.with(|slot| {
        let id = slot.get();
        slot.set(id + 1);
        id
    });
    for (file, bits) in [
        ("vert.spv", 1),
        ("tesc.spv", 2),
        ("tese.spv", 4),
        ("geom.spv", 8),
        ("frag.spv", 16),
    ] {
        let mut words = match reflect::read(&root.join(file)) {
            Ok(words) => words,
            Err(e) if !matches!(bits, 1 | 16) && e.kind() == std::io::ErrorKind::NotFound => {
                continue;
            }
            Err(e) => return Err(format!("{} ({e})", root.join(file).display())),
        };
        let stage = vk::ShaderStageFlags::from_raw(bits);
        layout
            .reflect(&mut words, stage)
            .map_err(|e| format!("{file} ({e})"))?;
        let shader = unsafe {
            dev.create_shader_module(&vk::ShaderModuleCreateInfo::default().code(&words), None)
        }
        .map_err(|e| format!("creating {file} ({e})"))?;
        parts.stages.push((stage, shader));
    }
    let max = backend::vk_backend_max_push_descriptors() as usize;
    if layout.bindings.len() > max {
        return Err(format!(
            "{} descriptors exceed limit of {max}",
            layout.bindings.len()
        ));
    }
    let bindings = layout
        .bindings
        .values()
        .map(|(b, stages)| {
            vk::DescriptorSetLayoutBinding::default()
                .binding(b.binding)
                .descriptor_count(1)
                .descriptor_type(vk::DescriptorType::from_raw(b.ty as i32))
                .stage_flags(*stages)
        })
        .collect::<Vec<_>>();
    let desc = vk::DescriptorSetLayoutCreateInfo::default()
        .flags(vk::DescriptorSetLayoutCreateFlags::PUSH_DESCRIPTOR_KHR)
        .bindings(&bindings);
    let set =
        unsafe { dev.create_descriptor_set_layout(&desc, None) }.map_err(|e| e.to_string())?;
    info.set = set;
    let mut sets = vec![set];
    if layout.traces {
        sets.push(vk_rt::vk_rt_textures_layout().ok_or("ray tracing textures unavailable")?);
    }
    let pipeline = unsafe {
        dev.create_pipeline_layout(
            &vk::PipelineLayoutCreateInfo::default().set_layouts(&sets),
            None,
        )
    }
    .map_err(|e| e.to_string())?;
    parts.layout = pipeline;
    unsafe {
        publish(program, &layout);
    }
    info.finish(layout);
    Ok(())
}

/// Only the GL-compatible shader parameter caches still belong to the
/// Shaders object. Reflection and pipeline data stay with the program.
unsafe fn publish(program: Ptr, layout: &reflect::Layout) {
    use crate::view::flat::{clear_labels, mutation::label};
    use crate::view::vector::assign_copy;
    unsafe {
        let mut samplers = Vec::new();
        let mut uniforms = [-1i32; 32];
        for (binding, _) in layout.bindings.values() {
            if matches!(binding.ty, 1 | 4) {
                samplers.push(binding.unit as i32);
                if let Some(tex) = uniforms.get_mut(binding.unit as usize) {
                    *tex = binding.unit as i32;
                }
            }
        }
        assign_copy::<4, _>(program.add(PROGRAM_TEX_UNIFORM), &uniforms);
        assign_copy::<4, _>(program.add(PROGRAM_SAMPLER_UNITS), &samplers);
        clear_labels(program.add(PROGRAM_ATTRIB_ADDRESS_CACHE));

        for (name, &(location, _)) in &layout.inputs {
            crate::calls::with_text(name.as_bytes(), |key| {
                label(program.add(PROGRAM_ATTRIB_ADDRESS_CACHE), key)
                    .cast::<u32>()
                    .write(location);
            });
        }
        clear_labels(program.add(PROGRAM_SHADOW_MEMBER_IDS));
        program.add(PROGRAM_SHADOW_DIRTY).cast::<bool>().write(true);
        program
            .add(PROGRAM_SHADOW_SENT_FRAME)
            .cast::<u64>()
            .write(u64::MAX);
        let mut members = Vec::new();
        let mut bytes = 0;
        if let Some(default) = layout.blocks.get(&3) {
            bytes = default.bytes;
            static FILTER: OnceValue<32> = OnceValue::new(Some(text::destroy));
            let filter = text::bytes(FILTER.get(|dst| {
                text::copy(
                    dst,
                    crate::internal::config::lookup::global_value("vk_program_debug"),
                )
            }));
            let name = text::bytes(program.add(PROGRAM_NAME));
            let debug = !filter.is_empty()
                && (filter == b"*" || name.windows(filter.len()).any(|s| s == filter));
            for (key, member) in &default.members {
                if debug {
                    eprintln!(
                        "Vulkan member {} | {key} {member:?}",
                        String::from_utf8_lossy(name)
                    );
                }
                crate::calls::with_text(key.as_bytes(), |k| {
                    label(program.add(PROGRAM_SHADOW_MEMBER_IDS), k)
                        .cast::<i32>()
                        .write(members.len() as i32);
                });
                members.push(*member);
            }
        }
        let mut zero = 0u8;
        crate::sdk::vector_assign_v4(
            program.add(PROGRAM_SHADOW_DATA),
            u64::from(bytes),
            &raw mut zero,
        );
        assign_copy::<24, _>(program.add(PROGRAM_SHADOW_MEMBERS), &members);
    }
}
