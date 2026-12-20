//! Sound/al_audio_source from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: al_audio_source.cpp
//      Developer: Wolfire Games LLC
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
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

use super::mixer;
use crate::{
    Ptr,
    view::{
        self,
        handles::{BUFFERS, buffer},
    },
};
const BOUND: usize = 8;
const QUEUED: usize = 24;
const FAILED: usize = 48;
unsafe fn id(this: Ptr) -> u32 {
    unsafe { this.cast::<u32>().read() }
}
pub(crate) unsafe extern "C" fn initialize_al_audio_source_al_audio_source(this: Ptr) {
    unsafe {
        this.cast::<u32>().write(u32::MAX);
        buffer::new(this.add(BOUND));
        view::owners::vector(this.add(QUEUED));
        view::owners::vector(this.add(FAILED));
    }
}
pub(crate) unsafe extern "C" fn destroy_al_audio_source_al_audio_source(this: Ptr) {
    unsafe {
        mixer::destroy_voice(this.cast::<u32>().replace(u32::MAX));
        BUFFERS.free(this.add(FAILED));
        BUFFERS.free(this.add(QUEUED));
        buffer::destroy(this.add(BOUND));
    }
}
pub(crate) unsafe extern "C" fn al_audio_source_allocate(this: Ptr) {
    unsafe {
        if !mixer::has_voice(id(this)) {
            this.cast::<u32>().write(mixer::create_voice());
        }
    }
}
pub(crate) unsafe extern "C" fn al_audio_source_set_buffer(this: Ptr, buf: Ptr) {
    unsafe {
        buffer::assign(this.add(BOUND), buf);
        mixer::bind(id(this), id(view::borrow::second(buf)));
    }
}
pub(crate) unsafe extern "C" fn al_audio_source_queue_buffers(this: Ptr, d: Ptr) {
    unsafe {
        let items = view::elements::<16>(d);
        for i in 0..items.len() {
            let item = items.get(i);
            let ok = mixer::queue(id(this), id(view::borrow::second(item)));
            BUFFERS.push(this.add(if ok { QUEUED } else { FAILED }), item);
        }
    }
}
pub(crate) unsafe extern "C" fn al_audio_source_dequeue_buffers(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let count = mixer::recycle(id(this));
        view::owners::vector(output);
        for (pos, n) in [(QUEUED, count), (FAILED, usize::MAX)] {
            let owner = this.add(pos);
            let items = view::elements::<16>(owner);
            let n = items.len().min(n as u64);
            if n == 0 {
                continue;
            }
            for i in 0..n {
                BUFFERS.push(output, items.get(i));
            }
            if n == items.len() {
                BUFFERS.clear(owner)
            } else {
                let mut result = crate::NULL;
                let mut a = items.first;
                let mut b = items.get(n);
                BUFFERS.erase_range(
                    (&raw mut result).cast(),
                    owner,
                    (&raw mut a).cast(),
                    (&raw mut b).cast(),
                );
            }
        }
        output
    }
}
pub(crate) unsafe extern "C" fn al_audio_source_sourcef(this: Ptr, param: i32, value: f32) {
    unsafe { mixer::param(id(this), param, value) }
}
pub(crate) unsafe extern "C" fn al_audio_source_source3f(
    this: Ptr,
    param: i32,
    v1: f32,
    v2: f32,
    v3: f32,
) {
    unsafe { mixer::vector(id(this), param, [v1, v2, v3]) }
}
pub(crate) unsafe extern "C" fn al_audio_source_sourcei(this: Ptr, param: i32, value: i32) {
    unsafe { mixer::param(id(this), param, value as f32) }
}
pub(crate) unsafe extern "C" fn al_audio_source_get_sourcei(this: Ptr, pname: i32) -> i32 {
    unsafe { mixer::query(id(this), pname) }
}
pub(crate) unsafe extern "C" fn al_audio_source_play(this: Ptr) {
    unsafe { mixer::play(id(this)) }
}
pub(crate) unsafe extern "C" fn al_audio_source_stop(this: Ptr) {
    unsafe { mixer::stop(id(this)) }
}
pub(crate) unsafe extern "C" fn al_audio_source_is_valid(this: Ptr) -> bool {
    unsafe { mixer::has_voice(id(this)) }
}
