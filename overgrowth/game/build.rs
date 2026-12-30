// SPDX-License-Identifier: Apache-2.0
//! Khronos function bindings and optional local NRD and DLSS SDKs. No headers, precompiled shaders or NVIDIA
//! runtime binaries are embedded in the source tree.
#[path = "build/dlss.rs"]
mod dlss;
#[path = "build/nrd.rs"]
mod nrd;
#[path = "../source_paths.rs"]
mod source_paths;
use std::{env, path::PathBuf};

fn main() {
    println!("cargo:rustc-check-cfg=cfg(lich_client, lich_reference)");
    println!("cargo:rustc-cfg=lich_client");
    // Use the same registry as glutin. The table belongs to a single GL
    // context and Cargo generates it entirely offline in OUT_DIR.
    use gl_generator::{Api, Fallbacks, Profile, Registry, StructGenerator};
    let bindings = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("gl.rs");
    Registry::new(
        Api::Gl,
        (4, 6),
        Profile::Core,
        Fallbacks::All,
        [
            "GL_AMD_debug_output",
            "GL_ARB_debug_output",
            "GL_EXT_texture_compression_s3tc",
            "GL_EXT_texture_sRGB",
        ],
    )
    .write_bindings(
        StructGenerator,
        &mut std::fs::File::create(bindings).unwrap(),
    )
    .expect("write OpenGL bindings");
    println!("cargo:rustc-check-cfg=cfg(lich_nrd)");
    println!("cargo:rerun-if-env-changed=OVERDONE_SOURCE");
    println!("cargo:rerun-if-changed=../source_paths.rs");
    // A shared target directory can reuse this build script across source
    // exports. Resolve the active crate when Cargo runs it.
    println!("cargo:rerun-if-changed=Cargo.toml");
    let project = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap())
        .join("../..")
        .canonicalize()
        .unwrap();
    let source = source_paths::build_overrides(&project);
    let mapgen = source.join("Source/MapGen/generator");
    let module = mapgen.join("mod.rs").canonicalize().unwrap_or_else(|_| {
        panic!(
            "Missing map generator at {}. Set OVERDONE_SOURCE to an up-to-date Overdone checkout.",
            mapgen.display()
        )
    });
    println!("cargo:rerun-if-changed={}", mapgen.display());
    std::fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("generator.rs"),
        format!("#[path = {module:?}] mod generator;"),
    )
    .unwrap();
    dlss::configure(&source);
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        // NRD uses a Linux shared object.
        return;
    }
    for key in ["LICH_RELOCATABLE", "OVERDONE_BUILD", "NRD_SDK"] {
        println!("cargo:rerun-if-env-changed={key}");
    }
    let dir = match env::var_os("NRD_SDK") {
        Some(value) if value.is_empty() => return,
        Some(value) => PathBuf::from(value),
        None => {
            let sdk = source_paths::dependencies(&source).join("NRD");
            if !sdk.join("Include/NRD.h").is_file() {
                return;
            }
            sdk
        }
    };
    nrd::generate(
        &dir.join("Include"),
        &PathBuf::from(env::var_os("OUT_DIR").unwrap()),
    );
    println!("cargo:rustc-cfg=lich_nrd");
    if source_paths::package_tag(env::var("LICH_RELOCATABLE").ok().as_deref()).is_some() {
        println!("cargo:rustc-env=LICH_NRD_LIBRARY=");
    } else {
        let library = dir.join("_Bin/libNRD.so");
        println!(
            "cargo:rustc-env=LICH_NRD_LIBRARY={}",
            library.canonicalize().unwrap_or(library).display()
        );
    }
}
