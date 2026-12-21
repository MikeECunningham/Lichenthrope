// SPDX-License-Identifier: Apache-2.0
//! One persistent mapping per render context. Submissions return buffer names
//! and byte offsets only. No caller can keep a CPU pointer across a grow,
//! device reset, draw, or fence. Loading-screen draws also use this ring.
use super::{
    Allocation,
    layout::{Action, Layout},
};
use crate::{
    NULL, Ptr,
    globals::explicit_renderer,
    graphics::{drivers::api as gl, resources},
};
use std::{cell::RefCell, mem::MaybeUninit, ptr::NonNull};

#[derive(Default)]
struct Ring {
    layout: Layout<Ptr>,
    mapping: Option<Mapping>,
    retired: Vec<u32>,
    texture: u32,
    frame: u64,
    limits: Option<Limits>,
}
struct Mapping {
    buffer: u32,
    base: NonNull<u8>,
}
#[derive(Clone, Copy)]
pub(super) struct Limits {
    pub max: u32,
    pub alignment: u32,
}
thread_local! {
    static ACTIVE: RefCell<Ring> = RefCell::default();
}

impl Ring {
    // Only renderer entry points can borrow a Ring. All driver calls below
    // are made on that thread with the creating context current.
    fn map(&mut self, size: u32) {
        let buffer = resources::create_buffer();
        let flags = gl::MAP_WRITE_BIT | gl::MAP_PERSISTENT_BIT | gl::MAP_COHERENT_BIT;
        // SAFETY: The immutable storage is mapped once
        // for the same length and flags, and retired before replacement.
        let base = unsafe {
            resources::named_buffer_storage(buffer, size.into(), NULL, flags);
            resources::map_named_buffer_range(buffer, 0, size.into(), flags)
        };
        let base = NonNull::new(base).expect("could not map frame upload buffer");
        if let Some(old) = self.mapping.replace(Mapping { buffer, base }) {
            // Earlier commands this frame may still name the old buffer.
            self.retired.push(old.buffer);
            self.clear_texture();
        }
        // The retired buffer won't be written again. The driver retains
        // its backing allocation until the last submitted draw has finished.
        self.layout.reset(size).for_each(delete_fence);
    }
    fn clear_texture(&mut self) {
        if self.texture != 0 {
            resources::delete_texture(std::mem::take(&mut self.texture));
        }
    }
    fn texture(&mut self) -> u32 {
        if self.texture == 0 {
            let mapping = self
                .mapping
                .as_ref()
                .expect("upload before texture binding");
            self.texture = resources::create_texture(gl::TEXTURE_BUFFER);
            resources::texture_buffer(self.texture, gl::RGBA32F, mapping.buffer);
        }
        self.texture
    }
    fn seal(&mut self) {
        self.layout.seal(|| {
            // SAFETY: runs after the draws using this range. A Vulkan
            // timeline serial of zero is valid before the first submit.
            let fence = unsafe { resources::fence_sync(gl::SYNC_GPU_COMMANDS_COMPLETE, 0) };
            assert!(
                explicit_renderer() || !fence.is_null(),
                "GPU fence creation failed"
            );
            fence
        });
    }
    fn write(
        &mut self,
        bytes: u32,
        alignment: u32,
        fill: impl FnOnce(&mut [MaybeUninit<u8>]),
    ) -> Allocation {
        let offset = loop {
            match self.layout.reserve(bytes, alignment) {
                Action::Grow(size) => self.map(size),
                Action::Wait(fence) => wait(fence),
                Action::Seal => self.seal(),
                Action::Allocate(at) => break at,
            }
        };
        let map = self.mapping.as_ref().expect("mapped upload heap");
        // SAFETY: the allocation is in bounds and disjoint from every
        // live submission. Only this scoped writer accesses it. Treat the
        // write-only mapping as uninitialized and never inspect its bytes.
        let dst = unsafe {
            std::slice::from_raw_parts_mut(
                map.base.as_ptr().add(offset as usize).cast(),
                bytes as usize,
            )
        };
        fill(dst);
        #[cfg(windows)]
        if crate::globals::direct3d() {
            super::super::vulkan::dx::dx_written(map.buffer, offset as usize, bytes as usize);
        }
        Allocation {
            buffer: map.buffer,
            offset,
        }
    }
    fn collect(&mut self) {
        for id in self.retired.drain(..) {
            // SAFETY: earlier draws were submitted before retiring the
            // name. The driver owns the allocation until they finish.
            unsafe {
                resources::delete_buffer(id);
            }
        }
    }
    fn limits(&mut self) -> Limits {
        *self.limits.get_or_insert_with(|| {
            let mut max = 0i32;
            let mut alignment = 0i32;
            // SAFETY: these two device queries each write a single GLint.
            unsafe {
                resources::get_integerv(gl::MAX_UNIFORM_BLOCK_SIZE, (&raw mut max).cast());
                resources::get_integerv(
                    gl::UNIFORM_BUFFER_OFFSET_ALIGNMENT,
                    (&raw mut alignment).cast(),
                );
            }
            assert!(max > 0 && alignment > 0, "invalid uniform buffer limits");
            Limits {
                max: max as u32,
                alignment: alignment as u32,
            }
        })
    }
}

fn delete_fence(fence: Ptr) {
    // SAFETY: created by seal and consumed exactly once by wait or reset.
    unsafe { resources::delete_sync(fence) }
}
fn wait(fence: Ptr) {
    // SAFETY: this is the oldest live fence owned by this context.
    let status = unsafe {
        let mut status = resources::client_wait_sync(fence, 0, 0);
        while status == gl::TIMEOUT_EXPIRED {
            status = resources::client_wait_sync(fence, gl::SYNC_FLUSH_COMMANDS_BIT, 100_000_000);
        }
        status
    };
    delete_fence(fence);
    assert!(
        matches!(status, gl::ALREADY_SIGNALED | gl::CONDITION_SATISFIED),
        "GPU wait failed. Refusing to overwrite a pending upload"
    );
}

/// Called before graphics context teardown, never from a TLS destructor.
pub(crate) unsafe fn dispose() {
    let mut ring = ACTIVE.take();
    if resources::live() {
        ring.layout.reset(0).for_each(delete_fence);
        ring.clear_texture();
        if let Some(mapping) = ring.mapping.take() {
            ring.retired.push(mapping.buffer);
        }
        ring.collect();
    }
}
pub(crate) unsafe fn frame_ring_end_frame() {
    ACTIVE.with_borrow_mut(|ring| {
        ring.seal();
        ring.collect();
        ring.frame = ring.frame.wrapping_add(1);
    });
}
pub(crate) fn frame_ring_frame() -> u64 {
    ACTIVE.with_borrow(|ring| ring.frame)
}
pub(crate) unsafe fn frame_ring_buffer_texture() -> u32 {
    ACTIVE.with_borrow_mut(Ring::texture)
}
pub(super) fn limits() -> Limits {
    ACTIVE.with_borrow_mut(Ring::limits)
}
pub(super) fn write(
    bytes: u32,
    alignment: u32,
    fill: impl FnOnce(&mut [MaybeUninit<u8>]),
) -> Allocation {
    ACTIVE.with_borrow_mut(|ring| ring.write(bytes, alignment, fill))
}
