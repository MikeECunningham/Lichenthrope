//! Local builds only. Use the installed SDK's public parameter identifiers.
//! No SDK source, binary, installer, or component loader is redistributed.
// SPDX-License-Identifier: Apache-2.0

use std::{collections::HashMap, env, fmt::Write, fs, path::PathBuf};

pub fn configure(source: &std::path::Path) {
    println!("cargo:rustc-check-cfg=cfg(lich_dlss)");
    println!("cargo:rerun-if-env-changed=DLSS_SDK");
    println!("cargo:rerun-if-env-changed=LICH_RELOCATABLE");
    let Some(value) = env::var_os("DLSS_SDK").filter(|v| !v.is_empty()) else {
        return;
    };
    if super::source_paths::package_tag(env::var("LICH_RELOCATABLE").ok().as_deref()).is_some() {
        return;
    }
    let target = env::var("TARGET").unwrap();
    let (folder, archive, windows) = match target.as_str() {
        "x86_64-unknown-linux-gnu" => ("Linux_x86_64", "libnvsdk_ngx.a", false),
        "x86_64-pc-windows-msvc" => ("Windows_x86_64", "x64/nvsdk_ngx_d.lib", true),
        _ => panic!(
            "The NVIDIA SDK needs x86-64 Linux (GNU) or Windows (MSVC). \
                     {target} cannot link it. Unset DLSS_SDK for an ordinary build."
        ),
    };
    let root = PathBuf::from(value)
        .canonicalize()
        .expect("invalid DLSS_SDK path");
    let dir = root.join("lib").join(folder);
    let runtime = dir.join("rel");
    for file in [
        "LICENSE.txt",
        "include/nvsdk_ngx_vk.h",
        "include/nvsdk_ngx_params.h",
    ] {
        let path = root.join(file);
        assert!(path.is_file(), "DLSS_SDK is missing {file}");
        println!("cargo:rerun-if-changed={}", path.display());
    }
    let library = dir.join(archive);
    assert!(library.is_file(), "Missing {}", library.display());
    println!("cargo:rerun-if-changed={}", library.display());
    println!("cargo:rerun-if-changed={}", runtime.display());
    let has_runtime = |prefix: &str| {
        fs::read_dir(&runtime)
            .unwrap_or_else(|e| panic!("{}: {e}", runtime.display()))
            .flatten()
            .any(|e| {
                let name = e.file_name();
                let name = name.to_string_lossy();
                (name == prefix || (!windows && name.starts_with(&format!("{prefix}."))))
                    && e.metadata()
                        .is_ok_and(|m| m.is_file() && m.len() > 1024 * 1024)
            })
    };
    let dll = if windows {
        "nvngx_dlss.dll"
    } else {
        "libnvidia-ngx-dlss.so"
    };
    for name in [
        dll,
        if windows {
            "nvngx_dlssd.dll"
        } else {
            "libnvidia-ngx-dlssd.so"
        },
    ] {
        assert!(has_runtime(name), "Missing {name} in {}", runtime.display());
    }

    let module = source.join("Source/Graphics/Direct3D/src/ngx");
    println!("cargo:rerun-if-changed={}", module.display());
    let variables = fs::read_to_string(module.join("parameters.txt"))
        .expect("Missing shared NGX module, update OVERDONE_SOURCE");
    let ngx = module.join("mod.rs").canonicalize().unwrap();
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("ngx.rs"),
        format!("#[path = {ngx:?}] pub(crate) mod ngx;"),
    )
    .unwrap();
    let mut identifiers = HashMap::new();
    let mut version = None;
    for name in ["nvsdk_ngx_defs.h", "nvsdk_ngx_defs_dlssd.h"] {
        let file = root.join("include").join(name);
        println!("cargo:rerun-if-changed={}", file.display());
        let header = fs::read_to_string(file).unwrap();
        for line in header.lines() {
            let mut tokens = line.split_whitespace();
            if tokens.next() != Some("#define") {
                continue;
            }
            let (Some(define), Some(val)) = (tokens.next(), tokens.next()) else {
                continue;
            };
            if define == "NVSDK_NGX_VERSION_API_MACRO" {
                version = Some(
                    u32::from_str_radix(val.trim_start_matches("0x"), 16).expect("NGX version"),
                );
            }
            if let Some(key) = define.strip_prefix("NVSDK_NGX_Parameter_")
                && let Some(text) = val.strip_prefix('"').and_then(|s| s.strip_suffix('"'))
            {
                identifiers.insert(key.to_owned(), text.to_owned());
            }
        }
    }
    let mut rust = String::new();
    writeln!(rust, "pub const API_VERSION:u32={};", version.unwrap()).unwrap();
    let id = |key: &str| {
        identifiers
            .get(key)
            .unwrap_or_else(|| panic!("missing DLSS parameter {key}"))
    };
    for name in variables.split_whitespace() {
        writeln!(rust, "pub const {name}: &std::ffi::CStr=c{:?};", id(name)).unwrap();
    }
    for mode in ["DLSS", "RayReconstruction"] {
        writeln!(rust, "pub const {mode}_PRESETS:[&std::ffi::CStr;5]=[").unwrap();
        for quality in [
            "DLAA",
            "Quality",
            "Balanced",
            "Performance",
            "UltraPerformance",
        ] {
            writeln!(
                rust,
                "c{:?},",
                id(&format!("{mode}_Hint_Render_Preset_{quality}"))
            )
            .unwrap();
        }
        rust.push_str("];\n");
    }
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("ngx_keys.rs"),
        rust,
    )
    .unwrap();
    println!("cargo:rustc-cfg=lich_dlss");
    // A build machine's path makes no sense to the target loader. The client
    // also accepts an explicit runtime DLSS_SDK when testing a cross build.
    if env::var("HOST").as_deref() == Ok(target.as_str()) {
        println!("cargo:rustc-env=NGX_LIBRARY_DIR={}", runtime.display());
    }
    println!(
        "cargo:rustc-link-search=native={}",
        library.parent().unwrap().display()
    );
    if windows {
        println!("cargo:rustc-link-lib=static=nvsdk_ngx_d");
        println!("cargo:rustc-link-lib=advapi32");
        println!("cargo:rustc-link-lib=user32");
    } else {
        println!("cargo:rustc-link-lib=static=nvsdk_ngx");
        println!("cargo:rustc-link-lib=dylib=stdc++");
    }
}
