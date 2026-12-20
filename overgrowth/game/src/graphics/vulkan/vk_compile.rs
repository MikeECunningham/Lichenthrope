//! Runtime GLSL compilation for Vulkan. The shipped and local cache keys are
//! part of Overdone's file format, including the trailing NUL on every input.
// Portions copyright Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

mod compiler;
mod spirv;

use crate::{Ptr, Storage, globals, internal::filesystem, text};
use lichenthrope_storage::OsStrExt;
use std::{
    ffi::{CStr, OsStr},
    fs,
    path::{Path, PathBuf},
    sync::OnceLock,
};

const INFO: u32 = 4;
const ERROR: u32 = 16;
const FILES: [&str; 5] = ["vert.spv", "tesc.spv", "tese.spv", "geom.spv", "frag.spv"];

fn log(level: u32, msg: &str) {
    crate::logging::Line::new(level, b"__", b"vk_compile.rs", line!() as i32)
        .bytes(msg.as_bytes())
        .newline();
}

fn base() -> Option<PathBuf> {
    std::env::current_exe().ok()?.parent().map(Path::to_owned)
}

fn shipped() -> Option<&'static Path> {
    static DIR: OnceLock<Option<PathBuf>> = OnceLock::new();
    DIR.get_or_init(|| {
        let path = base()?.join("Data/VulkanShaders/");
        if !path.is_dir() {
            return None;
        }
        log(
            INFO,
            &format!("Vulkan: shipped shaders in {}", path.display()),
        );
        Some(path)
    })
    .as_deref()
}

fn writable() -> PathBuf {
    unsafe {
        let buffer = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
        let path = buffer.create(|dst| {
            filesystem::get_write_path(dst, globals::global_core_game_mod_id());
        });
        Path::new(OsStr::from_bytes(text::bytes(path))).join("Data/VulkanShaders")
    }
}

fn cache_key(version: &str, sources: &[Option<&CStr>; 5]) -> String {
    let mut h = 1469598103934665603u64;
    let mut add = |bytes: &[u8]| {
        for b in bytes {
            h = (h ^ u64::from(*b)).wrapping_mul(1099511628211);
        }
    };
    add(b"1\0");
    add(version.as_bytes());
    add(&[0]);
    for (stage, source) in sources.iter().enumerate() {
        add(&(stage as u32).to_le_bytes());
        add(source.unwrap_or(c"").to_bytes_with_nul());
    }
    format!("{h:016x}")
}

fn program(name: &[u8], sources: &[Option<&CStr>; 5]) -> Option<PathBuf> {
    sources[0]?;
    sources[4]?;
    let driver = compiler::load()?;
    let key = cache_key(&driver.version, sources);
    if let Some(folder) = shipped() {
        let dir = folder.join(&key);
        if dir.join("program.txt").is_file() {
            return Some(dir);
        }
    }
    let dir = writable().join(key);
    let done = dir.join("program.txt");
    if done.is_file() {
        return Some(dir);
    }
    let start = lichenthrope_platform::ticks();
    let label = String::from_utf8_lossy(name);
    let binaries = match driver.graphics(sources) {
        Ok(words) => words,
        Err(error) => {
            log(
                ERROR,
                &format!(
                    "Vulkan: {label} doesn't compile: {}",
                    &error[..error.floor_char_boundary(2000.min(error.len()))]
                ),
            );
            return None;
        }
    };
    if let Err(e) = fs::create_dir_all(&dir) {
        log(
            ERROR,
            &format!("Vulkan: can't create {} ({e})", dir.display()),
        );
        return None;
    }
    for (file, words) in FILES.into_iter().zip(&binaries) {
        if !words.is_empty() && fs::write(dir.join(file), bytemuck::cast_slice(words)).is_err() {
            log(
                ERROR,
                &format!("Vulkan: can't write {}/{file}", dir.display()),
            );
            return None;
        }
    }
    // A shader is discoverable only after all of its stages are on disk.
    if let Err(e) = fs::write(&done, [name, b"\n"].concat()) {
        log(
            ERROR,
            &format!("Vulkan: can't write {} ({e})", done.display()),
        );
        return None;
    }
    let ms = lichenthrope_platform::ticks().wrapping_sub(start);
    log(INFO, &format!("Vulkan: compiled {label} ({ms} ms)"));
    Some(dir)
}

unsafe fn return_path(output: Ptr, dir: Option<&Path>) -> Ptr {
    let bytes = dir.map_or(&[][..], |path| path.as_os_str().as_bytes());
    unsafe {
        text::from_bytes(output, bytes.as_ptr().cast_mut(), bytes.len() as u64);
    }
    output
}

pub(crate) unsafe extern "C" fn vk_compile_shipped_dir(output: Ptr) -> Ptr {
    unsafe { return_path(output, shipped()) }
}

pub(crate) unsafe extern "C" fn vk_compile_program_dir(
    output: Ptr,
    name: Ptr,
    sources: Ptr,
) -> Ptr {
    unsafe {
        let stages = std::array::from_fn(|i| {
            let ptr = sources.cast::<Ptr>().add(i).read();
            (!ptr.is_null()).then(|| CStr::from_ptr(ptr.cast()))
        });
        return_path(output, program(text::bytes(name), &stages).as_deref())
    }
}

pub(super) fn compile_compute(code: &CStr) -> Result<Vec<u32>, String> {
    compiler::load()
        .ok_or_else(|| "no glslang".to_owned())
        .and_then(|api| api.compute(code))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_cache_key_includes_empty_stages_and_terminators() {
        let empty = [Some(c"v"), None, None, None, Some(c"f")];
        assert_eq!(cache_key("16.1.0", &empty), "8cf2e11561f6762e");
        let explicit = [Some(c"v"), None, Some(c""), None, Some(c"f")];
        assert_eq!(cache_key("16.1.0", &empty), cache_key("16.1.0", &explicit));
        assert_ne!(cache_key("16.1.1", &empty), cache_key("16.1.0", &empty));
    }
}
