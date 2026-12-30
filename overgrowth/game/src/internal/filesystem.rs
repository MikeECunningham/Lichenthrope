//! Internal/filesystem from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: filesystem.cpp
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


#[rustfmt::skip]
#[path = "bindings/filesystem.rs"]
mod ffi;
/// A ModID that has not resolved to content has the sentinel value -1.
pub(crate) unsafe fn clear_mod_ids<const COUNT: usize>(dst: Ptr) {
    unsafe {
        dst.cast::<i32>().write_bytes(0xff, COUNT);
    }
}
#[path = "filesystem/lookup.rs"]
mod lookup;
mod search;
pub(crate) use search::{SiblingFiles, find_file_path_3, find_file_paths, locate};
mod mounts;
pub(crate) use mounts::{mounts, write_dir};
mod priority;
pub(crate) use priority::prioritize_mods;
static FILES: lookup::Cache = lookup::Cache::new();
use crate::{NULL, OnceValue, Ptr, Storage, array_element, c_text, copy_bytes, view, zero_bytes};

const PATH_RESOLVED: usize = 2052;
const PATH_SOURCE: usize = 4100;
const MOD_INSTANCE_ID: usize = 296;
const PAIR_FIRST: usize = 0;
const PAIR_SECOND_2: usize = 32;
const ERROR: u32 = 16u32;
const FATAL: u32 = 32u32;
const K_MOD_PATHS: u32 = 4u32;
const K_DATA_PATHS: u32 = 1u32;
const K_MOD_WRITE_DIRS: u32 = 16u32;
const K_WRITE_DIR: u32 = 2u32;
const K_ABS_PATH: u32 = 8u32;
const K_NO_PATH: u32 = 0u32;
const K_ANY_PATH: u32 = 31u32;
const INFO: u32 = 4u32;
const WARNING: u32 = 8u32;

// FindFilePath
pub(crate) unsafe extern "C" fn find_file_path(
    output: Ptr,
    path: Ptr,
    flags: i32,
    is_necessary: bool,
) -> Ptr {
    unsafe {
        ffi::find_file_path(output, view::characters(path).first, flags, is_necessary);
        output
    }
}

// FindFilePath
pub(crate) unsafe extern "C" fn find_file_path_2(
    output: Ptr,
    path: Ptr,
    flags: i32,
    is_necessary: bool,
) -> Ptr {
    unsafe {
        let file = if path.is_null() {
            crate::AssetPath::default()
        } else {
            locate(std::ffi::CStr::from_ptr(path.cast()), flags, is_necessary)
        };
        output.cast::<crate::AssetPath>().write_unaligned(file);
        output
    }
}

/// Match the detail array loader, including converted-only Workshop textures.
pub(crate) fn image_available(path: &std::ffi::CStr) -> bool {
    if path.is_empty() {
        return false;
    }
    let mut resolved = [0u8; 2048];
    // SAFETY: both strings live for the lookup. The path is read-only and
    // the output buffer has exactly the length passed to the resolver.
    unsafe {
        find_image_path_2(
            path.as_ptr().cast_mut().cast(),
            resolved.as_mut_ptr(),
            resolved.len() as i32,
            (K_DATA_PATHS | K_MOD_PATHS | K_WRITE_DIR | K_MOD_WRITE_DIRS) as i32,
            false,
            NULL,
            true,
            true,
            NULL,
        ) != -1
    }
}

// FindImagePath

// Currently ignoring the modsource, should set it to the correct source if it's not null TODO
pub(crate) unsafe extern "C" fn find_image_path_2(
    path: Ptr,
    buf: Ptr,
    buf_size: i32,
    flags: i32,
    _is_necessary: bool,
    resulting_path: Ptr,
    allow_crn: bool,
    allow_dds: bool,
    modsource: Ptr,
) -> i32 {
    unsafe {
        let _fallback: Ptr = c_text(c"Data/Textures/error.tga");
        // We might want a converted image, let's assume it's priority for reasons like performance
        let k_max_paths: i32 = 5i32;
        let dds_paths_storage = std::pin::pin!(Storage::<10240>::new(None));
        let dds_paths = dds_paths_storage.zeroed();
        let orig_paths_storage = std::pin::pin!(Storage::<10240>::new(None));
        let orig_paths = orig_paths_storage.zeroed();
        let dds_flags_storage = std::pin::pin!(Storage::<20>::new(None));
        let dds_flags = dds_flags_storage.zeroed();
        let dds_modsources_storage = std::pin::pin!(Storage::<20>::new(None));
        let dds_modsources = dds_modsources_storage.create(|dst| ffi::init_array_mod_id_2(dst));
        let orig_flags_storage = std::pin::pin!(Storage::<20>::new(None));
        let orig_flags = orig_flags_storage.zeroed();
        let orig_modsources_storage = std::pin::pin!(Storage::<20>::new(None));
        let orig_modsources = orig_modsources_storage.create(|dst| ffi::init_array_mod_id_2(dst));
        let mut num_dds_paths_found = 0;
        let mut candidate = std::ffi::CStr::from_ptr(path.cast()).to_bytes().to_vec();
        let base = candidate.len();
        for (enabled, suffix) in [
            (allow_dds, b"_converted.dds\0"),
            (allow_crn, b"_converted.ddz\0"),
            (allow_crn, b"_converted.crn\0"),
        ] {
            if !enabled {
                continue;
            }
            candidate.truncate(base);
            candidate.extend_from_slice(suffix);
            num_dds_paths_found = ffi::find_file_paths(
                candidate.as_mut_ptr(),
                dds_paths,
                buf_size,
                k_max_paths,
                flags,
                false,
                dds_flags,
                dds_modsources,
            );
            if num_dds_paths_found != 0 {
                break;
            }
        }
        let num_orig_paths_found: i32 = ffi::find_file_paths(
            path,
            orig_paths,
            buf_size,
            k_max_paths,
            flags,
            false,
            orig_flags,
            orig_modsources,
        );
        let dds_date_modified_storage = std::pin::pin!(Storage::<40>::new(None));
        let dds_date_modified = dds_date_modified_storage.zeroed();
        let orig_date_modified_storage = std::pin::pin!(Storage::<40>::new(None));
        let orig_date_modified = orig_date_modified_storage.zeroed();
        let mut latest_dds_modified: i64 = 1i32.wrapping_neg() as i64;
        let mut latest_dds_id: i32 = 1i32.wrapping_neg();
        let mut latest_orig_modified: i64 = 1i32.wrapping_neg() as i64;
        let mut latest_orig_id: i32 = 1i32.wrapping_neg();
        {
            let mut i: i32 = 0i32;
            while i < num_dds_paths_found {
                {
                    *(array_element::<8>(dds_date_modified, i as isize)).cast::<i64>() =
                        ffi::get_date_modified_int64(array_element::<1>(
                            dds_paths,
                            i.wrapping_mul(buf_size) as isize,
                        ));
                    if *(array_element::<8>(dds_date_modified, i as isize)).cast::<i64>()
                        > latest_dds_modified
                    {
                        latest_dds_modified =
                            *(array_element::<8>(dds_date_modified, i as isize)).cast::<i64>();
                        latest_dds_id = i;
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        {
            let mut i_2: i32 = 0i32;
            while i_2 < num_orig_paths_found {
                {
                    *(array_element::<8>(orig_date_modified, i_2 as isize)).cast::<i64>() =
                        ffi::get_date_modified_int64(array_element::<1>(
                            orig_paths,
                            i_2.wrapping_mul(buf_size) as isize,
                        ));
                    if *(array_element::<8>(orig_date_modified, i_2 as isize)).cast::<i64>()
                        > latest_orig_modified
                    {
                        latest_orig_modified =
                            *(array_element::<8>(orig_date_modified, i_2 as isize)).cast::<i64>();
                        latest_orig_id = i_2;
                    }
                }
                i_2 = i_2.wrapping_add(1i32);
            }
        }
        if (latest_orig_modified > latest_dds_modified) && (num_orig_paths_found > 0i32) {
            ffi::format_string_2(
                buf,
                buf_size,
                c_text(c"%s"),
                array_element::<1>(orig_paths, latest_orig_id.wrapping_mul(2048i32) as isize),
            );
            if !resulting_path.is_null() {
                *resulting_path.cast::<u32>() =
                    *(array_element::<4>(orig_flags, latest_orig_id as isize)).cast::<u32>();
            }
            if !modsource.is_null() {
                ffi::mod_id_assign(
                    modsource,
                    array_element::<4>(orig_modsources, latest_orig_id as isize),
                );
            }
            if num_dds_paths_found > 0i32 {
                let checksum: u16 = {
                    let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::checksum(tmp_3.create(|dst| {
                        ffi::init_basic_string(
                            dst,
                            array_element::<1>(
                                orig_paths,
                                latest_orig_id.wrapping_mul(2048i32) as isize,
                            ),
                        );
                    }))
                };
                let file: Ptr = ffi::my_fopen(
                    array_element::<1>(dds_paths, latest_dds_id.wrapping_mul(2048i32) as isize),
                    c_text(c"rb"),
                );
                if !file.is_null() {
                    let intro_len: i32 =
                        ffi::strlen(crate::c_text(crate::globals::OVERGROWTH_DDS_CACHE_INTRO)) as i32;
                    let intro_check: Ptr =
                        ffi::og_malloc(intro_len.wrapping_add(1i32) as u64, 0i32 as u8);
                    *(array_element::<1>(intro_check, intro_len as isize)).cast::<i8>() =
                        0i32 as i8;
                    let mut version_check: i32 = 0i32;
                    let mut checksum_check: u16 = 0u16;
                    ffi::fseek(
                        file,
                        (((intro_len as u64).wrapping_add(4u64)).wrapping_add(2u64)).wrapping_neg()
                            as i64,
                        2i32,
                    );
                    ffi::fread(intro_check, intro_len as u64, 1i32 as u64, file);
                    ffi::fread(
                        (&raw mut version_check).cast::<u8>(),
                        4u64,
                        1i32 as u64,
                        file,
                    );
                    ffi::fread(
                        (&raw mut checksum_check).cast::<u8>(),
                        2u64,
                        1i32 as u64,
                        file,
                    );
                    ffi::fclose(file);
                    if ((ffi::strcmp(
                        intro_check,
                        crate::c_text(crate::globals::OVERGROWTH_DDS_CACHE_INTRO),
                    ) == 0i32)
                        && (1i32 == version_check))
                        && ((checksum as i32) == (checksum_check as i32))
                    {
                        ffi::format_string_2(
                            buf,
                            buf_size,
                            c_text(c"%s"),
                            array_element::<1>(
                                dds_paths,
                                latest_dds_id.wrapping_mul(2048i32) as isize,
                            ),
                        );
                        if !resulting_path.is_null() {
                            *resulting_path.cast::<u32>() =
                                *(array_element::<4>(dds_flags, latest_dds_id as isize))
                                    .cast::<u32>();
                        }
                        if !modsource.is_null() {
                            ffi::mod_id_assign(
                                modsource,
                                array_element::<4>(dds_modsources, latest_dds_id as isize),
                            );
                        }
                    }
                    ffi::og_free(intro_check);
                }
            }
            0i32
        } else {
            if (latest_dds_modified >= latest_orig_modified) && (num_dds_paths_found > 0i32) {
                ffi::format_string_2(
                    buf,
                    buf_size,
                    c_text(c"%s"),
                    array_element::<1>(dds_paths, latest_dds_id.wrapping_mul(2048i32) as isize),
                );
                if !resulting_path.is_null() {
                    *resulting_path.cast::<u32>() =
                        *(array_element::<4>(dds_flags, latest_dds_id as isize)).cast::<u32>();
                }
                if !modsource.is_null() {
                    ffi::mod_id_assign(
                        modsource,
                        array_element::<4>(dds_modsources, latest_dds_id as isize),
                    );
                }
                0i32
            } else {
                1i32.wrapping_neg()
            }
        }
    }
}

// Registration happens on the main thread. Asset workers see either the
// previous root or the new root, with its corresponding provider id.
unsafe fn directory(path: Ptr) -> Option<std::ffi::CString> {
    if !path.is_null()
        && let Some(dir) = mounts::directory(unsafe { std::ffi::CStr::from_ptr(path.cast()) })
    {
        return Some(dir);
    }
    crate::logging::Line::new(ERROR, b"__", b"filesystem.cpp", 83)
        .bytes(b"Invalid or overlong data directory")
        .newline();
    None
}

pub(crate) unsafe extern "C" fn add_path(path: Ptr, kind: u32) {
    let Some(dir) = (unsafe { directory(path) }) else {
        return;
    };
    match kind {
        K_WRITE_DIR => {
            crate::logging::Line::new(INFO, b"__", b"filesystem.cpp", 483)
                .bytes(b"Adding write path ")
                .bytes(dir.to_bytes())
                .newline();
            if let Err(second) = mounts::WRITE.set(dir)
                && second.as_c_str() != write_dir()
            {
                crate::logging::Line::new(ERROR, b"__", b"filesystem.cpp", 483)
                    .bytes(b"Write directory already initialized")
                    .newline();
                return;
            }
            FILES.invalidate();
        }
        K_DATA_PATHS => {
            crate::logging::Line::new(INFO, b"__", b"filesystem.cpp", 492)
                .bytes(b"Adding data path ")
                .bytes(dir.to_bytes())
                .newline();
            let core = crate::globals::CORE_GAME_MOD_ID;
            mounts::edit(|table| table.register(kind, dir, core, Default::default()));
        }
        K_MOD_WRITE_DIRS | K_MOD_PATHS => {
            crate::logging::Line::new(ERROR, b"__", b"filesystem.cpp", 497)
                .bytes(b"Register mod roots through the mod loader")
                .newline();
        }
        _ => {
            crate::logging::Line::new(ERROR, b"__", b"filesystem.cpp", 506)
                .bytes(b"Invalid data path kind")
                .newline();
        }
    }
}

pub(crate) fn add_mod_path(path: &std::ffi::CStr, id: i32, name: &std::ffi::CStr) -> bool {
    let Some(dir) = mounts::directory(path) else {
        return false;
    };
    let cache = if id == crate::globals::CORE_GAME_MOD_ID {
        write_dir().to_owned()
    } else {
        mounts::cache_dir(write_dir(), name)
    };
    mounts::edit(|table| table.register(K_MOD_PATHS, dir, id, cache))
}

pub(crate) unsafe extern "C" fn remove_path(path: Ptr, flags: u32) {
    if let Some(dir) = unsafe { directory(path) } {
        mounts::edit(|table| table.remove(flags, &dir));
    }
}

// GetWritePath
pub(crate) unsafe extern "C" fn get_write_path(output: Ptr, id: Ptr) -> Ptr {
    // A mounted mod retains a byte-owned write path in the same snapshot.
    // Inactive packages may also ask for their directory from the mod menu.
    unsafe {
        let key = id.cast::<i32>().read_unaligned();
        if key != crate::globals::CORE_GAME_MOD_ID && key != -1 {
            let roots = mounts();
            if let Some(found) = roots.mods.iter().find(|entry| entry.id == key) {
                crate::EngineText::create(output.cast(), found.cache.to_bytes());
                return output;
            }
            let module = ffi::mod_loading_get_mod(ffi::mod_loading_instance(), key);
            if !module.is_null() {
                let name = std::ffi::CStr::from_ptr(module.add(MOD_INSTANCE_ID).cast());
                let dir = mounts::cache_dir(write_dir(), name);
                crate::EngineText::create(output.cast(), dir.as_bytes());
                return output;
            }
            crate::logging::Line::new(FATAL, b"__", b"filesystem.cpp", 543)
                .bytes(b"Write directory requested for a missing mod")
                .newline();
        } else if key == -1 {
            crate::logging::Line::new(FATAL, b"__", b"filesystem.cpp", 547)
                .bytes(b"Got invalid mod id")
                .newline();
        }
        crate::EngineText::create(output.cast(), write_dir().to_bytes());
        output
    }
}

// GetWritePath
pub(crate) unsafe extern "C" fn get_write_path_2(id: Ptr, buf: Ptr, len: u64) {
    unsafe {
        // Fastpath to make the coredump routine a little more robust.
        if id.cast::<i32>().read_unaligned() == crate::globals::CORE_GAME_MOD_ID {
            ffi::strscpy(buf, ffi::global_write_path(), len);
        } else {
            let wp_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let wp = wp_storage.create(|dst| {
                ffi::get_write_path(dst, id);
            });
            ffi::strscpy(buf, view::characters(wp).first, len);
        }
    }
}

// FileExists
pub(crate) unsafe extern "C" fn file_exists(path: Ptr) -> bool {
    unsafe {
        ffi::path_is_valid(path) && ffi::file_exists(path.add(PATH_RESOLVED), K_ABS_PATH as i32)
    }
}

// FileExists
pub(crate) unsafe extern "C" fn file_exists_2(path: Ptr, flags: i32) -> bool {
    unsafe { ffi::file_exists(view::characters(path).first, flags) }
}

// FileExistsCached
pub(crate) unsafe extern "C" fn file_exists_cached(path: Ptr, flags: i32) -> bool {
    // FileExists only reads the path and can recursively resolve other names.
    let bytes = unsafe { crate::text::bytes(path) };
    FILES.probe(flags, bytes, || unsafe { file_exists_2(path, flags) })
}

// ClearFileLookups
pub(crate) unsafe extern "C" fn clear_file_lookups() {
    FILES.invalidate();
}

// FileExists
pub(crate) unsafe extern "C" fn file_exists_3(path: Ptr, flags: i32) -> bool {
    unsafe {
        let temp_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let temp_path = temp_path_storage.zeroed();
        if ffi::find_file_path_3(path, temp_path, 2048i32, flags, false) != 1i32.wrapping_neg() {
            ffi::is_file(temp_path)
        } else {
            false
        }
    }
}

// GetConfigPath
pub(crate) unsafe extern "C" fn get_config_path(output: Ptr) -> Ptr {
    unsafe {
        let config_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let config_path = config_path_storage.zeroed();
        ffi::get_config_path(config_path, 2048i32 as u64);
        ffi::init_basic_string(output, config_path);
        output
    }
}

// GetConfigPath
pub(crate) unsafe extern "C" fn get_config_path_2(buf: Ptr, len: u64) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::format_string(
                buf,
                len as i32,
                c_text(c"%sData/config.txt"),
                view::characters(tmp.create(|dst| {
                    ffi::get_write_path(dst, ffi::global_core_game_mod_id());
                }))
                .first,
            );
        }
    }
}

// GetLogfilePath
pub(crate) unsafe extern "C" fn get_logfile_path(output: Ptr) -> Ptr {
    unsafe {
        let logfile_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let logfile_path = logfile_path_storage.zeroed();
        ffi::get_logfile_path(logfile_path, 2048i32 as u64);
        ffi::init_basic_string(output, logfile_path);
        output
    }
}

// GetLogfilePath
pub(crate) unsafe extern "C" fn get_logfile_path_2(buf: Ptr, size: u64) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::format_string(
                buf,
                size as i32,
                c_text(c"%slogfile.txt"),
                view::characters(tmp.create(|dst| {
                    ffi::get_write_path(dst, ffi::global_core_game_mod_id());
                }))
                .first,
            );
        }
    }
}

// GetScenGraphDumpPath
pub(crate) unsafe extern "C" fn get_scen_graph_dump_path(buf: Ptr, size: u64) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::format_string(
                buf,
                size as i32,
                c_text(c"%sscene_dump.txt"),
                view::characters(tmp.create(|dst| {
                    ffi::get_write_path(dst, ffi::global_core_game_mod_id());
                }))
                .first,
            );
        }
    }
}

// GetASDumpPath
pub(crate) unsafe extern "C" fn get_as_dump_path(buf: Ptr, size: u64) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::format_string(
                buf,
                size as i32,
                c_text(c"%sas_dump.txt"),
                view::characters(tmp.create(|dst| {
                    ffi::get_write_path(dst, ffi::global_core_game_mod_id());
                }))
                .first,
            );
        }
    }
}

// GetHWReportPath
pub(crate) unsafe extern "C" fn get_hw_report_path_2(buf: Ptr, size: u64) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::format_string(
                buf,
                size as i32,
                c_text(c"%sData/hwreport.txt"),
                view::characters(tmp.create(|dst| {
                    ffi::get_write_path(dst, ffi::global_core_game_mod_id());
                }))
                .first,
            );
        }
    }
}

// readFile
pub(crate) unsafe extern "C" fn read_file(output: Ptr, filename: Ptr) -> Ptr {
    use lichenthrope_storage::OsStrExt;
    use std::ffi::{CStr, OsStr};

    unsafe {
        // A path from the game or a mod is a native byte path. This call
        // reads binary files, including embedded NULs and line endings.
        let bytes = if ffi::is_file(filename) {
            let path = OsStr::from_bytes(CStr::from_ptr(filename.cast()).to_bytes());
            std::fs::read(path).unwrap_or_else(|_| {
                crate::logging::Line::new(ERROR, b"__", b"filesystem.cpp", 769)
                    .bytes(b"Unable to read file ")
                    .c_string(filename)
                    .newline();
                Vec::new()
            })
        } else {
            Vec::new()
        };
        let first = bytes.as_ptr().cast_mut();
        ffi::init_file_bytes(output, first, first.wrapping_add(bytes.len()));
        output
    }
}

// CreateParentDirs
pub(crate) unsafe extern "C" fn create_parent_dirs(abs_path: Ptr) {
    unsafe {
        ffi::create_parent_dirs_2(view::characters(abs_path).first);
    }
}

// CheckFileAccess
pub(crate) unsafe extern "C" fn check_file_access(path: Ptr) -> bool {
    unsafe { ffi::check_file_access_2(path) }
}

// CreateParentDirs
pub(crate) unsafe extern "C" fn create_parent_dirs_2(abs_path: Ptr) {
    unsafe {
        ffi::create_parent_dirs_3(abs_path);
    }
}

// GenerateManifest
pub(crate) unsafe extern "C" fn generate_manifest(path: Ptr, files: Ptr) {
    unsafe {
        ffi::get_deep_manifest(path, c_text(c""), files);
    }
}

// AssemblePath
pub(crate) unsafe extern "C" fn assemble_path(output: Ptr, first: Ptr, second: Ptr) -> Ptr {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::assemble_path(
                output,
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, first);
                }),
                tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, second);
                }),
            );
            output
        }
    }
}

// AssemblePath
pub(crate) unsafe extern "C" fn assemble_path_2(
    first: Ptr,
    second: Ptr,
    out_value: Ptr,
    outsize: u64,
) {
    unsafe {
        if ffi::strlen(first) == (0i32 as u64) {
            {
                crate::logging::Line::new(ERROR, b"__", b"filesystem.cpp", 819)
                    .bytes(b"AssemblePath was provided with a zero length string")
                    .newline();
            }
            ffi::format_string(out_value, outsize as i32, c_text(c"%s"), second);
            return;
        }
        if ((*(array_element::<1>(first, ffi::strlen(first).wrapping_sub(1i32 as u64) as isize))
            .cast::<i8>() as i32)
            == (47i8 as i32))
            || ((*second.cast::<i8>() as i32) == (47i8 as i32))
        {
            ffi::format_string_3(out_value, outsize as i32, c_text(c"%s%s"), first, second);
        } else {
            ffi::format_string_3(out_value, outsize as i32, c_text(c"%s/%s"), first, second);
        }
    }
}

// AssemblePath
pub(crate) unsafe extern "C" fn assemble_path_3(output: Ptr, first: Ptr, second: Ptr) -> Ptr {
    unsafe {
        if view::characters(first).is_empty() {
            {
                crate::logging::Line::new(WARNING, b"__", b"filesystem.cpp", 833)
                    .bytes(b"AssemblePath was provided with a zero length string")
                    .newline();
            }
            ffi::init_basic_string_3(output, second);
            return output;
        }
        if ((*(view::characters(first).get(view::characters(first).len().wrapping_sub(1i32 as u64)))
            .cast::<i8>() as i32)
            == (47i8 as i32))
            || ((*(view::characters(second).get(0i32 as u64)).cast::<i8>() as i32) == (47i8 as i32))
        {
            ffi::std_add_2(output, first, second);
            output
        } else {
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::std_add_5(
                    output,
                    tmp_2.create(|dst| {
                        ffi::std_add_6(dst, first, c_text(c"/"));
                    }),
                    second,
                );
                output
            }
        }
    }
}

// AssemblePath
pub(crate) unsafe extern "C" fn assemble_path_4(
    output: Ptr,
    first: Ptr,
    second: Ptr,
    third: Ptr,
) -> Ptr {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::assemble_path(
                output,
                tmp.create(|dst| {
                    ffi::assemble_path(dst, first, second);
                }),
                third,
            );
            output
        }
    }
}

// SplitPathFileName
pub(crate) unsafe extern "C" fn split_path_file_name(output: Ptr, full_path: Ptr) -> Ptr {
    unsafe {
        let f_p_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let f_p = f_p_storage.create(|dst| {
            ffi::init_basic_string(dst, full_path);
        });
        ffi::split_path_file_name(output, f_p);
        output
    }
}

// SplitPathFileName
pub(crate) unsafe extern "C" fn split_path_file_name_2(output: Ptr, full_path: Ptr) -> Ptr {
    unsafe {
        let pos: u64 = ffi::basic_string_find_last_of(full_path, c_text(c"/\x5c"));
        if pos == 18446744073709551615u64 {
            {
                let tmp = std::pin::pin!(Storage::<40>::new(Some(ffi::drop_pair_2)));
                ffi::init_pair(
                    output,
                    tmp.create(|dst| {
                        ffi::std_make_pair(dst, c_text(c""), full_path);
                    }),
                );
                output
            }
        } else {
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::std_make_pair_2(
                    output,
                    tmp_2.create(|dst| {
                        ffi::basic_string_substr(dst, full_path, 0i32 as u64, pos);
                    }),
                    tmp_3.create(|dst| {
                        ffi::basic_string_substr_2(dst, full_path, pos.wrapping_add(1i32 as u64));
                    }),
                );
                output
            }
        }
    }
}

// CheckWritePermissions
pub(crate) unsafe extern "C" fn check_write_permissions(dir: Ptr) -> i32 {
    if dir.is_null() {
        return 1;
    }
    i32::from(!mounts::probe_write_dir(unsafe {
        std::ffi::CStr::from_ptr(dir.cast())
    }))
}

// copyfile
pub(crate) unsafe extern "C" fn copyfile_2(source: Ptr, dest: Ptr) -> i32 {
    unsafe { ffi::os_copyfile(source, dest) }
}

// movefile
pub(crate) unsafe extern "C" fn movefile(source: Ptr, dest: Ptr) -> i32 {
    unsafe { ffi::os_movefile(source, dest) }
}

// deletefile
pub(crate) unsafe extern "C" fn deletefile(filename: Ptr) -> i32 {
    unsafe { ffi::os_deletefile(filename) }
}

// createfile
pub(crate) unsafe extern "C" fn createfile(filename: Ptr) -> i32 {
    unsafe { ffi::os_createfile(filename) }
}

// fileexists
pub(crate) unsafe extern "C" fn fileexists(filename: Ptr) -> i32 {
    unsafe { ffi::os_fileexists(filename) }
}

// ApplicationPathSeparators
pub(crate) unsafe extern "C" fn application_path_separators(output: Ptr, v: Ptr) -> Ptr {
    unsafe {
        crate::EngineText::create(output.cast(), crate::text::bytes(v));
        mounts::slash(view::characters(output).write_slice::<u8>());
    }
    output
}

pub(crate) unsafe extern "C" fn application_path_separators_2(path: Ptr) {
    if path.is_null() {
        return;
    }
    // SAFETY: this overload accepts an exclusive C string and only replaces
    // individual non-terminating bytes without growing its storage.
    unsafe {
        let size = std::ffi::CStr::from_ptr(path.cast()).to_bytes().len();
        mounts::slash(std::slice::from_raw_parts_mut(path, size));
    }
}

// AreSame
pub(crate) unsafe extern "C" fn are_same(path1: Ptr, path2: Ptr) -> bool {
    unsafe { ffi::are_same(path1, path2) }
}

// FindShortestPath2
pub(crate) unsafe extern "C" fn find_shortest_path2(output: Ptr, p1: Ptr) -> Ptr {
    unsafe {
        let v_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let v = v_storage.create(|dst| {
            ffi::sanitize_path(dst, p1);
        });
        let match_value_storage = std::pin::pin!(Storage::<4108>::new(None));
        let match_value = match_value_storage.create(|dst| {
            ffi::init_path(dst);
        });
        let current_path_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let current_path = current_path_storage.create(|dst| {
            ffi::init_basic_string_3(dst, v);
        });
        let mut next_slash: u64 = 0i32 as u64;
        let mut path: i32 = K_ANY_PATH as i32;
        let mut try_again: bool = false;
        loop {
            {
                try_again = false;
                let new_path_storage = std::pin::pin!(Storage::<4108>::new(None));
                let new_path = new_path_storage.create(|dst| {
                    ffi::find_file_path(dst, view::characters(current_path).first, path, false);
                });
                if ffi::path_is_valid(new_path) {
                    if ffi::are_same_2(ffi::path_get_full_path(new_path), view::characters(v).first)
                    {
                        ffi::path_assign(match_value, new_path);
                        {
                            crate::logging::Line::new(INFO, b"__", b"filesystem.cpp", 975)
                                .bytes(b"Found a match for ")
                                .text(v)
                                .bytes(b" that is ")
                                .text(current_path)
                                .bytes(b" in ")
                                .path(&*(new_path).cast::<crate::AssetPath>())
                                .newline();
                        }
                    } else {
                        try_again = true;
                        path = path & !(*new_path.add(PATH_SOURCE).cast::<u32>() as i32);
                    }
                }
                if !try_again {
                    next_slash = ffi::basic_string_find_first_of_2(current_path, 47i8);
                    if next_slash != 18446744073709551615u64 {
                        {
                            let tmp_2 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::basic_string_assign(
                                current_path,
                                tmp_2.create(|dst| {
                                    ffi::basic_string_substr_2(
                                        dst,
                                        current_path,
                                        next_slash.wrapping_add(1i32 as u64),
                                    );
                                }),
                            );
                        }
                    }
                }
            }
            if !(next_slash != 18446744073709551615u64) {
                break;
            }
        }
        {
            crate::logging::Line::new(INFO, b"__", b"filesystem.cpp", 990)
                .bytes(b"Chose ")
                .path(&*(match_value).cast::<crate::AssetPath>())
                .newline();
        }
        copy_bytes(match_value, output, 4108);
        output
    }
}

// FindShortestPath
pub(crate) unsafe extern "C" fn find_shortest_path(output: Ptr, string: Ptr) -> Ptr {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<4108>::new(None));
            ffi::path_get_original_path_str(
                output,
                tmp.create(|dst| {
                    find_shortest_path2(dst, string);
                }),
            );
            output
        }
    }
}

// string_sort_by_length_r
pub(crate) unsafe extern "C" fn string_sort_by_length_r(a: Ptr, b: Ptr) -> bool {
    unsafe { view::characters(a).len() > view::characters(b).len() }
}

// ClearCache
pub(crate) unsafe extern "C" fn clear_cache(dry_run: bool) {
    unsafe {
        if write_dir().to_bytes().is_empty() {
            {
                crate::logging::Line::new(ERROR, b"__", b"filesystem.cpp", 1007)
                    .bytes(b"Write path is not set, will not clear cache")
                    .newline();
            }
            return;
        }
        if !dry_run {
            {
                crate::logging::Line::new(INFO, b"__", b"filesystem.cpp", 1012)
                    .bytes(b"Clearing Cache Data (For Real)...")
                    .newline();
            }
        } else {
            {
                crate::logging::Line::new(INFO, b"__", b"filesystem.cpp", 1014)
                    .bytes(b"Clearing Cache Data (Dry Run)...")
                    .newline();
            }
        }
        let modids_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
        let modids = modids_storage.create(|dst| {
            ffi::init_vector_4(dst);
        });
        {
            let tmp_4 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
            ffi::vector_assign(
                modids,
                tmp_4.create(|dst| {
                    ffi::mod_loading_get_mods_sid(dst, ffi::mod_loading_instance());
                }),
            );
        }
        ffi::vector_push_back_3(modids, ffi::global_core_game_mod_id());
        {
            let range1: Ptr = modids;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let modid: Ptr = view::cursor(begin1);
                    {
                        let write_data_path_storage =
                            std::pin::pin!(Storage::<392>::new(Some(ffi::drop_basic_stringstream)));
                        let write_data_path = write_data_path_storage.create(|dst| {
                            ffi::init_basic_stringstream(dst);
                        });
                        {
                            let tmp_5 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::std_append_2(
                                write_data_path.add(16),
                                tmp_5.create(|dst| {
                                    ffi::get_write_path(dst, modid);
                                }),
                            );
                        }
                        ffi::std_append(write_data_path.add(16), c_text(c"Data/"));
                        let write_dir_files_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                        let write_dir_files = write_dir_files_storage.create(|dst| {
                            ffi::init_vector(dst);
                        });
                        let exclude_with_ending_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
                        let exclude_with_ending = exclude_with_ending_storage.create(|dst| {
                            ffi::init_vector_5(dst);
                        });
                        {
                            let tmp_6 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
                            ffi::vector_push_back_4(
                                exclude_with_ending,
                                tmp_6.create(|dst| {
                                    ffi::init_pair_2(dst, c_text(c"Mods"), c_text(c""));
                                }),
                            );
                        }
                        let remove_with_ending_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
                        let remove_with_ending = remove_with_ending_storage.create(|dst| {
                            ffi::init_vector_5(dst);
                        });
                        // Clearly cache files
                        {
                            let tmp_7 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
                            ffi::vector_push_back_4(
                                remove_with_ending,
                                tmp_7.create(|dst| {
                                    ffi::init_pair_3(dst, c_text(c""), c_text(c".mcache"));
                                }),
                            );
                        }
                        {
                            let tmp_8 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
                            ffi::vector_push_back_4(
                                remove_with_ending,
                                tmp_8.create(|dst| {
                                    ffi::init_pair_4(dst, c_text(c""), c_text(c".cache"));
                                }),
                            );
                        }
                        {
                            let tmp_9 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
                            ffi::vector_push_back_4(
                                remove_with_ending,
                                tmp_9.create(|dst| {
                                    ffi::init_pair_5(dst, c_text(c""), c_text(c".lod_cache"));
                                }),
                            );
                        }
                        {
                            let tmp_10 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
                            ffi::vector_push_back_4(
                                remove_with_ending,
                                tmp_10.create(|dst| {
                                    ffi::init_pair_6(
                                        dst,
                                        c_text(c""),
                                        c_text(c".tga_image_sample_cache"),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_11 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
                            ffi::vector_push_back_4(
                                remove_with_ending,
                                tmp_11.create(|dst| {
                                    ffi::init_pair_7(
                                        dst,
                                        c_text(c""),
                                        c_text(c".tga_avg_color_cache"),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_12 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
                            ffi::vector_push_back_4(
                                remove_with_ending,
                                tmp_12.create(|dst| {
                                    ffi::init_pair_6(
                                        dst,
                                        c_text(c""),
                                        c_text(c".png_image_sample_cache"),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_13 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
                            ffi::vector_push_back_4(
                                remove_with_ending,
                                tmp_13.create(|dst| {
                                    ffi::init_pair_8(dst, c_text(c""), c_text(c".png_hmcache"));
                                }),
                            );
                        }
                        {
                            let tmp_14 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
                            ffi::vector_push_back_4(
                                remove_with_ending,
                                tmp_14.create(|dst| {
                                    ffi::init_pair_9(
                                        dst,
                                        c_text(c""),
                                        c_text(c".png_hmcache_scaled"),
                                    );
                                }),
                            );
                        }
                        // Probably cache files
                        {
                            let tmp_15 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
                            ffi::vector_push_back_4(
                                remove_with_ending,
                                tmp_15.create(|dst| {
                                    ffi::init_pair_10(
                                        dst,
                                        c_text(c""),
                                        c_text(c".tga_converted.dds"),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_16 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
                            ffi::vector_push_back_4(
                                remove_with_ending,
                                tmp_16.create(|dst| {
                                    ffi::init_pair_10(
                                        dst,
                                        c_text(c""),
                                        c_text(c".png_converted.dds"),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_17 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
                            ffi::vector_push_back_4(
                                remove_with_ending,
                                tmp_17.create(|dst| {
                                    ffi::init_pair_10(
                                        dst,
                                        c_text(c""),
                                        c_text(c".jpg_converted.dds"),
                                    );
                                }),
                            );
                        }
                        // Specific subcategories
                        {
                            let tmp_18 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
                            ffi::vector_push_back_4(
                                remove_with_ending,
                                tmp_18.create(|dst| {
                                    ffi::init_pair_11(
                                        dst,
                                        c_text(c"Prototypes"),
                                        c_text(c"weights.png"),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_19 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
                            ffi::vector_push_back_4(
                                remove_with_ending,
                                tmp_19.create(|dst| {
                                    ffi::init_pair_12(
                                        dst,
                                        c_text(c"Textures"),
                                        c_text(c"weights.png"),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_20 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
                            ffi::vector_push_back_4(
                                remove_with_ending,
                                tmp_20.create(|dst| {
                                    ffi::init_pair_13(
                                        dst,
                                        c_text(c"Prototypes"),
                                        c_text(c"cube.dds"),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_21 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
                            ffi::vector_push_back_4(
                                remove_with_ending,
                                tmp_21.create(|dst| {
                                    ffi::init_pair_14(
                                        dst,
                                        c_text(c"Textures"),
                                        c_text(c"cube.dds"),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_22 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
                            ffi::vector_push_back_4(
                                remove_with_ending,
                                tmp_22.create(|dst| {
                                    ffi::init_pair_15(
                                        dst,
                                        c_text(c"Prototypes"),
                                        c_text(c"cube_blur.dds"),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_23 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
                            ffi::vector_push_back_4(
                                remove_with_ending,
                                tmp_23.create(|dst| {
                                    ffi::init_pair_16(
                                        dst,
                                        c_text(c"Textures"),
                                        c_text(c"cube_blur.dds"),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_24 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
                            ffi::vector_push_back_4(
                                remove_with_ending,
                                tmp_24.create(|dst| {
                                    ffi::init_pair_17(
                                        dst,
                                        c_text(c"Prototypes"),
                                        c_text(c".png_normal.png"),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_25 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
                            ffi::vector_push_back_4(
                                remove_with_ending,
                                tmp_25.create(|dst| {
                                    ffi::init_pair_18(
                                        dst,
                                        c_text(c"Textures"),
                                        c_text(c".png_normal.png"),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_26 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
                            ffi::vector_push_back_4(
                                remove_with_ending,
                                tmp_26.create(|dst| {
                                    ffi::init_pair_13(
                                        dst,
                                        c_text(c"Prototypes"),
                                        c_text(c".png.obj"),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_27 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
                            ffi::vector_push_back_4(
                                remove_with_ending,
                                tmp_27.create(|dst| {
                                    ffi::init_pair_14(
                                        dst,
                                        c_text(c"Textures"),
                                        c_text(c".png.obj"),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_28 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
                            ffi::vector_push_back_4(
                                remove_with_ending,
                                tmp_28.create(|dst| {
                                    ffi::init_pair_19(
                                        dst,
                                        c_text(c"ScriptBytecode"),
                                        c_text(c".bytecode"),
                                    );
                                }),
                            );
                        }
                        // Older level cache files.
                        {
                            let tmp_29 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
                            ffi::vector_push_back_4(
                                remove_with_ending,
                                tmp_29.create(|dst| {
                                    ffi::init_pair_20(dst, c_text(c"Levels"), c_text(c".nav"));
                                }),
                            );
                        }
                        {
                            let tmp_30 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
                            ffi::vector_push_back_4(
                                remove_with_ending,
                                tmp_30.create(|dst| {
                                    ffi::init_pair_21(dst, c_text(c"Levels"), c_text(c".nav.obj"));
                                }),
                            );
                        }
                        {
                            let tmp_31 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
                            ffi::vector_push_back_4(
                                remove_with_ending,
                                tmp_31.create(|dst| {
                                    ffi::init_pair_21(dst, c_text(c"Levels"), c_text(c".nav.xml"));
                                }),
                            );
                        }
                        // Newer cache files
                        {
                            let tmp_32 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
                            ffi::vector_push_back_4(
                                remove_with_ending,
                                tmp_32.create(|dst| {
                                    ffi::init_pair_22(
                                        dst,
                                        c_text(c"LevelNavmeshes"),
                                        c_text(c".nav"),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_33 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
                            ffi::vector_push_back_4(
                                remove_with_ending,
                                tmp_33.create(|dst| {
                                    ffi::init_pair_23(
                                        dst,
                                        c_text(c"LevelNavmeshes"),
                                        c_text(c".nav.obj"),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_34 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
                            ffi::vector_push_back_4(
                                remove_with_ending,
                                tmp_34.create(|dst| {
                                    ffi::init_pair_23(
                                        dst,
                                        c_text(c"LevelNavmeshes"),
                                        c_text(c".nav.xml"),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_35 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
                            ffi::vector_push_back_4(
                                remove_with_ending,
                                tmp_35.create(|dst| {
                                    ffi::init_pair_24(dst, c_text(c"Temp"), c_text(c"navmesh.obj"));
                                }),
                            );
                        }
                        {
                            let tmp_36 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
                            ffi::vector_push_back_4(
                                remove_with_ending,
                                tmp_36.create(|dst| {
                                    ffi::init_pair_25(
                                        dst,
                                        c_text(c"Temp"),
                                        c_text(c"terrainlow.obj"),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_37 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
                            ffi::vector_push_back_4(
                                remove_with_ending,
                                tmp_37.create(|dst| {
                                    ffi::init_pair_26(dst, c_text(c"Models"), c_text(c".hull"));
                                }),
                            );
                        }
                        {
                            let tmp_38 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
                            ffi::vector_push_back_4(
                                remove_with_ending,
                                tmp_38.create(|dst| {
                                    ffi::init_pair_27(
                                        dst,
                                        c_text(c"BattleJSONDumps"),
                                        c_text(c".json"),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_39 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
                            ffi::vector_push_back_4(
                                remove_with_ending,
                                tmp_39.create(|dst| {
                                    ffi::init_pair_27(
                                        dst,
                                        c_text(c"CompiledShaders"),
                                        c_text(c".frag"),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_40 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
                            ffi::vector_push_back_4(
                                remove_with_ending,
                                tmp_40.create(|dst| {
                                    ffi::init_pair_27(
                                        dst,
                                        c_text(c"CompiledShaders"),
                                        c_text(c".vert"),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_41 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
                            ffi::vector_push_back_4(
                                remove_with_ending,
                                tmp_41.create(|dst| {
                                    ffi::init_pair_27(
                                        dst,
                                        c_text(c"CompiledShaders"),
                                        c_text(c".geom"),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_42 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
                            ffi::vector_push_back_4(
                                remove_with_ending,
                                tmp_42.create(|dst| {
                                    ffi::init_pair_27(
                                        dst,
                                        c_text(c"CompiledShaders"),
                                        c_text(c".glsl"),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_43 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::generate_manifest(
                                view::characters(tmp_43.create(|dst| {
                                    ffi::basic_stringstream_str(dst, write_data_path);
                                }))
                                .first,
                                write_dir_files,
                            );
                        }
                        let keep_files_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                        let keep_files = keep_files_storage.create(|dst| {
                            ffi::init_vector(dst);
                        });
                        let remove_files_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                        let remove_files = remove_files_storage.create(|dst| {
                            ffi::init_vector(dst);
                        });
                        {
                            let range2: Ptr = write_dir_files;
                            let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin2 = begin2_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<32>(range2).first);
                            });
                            let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end2 = end2_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<32>(range2).last);
                            });
                            while view::cursor(begin2) != view::cursor(end2) {
                                {
                                    let write_dir_file: Ptr = view::cursor(begin2);
                                    {
                                        let mut found: bool = false;
                                        {
                                            let range3: Ptr = remove_with_ending;
                                            let begin3_storage =
                                                std::pin::pin!(Storage::<8>::new(None));
                                            let begin3 = begin3_storage.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::elements::<64>(range3).first,
                                                );
                                            });
                                            let end3_storage =
                                                std::pin::pin!(Storage::<8>::new(None));
                                            let end3 = end3_storage.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::elements::<64>(range3).last,
                                                );
                                            });
                                            while view::cursor(begin3) != view::cursor(end3) {
                                                {
                                                    let fit: Ptr = view::cursor(begin3);
                                                    {
                                                        if ffi::has_beginning(
                                                            &*write_dir_file.cast(),
                                                            &*fit.add(PAIR_FIRST).cast(),
                                                        ) && ffi::has_ending(
                                                            &*write_dir_file.cast(),
                                                            &*fit.add(PAIR_SECOND_2).cast(),
                                                        ) {
                                                            found = true;
                                                        }
                                                    }
                                                }
                                                view::advance_cursor(begin3, 64);
                                            }
                                        }
                                        if found {
                                            {
                                                let range4: Ptr = exclude_with_ending;
                                                let begin4_storage =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let begin4 = begin4_storage.create(|dst| {
                                                    view::set_pointer(
                                                        dst,
                                                        view::elements::<64>(range4).first,
                                                    );
                                                });
                                                let end4_storage =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let end4 = end4_storage.create(|dst| {
                                                    view::set_pointer(
                                                        dst,
                                                        view::elements::<64>(range4).last,
                                                    );
                                                });
                                                while view::cursor(begin4) != view::cursor(end4) {
                                                    {
                                                        let fit_2: Ptr = view::cursor(begin4);
                                                        {
                                                            if ffi::has_beginning(
                                                                &*write_dir_file.cast(),
                                                                &*fit_2.add(PAIR_FIRST).cast(),
                                                            ) && (view::characters(
                                                                fit_2.add(PAIR_SECOND_2),
                                                            )
                                                            .is_empty()
                                                                || ffi::has_ending(
                                                                    &*write_dir_file.cast(),
                                                                    &*fit_2.add(PAIR_SECOND_2).cast(),
                                                                ))
                                                            {
                                                                found = false;
                                                            }
                                                        }
                                                    }
                                                    view::advance_cursor(begin4, 64);
                                                }
                                            }
                                        }
                                        if found {
                                            ffi::vector_push_back_2(remove_files, write_dir_file);
                                        } else {
                                            ffi::vector_push_back_2(keep_files, write_dir_file);
                                        }
                                    }
                                }
                                view::advance_cursor(begin2, 32);
                            }
                        }
                        {
                            let range2_2: Ptr = remove_files;
                            let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin2_2 = begin2_2_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<32>(range2_2).first);
                            });
                            let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end2_2 = end2_2_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<32>(range2_2).last);
                            });
                            while view::cursor(begin2_2) != view::cursor(end2_2) {
                                {
                                    let remove_file: Ptr = view::cursor(begin2_2);
                                    {
                                        let path_storage = std::pin::pin!(Storage::<32>::new(
                                            Some(ffi::drop_basic_string)
                                        ));
                                        let path = {
                                            let tmp_44 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            path_storage.create(|dst| {
                                                ffi::std_add_5(
                                                    dst,
                                                    tmp_44.create(|dst| {
                                                        ffi::basic_stringstream_str(
                                                            dst,
                                                            write_data_path,
                                                        );
                                                    }),
                                                    remove_file,
                                                );
                                            })
                                        };
                                        {
                                            crate::logging::Line::new(
                                                INFO,
                                                b"__",
                                                b"filesystem.cpp",
                                                1120,
                                            )
                                            .bytes(b"Removing: ")
                                            .text(path)
                                            .newline();
                                        }
                                        if (dry_run as i32) == (false as i32) {
                                            if ffi::deletefile(view::characters(path).first) != 0i32
                                            {
                                                {
                                                    crate::logging::Line::new(
                                                        ERROR,
                                                        b"__",
                                                        b"filesystem.cpp",
                                                        1123,
                                                    )
                                                    .bytes(b"Error removing: ")
                                                    .text(path)
                                                    .bytes(b" reason:")
                                                    .optional_string(ffi::strerror(
                                                        *ffi::errno_location().cast::<i32>(),
                                                    ))
                                                    .newline();
                                                }
                                            }
                                        }
                                    }
                                }
                                view::advance_cursor(begin2_2, 32);
                            }
                        }
                        // Now we want to remove all the empty folders resulting from this purge.
                        if (dry_run as i32) == (false as i32) {
                            // Create a set with all unique folder paths
                            let folder_paths_storage =
                                std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set)));
                            let folder_paths = folder_paths_storage.create(|dst| {
                                ffi::init_set(dst);
                            });
                            {
                                let range3_2: Ptr = remove_files;
                                let begin3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin3_2 = begin3_2_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<32>(range3_2).first);
                                });
                                let end3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end3_2 = end3_2_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<32>(range3_2).last);
                                });
                                while view::cursor(begin3_2) != view::cursor(end3_2) {
                                    {
                                        let remove_file_2: Ptr = view::cursor(begin3_2);
                                        {
                                            let base_storage = std::pin::pin!(Storage::<32>::new(
                                                Some(ffi::drop_basic_string)
                                            ));
                                            let base = {
                                                let tmp_48 = std::pin::pin!(Storage::<64>::new(
                                                    Some(ffi::drop_pair)
                                                ));
                                                base_storage.create(|dst| {
                                                    ffi::init_basic_string_4(
                                                        dst,
                                                        (tmp_48.create(|dst| {
                                                            ffi::split_path_file_name(
                                                                dst,
                                                                remove_file_2,
                                                            );
                                                        }))
                                                        .add(PAIR_FIRST),
                                                    );
                                                })
                                            };
                                            while (view::characters(base).is_empty() as i32)
                                                == (false as i32)
                                            {
                                                {
                                                    let tmp_49 =
                                                        std::pin::pin!(Storage::<16>::new(None));
                                                    tmp_49.create(|dst| {
                                                        ffi::set_insert(dst, folder_paths, base);
                                                    });
                                                }
                                                {
                                                    let tmp_50 = std::pin::pin!(
                                                        Storage::<64>::new(Some(ffi::drop_pair))
                                                    );
                                                    ffi::basic_string_assign(
                                                        base,
                                                        (tmp_50.create(|dst| {
                                                            ffi::split_path_file_name(dst, base);
                                                        }))
                                                        .add(PAIR_FIRST),
                                                    );
                                                }
                                            }
                                        }
                                    }
                                    view::advance_cursor(begin3_2, 32);
                                }
                            }
                            let empty_folder_paths_storage =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                            let empty_folder_paths = empty_folder_paths_storage.create(|dst| {
                                ffi::init_vector(dst);
                            });
                            let folder_path_it_storage = std::pin::pin!(Storage::<8>::new(None));
                            let folder_path_it = folder_path_it_storage.create(|dst| {
                                ffi::set_begin(dst, folder_paths);
                            });
                            while {
                                let tmp_52 = std::pin::pin!(Storage::<8>::new(None));
                                ffi::std_different(
                                    folder_path_it,
                                    tmp_52.create(|dst| {
                                        ffi::set_end(dst, folder_paths);
                                    }),
                                )
                            } {
                                {
                                    let temp_l_1_storage =
                                        std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                                    let temp_l_1 = temp_l_1_storage.create(|dst| {
                                        ffi::init_vector(dst);
                                    });
                                    {
                                        let tmp_53 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_54 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::generate_manifest(
                                            view::characters(tmp_54.create(|dst| {
                                                ffi::std_add_5(
                                                    dst,
                                                    tmp_53.create(|dst| {
                                                        ffi::basic_stringstream_str(
                                                            dst,
                                                            write_data_path,
                                                        );
                                                    }),
                                                    ffi::rb_tree_const_iterator_star(
                                                        folder_path_it,
                                                    ),
                                                );
                                            }))
                                            .first,
                                            temp_l_1,
                                        );
                                    }
                                    if view::elements::<32>(temp_l_1).len() == (0i32 as u64) {
                                        ffi::vector_push_back_2(
                                            empty_folder_paths,
                                            ffi::rb_tree_const_iterator_star(folder_path_it),
                                        );
                                    }
                                }
                                {
                                    let tmp_51 = std::pin::pin!(Storage::<8>::new(None));
                                    tmp_51.create(|dst| {
                                        ffi::rb_tree_const_iterator_next(dst, folder_path_it, 0i32);
                                    });
                                }
                            }
                            {
                                let tmp_55 = std::pin::pin!(Storage::<8>::new(None));
                                let tmp_56 = std::pin::pin!(Storage::<8>::new(None));
                                ffi::std_sort(
                                    tmp_55.create(|dst| {
                                        view::set_pointer(
                                            dst,
                                            view::elements::<32>(empty_folder_paths).first,
                                        );
                                    }),
                                    tmp_56.create(|dst| {
                                        view::set_pointer(
                                            dst,
                                            view::elements::<32>(empty_folder_paths).last,
                                        );
                                    }),
                                    crate::internal::filesystem::string_sort_by_length_r
                                        as *const () as Ptr,
                                );
                            }
                            {
                                let range3_3: Ptr = empty_folder_paths;
                                let begin3_3_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin3_3 = begin3_3_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<32>(range3_3).first);
                                });
                                let end3_3_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end3_3 = end3_3_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<32>(range3_3).last);
                                });
                                while view::cursor(begin3_3) != view::cursor(end3_3) {
                                    {
                                        let empty_folder_path: Ptr = view::cursor(begin3_3);
                                        {
                                            let path_2_storage = std::pin::pin!(
                                                Storage::<32>::new(Some(ffi::drop_basic_string))
                                            );
                                            let path_2 = {
                                                let tmp_57 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                path_2_storage.create(|dst| {
                                                    ffi::std_add_5(
                                                        dst,
                                                        tmp_57.create(|dst| {
                                                            ffi::basic_stringstream_str(
                                                                dst,
                                                                write_data_path,
                                                            );
                                                        }),
                                                        empty_folder_path,
                                                    );
                                                })
                                            };
                                            {
                                                crate::logging::Line::new(
                                                    INFO,
                                                    b"__",
                                                    b"filesystem.cpp",
                                                    1156,
                                                )
                                                .bytes(b"Removing Empty Folder:")
                                                .text(path_2)
                                                .newline();
                                            }
                                            if ffi::deletefile(view::characters(path_2).first)
                                                != 0i32
                                            {
                                                {
                                                    crate::logging::Line::new(
                                                        ERROR,
                                                        b"__",
                                                        b"filesystem.cpp",
                                                        1158,
                                                    )
                                                    .bytes(b"Error removing: ")
                                                    .text(path_2)
                                                    .bytes(b" reason:")
                                                    .optional_string(ffi::strerror(
                                                        *ffi::errno_location().cast::<i32>(),
                                                    ))
                                                    .newline();
                                                }
                                            }
                                        }
                                    }
                                    view::advance_cursor(begin3_3, 32);
                                }
                            }
                        }
                        {
                            let range2_3: Ptr = keep_files;
                            let begin2_3_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin2_3 = begin2_3_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<32>(range2_3).first);
                            });
                            let end2_3_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end2_3 = end2_3_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<32>(range2_3).last);
                            });
                            while view::cursor(begin2_3) != view::cursor(end2_3) {
                                {
                                    let keep_file: Ptr = view::cursor(begin2_3);
                                    {
                                        let path_3_storage = std::pin::pin!(Storage::<32>::new(
                                            Some(ffi::drop_basic_string)
                                        ));
                                        let path_3 = {
                                            let tmp_61 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            path_3_storage.create(|dst| {
                                                ffi::std_add_5(
                                                    dst,
                                                    tmp_61.create(|dst| {
                                                        ffi::basic_stringstream_str(
                                                            dst,
                                                            write_data_path,
                                                        );
                                                    }),
                                                    keep_file,
                                                );
                                            })
                                        };
                                        {
                                            crate::logging::Line::new(
                                                INFO,
                                                b"__",
                                                b"filesystem.cpp",
                                                1165,
                                            )
                                            .bytes(b"Keeping: ")
                                            .text(path_3)
                                            .newline();
                                        }
                                    }
                                }
                                view::advance_cursor(begin2_3, 32);
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 4);
            }
        }
    }
}

// GetMorphPath
pub(crate) unsafe extern "C" fn get_morph_path(output: Ptr, base_model: Ptr, morph: Ptr) -> Ptr {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::std_add(
                output,
                tmp_3.create(|dst| {
                    ffi::std_add_5(
                        dst,
                        tmp_2.create(|dst| {
                            ffi::std_add(
                                dst,
                                tmp.create(|dst| {
                                    ffi::basic_string_substr(
                                        dst,
                                        base_model,
                                        0i32 as u64,
                                        view::characters(base_model)
                                            .len()
                                            .wrapping_sub(4i32 as u64),
                                    );
                                }),
                                c_text(c"_"),
                            );
                        }),
                        morph,
                    );
                }),
                c_text(c".obj"),
            );
            output
        }
    }
}

// IsFile
pub(crate) unsafe extern "C" fn is_file(p: Ptr) -> bool {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::is_file(
                view::characters(tmp.create(|dst| {
                    ffi::path_get_abs_path_str(dst, p);
                }))
                .first,
            )
        }
    }
}

// IsImageFile
pub(crate) unsafe extern "C" fn is_image_file(image: Ptr) -> bool {
    unsafe {
        static ONCE_ENDING_ARR: OnceValue<88> = OnceValue::new(None);
        let ending_arr = ONCE_ENDING_ARR.get(|dst| {
            {
                zero_bytes(dst, 88);
                *dst.add(0).cast::<Ptr>() = c_text(c".png");
                *dst.add(8).cast::<Ptr>() = c_text(c".dds");
                *dst.add(16).cast::<Ptr>() = c_text(c".crn");
                *dst.add(24).cast::<Ptr>() = c_text(c".jpg");
                *dst.add(32).cast::<Ptr>() = c_text(c".jpeg");
                *dst.add(40).cast::<Ptr>() = c_text(c".PNG");
                *dst.add(48).cast::<Ptr>() = c_text(c".JPG");
                *dst.add(56).cast::<Ptr>() = c_text(c".JPEG");
                *dst.add(64).cast::<Ptr>() = c_text(c".DDS");
                *dst.add(72).cast::<Ptr>() = c_text(c".CRN");
                *dst.add(80).cast::<Ptr>() = NULL;
            };
        });
        let mut has_match: bool = false;
        let str_value: Ptr = ffi::path_get_original_path(image);
        let mut c: u32 = 0i32 as u32;
        'cycle_1: while *(array_element::<8>(ending_arr, c as isize)).cast::<Ptr>() != NULL {
            if ffi::endswith(
                str_value.cast(),
                (*(array_element::<8>(ending_arr, c as isize)).cast::<Ptr>()).cast(),
            ) {
                has_match = true;
                break 'cycle_1;
            }
            c = c.wrapping_add(1u32);
        }
        has_match && ffi::is_file_2(image)
    }
}

// SanitizePath
pub(crate) unsafe extern "C" fn sanitize_path(output: Ptr, path: Ptr) -> Ptr {
    unsafe {
        ffi::sanitize_path_2(output, view::characters(path).first);
        output
    }
}

// SanitizePath
pub(crate) unsafe extern "C" fn sanitize_path_2(output: Ptr, path: Ptr) -> Ptr {
    let input = if path.is_null() {
        &[][..]
    } else {
        unsafe { std::ffi::CStr::from_ptr(path.cast()).to_bytes() }
    };
    let normalized = mounts::sanitize(input);
    unsafe {
        crate::EngineText::create(output.cast(), &normalized);
    }
    output
}

pub(crate) unsafe extern "C" fn is_path_sane(path: Ptr) -> bool {
    !path.is_null() && mounts::sane(unsafe { std::ffi::CStr::from_ptr(path.cast()) }.to_bytes())
}

// GenerateParallelPath
pub(crate) unsafe extern "C" fn generate_parallel_path(
    output: Ptr,
    base: Ptr,
    target: Ptr,
    postfix: Ptr,
    mut asset: crate::AssetPath,
) -> Ptr {
    let asset = (&raw mut asset).cast::<u8>();
    unsafe {
        if !(ffi::strlen(base) > (0i32 as u64)) {
            {
                crate::logging::Line::new(FATAL, b"__", b"filesystem.cpp", 1245)
                    .bytes(b"Failed assert \x22strlen(base) > 0\x22")
                    .newline();
            }
        }
        if !(ffi::strlen(target) > (0i32 as u64)) {
            {
                crate::logging::Line::new(FATAL, b"__", b"filesystem.cpp", 1246)
                    .bytes(b"Failed assert \x22strlen(target) > 0\x22")
                    .newline();
            }
        }
        if !((*base.cast::<i8>() as i32) != (47i8 as i32)) {
            {
                crate::logging::Line::new(FATAL, b"__", b"filesystem.cpp", 1247)
                    .bytes(b"Failed assert \x22base[0] != '/'\x22")
                    .newline();
            }
        }
        if !((*(array_element::<1>(base, ffi::strlen(base).wrapping_sub(1i32 as u64) as isize))
            .cast::<i8>() as i32)
            != (47i8 as i32))
        {
            {
                crate::logging::Line::new(FATAL, b"__", b"filesystem.cpp", 1248)
                    .bytes(b"Failed assert \x22base[strlen(base) - 1] != '/'\x22")
                    .newline();
            }
        }
        if !((*target.cast::<i8>() as i32) != (47i8 as i32)) {
            {
                crate::logging::Line::new(FATAL, b"__", b"filesystem.cpp", 1249)
                    .bytes(b"Failed assert \x22target[0] != '/'\x22")
                    .newline();
            }
        }
        if !((*(array_element::<1>(
            target,
            ffi::strlen(target).wrapping_sub(1i32 as u64) as isize,
        ))
        .cast::<i8>() as i32)
            != (47i8 as i32))
        {
            {
                crate::logging::Line::new(FATAL, b"__", b"filesystem.cpp", 1250)
                    .bytes(b"Failed assert \x22target[strlen(target) - 1] != '/'\x22")
                    .newline();
            }
        }
        if !ffi::is_path_sane(base) {
            {
                crate::logging::Line::new(FATAL, b"__", b"filesystem.cpp", 1251)
                    .bytes(b"Failed assert \x22IsPathSane(base)\x22")
                    .newline();
            }
        }
        if !ffi::is_path_sane(target) {
            {
                crate::logging::Line::new(FATAL, b"__", b"filesystem.cpp", 1252)
                    .bytes(b"Failed assert \x22IsPathSane(target)\x22")
                    .newline();
            }
        }
        if !ffi::path_is_valid(asset) {
            {
                crate::logging::Line::new(FATAL, b"__", b"filesystem.cpp", 1253)
                    .bytes(b"Failed assert \x22asset.isValid()\x22")
                    .newline();
            }
        }
        let shortest_path_storage = std::pin::pin!(Storage::<4108>::new(None));
        let shortest_path = {
            let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            shortest_path_storage.create(|dst| {
                find_shortest_path2(
                    dst,
                    tmp_10.create(|dst| {
                        ffi::init_basic_string(dst, ffi::path_get_full_path(asset));
                    }),
                );
            })
        };
        let shortest_path_orig_folder_storage =
            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let shortest_path_orig_folder = {
            let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_12 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
            shortest_path_orig_folder_storage.create(|dst| {
                ffi::init_basic_string_4(
                    dst,
                    (tmp_12.create(|dst| {
                        ffi::split_path_file_name(
                            dst,
                            tmp_11.create(|dst| {
                                ffi::init_basic_string(
                                    dst,
                                    ffi::path_get_original_path(shortest_path),
                                );
                            }),
                        );
                    }))
                    .add(PAIR_FIRST),
                );
            })
        };
        let filename_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let filename = {
            let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_14 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
            let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            filename_storage.create(|dst| {
                ffi::remove_file_ending(
                    dst.cast(),
                    &*tmp_15.create(|dst| {
                        ffi::init_basic_string_4(
                            dst,
                            (tmp_14.create(|dst| {
                                ffi::split_path_file_name(
                                    dst,
                                    tmp_13.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            ffi::path_get_original_path(shortest_path),
                                        );
                                    }),
                                );
                            }))
                            .add(PAIR_SECOND_2),
                        );
                    }).cast(),
                );
            })
        };
        if ffi::pstrmtch(
            view::characters(shortest_path_orig_folder).first.cast(),
            base.cast(),
            ffi::strlen(base) as usize,
        ) {
            if view::characters(shortest_path_orig_folder).len()
                > ffi::strlen(base).wrapping_add(1i32 as u64)
            {
                if (*(view::characters(shortest_path_orig_folder).get(ffi::strlen(base)))
                    .cast::<i8>() as i32)
                    == (47i8 as i32)
                {
                    ffi::basic_string_assign_2(
                        shortest_path_orig_folder,
                        array_element::<1>(
                            view::characters(shortest_path_orig_folder).first,
                            ffi::strlen(base).wrapping_add(1i32 as u64) as isize,
                        ),
                    );
                } else {
                    ffi::basic_string_assign_2(
                        shortest_path_orig_folder,
                        c_text(c"unknown_source"),
                    );
                }
            } else {
                ffi::basic_string_assign_2(shortest_path_orig_folder, c_text(c""));
            }
        } else {
            ffi::basic_string_assign_2(shortest_path_orig_folder, c_text(c"unknown_source"));
        }
        let nav_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let nav_path = nav_path_storage.zeroed();
        if view::characters(shortest_path_orig_folder).len() > (0i32 as u64) {
            ffi::format_string_4(
                nav_path,
                2048i32,
                c_text(c"%s/%s/%s%s"),
                target,
                view::characters(shortest_path_orig_folder).first,
                view::characters(filename).first,
                postfix,
            );
        } else {
            ffi::format_string_5(
                nav_path,
                2048i32,
                c_text(c"%s/%s%s"),
                target,
                view::characters(filename).first,
                postfix,
            );
        }
        ffi::init_basic_string(output, nav_path);
        output
    }
}

// CreateBackup
pub(crate) unsafe extern "C" fn create_backup(path: Ptr, max_backup_count: i32) {
    unsafe {
        let path_file_name_storage = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
        let path_file_name = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            path_file_name_storage.create(|dst| {
                ffi::split_path_file_name(
                    dst,
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, path);
                    }),
                );
            })
        };
        {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_assign(
                path_file_name.add(PAIR_FIRST),
                tmp_2.create(|dst| {
                    ffi::application_path_separators(dst, path_file_name.add(PAIR_FIRST));
                }),
            );
        }
        let backup_dir_storage = std::pin::pin!(Storage::<2048>::new(None));
        let backup_dir = backup_dir_storage.zeroed();
        let mut find_index: u64 =
            ffi::basic_string_find(path_file_name.add(PAIR_FIRST), c_text(c"Data/"));
        if find_index != (0i32 as u64) {
            find_index = ffi::basic_string_find(path_file_name.add(PAIR_FIRST), c_text(c"/Data/"));
        }
        if find_index != 18446744073709551615u64 {
            if find_index == (0i32 as u64) {
                {
                    let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::format_string_3(
                        backup_dir,
                        2048i32,
                        c_text(c"%sData/backup/%s/"),
                        view::characters(tmp_3.create(|dst| {
                            ffi::get_write_path(dst, ffi::global_core_game_mod_id());
                        }))
                        .first,
                        (view::characters(path_file_name.add(PAIR_FIRST)).first)
                            .wrapping_offset(ffi::strlen(c_text(c"Data/")) as isize),
                    );
                }
            } else {
                {
                    let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::format_string_3(
                        backup_dir,
                        2048i32,
                        c_text(c"%sData/backup/%s/"),
                        view::characters(tmp_4.create(|dst| {
                            ffi::get_write_path(dst, ffi::global_core_game_mod_id());
                        }))
                        .first,
                        view::characters(tmp_5.create(|dst| {
                            ffi::basic_string_substr_2(
                                dst,
                                path_file_name.add(PAIR_FIRST),
                                find_index.wrapping_add(ffi::strlen(c_text(c"/Data/"))),
                            );
                        }))
                        .first,
                    );
                }
            }
        } else {
            {
                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::format_string(
                    backup_dir,
                    2048i32,
                    c_text(c"%s/Data/backup/"),
                    view::characters(tmp_6.create(|dst| {
                        ffi::get_write_path(dst, ffi::global_core_game_mod_id());
                    }))
                    .first,
                );
            }
        }
        ffi::application_path_separators_2(backup_dir);
        ffi::create_parent_dirs_2(backup_dir);
        let backup_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let backup_path = backup_path_storage.zeroed();
        let mut backup_number: i32 = 1i32;
        {
            let max: i32 = max_backup_count;
            'cycle_1: while backup_number < max {
                {
                    ffi::format_string_6(
                        backup_path,
                        2048i32,
                        c_text(c"%s%s%d"),
                        backup_dir,
                        view::characters(path_file_name.add(PAIR_SECOND_2)).first,
                        backup_number,
                    );
                    if ffi::fileexists(backup_path) != 0i32 {
                        break 'cycle_1;
                    }
                }
                backup_number = backup_number.wrapping_add(1i32);
            }
        }
        {
            let mut i: i32 = backup_number;
            while i > 1i32 {
                {
                    let target_path_storage = std::pin::pin!(Storage::<2048>::new(None));
                    let target_path = target_path_storage.zeroed();
                    ffi::format_string_6(
                        backup_path,
                        2048i32,
                        c_text(c"%s%s%d"),
                        backup_dir,
                        view::characters(path_file_name.add(PAIR_SECOND_2)).first,
                        i.wrapping_sub(1i32),
                    );
                    ffi::format_string_6(
                        target_path,
                        2048i32,
                        c_text(c"%s%s%d"),
                        backup_dir,
                        view::characters(path_file_name.add(PAIR_SECOND_2)).first,
                        i,
                    );
                    if ffi::movefile(backup_path, target_path) != 0i32 {
                        {
                            crate::logging::Line::new(WARNING, b"__", b"filesystem.cpp", 1335)
                                .bytes(b"Couldn't move file from ")
                                .c_string(backup_path)
                                .bytes(b" to ")
                                .c_string(target_path)
                                .bytes(b" when backing up, trying to copy it instead")
                                .newline();
                        }
                        if ffi::copyfile(backup_path, target_path) != 0i32 {
                            {
                                crate::logging::Line::new(WARNING, b"__", b"filesystem.cpp", 1337)
                                    .bytes(b"Couldn't copy file from ")
                                    .c_string(backup_path)
                                    .bytes(b" to ")
                                    .c_string(target_path)
                                    .bytes(b" when backing up, it will be skipped")
                                    .newline();
                            }
                        }
                    }
                }
                i = i.wrapping_sub(1i32);
            }
        }
        {
            crate::logging::Line::new(INFO, b"__", b"filesystem.cpp", 1342)
                .bytes(b"Saving file backup to ")
                .c_string(backup_path)
                .newline();
        }
        if ffi::movefile(path, backup_path) != 0i32 {
            if ffi::copyfile(path, backup_path) != 0i32 {
                {
                    crate::logging::Line::new(WARNING, b"__", b"filesystem.cpp", 1345)
                        .bytes(b"Couldn't copy file from ")
                        .c_string(path)
                        .bytes(b" to ")
                        .c_string(backup_path)
                        .bytes(b" when backing up, it will be skipped")
                        .newline();
                }
            }
        }
    }
}

/// Resolve through the active data and mod mounts before opening an owned file.
/// Preserve native Unix file names and the Windows port's UTF-8 convention.
pub(crate) fn resolve_file(name: &[u8], flags: i32) -> Option<std::path::PathBuf> {
    use lichenthrope_storage::OsStrExt;
    let name = std::ffi::CString::new(name).ok()?;
    let file = locate(&name, flags, false);
    file.valid().then(|| std::path::PathBuf::from(std::ffi::OsStr::from_bytes(file.resolved())))
}
