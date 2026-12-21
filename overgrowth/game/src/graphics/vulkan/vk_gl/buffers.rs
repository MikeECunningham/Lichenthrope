// Copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
use super::*;

#[derive(Default)]
pub(super) struct Buffer {
    allocation: Option<Backing>,
    immutable: bool,
    mapping: Option<Mapping>,
}

enum Mapping {
    Direct,
    Staged { dst: u64, src: staging::Range },
}

struct Backing {
    memory: mem::Bound,
    size: u64,
    host: bool,
}

impl Drop for Backing {
    fn drop(&mut self) {
        unsafe {
            backend::retire(backend::Release::Buffer(
                self.memory.handle,
                self.memory.memory,
            ))
        };
    }
}
impl Backing {
    fn new(size: u64, host: bool) -> Option<Self> {
        use vk::BufferUsageFlags as Usage;
        let usage = Usage::VERTEX_BUFFER
            | Usage::INDEX_BUFFER
            | Usage::UNIFORM_BUFFER
            | Usage::STORAGE_BUFFER
            | Usage::UNIFORM_TEXEL_BUFFER
            | Usage::STORAGE_TEXEL_BUFFER
            | Usage::INDIRECT_BUFFER
            | Usage::TRANSFER_SRC
            | Usage::TRANSFER_DST;
        let info = vk::BufferCreateInfo::default()
            .size(size.max(16))
            .usage(usage);
        let memory = unsafe {
            mem::buffer(
                backend::vk_backend_allocator(),
                &info,
                mem::Access::for_buffer(host),
            )
        }
        .map_err(|_| warn("could not allocate a graphics buffer"))
        .ok()?;
        Some(Self { memory, size, host })
    }
    fn buffer(&self) -> vk::Buffer {
        vk::Buffer::from_raw(self.memory.handle as u64)
    }
    fn transfer(&self, offset: u64, source: &staging::Range) {
        use vk::{AccessFlags2 as Access, PipelineStageFlags2 as Stage};
        let memory = Access::MEMORY_READ | Access::MEMORY_WRITE;
        let before = [vk::MemoryBarrier2::default()
            .src_stage_mask(Stage::ALL_COMMANDS)
            .src_access_mask(memory)
            .dst_stage_mask(Stage::ALL_TRANSFER)
            .dst_access_mask(Access::TRANSFER_WRITE | Access::TRANSFER_READ)];
        let after = [vk::MemoryBarrier2::default()
            .src_stage_mask(Stage::ALL_TRANSFER)
            .src_access_mask(Access::TRANSFER_WRITE)
            .dst_stage_mask(Stage::ALL_COMMANDS)
            .dst_access_mask(memory)];
        let region = vk::BufferCopy {
            src_offset: source.offset,
            dst_offset: offset,
            size: source.size,
        };
        vk_draw::end_pass();
        let src = source.buffer();
        backend::record_draw(|dev, _, cmd, _| unsafe {
            dev.cmd_pipeline_barrier2(cmd, &vk::DependencyInfo::default().memory_barriers(&before));
            dev.cmd_copy_buffer(cmd, src, self.buffer(), &[region]);
            dev.cmd_pipeline_barrier2(cmd, &vk::DependencyInfo::default().memory_barriers(&after));
        });
        uploaded(source.size);
    }
    unsafe fn upload(&self, offset: u64, bytes: u64, data: Ptr, direct: bool) {
        if data.is_null() || bytes == 0 {
            return;
        }
        if direct && self.host {
            unsafe {
                std::ptr::copy(
                    data,
                    self.memory.mapped.add(offset as usize),
                    bytes as usize,
                )
            };
        } else if let Some(src) = staging::stage(bytes) {
            unsafe { std::ptr::copy_nonoverlapping(data, src.address(), bytes as usize) };
            self.transfer(offset, &src);
        }
    }
}

fn region(start: i64, len: i64, capacity: u64) -> Option<(u64, u64)> {
    let (start, len) = (u64::try_from(start).ok()?, u64::try_from(len).ok()?);
    (len > 0 && start.checked_add(len)? <= capacity).then_some((start, len))
}

pub(super) fn stats() -> (u64, u64) {
    BUFFERS.with_borrow(|buffers| {
        buffers
            .values()
            .filter_map(|o| o.allocation.as_ref())
            .fold((0, 0), |(n, b), v| (n + 1, b + v.size))
    })
}
pub(in crate::graphics::vulkan) fn lookup(id: u32) -> Option<(vk::Buffer, u64)> {
    BUFFERS.with_borrow(|buffers| {
        let b = buffers.get(&id)?.allocation.as_ref()?;
        Some((b.buffer(), b.size))
    })
}
pub(crate) fn vkgl_create_buffer() -> u32 {
    #[cfg(windows)]
    if crate::globals::direct3d() {
        let id = next_render_id();
        dx::dx_create_buffer(id);
        return id;
    }
    create(&BUFFERS, Buffer::default())
}
pub(crate) fn vkgl_delete_buffer(id: u32) {
    #[cfg(windows)]
    if crate::globals::direct3d() {
        return dx::dx_buffer_delete(id);
    }
    delete(&BUFFERS, id);
}

unsafe fn allocate(id: u32, size: i64, host: bool, immutable: bool, data: Ptr) {
    #[cfg(windows)]
    if crate::globals::direct3d() {
        if size >= 0 {
            unsafe { dx::dx_buffer(id, size as usize, data) }
        }
        return;
    }
    let Ok(size) = u64::try_from(size) else {
        return;
    };
    BUFFERS.with_borrow_mut(|buffers| {
        let Some(b) = buffers.get_mut(&id) else {
            return;
        };
        if b.immutable || b.mapping.is_some() {
            warn("attempt to replace immutable or mapped buffer storage");
            return;
        }
        let Some(backing) = Backing::new(size, host) else {
            return;
        };
        unsafe {
            backing.upload(0, size, data, true);
        }
        b.immutable = immutable;
        b.allocation = Some(backing);
    })
}

pub(crate) unsafe fn vkgl_named_buffer_storage(id: u32, size: i64, data: Ptr, flags: u32) {
    let host = flags
        & (gl::MAP_WRITE_BIT | gl::MAP_READ_BIT | gl::MAP_PERSISTENT_BIT | gl::CLIENT_STORAGE_BIT)
        != 0;
    unsafe { allocate(id, size, host, true, data) }
}
pub(crate) unsafe fn vkgl_named_buffer_data(id: u32, size: i64, data: Ptr, usage: u32) {
    let host = matches!(
        usage,
        gl::STREAM_DRAW | gl::DYNAMIC_DRAW | gl::STREAM_COPY | gl::DYNAMIC_COPY
    );
    unsafe { allocate(id, size, host, false, data) }
}
pub(crate) unsafe fn vkgl_named_buffer_sub_data(id: u32, offset: i64, size: i64, data: Ptr) {
    #[cfg(windows)]
    if crate::globals::direct3d() {
        if offset >= 0 && size > 0 {
            unsafe { dx::dx_subdata(id, offset as usize, size as usize, data) }
        }
        return;
    }
    BUFFERS.with_borrow(|buffers| {
        let Some(b) = buffers.get(&id).and_then(|o| o.allocation.as_ref()) else {
            return;
        };
        if size == 0 {
            return;
        }
        let Some((offset, size)) = region(offset, size, b.size) else {
            warn("buffer upload past the end");
            return;
        };
        unsafe { b.upload(offset, size, data, false) };
    })
}

pub(crate) fn vkgl_map_named_buffer_range(id: u32, offset: i64, length: i64, access: u32) -> Ptr {
    #[cfg(windows)]
    if crate::globals::direct3d() {
        if offset < 0 || length <= 0 {
            return NULL;
        }
        return unsafe {
            dx::dx_map(
                id,
                offset as usize,
                length as usize,
                u32::from(access & gl::MAP_PERSISTENT_BIT != 0),
            )
        };
    }
    if access & gl::MAP_READ_BIT != 0 {
        warn("a buffer mapped for reading (unsupported)");
        return NULL;
    }
    BUFFERS
        .with_borrow_mut(|buffers| {
            let o = buffers.get_mut(&id)?;
            if o.mapping.is_some() {
                return None;
            }
            let size = o.allocation.as_ref()?.size;
            let (dst, len) = region(offset, length, size)?;
            let replace = access & gl::MAP_INVALIDATE_BUFFER_BIT != 0 && !o.immutable;
            if replace {
                o.allocation = Some(Backing::new(size, true)?);
            }
            let b = o.allocation.as_ref()?;
            if b.host
                && (replace || access & (gl::MAP_PERSISTENT_BIT | gl::MAP_UNSYNCHRONIZED_BIT) != 0)
            {
                o.mapping = Some(Mapping::Direct);
                Some(b.memory.mapped.wrapping_add(dst as usize))
            } else {
                let src = staging::stage(len)?;
                let ptr = src.address();
                o.mapping = Some(Mapping::Staged { dst, src });
                Some(ptr)
            }
        })
        .unwrap_or(NULL)
}
pub(crate) fn vkgl_unmap_named_buffer(id: u32) -> u8 {
    #[cfg(windows)]
    if crate::globals::direct3d() {
        return 1;
    }
    BUFFERS
        .with_borrow_mut(|buffers| {
            let o = buffers.get_mut(&id)?;
            if let Mapping::Staged { dst, src } = o.mapping.take()? {
                o.allocation.as_ref()?.transfer(dst, &src);
            }
            Some(1)
        })
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mapped_ranges_must_fit() {
        assert_eq!(region(3, 5, 8), Some((3, 5)));
        for (offset, len) in [(-1, 2), (0, -1), (0, 0), (8, 1), (i64::MAX, 2)] {
            assert_eq!(region(offset, len, 8), None);
        }
    }
}
