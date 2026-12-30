// SPDX-License-Identifier: Apache-2.0
//! Common to Cargo, the optional GPU SDK setup and local packaging.
use std::{
    env,
    path::{Path, PathBuf},
};

/// Emitted only in the build configuration that omits the private DLSS SDK.
pub fn package_tag(relocatable: Option<&str>) -> Option<&'static str> {
    (relocatable == Some("1")).then_some("Lichenthrope relocatable v1 (DLSS SDK excluded)")
}

pub fn overrides(project: &Path) -> PathBuf {
    if let Some(path) = env::var_os("OVERDONE_SOURCE").filter(|s| !s.is_empty()) {
        return PathBuf::from(path);
    }
    let parent = project.parent().unwrap_or(project);
    let default = parent.join("overgrowth-online");
    [
        project.join("sdk/overdone"),
        parent.join("Overdone"),
        parent.join("overdone"),
        default.clone(),
    ]
    .into_iter()
    .find(|root| root.join("Data/Scripts/multiplayer_lobby.as").is_file())
    .unwrap_or(default)
}

/// Cargo can reuse the output of a build script in a different checkout
/// with the same package name, version and target directory. In particular,
/// the absolute path in a generated module may still exist in a previous
/// source export. Track the selected layout *relative to this package* too.
#[allow(dead_code)]
pub fn build_overrides(project: &Path) -> PathBuf {
    let source = overrides(project);
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    if let Some((package, root)) = manifest.ancestors().find_map(|base| {
        Some((manifest.strip_prefix(base).ok()?, source.strip_prefix(base).ok()?))
    }) {
        let mut relative = PathBuf::new();
        relative.extend(package.components().map(|_| ".."));
        relative.push(root);
        relative.push("Data/Scripts/multiplayer_lobby.as");
        println!("cargo:rerun-if-changed={}", relative.display());
    }
    source
}

pub fn dependencies(source: &Path) -> PathBuf {
    env::var_os("OVERDONE_BUILD")
        .filter(|s| !s.is_empty())
        .map_or_else(|| source.join("Build"), PathBuf::from)
        .join("Dependencies")
}
