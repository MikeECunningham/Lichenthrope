//! One graphics queue, two command pools and a monotonically increasing GPU
//! timeline. Each flush borrows another command buffer from the same pool.
//! Reuse starts only after the last submit for that slot has completed.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
use super::{
    display::{Display, Target},
    startup::Gpu,
};
use ash::vk::{self, Handle};
use std::{sync::Arc, time::Instant};
type Result<T> = std::result::Result<T, vk::Result>;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(super) struct Diagnostics {
    pub submits: u32,
    pub waits: u32,
    pub wait_ms: f64,
    pub slot_wait_ms: f64,
}

#[derive(Default)]
struct Frame {
    pool: vk::CommandPool,
    acquired: vk::Semaphore,
    buffers: Vec<vk::CommandBuffer>,
    used: usize,
    last: u64,
}

#[derive(Default)]
struct Timeline {
    completed: u64,
    submitted: u64,
    recorded: bool,
}
impl Timeline {
    fn observe(&mut self, value: u64) {
        self.completed = self.completed.max(value);
    }
    fn next(&self) -> u64 {
        self.submitted + 1
    }
    fn fence(&self) -> u64 {
        self.submitted + u64::from(self.recorded)
    }
    fn submitted(&mut self) -> u64 {
        self.recorded = false;
        self.submitted += 1;
        self.submitted
    }
    fn needs_flush(&self, serial: u64) -> bool {
        serial > self.submitted
    }
}

/// Only the graphics thread owns a Stream. No borrow may cross into
/// user code (render hooks, pipeline release, blit or device recovery).
pub(super) struct Stream {
    pub gpu: Arc<Gpu>,
    pub display: Display,
    pub last: Diagnostics,
    diag: Diagnostics,
    frames: [Frame; 2],
    active: usize,
    command: vk::CommandBuffer,
    semaphore: vk::Semaphore,
    serial: Timeline,
}

impl Drop for Stream {
    fn drop(&mut self) {
        // Shutdown has waited for the device. Construction failures have
        // submitted nothing, and can clean up a partially initialized slot.
        let api = &self.gpu.device;
        unsafe {
            for frame in &self.frames {
                if !frame.acquired.is_null() {
                    api.destroy_semaphore(frame.acquired, None);
                }
                if !frame.pool.is_null() {
                    api.destroy_command_pool(frame.pool, None);
                }
            }
            if !self.semaphore.is_null() {
                api.destroy_semaphore(self.semaphore, None);
            }
        }
    }
}

impl Stream {
    pub fn new(gpu: Arc<Gpu>, vsync: bool) -> Result<Self> {
        let display = Display::new(&gpu, vsync)?;
        let mut queue = Self {
            gpu,
            display,
            last: Diagnostics::default(),
            diag: Diagnostics::default(),
            frames: Default::default(),
            active: 0,
            command: vk::CommandBuffer::null(),
            semaphore: vk::Semaphore::null(),
            serial: Timeline::default(),
        };
        let pool = vk::CommandPoolCreateInfo::default()
            .flags(vk::CommandPoolCreateFlags::TRANSIENT)
            .queue_family_index(queue.gpu.family);
        let binary = vk::SemaphoreCreateInfo::default();
        let device = &queue.gpu.device;
        for slot in &mut queue.frames {
            slot.pool = unsafe { device.create_command_pool(&pool, None)? };
            slot.acquired = unsafe { device.create_semaphore(&binary, None)? };
        }
        let mut timeline =
            vk::SemaphoreTypeCreateInfo::default().semaphore_type(vk::SemaphoreType::TIMELINE);
        queue.semaphore =
            unsafe { device.create_semaphore(&binary.push_next(&mut timeline), None)? };
        queue.begin()?;
        Ok(queue)
    }
    pub fn fence(&self) -> u64 {
        self.serial.fence()
    }
    pub fn recording(&self) -> u64 {
        self.serial.next()
    }
    pub fn needs_flush(&self, serial: u64) -> bool {
        self.serial.needs_flush(serial)
    }
    pub fn command(&self) -> vk::CommandBuffer {
        self.command
    }
    pub fn record(&mut self) -> vk::CommandBuffer {
        self.serial.recorded = true;
        self.command
    }
    pub fn completed(&mut self) -> u64 {
        if let Ok(value) = unsafe { self.gpu.device.get_semaphore_counter_value(self.semaphore) } {
            self.serial.observe(value)
        }
        self.serial.completed
    }
    fn wait_for(&mut self, serial: u64, timeout: u64, slot: bool) -> Result<()> {
        let info = vk::SemaphoreWaitInfo::default()
            .semaphores(std::slice::from_ref(&self.semaphore))
            .values(std::slice::from_ref(&serial));
        let start = Instant::now();
        let result = unsafe { self.gpu.device.wait_semaphores(&info, timeout) };
        let elapsed = start.elapsed().as_secs_f64() * 1e3;
        if slot {
            self.diag.slot_wait_ms += elapsed;
        } else {
            self.diag.wait_ms += elapsed;
            self.diag.waits += 1;
        }
        result?;
        self.serial.observe(serial);
        Ok(())
    }
    pub fn wait(&mut self, serial: u64, timeout: u64) -> bool {
        if self.needs_flush(serial) {
            return false;
        }
        match self.wait_for(serial, timeout, false) {
            Ok(()) => true,
            Err(vk::Result::TIMEOUT) => false,
            Err(e) => {
                report!(16, "Vulkan: vkWaitSemaphores: {e}");
                false
            }
        }
    }
    fn begin(&mut self) -> Result<u64> {
        let serial = self.frames[self.active].last;
        if serial > self.completed() {
            self.wait_for(serial, u64::MAX, true)?;
        }
        let slot = &mut self.frames[self.active];
        unsafe {
            self.gpu
                .device
                .reset_command_pool(slot.pool, vk::CommandPoolResetFlags::empty())?;
        }
        slot.used = 0;
        self.begin_commands()?;
        Ok(self.serial.completed)
    }
    fn begin_commands(&mut self) -> Result<()> {
        let frame = &mut self.frames[self.active];
        let device = &self.gpu.device;
        if frame.used == frame.buffers.len() {
            let alloc = vk::CommandBufferAllocateInfo::default()
                .command_pool(frame.pool)
                .level(vk::CommandBufferLevel::PRIMARY)
                .command_buffer_count(1);
            frame
                .buffers
                .extend(unsafe { device.allocate_command_buffers(&alloc)? });
        }
        let cmd = frame.buffers[frame.used];
        let info = vk::CommandBufferBeginInfo::default()
            .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);
        unsafe { device.begin_command_buffer(cmd, &info)? };
        frame.used += 1;
        self.command = cmd;
        Ok(())
    }
    fn submit(&mut self, target: Option<Target>) -> Result<()> {
        let device = &self.gpu.device;
        unsafe { device.end_command_buffer(self.command)? };
        let commands = [vk::CommandBufferSubmitInfo::default().command_buffer(self.command)];
        let timeline = vk::SemaphoreSubmitInfo::default()
            .stage_mask(vk::PipelineStageFlags2::ALL_COMMANDS)
            .semaphore(self.semaphore)
            .value(self.recording());
        let mut signals = [timeline, vk::SemaphoreSubmitInfo::default()];
        let wait;
        let mut submit = vk::SubmitInfo2::default().command_buffer_infos(&commands);
        if let Some(image) = target {
            wait = [vk::SemaphoreSubmitInfo::default()
                .semaphore(image.acquired)
                .stage_mask(vk::PipelineStageFlags2::ALL_TRANSFER)];
            signals[1] = signals[1]
                .semaphore(image.rendered)
                .stage_mask(vk::PipelineStageFlags2::ALL_COMMANDS);
            submit = submit.wait_semaphore_infos(&wait);
        }
        submit = submit.signal_semaphore_infos(&signals[..1 + usize::from(target.is_some())]);
        unsafe { device.queue_submit2(self.gpu.queue, &[submit], vk::Fence::null())? };
        self.diag.submits += 1;
        self.frames[self.active].last = self.serial.submitted();
        self.command = vk::CommandBuffer::null();
        Ok(())
    }
    pub fn flush(&mut self) -> Result<()> {
        self.submit(None)?;
        self.begin_commands()
    }
    pub fn acquire(&mut self) -> Result<Option<Target>> {
        self.display
            .acquire(&self.gpu, self.frames[self.active].acquired)
    }
    pub fn present(&mut self, target: Option<Target>) -> Result<u64> {
        self.submit(target)?;
        if let Some(image) = target {
            self.diag.slot_wait_ms += self.display.show(image)?;
        }
        self.active = (self.active + 1) % self.frames.len();
        let completed = self.begin()?;
        self.last = std::mem::take(&mut self.diag);
        Ok(completed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fences_only_include_a_recording_if_it_contains_work() {
        let mut s = Timeline::default();
        assert_eq!(s.fence(), 0);
        for value in 1..=12 {
            s.recorded = true;
            assert_eq!(s.next(), value);
            assert_eq!(s.fence(), value);
            assert!(s.needs_flush(value));
            assert_eq!(s.submitted(), value);
            assert_eq!(s.fence(), value);
            assert!(!s.needs_flush(value));
            s.observe(value);
            s.observe(value - 1);
            assert_eq!(s.completed, value);
        }
        assert_eq!(std::mem::size_of::<Diagnostics>(), 24);
    }
}
