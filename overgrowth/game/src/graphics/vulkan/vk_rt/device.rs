// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
//! Device-owned resources. Dropping a replaced allocation retires it at
//! the *recording* serial, including work still in the command buffer.
use super::{backend, mem, vk};
use ash::vk::Handle;
use bytemuck::NoUninit;
use vk::{AccessFlags2 as Access, BufferUsageFlags as Usage, PipelineStageFlags2 as Stage};

pub(super) struct Context {
    pub device: ash::Device,
    pub accel: ash::khr::acceleration_structure::Device,
    pub push: ash::khr::push_descriptor::Device,
    pub align: u64,
    pub fetch: bool,
}
impl Context {
    pub fn open() -> Option<Self> {
        let (device, accel, push, align) = backend::ray_device()?;
        Some(Self {
            device,
            accel,
            push,
            align,
            fetch: backend::vk_backend_rt_position_fetch(),
        })
    }

    pub fn buffer(&self, size: u64, usage: Usage, host: bool) -> Option<Buffer> {
        let size = size.max(16);
        let info = vk::BufferCreateInfo::default()
            .size(size)
            .usage(usage | Usage::SHADER_DEVICE_ADDRESS);
        let memory = unsafe {
            mem::buffer(
                backend::vk_backend_allocator(),
                &info,
                mem::Access::for_buffer(host),
            )
        }
        .ok()?;
        let handle = vk::Buffer::from_raw(memory.handle as u64);
        let address = unsafe {
            self.device
                .get_buffer_device_address(&vk::BufferDeviceAddressInfo::default().buffer(handle))
        };
        let b = Buffer {
            memory,
            handle,
            address,
            size,
        };
        (address != 0 && (!host || !b.memory.mapped.is_null())).then_some(b)
    }

    pub fn acceleration(
        &self,
        ty: vk::AccelerationStructureTypeKHR,
        bytes: u64,
    ) -> Option<Acceleration> {
        let storage = self.buffer(bytes, Usage::ACCELERATION_STRUCTURE_STORAGE_KHR, false)?;
        let info = vk::AccelerationStructureCreateInfoKHR::default()
            .buffer(storage.handle)
            .size(bytes)
            .ty(ty);
        let handle = unsafe { self.accel.create_acceleration_structure(&info, None) }.ok()?;
        let address = unsafe {
            self.accel.get_acceleration_structure_device_address(
                &vk::AccelerationStructureDeviceAddressInfoKHR::default()
                    .acceleration_structure(handle),
            )
        };
        Some(Acceleration {
            handle,
            address,
            storage,
        })
    }

    pub fn sizes(
        &self,
        info: &vk::AccelerationStructureBuildGeometryInfoKHR<'_>,
        count: u32,
    ) -> vk::AccelerationStructureBuildSizesInfoKHR<'static> {
        let mut result = vk::AccelerationStructureBuildSizesInfoKHR::default();
        unsafe {
            self.accel.get_acceleration_structure_build_sizes(
                vk::AccelerationStructureBuildTypeKHR::DEVICE,
                info,
                &[count],
                &mut result,
            )
        };
        result
    }
}

pub(super) struct Buffer {
    memory: mem::Bound,
    pub handle: vk::Buffer,
    pub address: u64,
    pub size: u64,
}
impl Drop for Buffer {
    fn drop(&mut self) {
        unsafe {
            backend::retire(backend::Release::Buffer(
                self.memory.handle,
                self.memory.memory,
            ))
        }
    }
}
impl Buffer {
    // HOST_COHERENT is a requirement of the allocator for mapped memory.
    // Only frame slots past their fence are handed back to writers.
    pub fn put<T: NoUninit>(&mut self, offset: u64, data: &[T]) {
        let data = bytemuck::cast_slice::<T, u8>(data);
        self.write(offset, data.len(), Some(data));
    }
    pub fn write(&mut self, offset: u64, len: usize, bytes: Option<&[u8]>) {
        assert!(
            !self.memory.mapped.is_null()
                && offset <= self.size
                && len as u64 <= self.size - offset
        );
        let dest = unsafe { self.memory.mapped.add(offset as usize) };
        if let Some(src) = bytes.and_then(|b| b.get(..len)) {
            unsafe { dest.copy_from_nonoverlapping(src.as_ptr(), len) }
        } else {
            unsafe { dest.write_bytes(0, len) }
        }
    }
}

pub(super) struct Acceleration {
    pub handle: vk::AccelerationStructureKHR,
    pub address: u64,
    pub storage: Buffer,
}
impl Drop for Acceleration {
    fn drop(&mut self) {
        // The handle must be destroyed before its storage.
        unsafe { backend::retire(backend::Release::Acceleration(self.handle)) }
    }
}

/// A frame retains each high-water mark until the associated fence signals.
#[derive(Default)]
pub(super) struct Growing(Option<Buffer>);
impl Growing {
    pub fn ensure(
        &mut self,
        ctx: &Context,
        bytes: u64,
        min: u64,
        host: bool,
    ) -> Option<&mut Buffer> {
        if self.0.as_ref().is_none_or(|b| b.size < bytes) {
            self.0 = Some(ctx.buffer(min.max(bytes + bytes / 2), Usage::STORAGE_BUFFER, host)?);
        }
        self.0.as_mut()
    }
    pub fn upload<T: NoUninit>(
        &mut self,
        ctx: &Context,
        data: &[T],
        min_count: u64,
    ) -> Option<vk::Buffer> {
        let b = self.ensure(
            ctx,
            size_of_val(data) as u64,
            min_count * size_of::<T>() as u64,
            true,
        )?;
        b.put(0, data);
        Some(b.handle)
    }
}

pub(super) const BUILD: Stage = Stage::ACCELERATION_STRUCTURE_BUILD_KHR;
pub(super) const COMPUTE: Stage = Stage::COMPUTE_SHADER;
pub(super) const SHADERS: Stage =
    Stage::from_raw(COMPUTE.as_raw() | Stage::FRAGMENT_SHADER.as_raw());
#[derive(Clone, Copy)]
pub(super) struct Commands<'a> {
    pub ctx: &'a Context,
    pub cmd: vk::CommandBuffer,
}
impl std::ops::Deref for Commands<'_> {
    type Target = Context;
    fn deref(&self) -> &Context {
        self.ctx
    }
}
impl Commands<'_> {
    pub fn barrier(&self, from: Stage, written: Access, to: Stage, read: Access) {
        let barriers = [vk::MemoryBarrier2::default()
            .src_stage_mask(from)
            .src_access_mask(written)
            .dst_stage_mask(to)
            .dst_access_mask(read)];
        unsafe {
            self.device.cmd_pipeline_barrier2(
                self.cmd,
                &vk::DependencyInfo::default().memory_barriers(&barriers),
            )
        };
    }
    pub fn uploaded(&self) {
        self.barrier(
            Stage::COPY,
            Access::TRANSFER_WRITE,
            BUILD | SHADERS,
            Access::SHADER_READ | Access::SHADER_STORAGE_READ,
        );
    }
    pub fn built(&self, stages: Stage) {
        self.barrier(
            BUILD,
            Access::ACCELERATION_STRUCTURE_WRITE_KHR,
            stages,
            Access::ACCELERATION_STRUCTURE_READ_KHR,
        );
    }
    pub fn compute(&self) {
        self.barrier(
            COMPUTE,
            Access::SHADER_STORAGE_WRITE,
            COMPUTE,
            Access::SHADER_STORAGE_WRITE
                | Access::SHADER_STORAGE_READ
                | Access::SHADER_SAMPLED_READ,
        );
    }
    pub fn copy(&self, source: &Buffer, target: &Buffer) {
        assert!(source.size >= target.size);
        let copy = vk::BufferCopy::default().size(target.size);
        unsafe {
            self.device
                .cmd_copy_buffer(self.cmd, source.handle, target.handle, &[copy])
        };
    }
    pub fn bind(&self, pipeline: vk::Pipeline) {
        unsafe {
            self.device
                .cmd_bind_pipeline(self.cmd, vk::PipelineBindPoint::COMPUTE, pipeline)
        };
    }
    pub fn dispatch<T: NoUninit>(&self, layout: vk::PipelineLayout, params: &T, groups: [u32; 2]) {
        unsafe {
            self.device.cmd_push_constants(
                self.cmd,
                layout,
                vk::ShaderStageFlags::COMPUTE,
                0,
                bytemuck::bytes_of(params),
            );
            self.device.cmd_dispatch(self.cmd, groups[0], groups[1], 1);
        }
    }
}
