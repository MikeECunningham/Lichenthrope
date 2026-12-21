//! Graphics/vboringcontainer from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: vboringcontainer.cpp
//      Developer: Wolfire Games LLC
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
//
//
//   Copyright 2022 Wolfire Games LLC
//
//   Licensed under the Apache License, Version 2.0 (the "License");
//   you may not use this file except in compliance with the License.
//   You may obtain a copy of the License at
//
//       http://www.apache.org/licenses/LICENSE-2.0
//
//   Unless required by applicable law or agreed to in writing, software
//   distributed under the License is distributed on an "AS IS" BASIS,
//   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//   See the License for the specific language governing permissions and
//   limitations under the License.
//
//-----------------------------------------------------------------------------
// The VBO and uniform handle records also live inline in legacy models.
// Preserve their C layout, but keep CPU addresses private to stream.rs.
mod layout;
mod stream;
pub(crate) use stream::{
    dispose, frame_ring_buffer_texture, frame_ring_end_frame, frame_ring_frame,
};

use super::{drivers::api as gl, frame_timers, resources};
use crate::{NULL, Ptr};
use std::{
    mem::MaybeUninit,
    sync::atomic::{AtomicU32, Ordering},
};

const ELEMENT: u8 = 1;
const FLOAT: u8 = 2;
const STATIC: u8 = 4;
const DYNAMIC: u8 = 8;
const STREAM: u8 = 16;
const FORCE: u8 = 32;
const FRAME: u8 = 64;
const ALIGN: u32 = 64;
const NONE: u32 = u32::MAX;

pub(crate) struct Allocation {
    pub(crate) buffer: u32,
    pub(crate) offset: u32,
}
fn length(size: usize) -> u32 {
    assert!(
        size <= layout::MAX as usize,
        "GPU transfer exceeds the signed offset range"
    );
    size as u32
}
fn padded(size: u32, alignment: u32) -> u32 {
    size.checked_next_multiple_of(alignment)
        .filter(|&n| n <= layout::MAX)
        .expect("GPU transfer alignment overflow")
}

/// The source must remain readable throughout the copy. Native attribute
/// and uniform records may contain padding. Preserve it without reading it.
unsafe fn source<'a>(data: Ptr, size: u32) -> &'a [MaybeUninit<u8>] {
    if size == 0 {
        return &[];
    }
    assert!(!data.is_null());
    unsafe { std::slice::from_raw_parts(data.cast(), size as usize) }
}
fn copy(src: &[MaybeUninit<u8>], alignment: u32) -> Allocation {
    let bytes = padded(length(src.len()), alignment);
    let _zone = frame_timers::zone(c"memcpy");
    stream::write(bytes, alignment, |dst| {
        dst[..src.len()].copy_from_slice(src)
    })
}

/// Only the active context owner can upload. These slices contain no
/// padding and their bounds determine the size of the GPU reservation.
pub(crate) unsafe fn upload<T: bytemuck::NoUninit>(data: &[T], alignment: u32) -> Allocation {
    let bytes: &[u8] = bytemuck::cast_slice(data);
    stream::write(length(bytes.len()), alignment, |dst| {
        dst.write_copy_of_slice(bytes);
    })
}

/// The mesh shader has just one buffer-texture binding for both poses.
/// A growth or wrap must never separate them. Missing history reuses the
/// current pose without making a duplicate GPU upload.
pub(crate) unsafe fn upload_poses(
    current: &[[f32; 16]],
    previous: Option<&[[f32; 16]]>,
) -> (i32, i32) {
    let prev = previous
        .filter(|p| p.len() == current.len())
        .unwrap_or_default();
    let a: &[u8] = bytemuck::cast_slice(current);
    let b: &[u8] = bytemuck::cast_slice(prev);
    let bytes = length(a.len() + b.len());
    let allocation = stream::write(bytes, 16, |dst| {
        let (now, before) = dst.split_at_mut(a.len());
        now.write_copy_of_slice(a);
        before.write_copy_of_slice(b);
    });
    let base = (allocation.offset / 16) as i32;
    let last = if b.is_empty() {
        base
    } else {
        base + (a.len() / 16) as i32
    };
    (base, last)
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Vertex {
    name: u32,
    flags: u8,
    element: bool,
    force_reload: bool,
    offset: u32,
    next: u32,
    allocated: u32,
    used: u32,
    capacity: u32,
    desired: u32,
    target: u32,
    hint: u32,
    multiplier: u32,
    shared: bool,
    frame: u64,
    warned: bool,
}
const _: () = {
    assert!(size_of::<Vertex>() == 64);
    assert!(std::mem::offset_of!(Vertex, offset) == 8);
    assert!(std::mem::offset_of!(Vertex, target) == 32);
    assert!(std::mem::offset_of!(Vertex, shared) == 44);
    assert!(std::mem::offset_of!(Vertex, frame) == 48);
    assert!(std::mem::offset_of!(Vertex, warned) == 56);
};

impl Vertex {
    fn new(bytes: u32, flags: u8, ignore: bool) -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let element = flags & ELEMENT != 0;
        assert!(
            element || flags & FLOAT != 0,
            "missing vertex buffer target"
        );
        let mut v = Self {
            name: NONE,
            flags,
            element,
            force_reload: flags & FORCE != 0,
            shared: flags & FRAME != 0,
            frame: u64::MAX,
            multiplier: 32 + NEXT.fetch_add(1, Ordering::Relaxed) % 32,
            target: if element {
                gl::ELEMENT_ARRAY_BUFFER
            } else {
                gl::ARRAY_BUFFER
            },
            ..Default::default()
        };
        v.hint(bytes, flags, ignore);
        v
    }
    fn hint(&mut self, size: u32, flags: u8, ignore: bool) {
        let hint = if flags & STATIC != 0 {
            gl::STATIC_DRAW
        } else if flags & DYNAMIC != 0 {
            gl::DYNAMIC_DRAW
        } else if flags & STREAM != 0 {
            gl::STREAM_DRAW
        } else {
            panic!("missing vertex buffer usage")
        };
        if self.hint != hint {
            self.hint = hint;
            self.next = self.capacity;
        }
        let scale = if ignore || hint == gl::STATIC_DRAW {
            1
        } else {
            self.multiplier
        };
        self.desired = padded(size, ALIGN)
            .checked_mul(scale)
            .expect("vertex capacity overflow");
    }
    fn valid(&self) -> bool {
        self.name != NONE && self.name != 0
    }
    /// A hint can shrink or be zero. Orphaning must still allocate room
    /// for this write, and a larger dynamic stream grows geometrically.
    fn reserve(&mut self) -> bool {
        let allocate = self.allocated > self.capacity.saturating_sub(self.next);
        if allocate {
            let mut size = self.desired.max(ALIGN);
            while size < self.allocated {
                size = size.checked_mul(4).unwrap_or(self.allocated);
            }
            self.capacity = size;
            self.desired = size;
            self.next = 0;
        }
        self.offset = self.next;
        self.next += self.allocated;
        allocate
    }
    fn shared_fill(&mut self, allocation: Option<Allocation>, size: u32, frame: u64) {
        (self.name, self.offset) = allocation.map_or((NONE, 0), |a| (a.buffer, a.offset));
        self.used = size;
        self.allocated = padded(size, ALIGN);
        self.frame = frame;
        self.warned = false;
    }
    unsafe fn fill(&mut self, size: u32, data: Ptr) {
        let bytes = unsafe { source(data, size) };
        if self.shared {
            let allocation = (!bytes.is_empty()).then(|| copy(bytes, ALIGN));
            self.shared_fill(allocation, size, frame_ring_frame());
            return;
        }
        if bytes.is_empty() {
            return;
        }
        self.used = size;
        self.allocated = padded(size, ALIGN);
        let fresh = !self.valid();
        let allocate = self.reserve();
        // SAFETY: the current context owns this buffer. Reserve guarantees
        // that offset..offset + used fits, even with a smaller new hint.
        unsafe {
            if fresh {
                self.name = resources::create_buffer();
                assert!(self.valid(), "GPU did not create a vertex buffer");
            }

            if allocate {
                let _zone = frame_timers::zone(if fresh {
                    c"Create VBORingContainer buffer"
                } else {
                    c"Orphan VBORingContainer buffer"
                });
                resources::named_buffer_data(self.name, self.capacity.into(), NULL, self.hint);
            }
            {
                let _zone = frame_timers::zone(c"glBufferSubData");
                resources::named_buffer_sub_data(
                    self.name,
                    self.offset.into(),
                    self.used.into(),
                    data,
                );
            }
        }
    }
    unsafe fn dispose(&mut self) {
        if self.valid() && !self.shared && resources::live() {
            unsafe {
                resources::delete_buffer(self.name);
            }
        }
        self.name = NONE;
        self.next = self.capacity;
        self.offset = 0;
        self.used = 0;
        self.allocated = 0;
    }
}

// Callers supply the initialized 64-byte record, exclusively for mutation.
// The constructor writes all fields before any of the accessors can run.
pub(crate) unsafe fn initialize_vbo_ring_container_vbo_ring_container(
    this: Ptr,
    size: u32,
    flags: i8,
    ignore: bool,
) {
    unsafe {
        this.cast::<Vertex>()
            .write(Vertex::new(size, flags as u8, ignore))
    }
}
pub(crate) unsafe fn new_ring(ring: Ptr, size: u32, flags: i8) {
    unsafe { initialize_vbo_ring_container_vbo_ring_container(ring, size, flags, false) }
}
pub(crate) unsafe extern "C" fn vbo_ring_container_set_hint(
    this: Ptr,
    size: u32,
    flags: i8,
    ignore: bool,
) {
    unsafe { (*this.cast::<Vertex>()).hint(size, flags as u8, ignore) }
}
pub(crate) unsafe extern "C" fn vbo_ring_container_fill(this: Ptr, size: u32, data: Ptr) {
    unsafe { (*this.cast::<Vertex>()).fill(size, data) }
}
pub(crate) unsafe extern "C" fn vbo_ring_container_dispose(this: Ptr) {
    unsafe { (*this.cast::<Vertex>()).dispose() }
}
pub(crate) unsafe extern "C" fn vbo_ring_container_id(this: Ptr) -> u32 {
    let v = unsafe { &mut *this.cast::<Vertex>() };
    if !v.valid() {
        return 0;
    }
    if v.shared && v.frame != frame_ring_frame() {
        if !v.warned {
            crate::logging::Line::new(16, b"__", b"vboringcontainer.cpp", 257)
                .bytes(b"Discarding a stale frame-ring vertex binding")
                .newline();
            v.warned = true;
        }
        return 0;
    }
    v.name
}
/// Read the handle and its byte offset from the same upload. A ring
/// handle for an earlier frame has already given its storage back.
pub(super) unsafe fn vertex_source(ring: Ptr) -> super::vertex_layout::Source {
    use super::vertex_layout::Source;
    let v = unsafe { &*ring.cast::<Vertex>() };
    if v.valid() && (!v.shared || v.frame == frame_ring_frame()) {
        Source::packed(v.name, v.offset.into(), 0)
    } else {
        Source::default()
    }
}
pub(crate) unsafe extern "C" fn vbo_ring_container_valid(this: Ptr) -> bool {
    let v = unsafe { &*this.cast::<Vertex>() };
    v.valid() && (!v.shared || v.frame == frame_ring_frame())
}
pub(crate) unsafe extern "C" fn vbo_ring_container_size(this: Ptr) -> u32 {
    if unsafe { vbo_ring_container_valid(this) } {
        unsafe { (*this.cast::<Vertex>()).used }
    } else {
        0
    }
}
pub(crate) unsafe extern "C" fn vbo_ring_container_offset(this: Ptr) -> u64 {
    if unsafe { vbo_ring_container_valid(this) } {
        unsafe { (*this.cast::<Vertex>()).offset.into() }
    } else {
        0
    }
}
#[unsafe(export_name = "_ZN16VBORingContainerD1Ev")]
pub(crate) unsafe extern "C" fn destroy_vbo_ring_container_vbo_ring_container(this: Ptr) {
    unsafe { vbo_ring_container_dispose(this) }
}

pub(crate) unsafe fn upload_uniform(data: Ptr, size: u64) -> Allocation {
    let limits = stream::limits();
    assert!(size <= u64::from(limits.max));
    let src = unsafe { source(data, size as u32) };
    stream::write(size as u32, limits.alignment, |dst| {
        dst.copy_from_slice(src)
    })
}
pub(crate) fn alignment() -> u32 {
    stream::limits().alignment
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shrinking_hint_and_zero_hint_still_fit_the_next_write() {
        let mut v = Vertex::new(0, FLOAT | STREAM, false);
        v.allocated = 128;
        assert!(v.reserve() && v.capacity >= 128);
        v.hint(1, STATIC, false);
        v.allocated = 256;
        assert!(v.reserve() && v.capacity >= 256);
        assert_eq!(v.offset, 0);
        // An oversized write raises the growth target. Supply a new
        // hint as a caller that is resizing back down would.
        v.hint(1, STATIC, false);
        v.allocated = 64;
        assert!(v.reserve());
        assert_eq!(v.capacity, ALIGN);
    }
    #[test]
    fn empty_shared_fills_retire_a_previous_buffer() {
        let mut v = Vertex::new(1024, FLOAT | STREAM | FRAME, false);
        v.name = 55;
        v.offset = 512;
        v.shared_fill(None, 0, 4);
        assert!(!v.valid());
        assert_eq!((v.offset, v.used, v.allocated), (0, 0, 0));
    }
}
