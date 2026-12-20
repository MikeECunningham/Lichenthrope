//! Sound/Loader/ogg_loader from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: ogg_loader.cpp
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

use super::vorbis::Stream;
use crate::{Ptr, internal::path::AssetPath};
use lichenthrope_storage::OsStrExt;
use std::{ffi::OsStr, path::Path};

#[repr(C)]
struct Player {
    table: *const (),
    stream: Option<Box<Stream>>,
}
unsafe fn get<'a>(p: Ptr) -> Option<&'a mut Stream> {
    unsafe { (*p.cast::<Player>()).stream.as_deref_mut() }
}

#[unsafe(export_name = "_ZN9oggLoader19stream_buffer_int16EPci")]
pub(crate) unsafe extern "C" fn ogg_loader_stream_buffer_int16(
    this: Ptr,
    buffer: Ptr,
    size: i32,
) -> i32 {
    if size <= 0 || buffer.is_null() {
        return 0;
    }
    let Some(s) = (unsafe { get(this) }) else {
        return 0;
    };
    match s.read(unsafe { std::slice::from_raw_parts_mut(buffer, size as usize) }) {
        Ok(n) => n as i32,
        Err(_) => {
            s.ended = true;
            -1
        }
    }
}
#[unsafe(export_name = "_ZN9oggLoader16get_sample_countEv")]
pub(crate) unsafe extern "C" fn ogg_loader_get_sample_count(this: Ptr) -> u64 {
    unsafe { get(this) }.map_or(0, |s| s.frames)
}
#[unsafe(export_name = "_ZN9oggLoader12get_channelsEv")]
pub(crate) unsafe extern "C" fn ogg_loader_get_channels(this: Ptr) -> u64 {
    unsafe { get(this) }.map_or(0, |s| s.channels as u64)
}
#[unsafe(export_name = "_ZN9oggLoader15get_sample_rateEv")]
pub(crate) unsafe extern "C" fn ogg_loader_get_sample_rate(this: Ptr) -> i32 {
    unsafe { get(this) }.map_or(0, |s| s.rate as i32)
}
#[unsafe(export_name = "_ZN9oggLoader6rewindEv")]
pub(crate) unsafe extern "C" fn ogg_loader_rewind(this: Ptr) -> i32 {
    if unsafe { get(this) }.is_some_and(|s| s.seek(0).is_ok()) {
        0
    } else {
        -1
    }
}
#[unsafe(export_name = "_ZN9oggLoader9is_at_endEv")]
pub(crate) unsafe extern "C" fn ogg_loader_is_at_end(this: Ptr) -> bool {
    unsafe { get(this) }.is_none_or(|s| s.ended)
}
#[unsafe(export_name = "_ZN9oggLoader11get_pcm_posEv")]
pub(crate) unsafe extern "C" fn ogg_loader_get_pcm_pos(this: Ptr) -> i64 {
    unsafe { get(this) }.map_or(-1, |s| s.pos as i64)
}
#[unsafe(export_name = "_ZN9oggLoader11set_pcm_posEl")]
pub(crate) unsafe extern "C" fn ogg_loader_set_pcm_pos(this: Ptr, pos: i64) {
    if let Some(s) = unsafe { get(this) }
        && s.seek(pos as u64).is_err()
    {
        eprintln!("Ogg seek failed at frame {pos}");
    }
}

crate::class::derived_class!("9oggLoader","10baseLoader";complete,delete,ogg_loader_stream_buffer_int16,ogg_loader_get_sample_count,ogg_loader_get_channels,ogg_loader_get_sample_rate,ogg_loader_rewind,ogg_loader_is_at_end,ogg_loader_get_pcm_pos,ogg_loader_set_pcm_pos);

fn load(path: &AssetPath) -> Player {
    let path = Path::new(OsStr::from_bytes(path.resolved()));
    let stream = Stream::open(path)
        .map(Box::new)
        .map_err(|e| eprintln!("Could not open {} ({e})", path.display()))
        .ok();
    Player {
        table: VIRTUALS,
        stream,
    }
}
#[unsafe(export_name = "_ZN9oggLoaderC1E4Path")]
unsafe extern "C" fn from_path(this: Ptr, path: AssetPath) {
    unsafe { this.cast::<Player>().write(load(&path)) }
}
pub(crate) unsafe fn create(path: Ptr) -> Ptr {
    Box::into_raw(Box::new(load(unsafe { &*path.cast::<AssetPath>() }))).cast()
}
#[unsafe(export_name = "_ZN9oggLoaderD1Ev")]
pub(crate) unsafe extern "C" fn complete(this: Ptr) {
    unsafe { this.cast::<Player>().drop_in_place() }
}
unsafe extern "C" fn delete(this: Ptr) {
    unsafe { drop(Box::from_raw(this.cast::<Player>())) }
}
