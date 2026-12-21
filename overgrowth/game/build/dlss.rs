//! Local builds only. Use the installed SDK's public parameter identifiers.
//! No SDK source, binary, installer, or component loader is redistributed.
// SPDX-License-Identifier: Apache-2.0

use std::{collections::HashMap, env, fmt::Write, fs, path::PathBuf};

const VARIABLES: &str = "
SuperSampling_Available SuperSamplingDenoising_Available
SuperSampling_NeedsUpdatedDriver SuperSampling_FeatureInitResult
CreationNodeMask VisibilityNodeMask Width Height OutWidth OutHeight
PerfQualityValue DLSS_Feature_Create_Flags DLSS_Enable_Output_Subrects
DLSS_Denoise_Mode DLSS_Roughness_Mode Use_HW_Depth
Color Output Depth MotionVectors Jitter_Offset_X Jitter_Offset_Y Sharpness
Reset MV_Scale_X MV_Scale_Y TonemapperType FrameTimeDeltaInMsec
DLSS_Render_Subrect_Dimensions_Width DLSS_Render_Subrect_Dimensions_Height
DLSS_Pre_Exposure DLSS_Exposure_Scale DLSS_Indicator_Invert_X_Axis DLSS_Indicator_Invert_Y_Axis
DiffuseAlbedo SpecularAlbedo GBuffer_Normals GBuffer_Roughness
DLSS_WORLD_TO_VIEW_MATRIX DLSS_VIEW_TO_CLIP_MATRIX
";

pub fn configure() {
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
    assert!(has_runtime(dll), "Missing {dll} in {}", runtime.display());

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
    for name in VARIABLES.split_whitespace() {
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
        println!(
            "cargo:rustc-env=LICH_DLSS_LIBRARY_DIR={}",
            runtime.display()
        );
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
