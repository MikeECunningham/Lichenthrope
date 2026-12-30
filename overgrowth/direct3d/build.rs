// SPDX-License-Identifier: Apache-2.0
#[path = "../source_paths.rs"]
#[allow(dead_code)]
mod source_paths;
use std::{env, fs, path::PathBuf};
fn main() {
    println!("cargo:rerun-if-env-changed=OVERDONE_SOURCE");
    println!("cargo:rerun-if-changed=../source_paths.rs");
    if env::var_os("CARGO_CFG_WINDOWS").is_none() {
        return;
    }
    // A shared target directory can reuse this build script across source
    // exports. Resolve the active crate when Cargo runs it.
    println!("cargo:rerun-if-changed=Cargo.toml");
    let project = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap())
        .join("../..")
        .canonicalize()
        .unwrap();
    let root = source_paths::build_overrides(&project).join("Source/Graphics/Direct3D/src/driver");
    let module = root.join("mod.rs").canonicalize().unwrap_or_else(|_| {
        panic!(
            "Missing Direct3D renderer at {}. Set OVERDONE_SOURCE to an up-to-date Overdone checkout.",
            root.display()
        )
    });
    println!("cargo:rerun-if-changed={}", root.display());
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("renderer.rs"),
        format!("#[path = {module:?}] pub mod driver;"),
    )
    .unwrap();
}
