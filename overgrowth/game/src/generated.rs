//! A generated level is a regular game asset whose name also encodes its
//! immutable recipe. Never consult lobby state when recreating a saved map.
// SPDX-License-Identifier: Apache-2.0
use crate::internal::filesystem::{mounts, write_dir};
use std::path::{Path, PathBuf};

include!(concat!(env!("OUT_DIR"), "/generator.rs"));

pub(crate) use generator::{fixed_scenery, objectives, simplify};

// Match the upstream scenery cutoffs. Objects without their own draw
// distances fade when their projected radius is about five pixels.
pub(crate) const HIDE_SMALL: f32 = 230.;
pub(crate) const LOD_BAND: f32 = 0.22;

const LEVEL: &[u8] = b"Data/Levels/_gen/";
const TERRAIN: &[u8] = b"Data/Textures/Terrain/_gen/";

pub(crate) fn level(name: &[u8]) -> bool {
    name.starts_with(LEVEL)
}
fn game() -> Result<PathBuf, String> {
    mounts()
        .data
        .iter()
        .filter_map(|m| m.path.to_str().ok())
        .map(PathBuf::from)
        .find(|root| {
            root.join("Data/Objects/Plants/Trees/prefabs/elm_small.xml")
                .is_file()
        })
        .ok_or_else(|| "Cannot find Overgrowth tree prefabs".into())
}
fn profile() -> Result<&'static Path, String> {
    write_dir()
        .to_str()
        .map(Path::new)
        .map_err(|e| e.to_string())
}

pub(crate) fn roll(name: &str, players: usize, sides: usize) -> Result<String, String> {
    let request = generator::Request::fresh(name, players.min(8) as u8, sides.min(5) as u8)?;
    generator::prepare(&game()?, profile()?, request)
}

pub(crate) fn advance(current: &mut crate::EngineText) -> bool {
    if !current.bytes().starts_with(b"Data/Levels/_gen/v1_a") {
        return false;
    }
    let next = (|| {
        let name = std::str::from_utf8(current.bytes()).map_err(|e| e.to_string())?;
        generator::prepare(&game()?, profile()?, generator::Request::following(name)?)
    })();
    match next {
        Ok(path) => {
            current.set(path.as_bytes());
            true
        }
        Err(e) => {
            eprintln!("Cannot advance arena: {e}");
            false
        }
    }
}

pub(crate) fn launch(selected: &mut crate::EngineText, players: usize, sides: usize) -> bool {
    let result = (|| {
        let name = std::str::from_utf8(selected.bytes()).map_err(|e| e.to_string())?;
        if name.starts_with("@generate:") {
            let path = roll(name, players, sides)?;
            eprintln!("Generated {path}");
            selected.set(path.as_bytes());
        } else if level(name.as_bytes()) {
            generator::ensure(&game()?, profile()?, name)?;
        }
        Ok::<_, String>(())
    })();
    if let Err(message) = result {
        eprintln!("Cannot start generated level: {message}");
        return false;
    }
    true
}

/// Only the reserved subtrees resolve against the local generated cache.
/// A modified map may name its parent terrain without naming its level.
pub(crate) fn local(name: &[u8]) -> Result<bool, String> {
    if !(level(name)
        || name.starts_with(TERRAIN)
        || name.starts_with(b"Data/Objects/_gen/")
        || name.starts_with(b"Data/Models/_gen/"))
    {
        return Ok(false);
    }
    let path = std::str::from_utf8(name).map_err(|e| e.to_string())?;
    if path.contains([':', '\\']) || path.contains("..") {
        return Err("Invalid generated asset name".into());
    }
    if (level(name) && name.ends_with(b".xml"))
        || (name.starts_with(TERRAIN) && name.ends_with(b"_hm.png"))
    {
        generator::ensure(&game()?, profile()?, path)?;
    }
    Ok(true)
}

pub(crate) fn ground(name: &[u8]) -> Option<generator::Ground> {
    if !name.starts_with(TERRAIN) || !local(name).ok()? {
        return None;
    }
    let path = profile()
        .ok()?
        .join(format!("{}.ground", std::str::from_utf8(name).ok()?));
    match generator::Ground::read(&path) {
        Ok(mesh) => Some(mesh),
        Err(error) => {
            eprintln!("Cannot read generated terrain: {error}");
            None
        }
    }
}

pub(crate) fn terrain_asset(name: &str) -> Result<PathBuf, String> {
    let name = name.replace('\\', "/");
    if !name.starts_with("Data/Textures/Terrain/_gen/") || !local(name.as_bytes())? {
        return Err("Invalid terrain input".into());
    }
    Ok(profile()?.join(name))
}
