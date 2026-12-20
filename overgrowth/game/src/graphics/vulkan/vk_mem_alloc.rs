// SPDX-License-Identifier: Apache-2.0
//! The device owns one suballocator. Every buffer and image carries its own
//! allocation until the existing submission retirement queue releases it.
//! Host accesses require HOST_COHERENT before publishing a mapping, so
//! transfer barriers and fence waits suffice for CPU/GPU visibility.
use crate::Ptr;
use ash::{
    Device, Instance,
    vk::{self, Handle},
};
use gpu_allocator::{
    MemoryLocation,
    vulkan::{Allocation, AllocationCreateDesc, AllocationScheme, Allocator, AllocatorCreateDesc},
};
use std::sync::{
    Mutex,
    atomic::{AtomicU64, Ordering},
};

pub(super) struct Pool {
    allocator: Mutex<Allocator>,
    instance: Instance,
    dev: Device,
    physical: vk::PhysicalDevice,
    has_budget: bool,
    other_heaps: u32,
    resident: AtomicU64,
}

pub(super) unsafe fn create(
    instance: &Instance,
    physical: vk::PhysicalDevice,
    dev: &Device,
    addresses: bool,
    budget: bool,
) -> Option<Box<Pool>> {
    let props = unsafe { instance.get_physical_device_memory_properties(physical) };
    let other_heaps = props.memory_types[..props.memory_type_count as usize]
        .iter()
        .enumerate()
        .filter(|(_, t)| {
            !props.memory_heaps[t.heap_index as usize]
                .flags
                .contains(vk::MemoryHeapFlags::DEVICE_LOCAL)
        })
        .fold(0, |bits, (id, _)| bits | (1 << id));
    let allocator = Allocator::new(&AllocatorCreateDesc {
        instance: instance.clone(),
        device: dev.clone(),
        physical_device: physical,
        buffer_device_address: addresses,
        debug_settings: Default::default(),
        allocation_sizes: gpu_allocator::AllocationSizes::new(32 << 20, 8 << 20)
            .with_max_device_memblock_size(128 << 20)
            .with_max_host_memblock_size(32 << 20),
    })
    .map_err(|e| eprintln!("Could not initialize Vulkan memory pool ({e})"))
    .ok()?;
    Some(Box::new(Pool {
        allocator: Mutex::new(allocator),
        instance: instance.clone(),
        dev: dev.clone(),
        physical,
        has_budget: budget,
        other_heaps,
        resident: AtomicU64::new(0),
    }))
}

pub(super) unsafe fn instance<'a>(pool: Ptr) -> &'a Instance {
    unsafe { &(*pool.cast::<Pool>()).instance }
}

pub(super) unsafe fn device<'a>(pool: Ptr) -> &'a Device {
    unsafe { &(*pool.cast::<Pool>()).dev }
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Access {
    Device,
    Upload,
    Readback,
}
impl Access {
    pub(super) fn for_buffer(host: bool) -> Self {
        if host { Self::Upload } else { Self::Device }
    }
}
#[derive(Clone, Copy)]
enum HandleKind {
    Buffer(vk::Buffer),
    Image(vk::Image),
}

pub(super) struct Bound {
    pub handle: Ptr,
    pub memory: Ptr,
    pub mapped: Ptr,
    pub bytes: u64,
}

impl Pool {
    fn release(&self, allocation: Allocation) {
        if allocation
            .memory_properties()
            .contains(vk::MemoryPropertyFlags::DEVICE_LOCAL)
        {
            self.resident
                .fetch_sub(allocation.size(), Ordering::Relaxed);
        }
        if let Err(e) = self.allocator.lock().unwrap().free(allocation) {
            eprintln!("Could not free GPU memory ({e})");
        }
    }
    unsafe fn free_handle(&self, handle: HandleKind) {
        unsafe {
            match handle {
                HandleKind::Buffer(h) => self.dev.destroy_buffer(h, None),
                HandleKind::Image(h) => self.dev.destroy_image(h, None),
            }
        }
    }
    unsafe fn bind(
        &self,
        handle: HandleKind,
        access: Access,
        linear: bool,
    ) -> Result<Bound, vk::Result> {
        let mut dedicated = vk::MemoryDedicatedRequirements::default();
        let mut req = vk::MemoryRequirements2::default().push_next(&mut dedicated);
        let (name, scheme, raw) = unsafe {
            match handle {
                HandleKind::Buffer(h) => {
                    self.dev.get_buffer_memory_requirements2(
                        &vk::BufferMemoryRequirementsInfo2::default().buffer(h),
                        &mut req,
                    );
                    ("buffer", AllocationScheme::DedicatedBuffer(h), h.as_raw())
                }
                HandleKind::Image(h) => {
                    self.dev.get_image_memory_requirements2(
                        &vk::ImageMemoryRequirementsInfo2::default().image(h),
                        &mut req,
                    );
                    ("image", AllocationScheme::DedicatedImage(h), h.as_raw())
                }
            }
        };
        let requirements = req.memory_requirements;
        let location = match access {
            Access::Device => MemoryLocation::GpuOnly,
            Access::Upload => MemoryLocation::CpuToGpu,
            Access::Readback => MemoryLocation::GpuToCpu,
        };
        let required = dedicated.requires_dedicated_allocation == vk::TRUE;
        let allocation_scheme = if required
            || (dedicated.prefers_dedicated_allocation == vk::TRUE
                && requirements.size >= 64 * 1024 * 1024)
        {
            scheme
        } else {
            AllocationScheme::GpuAllocatorManaged
        };
        let memory = {
            let mut allocator = self.allocator.lock().unwrap();
            let desc = AllocationCreateDesc {
                name,
                location,
                linear,
                requirements,
                allocation_scheme,
            };
            // Prefer local storage. Under pressure use the driver's compatible
            // shared heaps, with the same alignment and dedicated constraints.
            allocator.allocate(&desc).or_else(|original| {
                let compatible = requirements.memory_type_bits & self.other_heaps;
                if compatible == 0 || access != Access::Device {
                    return Err(original);
                }
                allocator.allocate(&AllocationCreateDesc {
                    requirements: vk::MemoryRequirements {
                        memory_type_bits: compatible,
                        ..requirements
                    },
                    location: MemoryLocation::Unknown,
                    ..desc
                })
            })
        }
        .map_err(|e| {
            eprintln!(
                "GPU allocation for {} byte {name} failed ({e})",
                requirements.size
            );
            vk::Result::ERROR_OUT_OF_DEVICE_MEMORY
        })?;
        if memory
            .memory_properties()
            .contains(vk::MemoryPropertyFlags::DEVICE_LOCAL)
        {
            self.resident.fetch_add(memory.size(), Ordering::Relaxed);
        }
        let mapped = if access == Access::Device {
            crate::NULL
        } else {
            let Some(mapping) = memory.mapped_ptr().filter(|_| {
                memory
                    .memory_properties()
                    .contains(vk::MemoryPropertyFlags::HOST_COHERENT)
            }) else {
                self.release(memory);
                return Err(vk::Result::ERROR_MEMORY_MAP_FAILED);
            };
            mapping.as_ptr().cast()
        };
        let status = unsafe {
            match handle {
                HandleKind::Buffer(h) => {
                    self.dev
                        .bind_buffer_memory(h, memory.memory(), memory.offset())
                }
                HandleKind::Image(h) => {
                    self.dev
                        .bind_image_memory(h, memory.memory(), memory.offset())
                }
            }
        };
        if let Err(e) = status {
            self.release(memory);
            return Err(e);
        }
        Ok(Bound {
            handle: raw as Ptr,
            bytes: memory.size(),
            memory: Box::into_raw(Box::new(memory)).cast(),
            mapped,
        })
    }
    unsafe fn attach(
        &self,
        handle: HandleKind,
        access: Access,
        linear: bool,
    ) -> Result<Bound, vk::Result> {
        let result = unsafe { self.bind(handle, access, linear) };
        if result.is_err() {
            unsafe { self.free_handle(handle) }
        }
        result
    }
    unsafe fn retire(&self, handle: HandleKind, memory: Ptr) {
        unsafe { self.free_handle(handle) };
        if !memory.is_null() {
            self.release(unsafe { *Box::from_raw(memory.cast::<Allocation>()) })
        }
    }
}

pub(super) unsafe fn buffer(
    pool: Ptr,
    info: &vk::BufferCreateInfo<'_>,
    access: Access,
) -> Result<Bound, vk::Result> {
    unsafe {
        let pool = &*pool.cast::<Pool>();
        let h = pool.dev.create_buffer(info, None)?;
        pool.attach(HandleKind::Buffer(h), access, true)
    }
}
pub(super) unsafe fn image(pool: Ptr, info: &vk::ImageCreateInfo<'_>) -> Result<Bound, vk::Result> {
    unsafe {
        let pool = &*pool.cast::<Pool>();
        let h = pool.dev.create_image(info, None)?;
        pool.attach(
            HandleKind::Image(h),
            Access::Device,
            info.tiling == vk::ImageTiling::LINEAR,
        )
    }
}
pub(super) unsafe fn destroy_buffer(pool: Ptr, h: Ptr, alloc: Ptr) {
    if h.is_null() {
        return;
    }
    unsafe {
        (*pool.cast::<Pool>()).retire(HandleKind::Buffer(vk::Buffer::from_raw(h as u64)), alloc)
    }
}
pub(super) unsafe fn destroy_image(pool: Ptr, h: Ptr, alloc: Ptr) {
    if h.is_null() {
        return;
    }
    unsafe {
        (*pool.cast::<Pool>()).retire(HandleKind::Image(vk::Image::from_raw(h as u64)), alloc)
    }
}

fn combine(
    heaps: &[vk::MemoryHeap],
    report: Option<&vk::PhysicalDeviceMemoryBudgetPropertiesEXT<'_>>,
    allocated: u64,
) -> [u64; 3] {
    let (mut capacity, mut available) = (0_u64, 0_u64);
    for (i, h) in heaps.iter().enumerate() {
        if !h.flags.contains(vk::MemoryHeapFlags::DEVICE_LOCAL) {
            continue;
        }
        let (limit, used) = report.map_or((h.size, 0), |b| (b.heap_budget[i], b.heap_usage[i]));
        capacity = capacity.saturating_add(limit);
        available = available.saturating_add(limit.saturating_sub(used));
    }
    if report.is_none() {
        available = available.saturating_sub(allocated);
    }
    [available, capacity, allocated]
}
pub(super) unsafe fn budget(pool: Ptr) -> [u64; 3] {
    if pool.is_null() {
        return [0; 3];
    }
    let pool = unsafe { &*pool.cast::<Pool>() };
    let mut report = vk::PhysicalDeviceMemoryBudgetPropertiesEXT::default();
    let mut props = vk::PhysicalDeviceMemoryProperties2::default();
    if pool.has_budget {
        props = props.push_next(&mut report);
    }
    unsafe {
        pool.instance
            .get_physical_device_memory_properties2(pool.physical, &mut props)
    };
    let props = props.memory_properties;
    let allocated = pool.resident.load(Ordering::Relaxed);
    combine(
        &props.memory_heaps[..props.memory_heap_count as usize],
        pool.has_budget.then_some(&report),
        allocated,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ignores_host_only_and_saturates_overcommitted_heaps() {
        let mut heaps = [vk::MemoryHeap::default()
            .size(256)
            .flags(vk::MemoryHeapFlags::DEVICE_LOCAL); 3];
        heaps[1].flags = vk::MemoryHeapFlags::empty();
        assert_eq!(combine(&heaps, None, 110), [402, 512, 110]);
        let mut report = vk::PhysicalDeviceMemoryBudgetPropertiesEXT::default();
        report.heap_budget[..3].copy_from_slice(&[120, 230, 235]);
        report.heap_usage[..3].copy_from_slice(&[140, 0, 55]);
        assert_eq!(combine(&heaps, Some(&report), 111), [180, 355, 111]);
    }
}
