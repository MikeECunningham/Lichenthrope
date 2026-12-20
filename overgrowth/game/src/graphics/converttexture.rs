//! Graphics/converttexture from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: converttexture.cpp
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
#[path = "bindings/converttexture.rs"]
mod ffi;
use crate::{
    Ptr, Storage,
    images::{raster::filename, texture_data::surface::Texture},
    view,
};
use std::{
    fs,
    io::{self, Write},
    path::Path,
};
const DXT5: u32 = 894720068;

fn convert(src: &Path, dst: &Path, tmp: &Path, quality: u32, checksum: u16) -> io::Result<()> {
    let mut texture = Texture::load(src)?;
    texture.mipmaps()?;
    texture.convert(DXT5, quality)?;
    if let Some(dir) = tmp.parent() {
        fs::create_dir_all(dir)?;
    }
    if let Some(dir) = dst.parent() {
        fs::create_dir_all(dir)?;
    }
    let compact = dst
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("ddz"));
    texture.save(tmp, compact)?;
    // The search path checks this footer before accepting a cache entry.
    {
        let mut out = fs::OpenOptions::new().append(true).open(tmp)?;
        out.write_all(b"OVERGROWTH_DDS_CACHE")?;
        out.write_all(&1i32.to_le_bytes())?;
        out.write_all(&checksum.to_le_bytes())?;
        out.flush()?;
    }
    if let Err(e) = fs::rename(tmp, dst) {
        if e.kind() != io::ErrorKind::CrossesDevices {
            return Err(e);
        }
        let mut staging = dst.as_os_str().to_owned();
        staging.push(".partial");
        fs::copy(tmp, &staging)?;
        fs::rename(staging, dst)?;
        fs::remove_file(tmp)?;
    }
    Ok(())
}

// ConvertImage
pub(crate) unsafe extern "C" fn convert_image(
    src_value: Ptr,
    dst_value: Ptr,
    temp_conversion_path: Ptr,
    quality: u32,
) -> bool {
    let (src, dst, tmp, checksum) = unsafe {
        (
            filename(view::characters(src_value).first),
            filename(view::characters(dst_value).first),
            filename(view::characters(temp_conversion_path).first),
            ffi::checksum(src_value),
        )
    };
    if let Err(e) = convert(src, dst, tmp, quality, checksum) {
        eprintln!(
            "Could not convert {} to {} ({e})",
            src.display(),
            dst.display()
        );
        let _ = fs::remove_file(tmp);
        return false;
    }
    true
}

// GetTempDDSPath
pub(crate) unsafe extern "C" fn get_temp_dds_path(
    output: Ptr,
    dst_value: Ptr,
    write_path: bool,
    concurrent_id: i32,
) -> Ptr {
    unsafe {
        use lichenthrope_storage::OsStrExt;
        let mut path = if write_path {
            let buf = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let root = buf.create(|dst| {
                ffi::get_write_path(dst, ffi::global_core_game_mod_id());
            });
            filename(view::characters(root).first)
                .join(format!("Data/Temp/conversion{concurrent_id}.dds"))
                .as_os_str()
                .as_bytes()
                .to_vec()
        } else {
            let mut bytes = crate::text::bytes(dst_value).to_vec();
            bytes.extend_from_slice(b"_tmp");
            bytes
        };
        path.push(0);
        crate::text::from_c(output, path.as_mut_ptr());
        output
    }
}
