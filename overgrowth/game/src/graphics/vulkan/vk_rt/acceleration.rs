// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
//! BLAS and TLAS construction. The CPU tracks one address per model, not
//! pointers into a mutable map. Instances read the finished address *after*
//! queued construction and compaction, including instances gathered earlier.
use super::{
    backend,
    device::{Acceleration, BUILD, Buffer, Commands, Context},
    model::{Geometry, Model, Shape},
    vk,
};
use std::{cell::Cell, collections::HashMap, rc::Rc, slice};
use vk::{
    AccelerationStructureBuildGeometryInfoKHR as Info,
    AccelerationStructureBuildRangeInfoKHR as Range,
    AccelerationStructureGeometryKHR as Description, AccelerationStructureTypeKHR as Level,
    BufferUsageFlags as Usage, BuildAccelerationStructureFlagsKHR as Flags,
    BuildAccelerationStructureModeKHR as Mode, DeviceOrHostAddressConstKHR as Source,
};

pub(super) const REBUILD: u32 = 60;
const SCRATCH_LIMIT: u64 = 256 << 20;
const QUERIES: u32 = 1024;
const COMPACT: vk::QueryType = vk::QueryType::ACCELERATION_STRUCTURE_COMPACTED_SIZE_KHR;

#[derive(Clone, Default)]
pub(super) struct Address(Rc<Cell<u64>>);
impl Address {
    #[cfg(test)]
    pub fn test_address(value: u64) -> Self {
        Self(Rc::new(Cell::new(value)))
    }
    pub fn get(&self) -> u64 {
        self.0.get()
    }
    fn publish(&self, value: &Acceleration) {
        self.0.set(value.address)
    }
}

fn triangles(shape: &Shape, vertices: u64, indices: u64) -> Description<'static> {
    let data = vk::AccelerationStructureGeometryTrianglesDataKHR::default()
        .vertex_format(vk::Format::R32G32B32_SFLOAT)
        .vertex_stride(12)
        .max_vertex(shape.count - 1)
        .vertex_data(Source {
            device_address: vertices,
        })
        .index_type(vk::IndexType::UINT32)
        .index_data(Source {
            device_address: indices,
        });
    Description::default()
        .geometry_type(vk::GeometryTypeKHR::TRIANGLES)
        .geometry(vk::AccelerationStructureGeometryDataKHR { triangles: data })
}
fn info<'a>(geom: &'a Description<'a>, flags: Flags) -> Info<'a> {
    Info::default()
        .ty(Level::BOTTOM_LEVEL)
        .mode(Mode::BUILD)
        .flags(flags)
        .geometries(slice::from_ref(geom))
}

pub(super) struct Blas {
    acceleration: Acceleration,
    pub address: Address,
    geometry: Description<'static>,
    flags: Flags,
    faces: u32,
    scratch: u64,
    update: u64,
    refits: Cell<u32>,
    stagger: u32,
}
impl Blas {
    pub fn new(
        ctx: &Context,
        shape: &Shape,
        vertices: u64,
        indices: u64,
        owner: Option<usize>,
    ) -> Option<Self> {
        let geometry = triangles(shape, vertices, indices);
        let mut flags = if owner.is_some() {
            Flags::ALLOW_UPDATE | Flags::PREFER_FAST_BUILD
        } else {
            Flags::PREFER_FAST_TRACE | Flags::ALLOW_COMPACTION
        };
        if ctx.fetch {
            flags |= Flags::ALLOW_DATA_ACCESS
        }
        let sizes = ctx.sizes(&info(&geometry, flags), shape.faces);
        let acceleration =
            ctx.acceleration(Level::BOTTOM_LEVEL, sizes.acceleration_structure_size)?;
        let stagger = owner.map_or(0, |id| ((id >> 4) % REBUILD as usize) as u32);
        Some(Self {
            acceleration,
            address: Address::default(),
            geometry,
            flags,
            faces: shape.faces,
            scratch: sizes.build_scratch_size.next_multiple_of(ctx.align),
            update: sizes.update_scratch_size.next_multiple_of(ctx.align),
            refits: Cell::new(0),
            stagger,
        })
    }
    fn refit(&self) -> bool {
        self.flags.contains(Flags::ALLOW_UPDATE)
            && self.address.get() != 0
            && self.refits.get() < REBUILD
    }
    pub fn bytes(&self) -> u64 {
        if self.refit() {
            self.update
        } else {
            self.scratch
        }
    }
}

/// Batch independent builds into one driver call. Establish the fixed
/// storage for geometry and ranges before borrowing either for Vulkan.
pub(super) fn build(c: &Commands<'_>, scratch: &Buffer, work: Vec<&Blas>) {
    if work.is_empty() {
        return;
    }
    let mut address = scratch.address.next_multiple_of(c.align);
    let mut infos = Vec::with_capacity(work.len());
    let mut ranges = Vec::with_capacity(work.len());
    for b in &work {
        let mut i = info(&b.geometry, b.flags)
            .dst_acceleration_structure(b.acceleration.handle)
            .scratch_data(vk::DeviceOrHostAddressKHR {
                device_address: address,
            });
        if b.refit() {
            i = i
                .mode(Mode::UPDATE)
                .src_acceleration_structure(b.acceleration.handle);
        }
        address += b.bytes();
        infos.push(i);
        ranges.push([Range::default().primitive_count(b.faces)]);
    }
    assert!(address <= scratch.address + scratch.size);
    let refs: Vec<_> = ranges.iter().map(|r| r.as_slice()).collect();
    unsafe {
        c.accel
            .cmd_build_acceleration_structures(c.cmd, &infos, &refs)
    };
    for b in work {
        b.refits.set(if b.refit() {
            b.refits.get() + 1
        } else if b.address.get() == 0 {
            b.stagger
        } else {
            0
        });
        b.address.publish(&b.acceleration);
    }
}

pub(super) struct Mesh {
    pub source: Geometry,
    pub blas: Blas,
    last: u64,
}
struct Query {
    serial: u64,
    slot: u32,
    model: usize,
    address: Address,
}
pub(super) struct Meshes {
    pub items: HashMap<usize, Mesh>,
    pending: Vec<usize>,
    compacting: Vec<Query>,
    pool: vk::QueryPool,
    free: Vec<u32>,
    compacted: usize,
    last_report: u64,
}
impl Meshes {
    pub fn new(ctx: &Context) -> Self {
        let info = vk::QueryPoolCreateInfo::default()
            .query_count(QUERIES)
            .query_type(COMPACT);
        let pool = unsafe { ctx.device.create_query_pool(&info, None) }.unwrap_or_default();
        let free = if pool == vk::QueryPool::null() {
            Vec::new()
        } else {
            (0..QUERIES).rev().collect()
        };
        Self {
            items: HashMap::new(),
            pending: vec![],
            compacting: vec![],
            pool,
            free,
            compacted: 0,
            last_report: 0,
        }
    }

    pub fn get(&mut self, ctx: &Context, m: &Model<'_>, scene: u64) -> Option<&Mesh> {
        use std::collections::hash_map::Entry;
        let entry = match self.items.entry(m.id) {
            Entry::Occupied(e) if e.get().source.shape.matches(m) => e.into_mut(),
            e => {
                let source = Geometry::allocate(ctx, m, false)?;
                let streams = source.streams;
                let blas = Blas::new(ctx, &source.shape, streams.vertices, streams.indices, None)?;
                if matches!(e, Entry::Occupied(_)) {
                    self.pending.retain(|k| *k != m.id);
                }
                self.pending.push(m.id);
                e.insert_entry(Mesh {
                    source,
                    blas,
                    last: scene,
                })
                .into_mut()
            }
        };
        entry.last = scene;
        Some(entry)
    }

    pub fn forget(&mut self, scene: u64) {
        self.items.retain(|_, m| scene <= m.last + 600);
        self.pending.retain(|id| self.items.contains_key(id));
    }

    pub fn prepare(&mut self, c: &Commands<'_>, scene: u64) {
        self.compact(c, scene);
        if self.pending.is_empty() {
            return;
        }
        let mut bytes = 0;
        let mut ready = Vec::with_capacity(self.pending.len());
        for &key in &self.pending {
            let needed = self.items[&key].blas.bytes();
            if ready.is_empty() || bytes + needed <= SCRATCH_LIMIT {
                ready.push(key);
                bytes += needed;
            }
        }
        // Retain the queue on allocation failure so another frame can retry.
        let Some(scratch) = c.buffer(bytes + c.align, Usage::STORAGE_BUFFER, false) else {
            return;
        };
        for k in &ready {
            self.items.get_mut(k).unwrap().source.upload(c);
        }
        c.uploaded();
        let mut i = 0;
        self.pending.retain(|id| {
            if ready.get(i) == Some(id) {
                i += 1;
                false
            } else {
                true
            }
        });
        let work = ready.iter().map(|id| &self.items[id].blas).collect();
        build(c, &scratch, work);
        if self.free.is_empty() {
            return;
        }
        c.built(BUILD);
        let serial = backend::vk_backend_recording_serial();
        for model in ready {
            let Some(slot) = self.free.pop() else { break };
            let b = &self.items[&model].blas;
            unsafe {
                c.device.cmd_reset_query_pool(c.cmd, self.pool, slot, 1);
                c.accel.cmd_write_acceleration_structures_properties(
                    c.cmd,
                    &[b.acceleration.handle],
                    COMPACT,
                    self.pool,
                    slot,
                );
            }
            self.compacting.push(Query {
                slot,
                model,
                serial,
                address: b.address.clone(),
            });
        }
    }

    fn compact(&mut self, c: &Commands<'_>, scene: u64) {
        if self.compacting.is_empty() {
            return;
        }
        let done = backend::vk_backend_completed_serial();
        let mut moved = 0;
        self.compacting.retain(|q| {
            if q.serial > done {
                return true;
            }
            // A model address may have been recycled in the intervening frames.
            if let Some(mesh) = self.items.get_mut(&q.model)
                && Rc::ptr_eq(&q.address.0, &mesh.blas.address.0)
            {
                let mut size = [0u64];
                let r = unsafe {
                    c.device.get_query_pool_results(
                        self.pool,
                        q.slot,
                        &mut size,
                        vk::QueryResultFlags::TYPE_64,
                    )
                };
                if r == Err(vk::Result::NOT_READY) {
                    return true;
                }
                let b = &mut mesh.blas;
                if r.is_ok()
                    && size[0] > 0
                    && size[0] < b.acceleration.storage.size
                    && let Some(dst) = c.acceleration(Level::BOTTOM_LEVEL, size[0])
                {
                    let copy = vk::CopyAccelerationStructureInfoKHR::default()
                        .src(b.acceleration.handle)
                        .dst(dst.handle)
                        .mode(vk::CopyAccelerationStructureModeKHR::COMPACT);
                    unsafe { c.accel.cmd_copy_acceleration_structure(c.cmd, &copy) };
                    b.address.publish(&dst);
                    b.acceleration = dst;
                    moved += 1;
                }
            }
            self.free.push(q.slot);
            false
        });
        if moved > 0 {
            c.built(BUILD);
            self.compacted += moved;
            if self.last_report == 0 || scene - self.last_report > 600 {
                self.last_report = scene;
                report!(
                    4,
                    "Ray tracing: {} meshes' BLASes compacted so far",
                    self.compacted
                );
            }
        }
    }
}
impl Drop for Meshes {
    fn drop(&mut self) {
        if self.pool != vk::QueryPool::null() {
            // The tracing shutdown hook runs after device_wait_idle.
            backend::with_device(|d, _, _| unsafe { d.destroy_query_pool(self.pool, None) });
        }
    }
}

#[repr(C)]
#[derive(Copy, Clone, bytemuck::NoUninit)]
pub(super) struct Instance {
    pub transform: [f32; 12],
    pub custom_and_mask: u32,
    pub flags: u32,
    pub address: u64,
}
const _: () = assert!(size_of::<Instance>() == size_of::<vk::AccelerationStructureInstanceKHR>());

pub(super) struct Tlas {
    instances: Buffer,
    scratch: Buffer,
    acceleration: Acceleration,
    capacity: u32,
}
fn instances(address: u64) -> Description<'static> {
    let data = vk::AccelerationStructureGeometryInstancesDataKHR::default().data(Source {
        device_address: address,
    });
    Description::default()
        .geometry_type(vk::GeometryTypeKHR::INSTANCES)
        .geometry(vk::AccelerationStructureGeometryDataKHR { instances: data })
}
impl Tlas {
    pub fn update(
        slot: &mut Option<Self>,
        c: &Commands<'_>,
        ready: &[Instance],
    ) -> Option<vk::AccelerationStructureKHR> {
        let count = u32::try_from(ready.len()).ok()?;
        let top = Info::default()
            .ty(Level::TOP_LEVEL)
            .mode(Mode::BUILD)
            .flags(Flags::PREFER_FAST_TRACE);
        if slot.as_ref().is_none_or(|t| t.capacity < count) {
            let capacity = count.checked_add(count / 2)?.max(256);
            let inputs = [instances(0)];
            let sizes = c.sizes(&top.geometries(&inputs), capacity);
            let instances = c.buffer(
                u64::from(capacity) * size_of::<Instance>() as u64,
                Usage::ACCELERATION_STRUCTURE_BUILD_INPUT_READ_ONLY_KHR,
                true,
            )?;
            let scratch = c.buffer(
                sizes.build_scratch_size + c.align,
                Usage::STORAGE_BUFFER,
                false,
            )?;
            let acceleration =
                c.acceleration(Level::TOP_LEVEL, sizes.acceleration_structure_size)?;
            *slot = Some(Self {
                instances,
                scratch,
                acceleration,
                capacity,
            });
        }
        let t = slot.as_mut()?;
        t.instances.put(0, ready);
        let inputs = [instances(t.instances.address)];
        let info = top
            .geometries(&inputs)
            .dst_acceleration_structure(t.acceleration.handle)
            .scratch_data(vk::DeviceOrHostAddressKHR {
                device_address: t.scratch.address.next_multiple_of(c.align),
            });
        let ranges = [Range::default().primitive_count(count)];
        unsafe {
            c.accel
                .cmd_build_acceleration_structures(c.cmd, &[info], &[&ranges])
        };
        Some(t.acceleration.handle)
    }
}
