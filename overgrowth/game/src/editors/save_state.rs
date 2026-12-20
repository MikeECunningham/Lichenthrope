//! Editors/save_state from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: save_state.cpp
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

#[rustfmt::skip]
#[path = "bindings/save_state.rs"]
mod ffi;
use crate::{Ptr, view};

const SAVED_CHUNK_GLOBAL_CHUNK_ID: usize = 0;
const SAVED_CHUNK_DESC: usize = 16;
const SAVED_CHUNK_STATE_ID: usize = 4;
const STATE_HISTORY_CHUNKS: usize = 0;
const STATE_HISTORY_CURRENT_STATE: usize = 24;
const STATE_HISTORY_START_STATE: usize = 28;
const STATE_HISTORY_NUM_STATES: usize = 32;

// SavedChunk::SavedChunk
pub(crate) unsafe extern "C" fn initialize_saved_chunk_saved_chunk(this: Ptr) {
    unsafe {
        *this.add(SAVED_CHUNK_GLOBAL_CHUNK_ID).cast::<u32>() = {
            let place = ffi::global_global_chunk_id_counter();
            let previous = *place.cast::<u32>();
            *place.cast::<u32>() = (*place.cast::<u32>()).wrapping_add(1u32);
            previous
        };
        ffi::init_entity_description(this.add(SAVED_CHUNK_DESC));
    }
}

// SavedChunk::GetGlobalID
pub(crate) unsafe extern "C" fn saved_chunk_get_global_id(this: Ptr) -> u32 {
    unsafe { *this.add(SAVED_CHUNK_GLOBAL_CHUNK_ID).cast::<u32>() }
}

// AddChunkToHistory
pub(crate) unsafe extern "C" fn add_chunk_to_history(
    chunk_list: Ptr,
    state_id: i32,
    saved_chunk: Ptr,
) {
    unsafe {
        *saved_chunk.add(SAVED_CHUNK_STATE_ID).cast::<i32>() = state_id;
        ffi::list_push_back(chunk_list, saved_chunk);
    }
}

// StateHistory::clear
pub(crate) unsafe extern "C" fn state_history_clear(this: Ptr) {
    unsafe {
        ffi::list_clear(this.add(STATE_HISTORY_CHUNKS));
        *this.add(STATE_HISTORY_CURRENT_STATE).cast::<i32>() = 1i32.wrapping_neg();
        *this.add(STATE_HISTORY_START_STATE).cast::<i32>() = 0i32;
        *this.add(STATE_HISTORY_NUM_STATES).cast::<i32>() = 0i32;
    }
}

// StateHistory::GetCurrentChunk
pub(crate) unsafe extern "C" fn state_history_get_current_chunk(this: Ptr) -> Ptr {
    unsafe {
        let state = this.add(STATE_HISTORY_CURRENT_STATE).cast::<i32>().read();
        view::iter::list_find(this.add(STATE_HISTORY_CHUNKS), |entry| {
            entry.add(SAVED_CHUNK_STATE_ID).cast::<i32>().read() == state
        })
    }
}

pub(crate) const CHUNKS: view::element::Ops = view::element::Ops::copying(
    64,
    initialize_saved_chunk_saved_chunk,
    release_chunk,
    copy_chunk,
);
pub(crate) unsafe extern "C" fn release_chunk(dst: Ptr) {
    unsafe { view::records::release(dst.add(SAVED_CHUNK_DESC)) }
}
unsafe extern "C" fn copy_chunk(dst: Ptr, src: Ptr) {
    unsafe {
        // A history snapshot retains the global chunk ID. Allocating a new ID
        // during a list copy breaks the editor's undo index.
        dst.copy_from_nonoverlapping(src, SAVED_CHUNK_DESC);
        view::records::copy(dst.add(SAVED_CHUNK_DESC), src.add(SAVED_CHUNK_DESC));
    }
}

#[unsafe(export_name = "_ZN10SavedChunk23global_chunk_id_counterE")]
static mut CHUNK_ID: u32 = 1;
