//! Revision two of the mounted data fingerprint. Gameplay meshes live
//! outside object definitions and the terrain is often an ordinary PNG.
//! Hash the selected source files, never paths in a player's write cache.
#[cfg(unix)]
use lichenthrope_storage::OsStrExt;
use quick_xml::{Reader, events::Event};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs, io,
    path::{Component, Path, PathBuf},
};

type Catalog = BTreeMap<PathBuf, PathBuf>;

fn digest(path: &Path) -> io::Result<[u8; 32]> {
    let mut file = fs::File::open(path)?;
    let mut hash = blake3::Hasher::new();
    let size = file.metadata()?.len();
    if io::copy(&mut file, &mut hash)? != size {
        return Err(io::Error::other("Asset changed during fingerprinting"));
    }
    Ok(*hash.finalize().as_bytes())
}

fn entry(hash: &mut blake3::Hasher, name: &Path, id: &[u8; 32]) {
    // Path::join inserts native separators. The mounted asset key must
    // have the same bytes on a Windows host and a Linux replay viewer.
    #[cfg(windows)]
    let key = lichenthrope_storage::game_path(name);
    #[cfg(windows)]
    let name = key.as_bytes();
    #[cfg(unix)]
    let name = name.as_os_str().as_bytes();
    hash.update(&(name.len() as u64).to_le_bytes())
        .update(name)
        .update(id);
}

/// Fixed positions in sorted mount order, independent of completion order.
/// Only disk reads and hashing run on the IO workers. No filesystem calls
/// here consult the live mod registry, VM or simulation's random stream.
pub(super) fn catalog(files: &Catalog) -> io::Result<[u8; 32]> {
    let pool = super::super::data_pool();
    let mut records: Vec<_> = files
        .iter()
        .map(|(k, path)| (k, path, Ok([0; 32])))
        .collect();
    pool.scope(|s| {
        for chunk in records.chunks_mut(16) {
            s.spawn(async move {
                for (_, path, result) in chunk {
                    *result = digest(path);
                }
            });
        }
    });
    let mut hash = blake3::Hasher::new_derive_key("Lichenthrope game data revision 2");
    for (key, path, result) in records {
        let id = result.map_err(|e| io::Error::other(format!("{}: {e}", path.display())))?;
        entry(&mut hash, key, &id);
    }
    Ok(*hash.finalize().as_bytes())
}

fn terrain(level: &[u8], names: &mut BTreeSet<PathBuf>) -> io::Result<()> {
    // Wolfire levels can have several top-level XML elements. Stop after
    // terrain rather than walking every entity on a large campaign map.
    let mut xml = Reader::from_reader(level);
    let mut in_terrain = false;
    loop {
        match xml.read_event().map_err(io::Error::other)? {
            Event::Start(tag) if tag.name().as_ref() == b"Terrain" => in_terrain = true,
            Event::End(tag) if tag.name().as_ref() == b"Terrain" => break,
            Event::Start(tag)
                if in_terrain
                    && matches!(
                        tag.name().as_ref(),
                        b"Heightmap" | b"WeightMap" | b"ModelOverride"
                    ) =>
            {
                let text = xml.read_text(tag.name()).map_err(io::Error::other)?;
                let text = text.decode().map_err(io::Error::other)?;
                let text = quick_xml::escape::unescape(text.trim()).map_err(io::Error::other)?;
                let path = PathBuf::from(text.replace('\\', "/"));
                if path.as_os_str().is_empty() {
                    continue;
                }
                if !path.starts_with("Data")
                    || !path.components().all(|c| matches!(c, Component::Normal(_)))
                {
                    return Err(io::Error::other(
                        "Terrain references a path outside mounted data",
                    ));
                }
                if path.starts_with("Data/Textures/Terrain/_gen") && text.ends_with("_hm.png") {
                    names.insert(PathBuf::from(format!("{text}.ground")));
                }
                names.insert(path);
            }
            Event::Eof => break,
            _ => {}
        }
    }
    Ok(())
}

pub(super) fn level(roots: &[PathBuf], name: &str, xml: &[u8]) -> io::Result<[u8; 32]> {
    let mut names = BTreeSet::new();
    terrain(xml, &mut names)?;
    // Directory walks can introduce native separators immediately after
    // Data/Levels. Compare path components here. Tape headers still require
    // portable names, and entry() canonicalizes the bytes used for hashing.
    let map = Path::new(name);
    if !lichenthrope_game::session_saves::valid_map(
        name.replace(std::path::MAIN_SEPARATOR, "/").as_bytes(),
    ) {
        return Err(io::Error::other("Invalid level name"));
    }
    // Match AssetPath::parallel and ai/navmesh/cache::location for mod maps
    // with a complete Data/Custom path in their manifest.
    let nav = Path::new("Data/LevelNavmeshes").join(match map.strip_prefix("Data/Levels") {
        Ok(relative) => relative.to_owned(),
        Err(_) => Path::new("unknown_source").join(map.file_name().unwrap()),
    });
    for suffix in ["nav", "nav.xml", "nav.zip"] {
        names.insert(nav.with_extension(suffix));
    }
    names.insert(PathBuf::from(format!("{name}.col_norm.zip")));
    let mut hash = blake3::Hasher::new_derive_key("Lichenthrope map data revision 2");
    entry(&mut hash, map, blake3::hash(xml).as_bytes());
    for key in names {
        if key.starts_with("Data/Textures/Terrain/_gen") {
            let name = key
                .to_str()
                .ok_or_else(|| io::Error::other("Invalid terrain path"))?;
            let path = lichenthrope_game::timeline::generated_input(name)?;
            entry(&mut hash, &key, &digest(&path)?);
            continue;
        }
        for root in roots {
            let path = root.join(&key);
            if path.try_exists()? {
                entry(&mut hash, &key, &digest(&path)?);
                break;
            }
        }
    }
    Ok(*hash.finalize().as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chronicle::environment::content;

    #[test]
    fn fingerprint_is_independent_of_native_join_separators() {
        let mut native = blake3::Hasher::new();
        let mut portable = native.clone();
        entry(
            &mut native,
            &Path::new("Data/LevelNavmeshes")
                .join("town")
                .join("tower.nav"),
            &[42; 32],
        );
        entry(
            &mut portable,
            Path::new("Data/LevelNavmeshes/town/tower.nav"),
            &[42; 32],
        );
        assert_eq!(native.finalize(), portable.finalize());
    }

    fn write(root: &Path, path: &str, bytes: &[u8]) {
        let path = root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }

    #[test]
    fn local_level_lookup_stays_under_the_mount() {
        for name in [
            "Data/Levels",
            "Data/LevelsOther/level.xml",
            "Data/Levels/../outside.xml",
            "Data/Levels/C:/outside.xml",
        ] {
            assert!(level(&[], name, b"").is_err(), "{name}");
        }
    }

    #[test]
    fn compare_visible_models_and_map_inputs_only() {
        let temp = std::env::temp_dir().join(format!("lich-geometry-{}", std::process::id()));
        let roots = [temp.join("mod"), temp.join("game")];
        let xml = br#"<Type>saved</Type><Terrain>
            <Heightmap>Data/Textures/ice &amp; snow.png</Heightmap>
            <WeightMap>Data\Textures\weights.tga</WeightMap>
            <ModelOverride>Data/Levels/alt.obj</ModelOverride>
            <ColorMap>Data/Textures/paint.tga</ColorMap></Terrain>"#;
        let map = "Data/Levels/story/test.01.xml";
        let native = Path::new("Data/Levels").join("story").join("test.01.xml");
        let fingerprint = || level(&roots, map, xml).unwrap();
        let mut expected = fingerprint();
        for key in [
            "Data/Textures/ice & snow.png",
            "Data/Textures/weights.tga",
            "Data/Levels/alt.obj",
            "Data/LevelNavmeshes/story/test.01.nav.zip",
            "Data/LevelNavmeshes/story/test.01.nav.xml",
            "Data/LevelNavmeshes/story/test.01.nav",
            "Data/Levels/story/test.01.xml.col_norm.zip",
        ] {
            write(&roots[1], key, b"base");
            assert_ne!(fingerprint(), expected, "ignored {key}");
            expected = fingerprint();
            write(&roots[0], key, b"base");
            write(&roots[1], key, b"shadowed");
            assert_eq!(fingerprint(), expected);
            write(&roots[0], key, b"visible");
            assert_ne!(fingerprint(), expected);
            expected = fingerprint();
        }
        write(&roots[0], "Data/Textures/paint.tga", b"color");
        assert_eq!(
            level(&roots, native.to_str().unwrap(), xml).unwrap(),
            expected
        );
        write(&roots[1], "Data/LevelNavmeshes/elsewhere.nav", b"other");
        assert_eq!(fingerprint(), expected);
        let custom = "Data/Custom/author/maps/Levels/test.01.xml";
        let initial = level(&roots, custom, xml).unwrap();
        write(
            &roots[0],
            "Data/LevelNavmeshes/unknown_source/test.01.nav",
            b"authored",
        );
        assert_ne!(level(&roots, custom, xml).unwrap(), initial);
        let mut before = content(&roots).unwrap();
        for item in [
            "Data/Models/camp.OBJ",
            "Data/Models/boxes/one.obj",
            "Data/Models/tree.fzx",
            "Data/Custom/test/Items/scythe.xml",
            "Data/Custom/test/Scythe.AS",
            "Data/Custom/test/Models/geometry.obj",
        ] {
            write(&roots[1], item, b"a");
            let after = content(&roots).unwrap();
            assert_ne!(before, after);
            write(&roots[0], item, b"a");
            write(&roots[1], item, b"b");
            assert_eq!(content(&roots).unwrap(), after);
            before = after;
        }
        write(&roots[1], "Data/Models/camp.obj_UV2", b"visual");
        write(&roots[1], "Data/Custom/test/scythe.tga", b"visual");
        assert_eq!(content(&roots).unwrap(), before);
        fs::remove_dir_all(temp).unwrap();
    }

    #[test]
    fn rejects_external_terrain_references() {
        for path in [
            "/tmp/file",
            "Data/../file",
            "Data\\..\\file",
            "C:/test",
            "Data//../file",
        ] {
            let xml = format!("<Terrain><Heightmap>{path}</Heightmap></Terrain>");
            assert!(terrain(xml.as_bytes(), &mut BTreeSet::new()).is_err());
        }
    }

    #[test]
    #[ignore = "requires a local Overgrowth install via LICH_TEST_GAME"]
    fn installed_maps_have_resolvable_terrain_descriptors() {
        let root = PathBuf::from(std::env::var_os("LICH_TEST_GAME").expect("set LICH_TEST_GAME"));
        let mut files = BTreeMap::new();
        super::super::files(&root, Path::new("Data/Levels"), &mut files, 0).unwrap();
        let mut count = 0;
        let mut issues = Vec::new();
        for (name, path) in files {
            if name.extension().is_some_and(|e| e == "xml") {
                count += 1;
                if let Err(e) = level(
                    std::slice::from_ref(&root),
                    name.to_str().unwrap(),
                    &fs::read(&path).unwrap(),
                ) {
                    issues.push((name, e));
                }
            }
        }
        eprintln!("Scanned {count} levels in {}", root.display());
        assert!(count > 0 && issues.is_empty(), "{issues:?}");
    }
}
