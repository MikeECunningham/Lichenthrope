// SPDX-License-Identifier: Apache-2.0
//! A detached Cargo workspace for the playable client. Reference compilers,
//! test SDKs, caches and personal files stay in the development checkout.
use super::{Result, copy, overrides, regular, run};
use std::{
    collections::{BTreeMap, HashSet},
    env, fs,
    path::Path,
    process::{Command, Stdio},
};

// Exclude the legacy SDK root, but keep Rust modules such as
// language/src/native that implement the script compiler.
fn excluded(path: &Path) -> bool {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    name.starts_with('.')
        || path == Path::new("native")
        || matches!(name.as_ref(), "target" | "abi" | "__pycache__")
}

fn wanted(path: &Path) -> bool {
    // The differential probes are executable only alongside the external
    // Overdone test SDK. Keep self-contained Rust tests in their own crates.
    if path.starts_with("game/checks")
        || path.starts_with("tests")
        || path == Path::new("src/transport.rs")
    {
        return false;
    }
    matches!(
        path.file_name().and_then(|s| s.to_str()),
        Some(
            "Cargo.toml"
                | "LICENSE"
                | "PLAY.md"
                | "PORT.md"
                | "README.md"
                | "BULLET-STATUS.md"
                | "VALIDATION.md"
        )
    ) || path.to_string_lossy().ends_with("-LICENSE.txt")
        || matches!(path.extension().and_then(|s| s.to_str()), Some("rs"))
        || (path.starts_with("game/src/graphics/vulkan/vk_ffx/shaders")
            && path.extension().is_some_and(|s| s == "glsl"))
        || path == Path::new("package/overrides.txt")
        || path == Path::new("src/chronicle/checkpoint/views.def")
        || (path.parent() == Some(Path::new("src/chronicle"))
            && path.extension().is_some_and(|e| e == "as"))
}

fn visit(
    game: &Path,
    dir: &Path,
    include: &mut impl FnMut(&Path, &Path) -> Result<()>,
) -> Result<()> {
    for entry in fs::read_dir(game.join(dir))? {
        let entry = entry?;
        let name = entry.file_name();
        let rel = dir.join(&name);
        if excluded(&rel) {
            continue;
        }
        let ty = entry.file_type()?;
        if ty.is_dir() {
            visit(game, &rel, include)?;
        } else if wanted(&rel) {
            include(&regular(game, &rel)?, &rel)?;
        }
    }
    Ok(())
}

const SHARED: [&str; 3] = [
    "Source/Graphics/Direct3D/src/ngx",
    "Source/Graphics/Direct3D/src/driver",
    "Source/MapGen/generator",
];

fn language(path: &Path) -> Option<&'static str> {
    Some(
        match path.extension()?.to_str()?.to_ascii_lowercase().as_str() {
            "rs" => "Rust",
            "as" => "AngelScript",
            "glsl" | "vert" | "frag" | "geom" | "comp" | "tess_ctrl" | "tess_eval" => "GLSL",
            "cpp" | "cxx" | "cc" | "hpp" | "hh" | "inc" | "inl" | "ipp" | "tcc" => "C++",
            "c" => "C",
            "h" => "C/C++ headers",
            "py" => "Python",
            "js" => "JavaScript",
            "sh" | "cmd" => "Shell",
            "mm" | "m4" | "gradle" | "asm" | "s" | "sse" | "def" => "Other",
            _ => return None,
        },
    )
}

/// Same walk and regular-file checks as export. No need to stage a second
/// copy or pull test fixtures and cached SDK files into the source count.
pub(super) fn languages(project: &Path, source: &Path) -> Result<()> {
    let mut counts = BTreeMap::new();
    let mut total = [0u64; 2];
    let mut add = |path: &Path, workspace: bool| -> Result<()> {
        if let Some(lang) = language(path) {
            let bytes = path.metadata()?.len();
            let count = counts.entry(lang).or_insert([0u64; 2]);
            for i in usize::from(!workspace)..2 {
                count[i] += bytes;
                total[i] += bytes;
            }
        }
        Ok(())
    };
    visit(
        &project.join("overgrowth"),
        Path::new(""),
        &mut |path, _| add(path, true),
    )?;
    for module in SHARED {
        visit(&source.join(module), Path::new(""), &mut |path, _| {
            add(path, false)
        })?;
    }
    for path in overrides()? {
        add(&regular(source, path)?, false)?;
    }
    let mut rows: Vec<_> = counts.into_iter().collect();
    rows.sort_by_key(|(_, count)| std::cmp::Reverse(count[1]));
    println!("Language\tWorkspace\tShare\tWith overrides\tCombined share");
    for (lang, bytes) in rows {
        let percentage = |i: usize| bytes[i] as f64 * 100. / total[i].max(1) as f64;
        println!(
            "{lang}\t{}\t{:.2}%\t{}\t{:.2}%",
            bytes[0],
            percentage(0),
            bytes[1],
            percentage(1)
        );
    }
    Ok(())
}

fn pins(lock: &str) -> HashSet<&str> {
    lock.split("[[package]]")
        .skip(1)
        .map(|p| {
            p.split_once("dependencies = [")
                .map_or(p, |(pin, _)| pin)
                .trim()
        })
        .collect()
}

pub(super) fn export(project: &Path, source: &Path, out: &Path) -> Result<()> {
    for name in [
        "LICENSE",
        "README.md",
        "DEVELOPMENT.md",
        "Cargo.lock",
        ".gitignore",
        ".cargo/config.toml",
    ] {
        copy(&regular(project, Path::new(name))?, &out.join(name))?;
    }
    let manifest = fs::read_to_string(project.join("Cargo.toml"))?;
    let start = manifest
        .find("[profile.dev]")
        .ok_or("Missing workspace profiles")?;
    let game = &manifest[start..];
    if !game.contains("[workspace]") || game.contains("[package]") {
        return Err("Expected the client workspace".into());
    }
    fs::write(out.join("Cargo.toml"), game)?;
    visit(
        &project.join("overgrowth"),
        Path::new(""),
        &mut |source, rel| copy(source, &out.join("overgrowth").join(rel)),
    )?;
    for module in SHARED {
        visit(&source.join(module), Path::new(""), &mut |file, rel| {
            copy(file, &out.join("sdk/overdone").join(module).join(rel))
        })?;
    }
    for p in overrides()?.into_iter().chain([
        Path::new("LICENSE"),
        Path::new("Source/Graphics/Direct3D/THIRD_PARTY.txt"),
        Path::new("Source/Graphics/Direct3D/src/ngx/parameters.txt"),
        Path::new("Source/MapGen/NOTICE.txt"),
    ]) {
        copy(&regular(source, p)?, &out.join("sdk/overdone").join(p))?;
    }
    // Retire unused optional packages of the independent prototype. Cargo
    // may only prune the lock file, never add packages or change checksums.
    let lock = out.join("Cargo.lock");
    let original = fs::read_to_string(&lock)?;
    let cargo = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let mut tree = Command::new(cargo);
    tree.current_dir(out)
        .args(["tree", "--offline", "--workspace", "--depth", "0"])
        .stdout(Stdio::null());
    run(&mut tree)?;
    if !pins(&fs::read_to_string(&lock)?).is_subset(&pins(&original)) {
        return Err("Dependency changed while exporting".into());
    }
    run(tree.arg("--locked"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn source_bytes_include_shaders_and_skip_assets() {
        assert_eq!(language(Path::new("Data/GLSL/post.frag")), Some("GLSL"));
        assert_eq!(language(Path::new("Data/test.as")), Some("AngelScript"));
        assert_eq!(language(Path::new("Data/mod.xml")), None);
        assert_eq!(language(Path::new("Cargo.lock")), None);
    }
    #[test]
    fn script_compiler_is_part_of_the_source_package() {
        assert!(excluded(Path::new("native")));
        let compiler = Path::new("language/src/native/x64.rs");
        assert!(wanted(compiler));
        assert!(!compiler.ancestors().any(excluded));
    }
    #[test]
    fn keeps_client_scripts_but_no_engine_sources_or_binaries() {
        for p in [
            "src/chronicle/replay_lobby.as",
            "Cargo.toml",
            "language/LICENSE",
            "game/build/nrd.rs",
            "direct3d/build.rs",
            "direct3d/src/lib.rs",
            "game/src/graphics/vulkan/vk_ffx/shaders/upsample.glsl",
            "src/chronicle/link/transport.rs",
            "transport/tests/loopback.rs",
            "VALIDATION.md",
        ] {
            assert!(wanted(Path::new(p)));
        }
        for p in [
            "test/foo.cpp",
            "game/standalone.glsl",
            "src/transport.rs",
            "tests/support/methods.rs",
            "tests/fixtures/markup.rs",
            "game/checks/weapons.rs",
            "test.so",
            "game/stale.as",
            "MyCampaign.xml",
            "map.nav",
        ] {
            assert!(!wanted(Path::new(p)));
        }
    }
    #[test]
    fn dependency_pruning_cannot_upgrade_or_change_integrity() {
        let key = "[[package]]\nname = \"int\"\nversion = \"1\"\nchecksum = \"abc\"\n";
        let deps = format!("{key}dependencies = [\"unused\"]\n");
        assert_eq!(pins(key), pins(&deps));
        assert_ne!(pins(key), pins(&key.replace("abc", "def")));
        assert_ne!(pins(key), pins(&key.replace('1', "2")));
    }
}
