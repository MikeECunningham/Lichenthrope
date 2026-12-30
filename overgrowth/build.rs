//! Configure paths and generate game storage views using Cargo alone.
use std::{env, path::PathBuf};

mod checkpoint_build;
mod source_paths;

fn main() {
    checkpoint_build::emit(false);
    println!("cargo:rerun-if-changed=source_paths.rs");
    println!("cargo:rustc-check-cfg=cfg(lich_client)");
    println!("cargo:rustc-cfg=lich_client");
    println!("cargo:rustc-check-cfg=cfg(lich_bullet_reference)");
    println!("cargo:rerun-if-env-changed=LICH_RELOCATABLE");
    println!("cargo:rerun-if-env-changed=OVERDONE_SOURCE");
    configure();
}

fn configure() {
    // A shared target directory can reuse this build script across source
    // exports. Resolve the active crate when Cargo runs it.
    println!("cargo:rerun-if-changed=Cargo.toml");
    let project = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let root = source_paths::build_overrides(project.parent().unwrap());
    let package_tag = source_paths::package_tag(env::var("LICH_RELOCATABLE").ok().as_deref());
    println!(
        "cargo:rustc-env=LICH_BUILD_KIND={}",
        package_tag.unwrap_or_default()
    );
    let relocatable = package_tag.is_some();
    let data_root = if relocatable {
        PathBuf::new()
    } else {
        root.canonicalize().unwrap_or_else(|_| root.clone())
    };
    println!("cargo:rustc-env=OVERDONE_ROOT={}", data_root.display());
    println!("cargo:rerun-if-env-changed=LICH_CONFIGURED_CONTENT");
    let assets = if relocatable {
        String::new()
    } else {
        env::var("LICH_CONFIGURED_CONTENT").unwrap_or_default()
    };
    println!("cargo:rustc-env=LICH_CONFIGURED_CONTENT={assets}");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        // The script compiler and registration frames exceed the default
        // one megabyte PE stack. Reserve address space, commit on demand.
        if env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
            println!("cargo:rustc-link-arg=/STACK:33554432");
        } else {
            println!("cargo:rustc-link-arg=-Wl,--stack,33554432");
        }
        return;
    }
    println!("cargo:rustc-link-arg=-Wl,-z,defs");
    if relocatable {
        println!("cargo:rustc-link-arg=-Wl,-rpath,$ORIGIN/lib");
    } else {
        println!(
            "cargo:rustc-link-arg=-Wl,-rpath,{}",
            source_paths::dependencies(&root)
                .join("gpu/runtime")
                .display()
        );
    }
}
