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

pub fn dependencies(source: &Path) -> PathBuf {
    env::var_os("OVERDONE_BUILD")
        .filter(|s| !s.is_empty())
        .map_or_else(|| source.join("Build"), PathBuf::from)
        .join("Dependencies")
}
