//! Graphics/vbocontainer from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: vbocontainer.cpp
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
// Vertex and index buffers embedded in models, flat UI, terrain and rigs.
// Keep the engine's layout, including when a model is relocated as bytes.
use super::{drivers::api as gl, frame_timers, resources};
use crate::{NULL, Ptr};

const ELEMENT: u8 = 1;
const FLOAT: u8 = 2;
const STATIC: u8 = 4;
const DYNAMIC: u8 = 8;
const STREAM: u8 = 16;

#[repr(C)]
#[derive(Default)]
struct Buffer {
    name: u32,
    element: bool,
    capacity: u32,
    size: u32,
    immutable: bool,
    valid: bool,
}
const _: () = {
    assert!(size_of::<Buffer>() == 20);
    assert!(std::mem::offset_of!(Buffer, element) == 4);
    assert!(std::mem::offset_of!(Buffer, capacity) == 8);
    assert!(std::mem::offset_of!(Buffer, size) == 12);
    assert!(std::mem::offset_of!(Buffer, immutable) == 16);
    assert!(std::mem::offset_of!(Buffer, valid) == 17);
};
impl Buffer {
    fn id(&self) -> u32 {
        if self.valid { self.name } else { 0 }
    }
    unsafe fn dispose(&mut self) {
        let old = std::mem::take(self);
        if old.valid && resources::live() {
            // SAFETY: the owner invalidated its handle before the driver
            // can recycle this name. Uploads never change the bound VAO.
            unsafe {
                resources::delete_buffer(old.name);
            }
        }
    }
    unsafe fn fill(&mut self, flags: u8, size: u32, data: Ptr) {
        self.size = size;
        if size == 0 {
            return;
        }
        assert!(!data.is_null() && flags & (ELEMENT | FLOAT) != 0);
        let hint = if flags & STATIC != 0 {
            gl::STATIC_DRAW
        } else if flags & DYNAMIC != 0 {
            gl::DYNAMIC_DRAW
        } else if flags & STREAM != 0 {
            gl::STREAM_DRAW
        } else {
            panic!("missing vertex buffer usage")
        };
        let immutable = hint == gl::STATIC_DRAW;
        let element = flags & ELEMENT != 0;
        // SAFETY: data is readable for size bytes during this call. The
        // context is current and no mapping survives the call.
        unsafe {
            if immutable || !self.valid || self.immutable || element != self.element {
                self.dispose();
                self.name = resources::create_buffer();
                assert_ne!(self.name, 0, "GPU did not create a buffer");
                if immutable {
                    resources::named_buffer_storage(self.name, size.into(), data, 0);
                } else {
                    resources::named_buffer_data(self.name, size.into(), data, hint);
                }
                self.element = element;
                self.immutable = immutable;
                self.capacity = size;
                self.size = size;
                self.valid = true;
                return;
            }
            if size > self.capacity {
                let _zone = frame_timers::zone(c"glBufferData");
                resources::named_buffer_data(self.name, size.into(), NULL, hint);
                self.capacity = size;
            }
            let _zone = frame_timers::zone(c"glMapBufferRange");
            let map = resources::map_named_buffer_range(
                self.name,
                0,
                size.into(),
                gl::MAP_WRITE_BIT | gl::MAP_INVALIDATE_BUFFER_BIT | gl::MAP_INVALIDATE_RANGE_BIT,
            );
            if !map.is_null() {
                std::ptr::copy_nonoverlapping(data, map, size as usize);
                if resources::unmap_named_buffer(self.name) != 0 {
                    return;
                }
            }
            // Mapping can fail, or unmap can report lost storage.
            resources::named_buffer_sub_data(self.name, 0, size.into(), data);
        }
    }
}

// The client calls these with a live inline record. A fresh or released
// record always resolves to GL name zero, including optional mesh streams.
pub(crate) unsafe extern "C" fn initialize_vbo_container_vbo_container(this: Ptr) {
    unsafe { this.cast::<Buffer>().write(Buffer::default()) }
}
pub(crate) unsafe fn vbo_id(object: Ptr) -> u32 {
    unsafe { (*object.cast::<Buffer>()).id() }
}
pub(crate) unsafe extern "C" fn vbo_container_fill(this: Ptr, flags: i8, size: u32, data: Ptr) {
    unsafe { (*this.cast::<Buffer>()).fill(flags as u8, size, data) }
}
pub(crate) unsafe extern "C" fn vbo_container_dispose(this: Ptr) {
    unsafe { (*this.cast::<Buffer>()).dispose() }
}
pub(crate) unsafe extern "C" fn vbo_container_valid(this: Ptr) -> bool {
    unsafe { (*this.cast::<Buffer>()).valid }
}
pub(crate) unsafe extern "C" fn vbo_container_size(this: Ptr) -> u32 {
    let buffer = unsafe { &*this.cast::<Buffer>() };
    if buffer.valid { buffer.size } else { 0 }
}
pub(crate) extern "C" fn vbo_container_offset(_this: Ptr) -> u64 {
    0
}
pub(crate) unsafe extern "C" fn destroy_vbo_container_vbo_container(this: Ptr) {
    unsafe { vbo_container_dispose(this) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reused_model_storage_does_not_expose_an_old_gl_name() {
        let mut words = [0x0bf9_ec80_u32; 5];
        let object = words.as_mut_ptr().cast();
        // SAFETY: aligned inline storage exactly the size of a model buffer.
        unsafe {
            initialize_vbo_container_vbo_container(object);
            assert_eq!(vbo_id(object), 0);
            assert_eq!(vbo_container_size(object), 0);
            assert!(!vbo_container_valid(object));
            (*object.cast::<Buffer>()).name = 19;
            assert_eq!(vbo_id(object), 0);
            assert!(!vbo_container_valid(object));
        }
    }
}
