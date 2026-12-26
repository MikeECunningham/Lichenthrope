// SPDX-License-Identifier: Apache-2.0
//! Assemble a relocatable Linux or Windows client from the Rust workspace and an
//! explicit list of Overdone overrides, never a copy of the Steam tree.
#![forbid(unsafe_code)]
mod graphics_sdk;
mod source;
#[path = "../../source_paths.rs"]
mod source_paths;
use std::{
    collections::HashSet,
    env,
    error::Error,
    ffi::OsString,
    fs,
    io::{Read, Seek, SeekFrom},
    path::{Component, Path, PathBuf},
    process::{Command, ExitCode},
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const CLIENT: &str = "lichenthrope-client";
const WINDOWS_CLIENT: &str = "lichenthrope-client.exe";
const WIN64: &str = "x86_64-pc-windows-gnu";
const HELP: &str = "cargo run --locked -p lichenthrope-stage -- [OUTPUT] [options]
  --setup-dlss          Install the pinned NVIDIA SDK for local use (see DEVELOPMENT.md)
  --play-dlss           Set up, build and play with DLSS. Pass game arguments after --
  --renderer API        With --play-dlss, use gl or vulkan, or d3d11 or d3d12 on Windows
  --languages           Count source bytes in the export, with and without game overrides
  --sources             Export a detached Rust workspace (requires OUTPUT)
  --source DIR          Overdone checkout or exported content root
  --target-dir DIR      Cargo build tree for the movable client
  --windows             Build a Windows x64 MinGW package, including from Linux
  --windows-client EXE  Stage an existing relocatable Windows x64 client
  -j, --jobs N          Rust compilation jobs
  --nrd                 Include an installed local NRD SDK runtime and license
  --shader-runtime DIR  Include local glslang libraries and copyright
  --system-shaders      Use glslang from the system on the target machine
  --verifier FILE       Include an independently built software verifier
  --check               Validate the input file list without building";

struct Options {
    windows: bool,
    windows_client: Option<PathBuf>,
    output: PathBuf,
    source: PathBuf,
    target: PathBuf,
    jobs: usize,
    nrd: bool,
    shaders: Option<PathBuf>,
    verifier: Option<PathBuf>,
    check: bool,
    sources: bool,
    languages: bool,
}
impl Options {
    fn parse(project: &Path, mut args: impl Iterator<Item = OsString>) -> Result<Self> {
        let mut output = None;
        let mut source = source_paths::overrides(project);
        let mut target = None;
        let mut windows = cfg!(windows);
        let mut windows_client = None;
        let mut jobs = std::thread::available_parallelism()
            .map_or(2, usize::from)
            .min(6);
        let mut nrd = false;
        let mut system = false;
        let mut shaders = None;
        let mut verifier = None;
        let mut check = false;
        let mut sources = false;
        let mut languages = false;
        while let Some(option) = args.next() {
            let mut next = || {
                args.next()
                    .ok_or_else(|| format!("Missing value after {}", option.to_string_lossy()))
            };
            match option.to_str() {
                Some("-h" | "--help") => {
                    println!("{HELP}");
                    std::process::exit(0)
                }
                Some("--source") => source = next()?.into(),
                Some("--target-dir") => target = Some(PathBuf::from(next()?)),
                Some("--windows") => windows = true,
                Some("--windows-client") => {
                    windows = true;
                    windows_client = Some(PathBuf::from(next()?).canonicalize()?);
                }
                Some("-j" | "--jobs") => {
                    jobs = next()?
                        .to_string_lossy()
                        .parse::<std::num::NonZeroUsize>()?
                        .get()
                }
                Some("--nrd") => nrd = true,
                Some("--shader-runtime") => shaders = Some(PathBuf::from(next()?).canonicalize()?),
                Some("--system-shaders") => system = true,
                Some("--verifier") => verifier = Some(PathBuf::from(next()?).canonicalize()?),
                Some("--languages") => languages = true,
                Some("--sources") => sources = true,
                Some("--check") => check = true,
                Some(key) if key.starts_with('-') => {
                    return Err(format!("Unknown option {key}\n{HELP}").into());
                }
                _ if output.is_none() => output = Some(PathBuf::from(option)),
                _ => return Err(HELP.into()),
            }
        }
        if windows_client.is_some() && (sources || languages || target.is_some()) {
            return Err(
                "Use --windows-client without --sources, --languages or --target-dir".into(),
            );
        }
        if languages
            && (sources
                || check
                || nrd
                || shaders.is_some()
                || system
                || verifier.is_some()
                || output.is_some())
        {
            return Err("Use --languages by itself or with --source DIR".into());
        }
        if sources && (nrd || shaders.is_some() || system || verifier.is_some() || output.is_none())
        {
            return Err("Use --sources OUTPUT without binary options".into());
        }
        if system && shaders.is_some() {
            return Err("Choose one shader runtime".into());
        }
        if windows && (nrd || verifier.is_some()) {
            return Err("The NRD and software verifier packages are Linux-only".into());
        }
        let source = source.canonicalize()?;
        let default = source_paths::dependencies(&source).join("gpu/runtime");
        if !sources && !system && shaders.is_none() && !windows && default.is_dir() {
            shaders = Some(default);
        }
        let target = target.unwrap_or_else(|| {
            project.join(if windows {
                "target/windows-runtime"
            } else {
                "target/linux-runtime"
            })
        });
        let output =
            std::path::absolute(output.unwrap_or_else(|| project.join("target/Lichenthrope")))?;
        Ok(Self {
            windows,
            windows_client,
            output,
            source,
            target: std::path::absolute(target)?,
            jobs,
            nrd,
            shaders,
            verifier,
            check,
            sources,
            languages,
        })
    }
}

fn regular(source: &Path, rel: &Path) -> Result<PathBuf> {
    if rel.components().any(|c| !matches!(c, Component::Normal(_))) {
        return Err(format!("Invalid override {}", rel.display()).into());
    }
    // Windows canonicalization adds a verbatim prefix even for ordinary
    // files. Compare paths in the same namespace, including when Cargo
    // supplies an unprefixed project directory for a source export.
    let path = source.canonicalize()?.join(rel);
    if !path.is_file() || path.canonicalize()? != path {
        return Err(format!("Missing or linked input {}", path.display()).into());
    }
    Ok(path)
}
fn overrides() -> Result<Vec<&'static Path>> {
    let mut unique = HashSet::new();
    let mut paths = Vec::new();
    for line in include_str!("../overrides.txt").lines() {
        let path = Path::new(line);
        if !path.starts_with("Data")
            || !unique.insert(path)
            || path
                .components()
                .any(|c| !matches!(c, Component::Normal(_)))
        {
            return Err(format!("Invalid or duplicate override {line}").into());
        }
        paths.push(path);
    }
    for required in [
        "Data/Scripts/multiplayer_lobby.as",
        "Data/Scripts/lobby_party.as",
        "Data/Scripts/lobby_recap.as",
        "Data/Scripts/lobby_watch.as",
        "Data/Scripts/main_menu_profiles.as",
        "Data/Scripts/settings_page.as",
        "Data/Scripts/modmenu/main.as",
        "Data/Scripts/modmenu/sources.as",
        "Data/Mods/og-online-survival/Data/Scripts/survival.as",
        "Data/Mods/og-online-survival/Data/Scripts/wolfire_survivors.as",
    ] {
        if !unique.contains(Path::new(required)) {
            return Err(format!("Missing game script {required}").into());
        }
    }
    Ok(paths)
}
fn copy(src: &Path, dst: &Path) -> Result<()> {
    fs::create_dir_all(dst.parent().unwrap())?;
    fs::copy(src, dst).map_err(|e| format!("{} → {} ({e})", src.display(), dst.display()))?;
    Ok(())
}
// Refuse an accidental developer build, including a user-supplied verifier.
// Inspect the staged file without executing a separately provided binary.
// This is a build-mode guard, not authentication of untrusted input.
fn package_build(mut source: impl Read) -> Result<bool> {
    let needle = source_paths::package_tag(Some("1")).unwrap().as_bytes();
    let mut block = [0_u8; 65536];
    let mut keep = 0;
    loop {
        let n = source.read(&mut block[keep..])?;
        if n == 0 {
            return Ok(false);
        }
        let end = keep + n;
        if block[..end].windows(needle.len()).any(|s| s == needle) {
            return Ok(true);
        }
        keep = end.min(needle.len() - 1);
        block.copy_within(end - keep..end, 0);
    }
}

fn require_package_build(file: &Path) -> Result<()> {
    if !package_build(fs::File::open(file)?)? {
        return Err(format!(
            "{} is not a package build. Rebuild with LICH_RELOCATABLE=1 before staging.",
            file.display()
        )
        .into());
    }
    Ok(())
}

// Cross builds cannot run the Windows program on the build host. Reject
// misplaced import libraries, Linux shared objects and 32-bit DLLs.
fn require_win64(path: &Path) -> Result<()> {
    let mut file = fs::File::open(path)?;
    let mut header = [0; 64];
    file.read_exact(&mut header)?;
    let offset = u32::from_le_bytes(header[60..64].try_into()?);
    file.seek(SeekFrom::Start(offset.into()))?;
    let mut signature = [0; 6];
    file.read_exact(&mut signature)?;
    if &header[..2] != b"MZ" || &signature != b"PE\0\0\x64\x86" {
        return Err(format!("Expected a Windows x64 binary at {}", path.display()).into());
    }
    Ok(())
}

fn run(command: &mut Command) -> Result<()> {
    let status = command.status()?;
    if !status.success() {
        return Err(format!("{command:?} exited with {status}").into());
    }
    Ok(())
}

fn stage(opt: Options, project: &Path) -> Result<()> {
    if opt.languages {
        return source::languages(project, &opt.source);
    }
    let paths = overrides()?;
    if let Some(path) = &opt.windows_client {
        require_win64(path)?;
        require_package_build(path)?;
    }
    if let Some(path) = &opt.verifier {
        require_package_build(path)?;
    }
    if !opt.check && opt.output.symlink_metadata().is_ok() {
        return Err(format!(
            "Choose an unused output folder. {} already exists.",
            opt.output.display()
        )
        .into());
    }
    for p in &paths {
        regular(&opt.source, p)?;
    }
    regular(&opt.source, Path::new("LICENSE"))?;
    regular(&opt.source, Path::new("Source/MapGen/generator/mod.rs"))?;
    let map_notice = regular(&opt.source, Path::new("Source/MapGen/NOTICE.txt"))?;
    if opt.windows || opt.sources {
        regular(
            &opt.source,
            Path::new("Source/Graphics/Direct3D/src/driver/mod.rs"),
        )?;
        regular(
            &opt.source,
            Path::new("Source/Graphics/Direct3D/THIRD_PARTY.txt"),
        )?;
    }
    if opt.sources {
        for path in ["mod.rs", "parameters.txt"] {
            regular(
                &opt.source,
                &Path::new("Source/Graphics/Direct3D/src/ngx").join(path),
            )?;
        }
    }
    let nrd = if opt.nrd {
        let root = env::var_os("NRD_SDK")
            .filter(|v| !v.is_empty())
            .map_or_else(
                || source_paths::dependencies(&opt.source).join("NRD"),
                PathBuf::from,
            )
            .canonicalize()?;
        for path in ["Include/NRD.h", "_Bin/libNRD.so", "LICENSE.txt"] {
            regular(&root, Path::new(path))?;
        }
        Some(root)
    } else {
        None
    };
    let runtime = if opt.windows {
        ["glslang.dll", "glslang-default-resource-limits.dll"]
    } else {
        ["libglslang.so", "libglslang-default-resource-limits.so"]
    };
    if let Some(dir) = &opt.shaders {
        for name in runtime {
            let path = regular(dir, Path::new(name))?;
            if opt.windows {
                require_win64(&path)?;
            }
        }
        regular(dir, Path::new("glslang-copyright.txt"))?;
    } else if !opt.sources {
        println!("The renderer will look for glslang on the target machine.");
    }
    println!(
        "Checked {} overrides under {}",
        paths.len(),
        opt.source.display()
    );
    if opt.check {
        return Ok(());
    }
    let mut build_dir = opt.target.clone();
    if !opt.sources && opt.windows_client.is_none() {
        let cargo = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
        let mut build = Command::new(cargo);
        build
            .current_dir(project)
            .args([
                "build",
                "--release",
                "--locked",
                "-p",
                "overgrowth-port",
                "--bin",
                CLIENT,
            ])
            .arg("--target-dir")
            .arg(&opt.target)
            .arg("-j")
            .arg(opt.jobs.to_string())
            .env_remove("DLSS_SDK")
            .env("LICH_RELOCATABLE", "1")
            .env("OVERDONE_SOURCE", &opt.source)
            .env("NRD_SDK", nrd.as_deref().unwrap_or(Path::new("")));
        if opt.windows {
            build
                .args(["--target", WIN64])
                .env("CXXSTDLIB_STATIC_x86_64_pc_windows_gnu", "1")
                .env(
                    "CXXFLAGS_x86_64_pc_windows_gnu",
                    env::var_os("CXXFLAGS_x86_64_pc_windows_gnu")
                        .unwrap_or_else(|| "-Wa,-mbig-obj".into()),
                );
            build_dir.push(WIN64);
        }
        run(&mut build)?;
    }
    let parent = opt
        .output
        .parent()
        .ok_or("A destination directory is required")?;
    fs::create_dir_all(parent)?;
    if opt.sources {
        let destination = parent.canonicalize()?;
        if destination.starts_with(&opt.source)
            || destination.starts_with(project.join("overgrowth").canonicalize()?)
        {
            return Err("Choose a location outside the client and content source trees".into());
        }
    }
    let out = parent.join(format!(".lich-stage-{}", std::process::id()));
    fs::create_dir(&out)?;
    let assemble = || -> Result<()> {
        if opt.sources {
            source::export(project, &opt.source, &out)?;
        } else {
            let name = if opt.windows { WINDOWS_CLIENT } else { CLIENT };
            let client = out.join(name);
            let built = build_dir.join("release").join(name);
            copy(opt.windows_client.as_deref().unwrap_or(&built), &client)?;
            require_package_build(&client)?;
            if opt.windows {
                require_win64(&client)?;
            }
            if let Some(path) = &opt.verifier {
                let verifier = out.join("lichenthrope-software");
                copy(path, &verifier)?;
                require_package_build(&verifier)?;
            }
            for p in paths {
                copy(&regular(&opt.source, p)?, &out.join(p))?;
            }
            let notices = out.join("notices");
            let game = project.join("overgrowth");
            copy(&game.join("PLAY.md"), &out.join("PLAY.md"))?;
            copy(&opt.source.join("LICENSE"), &notices.join("Overdone.txt"))?;
            copy(&project.join("LICENSE"), &notices.join("Lichenthrope.txt"))?;
            copy(&map_notice, &notices.join("GeneratedMaps.txt"))?;
            copy(
                &game.join("language/LICENSE"),
                &notices.join("AngelScript.txt"),
            )?;
            for folder in [game.clone(), game.join("game")] {
                for entry in fs::read_dir(folder)? {
                    let entry = entry?;
                    if entry
                        .file_name()
                        .to_string_lossy()
                        .ends_with("-LICENSE.txt")
                    {
                        copy(&entry.path(), &notices.join(entry.file_name()))?;
                    }
                }
            }
            if opt.windows {
                let dx = Path::new("Source/Graphics/Direct3D/THIRD_PARTY.txt");
                copy(&regular(&opt.source, dx)?, &notices.join("Direct3D.txt"))?;
            }
            if let Some(dir) = &opt.shaders {
                for name in runtime {
                    copy(&dir.join(name), &out.join(name))?;
                }
                // The cross-build runtime prepared by Overdone includes
                // notices for the static MinGW C++ runtime as well.
                if opt.windows {
                    for name in ["MinGW-w64.txt", "GCC-runtime.txt"] {
                        if dir.join(name).is_file() {
                            copy(&regular(dir, Path::new(name))?, &notices.join(name))?;
                        }
                    }
                }
                copy(
                    &dir.join("glslang-copyright.txt"),
                    &notices.join("glslang.txt"),
                )?;
            }
            if let Some(dir) = &nrd {
                copy(&dir.join("_Bin/libNRD.so"), &out.join("libNRD.so"))?;
                copy(&dir.join("LICENSE.txt"), &notices.join("NRD.txt"))?;
            }
            if opt.windows == cfg!(windows) {
                run(Command::new(client)
                    .arg("--version")
                    .current_dir(&out)
                    .env_remove("LD_PRELOAD")
                    .env_remove("LD_LIBRARY_PATH"))?;
            }
        }
        if opt.output.symlink_metadata().is_ok() {
            return Err("Output created by another process during build".into());
        }
        fs::rename(&out, &opt.output)?;
        Ok(())
    };
    let result = assemble();
    if result.is_err() {
        let _ = fs::remove_dir_all(out);
    }
    result?;
    if opt.sources {
        println!("Source workspace at {}", opt.output.display());
    } else {
        let name = if opt.windows { WINDOWS_CLIENT } else { CLIENT };
        println!("Ready to play at {}", opt.output.join(name).display());
    }
    Ok(())
}
fn main() -> ExitCode {
    let project = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    let mut args = env::args_os().skip(1).peekable();
    let result = match args.peek().and_then(|a| a.to_str()) {
        Some("--play-dlss" | "--setup-dlss") => graphics_sdk::command(project, args.collect()),
        _ => Options::parse(project, args).and_then(|opt| stage(opt, project)),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn private_builds_fail_closed_even_when_markers_straddle_blocks() {
        let mut bytes = vec![0; 65530];
        assert!(!package_build(&bytes[..]).unwrap());
        bytes.extend_from_slice(source_paths::package_tag(Some("1")).unwrap().as_bytes());
        assert!(package_build(&bytes[..]).unwrap());
        bytes.pop();
        assert!(!package_build(&bytes[..]).unwrap());
    }
    #[test]
    fn no_maps_saves_or_precomputed_navigation() {
        for path in overrides().unwrap() {
            assert!(!path.starts_with("Data/Levels"));
            assert!(!path.starts_with("Data/Cache"));
            assert!(!path.to_string_lossy().contains(".nav"));
            assert!(matches!(
                path.extension().and_then(|e| e.to_str()),
                Some(
                    "xml"
                        | "as"
                        | "txt"
                        | "jpg"
                        | "png"
                        | "glsl"
                        | "frag"
                        | "vert"
                        | "geom"
                        | "comp"
                        | "tess_ctrl"
                        | "tess_eval"
                )
            ));
        }
    }
    #[test]
    fn reviewed_list_covers_scripts_in_the_reference_checkout() {
        let project = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let source = source_paths::overrides(project);
        // A detached source export only contains the reviewed files.
        if !source.join(".git").exists() {
            return;
        }
        let tracked = Command::new("git")
            .current_dir(&source)
            .args([
                "ls-files",
                "-z",
                "--",
                "Data/Scripts/*.as",
                "Data/Mods/*.as",
            ])
            .output()
            .unwrap();
        assert!(tracked.status.success());
        let list = overrides().unwrap();
        for script in std::str::from_utf8(&tracked.stdout)
            .unwrap()
            .split_terminator('\0')
        {
            assert!(
                list.contains(&Path::new(script)),
                "Review and add {script} to overrides.txt"
            );
        }
    }

    #[test]
    fn refuses_links_and_parent_traversals() {
        let root = env::temp_dir().join(format!("lt-package-test-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        fs::write(root.join("plain"), b"ok").unwrap();
        fs::create_dir(root.join("Data")).unwrap();
        fs::write(root.join("Data").join("plain"), b"ok").unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink("plain", root.join("link")).unwrap();
        #[cfg(windows)]
        fs::create_dir(root.join("link")).unwrap();
        assert!(regular(&root, Path::new("plain")).is_ok());
        let absolute = root.canonicalize().unwrap();
        assert_eq!(
            regular(&absolute, Path::new("Data/plain")).unwrap(),
            absolute.join("Data").join("plain")
        );
        assert!(regular(&root, Path::new("link")).is_err());
        assert!(regular(&root, Path::new("../plain")).is_err());
        fs::remove_dir_all(&root).unwrap();
    }
}
