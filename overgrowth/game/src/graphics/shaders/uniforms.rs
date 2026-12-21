//! Uniform lookup, reflection and submission. GL locations are opaque signed
//! handles. Default-block members use a separate range on both backends.
//! Copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
//! SPDX-License-Identifier: Apache-2.0
use super::{
    Program, data, gl,
    program::{MEMBER_BASE, Member, Sent, Shadow, Uniform},
    explicit_renderer, vk_programs,
};
use crate::{Ptr, graphics::vboringcontainer as ring, view};
use std::ffi::CStr;

pub(crate) enum Key<'a> {
    Location(i32),
    Name(&'a CStr),
}
impl From<i32> for Key<'_> {
    fn from(id: i32) -> Self {
        Self::Location(id)
    }
}
impl<'a> From<&'a CStr> for Key<'a> {
    fn from(name: &'a CStr) -> Self {
        Self::Name(name)
    }
}

unsafe fn location(program: &mut Program, name: &CStr) -> i32 {
    let interface = &mut program.interface;
    if let Some(&v) = interface.uniforms.get(name.to_bytes()) {
        return v;
    }
    let mut id = if explicit_renderer() {
        -1
    } else {
        unsafe { gl(|ctx| ctx.GetUniformLocation(program.handle, name.as_ptr())) }
    };
    if id < 0 {
        id = interface.shadow.location(name.to_bytes());
    }
    interface.uniforms.insert(name.to_bytes().into(), id);
    id
}

pub(crate) unsafe fn shaders_return_shader_variable(this: Ptr, name: &CStr, which: i32) -> i32 {
    unsafe {
        data::programs_mut(this)
            .get_mut(which)
            .map_or(-1, |p| location(p, name))
    }
}

pub(crate) unsafe fn shaders_return_shader_attrib(this: Ptr, name: &CStr, which: i32) -> i32 {
    unsafe {
        let Some(p) = data::programs_mut(this).get_mut(which) else {
            return -1;
        };
        if let Some(&v) = p.interface.attributes.get(name.to_bytes()) {
            return v;
        }
        if explicit_renderer() {
            return -1;
        }
        let v = gl(|ctx| ctx.GetAttribLocation(p.handle, name.as_ptr()));
        p.interface.attributes.insert(name.to_bytes().into(), v);
        v
    }
}

pub(crate) unsafe fn shaders_return_shader_variable_index(
    this: Ptr,
    name: &CStr,
    which: i32,
) -> i32 {
    unsafe {
        let Some(p) = data::programs_mut(this).get_mut(which) else {
            return -1;
        };
        if let Some(&v) = p.interface.indices.get(name.to_bytes()) {
            return v;
        }
        let v = if explicit_renderer() {
            vk_programs::vk_programs_member_index(p.handle, name.to_bytes())
        } else {
            let mut index = u32::MAX;
            gl(|ctx| ctx.GetUniformIndices(p.handle, 1, &name.as_ptr(), &mut index));
            index as i32
        };
        p.interface.indices.insert(name.to_bytes().into(), v);
        v
    }
}

pub(crate) unsafe fn shaders_return_shader_variable_offset(
    this: Ptr,
    index: i32,
    which: i32,
) -> i32 {
    if index < 0 {
        return -1;
    }
    unsafe {
        let Some(p) = data::programs_mut(this).get_mut(which) else {
            return -1;
        };
        *p.interface.offsets.entry(index).or_insert_with(|| {
            if explicit_renderer() {
                return vk_programs::vk_programs_member_offset(p.handle, index);
            }
            let mut offset = -1;
            gl(|ctx| ctx.GetActiveUniformsiv(p.handle, 1, &(index as u32), 35387, &mut offset));
            offset
        })
    }
}

pub(crate) unsafe fn shaders_return_shader_block_size(this: Ptr, index: i32, which: i32) -> i32 {
    if index < 0 {
        return 0;
    }
    unsafe {
        let Some(p) = data::programs_mut(this).get_mut(which) else {
            return 0;
        };
        *p.interface.sizes.entry(index).or_insert_with(|| {
            if explicit_renderer() {
                return vk_programs::vk_programs_block_size(p.handle, index);
            }
            let mut size = 0;
            gl(|ctx| ctx.GetActiveUniformBlockiv(p.handle, index as u32, 35392, &mut size));
            size
        })
    }
}

pub(crate) unsafe fn shaders_get_ubo_bind_index(this: Ptr, which: i32, name: &CStr) -> i32 {
    unsafe {
        let Some(p) = data::programs_mut(this).get_mut(which) else {
            return -1;
        };
        if let Some(&v) = p.interface.blocks.get(name.to_bytes()) {
            return v;
        }
        let index = if explicit_renderer() {
            vk_programs::vk_programs_block_index(p.handle, name.to_bytes())
        } else {
            gl(|ctx| ctx.GetUniformBlockIndex(p.handle, name.as_ptr())) as i32
        };
        p.interface.blocks.insert(name.to_bytes().into(), index);
        index
    }
}

pub(super) unsafe fn reflect(program: &mut Program) {
    // Each driver query below writes either a single value, exactly count
    // values for the reflected block, or a name bounded by its buffer.
    unsafe {
        let id = program.handle;
        gl(|ctx| {
            let mut blocks = 0;
            ctx.GetProgramiv(id, 35382, &mut blocks);
            for block in 0..blocks as u32 {
                let mut label = [0u8; 256];
                let mut len = 0;
                ctx.GetActiveUniformBlockName(
                    id,
                    block,
                    label.len() as i32,
                    &mut len,
                    label.as_mut_ptr().cast(),
                );
                const DEFAULT: &[u8] = b"gl_DefaultUniformBlock";
                if !label.windows(DEFAULT.len()).any(|w| w == DEFAULT) {
                    continue;
                }
                let (mut size, mut count) = (0, 0);
                ctx.GetActiveUniformBlockiv(id, block, 35392, &mut size);
                ctx.GetActiveUniformBlockiv(id, block, 35394, &mut count);
                if count <= 0 || size <= 0 {
                    return;
                }
                let mut indices = vec![0u32; count as usize];
                ctx.GetActiveUniformBlockiv(id, block, 35395, indices.as_mut_ptr().cast());
                let field = |key| {
                    let mut v = vec![0i32; count as usize];
                    ctx.GetActiveUniformsiv(id, count, indices.as_ptr(), key, v.as_mut_ptr());
                    v
                };
                let offsets = field(35387);
                let strides = field(35388);
                let matrices = field(35389);
                let types = field(35383);
                let counts = field(35384);
                let mut shadow = Shadow::new(size as usize);
                let mut max_len = 0;
                ctx.GetProgramiv(id, 0x8b87, &mut max_len);
                let mut name = vec![0u8; max_len.max(256) as usize];
                for (i, &index) in indices.iter().enumerate() {
                    ctx.GetActiveUniformName(
                        id,
                        index,
                        name.len() as i32,
                        &mut len,
                        name.as_mut_ptr().cast(),
                    );
                    let member = name[..len as usize]
                        .rsplit(|&c| c == b'.')
                        .next()
                        .unwrap_or_default();
                    if member.is_empty() || offsets[i] < 0 {
                        continue;
                    }
                    shadow.register(
                        member,
                        Member {
                            offset: offsets[i] as u32,
                            array_stride: strides[i].max(0) as u32,
                            matrix_stride: matrices[i].max(0) as u32,
                            count: counts[i].max(1) as u32,
                            kind: types[i] as u32,
                        },
                    );
                }
                ctx.UniformBlockBinding(id, block, 3);
                program.interface.shadow = shadow;
                return;
            }
        });
    }
}

pub(crate) unsafe fn shaders_flush_shadow_block(this: Ptr) {
    unsafe {
        let Some(program) = data::bound_mut(this) else {
            return;
        };
        let block = &mut program.interface.shadow;
        if block.bytes.is_empty() {
            return;
        }
        let size = block.bytes.len();
        let frame = ring::frame_ring_frame();
        let sent = match block.sent {
            Some(sent) if sent.frame == frame => sent,
            _ => {
                let alignment = ring::alignment();
                let allocation = ring::upload(&block.bytes, alignment);
                let sent = Sent {
                    frame,
                    buffer: allocation.buffer,
                    offset: allocation.offset,
                };
                block.sent = Some(sent);
                sent
            }
        };
        // Another draw can bind its own buffer to this binding in between.
        crate::graphics::graphics::bind_uniform(3, sent.buffer, sent.offset, size as u32);
    }
}

unsafe fn submit<'a>(this: Ptr, key: impl Into<Key<'a>>, value: Uniform<'_>, array: Option<usize>) {
    if array == Some(0) {
        return;
    }
    unsafe {
        let Some(p) = data::bound_mut(this) else {
            return;
        };
        let id = match key.into() {
            Key::Location(id) => id,
            Key::Name(name) => location(p, name),
        };
        if id < 0 {
            return;
        }
        if id >= MEMBER_BASE {
            if let Some((expected, actual)) = p.interface.shadow.write(id, value) {
                crate::logging::Line::new(8, b"__", b"shaders.cpp", 1209)
                    .bytes(b"Uniform write refused (type ")
                    .number(expected)
                    .bytes(b", given ")
                    .number(actual)
                    .bytes(b") in ")
                    .bytes(&p.name)
                    .newline();
            }
            return;
        }
        if explicit_renderer() {
            return;
        }
        let count = if let Some(n) = array {
            let Ok(count) = i32::try_from(n) else { return };
            p.interface.invalidate_array(id, n);
            count
        } else {
            if !p.interface.changed(id, value) {
                return;
            }
            1
        };
        gl(|ctx| match value {
            Uniform::Integer(i) => ctx.Uniform1i(id, i),
            Uniform::Float(f) => ctx.Uniform1f(id, f),
            Uniform::Vec2(v) => ctx.Uniform2fv(id, count, v.as_ptr().cast()),
            Uniform::Vec3(v) => ctx.Uniform3fv(id, count, v.as_ptr().cast()),
            Uniform::Vec4(v) => ctx.Uniform4fv(id, count, v.as_ptr().cast()),
            Uniform::Mat3(v) => ctx.UniformMatrix3fv(id, count, 0, v.as_ptr().cast()),
            Uniform::Mat4(v) => ctx.UniformMatrix4fv(id, count, 0, v.as_ptr().cast()),
        });
    }
}

pub(crate) unsafe fn shaders_set_uniform_float<'a>(this: Ptr, key: impl Into<Key<'a>>, value: f32) {
    unsafe { submit(this, key, Uniform::Float(value), None) }
}

pub(crate) unsafe fn shaders_set_uniform_int<'a>(this: Ptr, key: impl Into<Key<'a>>, value: i32) {
    unsafe { submit(this, key, Uniform::Integer(value), None) }
}

// Vector/matrix call sites still pass addresses into scene records. Read
// exactly one value, also for the packed components in script/particle data.
macro_rules! setter {
    ($name:ident,$kind:ident,$n:literal) => {
        pub(crate) unsafe fn $name<'a>(this: Ptr, key: impl Into<Key<'a>>, data: Ptr) {
            unsafe {
                let entry = data.cast::<[f32; $n]>().read_unaligned();
                submit(
                    this,
                    key,
                    Uniform::$kind(std::slice::from_ref(&entry)),
                    None,
                );
            }
        }
    };
}
setter!(shaders_set_uniform_vec2, Vec2, 2);
setter!(shaders_set_uniform_vec3, Vec3, 3);
setter!(shaders_set_uniform_vec4, Vec4, 4);
setter!(shaders_set_uniform_mat3, Mat3, 9);
setter!(shaders_set_uniform_mat4, Mat4, 16);

pub(crate) unsafe fn shaders_set_uniform_mat4_array<'a>(
    this: Ptr,
    key: impl Into<Key<'a>>,
    data: Ptr,
) {
    unsafe {
        let v = view::elements::<64>(data).read_slice::<[f32; 16]>();
        submit(this, key, Uniform::Mat4(v), Some(v.len()));
    }
}
pub(crate) unsafe fn shaders_set_uniform_vec3_array<'a>(
    this: Ptr,
    key: impl Into<Key<'a>>,
    data: Ptr,
) {
    unsafe {
        let v = view::elements::<12>(data).read_slice::<[f32; 3]>();
        submit(this, key, Uniform::Vec3(v), Some(v.len()));
    }
}
