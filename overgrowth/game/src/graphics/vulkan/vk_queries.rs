//! GL-style occlusion and timestamps backed by Vulkan query pools. A GL
//! occlusion query can span several dynamic rendering passes. Each needs its
//! own slot and their samples are summed before the GL result is published.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
use super::vk_backend::{self as backend, hooks};
use ash::{Device, vk};
use std::{cell::RefCell, collections::HashMap};
const REGIONS: u32 = 8;
const VISIBLE: u64 = 1_000_000;

struct Pool {
    handle: vk::QueryPool,
    capacity: u32,
    used: u32,
}

impl Pool {
    fn new(device: &Device, kind: vk::QueryType, capacity: u32) -> Option<Self> {
        let info = vk::QueryPoolCreateInfo::default()
            .query_type(kind)
            .query_count(capacity * REGIONS);
        let handle = unsafe { device.create_query_pool(&info, None) }
            .map_err(|e| eprintln!("Vulkan query pool: {e}"))
            .ok()?;
        Some(Self {
            handle,
            capacity,
            used: 0,
        })
    }
    fn reset(&mut self, device: &Device, cmd: vk::CommandBuffer, region: u32) {
        unsafe {
            device.cmd_reset_query_pool(cmd, self.handle, self.capacity * region, self.capacity);
        }
        self.used = 0;
    }
    fn allocate(&mut self, region: u32) -> Option<u32> {
        if self.used >= self.capacity {
            return None;
        }
        let slot = region * self.capacity + self.used;
        self.used += 1;
        Some(slot)
    }
}

struct Pools {
    device: Device,
    samples: Pool,
    timestamps: Option<Pool>,
    mask: u64,
    period: f64,
    precise: vk::QueryControlFlags,
}

impl Pools {
    fn create() -> Option<Self> {
        let (device, bits, period, flags) = backend::query_support();
        let samples = Pool::new(&device, vk::QueryType::OCCLUSION, 512)?;
        let timestamps = if bits == 0 {
            None
        } else {
            Pool::new(&device, vk::QueryType::TIMESTAMP, 8192)
        };
        let mask = u64::MAX
            .checked_shr(64_u32.saturating_sub(bits))
            .unwrap_or(0);
        let precise = if flags {
            vk::QueryControlFlags::PRECISE
        } else {
            vk::QueryControlFlags::empty()
        };
        Some(Self {
            device,
            samples,
            timestamps,
            period,
            mask,
            precise,
        })
    }
    fn reset(&mut self, cmd: vk::CommandBuffer, region: u32) {
        self.samples.reset(&self.device, cmd, region);
        if let Some(pool) = &mut self.timestamps {
            pool.reset(&self.device, cmd, region);
        }
    }
    fn read(&self, query: &mut Query) -> u64 {
        if let Some(value) = query.value {
            return value;
        }
        let (pool, fallback) = if query.timestamp {
            (self.timestamps.as_ref(), 0)
        } else {
            (Some(&self.samples), VISIBLE)
        };
        let Some(pool) = pool else { return fallback };
        let mut sum = 0u64;
        for slot in query.slots.iter() {
            let mut value = 0u64;
            let read = unsafe {
                self.device.get_query_pool_results(
                    pool.handle,
                    slot,
                    std::slice::from_mut(&mut value),
                    vk::QueryResultFlags::TYPE_64 | vk::QueryResultFlags::WAIT,
                )
            };
            if let Err(e) = read {
                eprintln!("Vulkan query result: {e}");
                sum = fallback;
                break;
            }
            if query.timestamp {
                value = ((value & self.mask) as f64 * self.period) as u64;
            }
            sum = sum.saturating_add(value);
        }
        query.value = Some(sum);
        sum
    }
}

impl Drop for Pools {
    fn drop(&mut self) {
        // Only called by the device shutdown hook, after the idle wait.
        unsafe {
            self.device.destroy_query_pool(self.samples.handle, None);
            if let Some(pool) = &self.timestamps {
                self.device.destroy_query_pool(pool.handle, None);
            }
        }
    }
}

/// Timestamps and a single uninterrupted draw pass don't allocate.
#[derive(Default)]
struct Slots {
    first: Option<u32>,
    rest: Vec<u32>,
}
impl Slots {
    fn push(&mut self, slot: u32) {
        if self.first.is_none() {
            self.first = Some(slot)
        } else {
            self.rest.push(slot)
        }
    }
    fn iter(&self) -> impl Iterator<Item = u32> + '_ {
        self.first.into_iter().chain(self.rest.iter().copied())
    }
    fn clear(&mut self) {
        self.first = None;
        self.rest.clear();
    }
}

#[derive(Default)]
struct Query {
    timestamp: bool,
    slots: Slots,
    region: u32,
    serial: u64,
    value: Option<u64>,
}
impl Query {
    fn reset(&mut self, region: u32, timestamp: bool) {
        self.timestamp = timestamp;
        self.slots.clear();
        self.region = region;
        self.serial = backend::vk_backend_recording_serial();
        self.value = None;
    }
}

#[derive(Default)]
struct Queries {
    names: HashMap<u32, Query>,
    pools: Option<Box<Pools>>,
    attempted: bool,
    region: u32,
    pass: bool,
    active: Option<u32>,
    open: Option<u32>,
}

fn commands() -> vk::CommandBuffer {
    backend::commands()
}

impl Queries {
    fn start_slot(&mut self) {
        let (Some(id), Some(pools)) = (self.active, self.pools.as_mut()) else {
            return;
        };
        let query = self.names.get_mut(&id).expect("active occlusion query");
        let Some(slot) = pools.samples.allocate(self.region) else {
            query.value = Some(VISIBLE);
            self.active = None;
            return;
        };
        unsafe {
            pools
                .device
                .cmd_begin_query(commands(), pools.samples.handle, slot, pools.precise)
        };
        query.slots.push(slot);
        self.open = Some(slot);
    }
    fn end_slot(&mut self) {
        let Some(slot) = self.open.take() else { return };
        let pools = self.pools.as_ref().unwrap();
        unsafe {
            pools
                .device
                .cmd_end_query(commands(), pools.samples.handle, slot)
        };
        self.names.get_mut(&self.active.unwrap()).unwrap().serial =
            backend::vk_backend_recording_serial();
    }
    fn finish(&mut self) {
        self.end_slot();
        if let Some(id) = self.active.take() {
            let query = self.names.get_mut(&id).unwrap();
            if query.slots.first.is_none() {
                query.value = Some(0);
            }
        }
    }
    fn advance(&mut self, cmd: vk::CommandBuffer) {
        let Some(pools) = self.pools.as_mut() else {
            return;
        };
        self.region = (self.region + 1) % REGIONS;
        // Keep a completed value even if the caller has not polled it before
        // this frame's ring region is reused.
        for (&id, q) in &mut self.names {
            if q.region == self.region && q.value.is_none() && q.slots.first.is_some() {
                if self.active == Some(id) {
                    // A caller has held an unfinished query for the entire ring.
                    // Don't let it alias a new slot or wait for an unissued end.
                    self.active = None;
                    self.open = None;
                    q.value = Some(VISIBLE);
                } else {
                    pools.read(q);
                }
            }
        }
        pools.reset(cmd, self.region);
    }
}

thread_local! {static STATE:RefCell<Queries>=RefCell::new(Queries::default());}

unsafe extern "C" fn frame_begin() {
    if STATE.with_borrow(|q| q.pools.is_some()) {
        let cmd = backend::start_compute();
        STATE.with_borrow_mut(|q| q.advance(cmd));
    }
}
extern "C" fn shutdown() {
    drop(STATE.take());
}

fn ensure() -> bool {
    if let Some(ready) = STATE.with_borrow(|q| q.attempted.then(|| q.pools.is_some())) {
        return ready;
    }
    if !backend::vk_backend_ready() {
        return false;
    }
    // TransferCommands may end a pass and invoke on_pass_end. Do not hold
    // the query registry across a call back into rendering.
    let cmd = backend::start_compute();
    hooks::register(hooks::Owner::Queries, shutdown, Some(frame_begin));
    STATE.with_borrow_mut(|q| {
        q.attempted = true;
        q.pools = Pools::create().map(Box::new);
        if let Some(pools) = &mut q.pools {
            pools.reset(cmd, q.region);
            true
        } else {
            false
        }
    })
}

pub(crate) fn vk_queries_create(timestamp: bool) -> u32 {
    #[cfg(windows)]
    if crate::globals::direct3d() {
        return crate::graphics::state::next_render_id();
    }
    let id = crate::graphics::state::next_render_id();
    STATE.with_borrow_mut(|q| {
        q.names.insert(
            id,
            Query {
                timestamp,
                ..Default::default()
            },
        );
    });
    id
}
pub(crate) fn vk_queries_delete(id: u32) {
    #[cfg(windows)]
    if crate::globals::direct3d() {
        return super::dx::dx_query_delete(id);
    }
    STATE.with_borrow_mut(|q| {
        if q.active == Some(id) {
            q.finish();
        }
        q.names.remove(&id);
    });
}
pub(crate) fn vk_queries_begin_occlusion(id: u32) {
    #[cfg(windows)]
    if crate::globals::direct3d() {
        return super::dx::dx_query_begin(id);
    }
    if !ensure() {
        return;
    }
    STATE.with_borrow_mut(|q| {
        q.finish();
        q.names.entry(id).or_default().reset(q.region, false);
        q.active = Some(id);
        if q.pass {
            q.start_slot();
        }
    });
}
pub(crate) fn vk_queries_end_occlusion() {
    #[cfg(windows)]
    if crate::globals::direct3d() {
        return super::dx::dx_query_end();
    }
    STATE.with_borrow_mut(Queries::finish)
}
pub(crate) fn vk_queries_write_timestamp(id: u32) {
    #[cfg(windows)]
    if crate::globals::direct3d() {
        return super::dx::dx_timestamp(id);
    }
    if !ensure() {
        return;
    }
    STATE.with_borrow_mut(|q| {
        if q.active == Some(id) {
            q.finish();
        }
        let query = q.names.entry(id).or_default();
        query.reset(q.region, true);
        let pools = q.pools.as_mut().unwrap();
        if let Some(pool) = &mut pools.timestamps
            && let Some(slot) = pool.allocate(q.region)
        {
            unsafe {
                pools.device.cmd_write_timestamp2(
                    commands(),
                    vk::PipelineStageFlags2::ALL_COMMANDS,
                    pool.handle,
                    slot,
                );
            }
            query.slots.push(slot);
        } else {
            query.value = Some(0);
        }
    });
}
pub(crate) fn vk_queries_available(id: u32) -> bool {
    #[cfg(windows)]
    if crate::globals::direct3d() {
        return super::dx::dx_query_ready(id);
    }
    STATE.with_borrow(|q| {
        if q.active == Some(id) {
            return false;
        }
        q.pools.is_none()
            || q.names.get(&id).is_none_or(|item| {
                item.value.is_some() || backend::vk_backend_completed_serial() >= item.serial
            })
    })
}
pub(crate) fn vk_queries_result(id: u32) -> u64 {
    #[cfg(windows)]
    if crate::globals::direct3d() {
        return super::dx::dx_query_result(id);
    }
    let pending = STATE.with_borrow(|q| {
        if q.pools.is_none() {
            return Err(VISIBLE);
        }
        let Some(item) = q.names.get(&id) else {
            return Err(0);
        };
        if q.active == Some(id) {
            return Err(0);
        }
        item.value.map_or(Ok(item.serial), Err)
    });
    // Waiting on a recording can flush and end a pass. Drop the borrow
    // before waiting, then reborrow by the stable GL name.
    match pending {
        Err(ready) => ready,
        Ok(serial) => {
            if !unsafe { backend::vk_backend_wait_serial(serial, u64::MAX) } {
                return 0;
            }
            STATE.with_borrow_mut(|q| {
                let Some(pools) = &q.pools else {
                    return VISIBLE;
                };
                q.names.get_mut(&id).map_or(0, |item| pools.read(item))
            })
        }
    }
}
pub(crate) fn vk_queries_on_pass_begin() {
    STATE.with_borrow_mut(|q| {
        q.pass = true;
        q.start_slot();
    })
}
pub(crate) fn vk_queries_on_pass_end() {
    STATE.with_borrow_mut(|q| {
        q.end_slot();
        q.pass = false;
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn single_pass_uses_inline_storage_and_reuses_spill_capacity() {
        let mut slots = Slots::default();
        slots.push(6);
        assert_eq!(slots.rest.capacity(), 0);
        slots.push(9);
        slots.push(11);
        assert_eq!(slots.iter().collect::<Vec<_>>(), [6, 9, 11]);
        let allocated = slots.rest.capacity();
        slots.clear();
        slots.push(12);
        assert_eq!(slots.iter().collect::<Vec<_>>(), [12]);
        assert_eq!(slots.rest.capacity(), allocated);
    }
    #[test]
    fn region_overflow_does_not_borrow_the_next_frames_queries() {
        let mut pool = Pool {
            handle: vk::QueryPool::null(),
            capacity: 2,
            used: 0,
        };
        assert_eq!(pool.allocate(3), Some(6));
        assert_eq!(pool.allocate(3), Some(7));
        assert_eq!(pool.allocate(3), None);
    }
}
