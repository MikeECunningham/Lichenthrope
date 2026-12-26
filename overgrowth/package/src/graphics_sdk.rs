// SPDX-License-Identifier: Apache-2.0
//! Explicit local developer setup. Building, staging and exporting source never
//! invoke this code. Keep the SDK and compiler outside both checkouts.
use super::{Result, run};
use std::{
    env,
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

const NGX: Repository = Repository {
    url: "https://github.com/NVIDIA/DLSS.git",
    tag: "v310.9.16",
    commit: "9981c6350dc58c0ce21f024fd65e31e851c31689",
};
const SHADERS: Repository = Repository {
    url: "https://github.com/KhronosGroup/glslang.git",
    tag: "16.2.0",
    commit: "f0bd0257c308b9a26562c1a30c4748a0219cc951",
};

struct Repository {
    url: &'static str,
    tag: &'static str,
    commit: &'static str,
}

impl Repository {
    fn checkout(&self, dest: &Path, files: &[&str]) -> Result<()> {
        if env::var("CARGO_NET_OFFLINE").is_ok_and(|v| v == "true" || v == "1") {
            return Err(format!(
                "{} is unavailable offline. Set DLSS_SDK or VULKAN_SDK to a local installation.",
                self.url
            )
            .into());
        }
        run(Command::new("git")
            .args([
                "clone",
                "--depth=1",
                "--filter=blob:none",
                "--no-checkout",
                "--branch",
                self.tag,
                self.url,
            ])
            .arg(dest))?;
        let git = || {
            let mut git = Command::new("git");
            git.current_dir(dest);
            git
        };
        let rev = git().args(["rev-parse", "HEAD"]).output()?;
        if !rev.status.success() || std::str::from_utf8(&rev.stdout)?.trim() != self.commit {
            return Err(format!("Unexpected {} revision for {}", self.url, self.tag).into());
        }
        run(git()
            .args(["restore", "--source=HEAD", "--staged", "--worktree", "--"])
            .args(files))
    }
}

fn cache() -> Result<PathBuf> {
    let base = if cfg!(windows) {
        env::var_os("LOCALAPPDATA").map(PathBuf::from)
    } else {
        env::var_os("XDG_CACHE_HOME")
            .filter(|s| !s.is_empty())
            .map(PathBuf::from)
            .or_else(|| env::var_os("HOME").map(|s| PathBuf::from(s).join(".cache")))
    };
    Ok(base
        .filter(|p| p.is_absolute())
        .ok_or("No per-user cache directory")?
        // Both Windows source builds can use the same verified download.
        .join(if cfg!(windows) {
            "Overdone/SDK"
        } else {
            "Lichenthrope/SDK"
        }))
}

/// Publish only a completed installation. Never overwrite an existing SDK tree.
fn install(dest: &Path, build: impl FnOnce(&Path) -> Result<()>) -> Result<()> {
    if dest.is_dir() {
        return Ok(());
    }
    fs::create_dir_all(dest.parent().ok_or("Missing cache directory")?)?;
    let stage = dest.with_added_extension(format!("setup-{}", std::process::id()));
    fs::create_dir(&stage)?;
    let result = build(&stage).and_then(|()| {
        match fs::rename(&stage, dest) {
            Ok(()) => Ok(()),
            Err(_) if dest.is_dir() => Ok(()), // Concurrent successful setup.
            Err(e) => Err(e.into()),
        }
    });
    let _ = fs::remove_dir_all(&stage);
    result
}

fn sdk(windows: bool) -> Result<PathBuf> {
    if let Some(dir) = env::var_os("DLSS_SDK").filter(|s| !s.is_empty()) {
        return Ok(PathBuf::from(dir).canonicalize()?);
    }
    let platform = if windows { "windows" } else { "linux" };
    let dest = cache()?.join(format!("dlss-{}-{platform}", NGX.tag));
    let paths = if windows {
        [
            "lib/Windows_x86_64/x64/nvsdk_ngx_d.lib",
            "lib/Windows_x86_64/rel/nvngx_dlss.dll",
            "lib/Windows_x86_64/rel/nvngx_dlssd.dll",
        ]
    } else {
        [
            "lib/Linux_x86_64/libnvsdk_ngx.a",
            "lib/Linux_x86_64/rel/libnvidia-ngx-dlss.so.310.9.16",
            "lib/Linux_x86_64/rel/libnvidia-ngx-dlssd.so.310.9.16",
        ]
    };
    let files = ["LICENSE.txt", "include", paths[0], paths[1], paths[2]];
    let verify = |root: &Path| -> Result<()> {
        if !root.join("LICENSE.txt").is_file()
            || !root.join("include/nvsdk_ngx_vk.h").is_file()
            || paths.iter().any(|p| {
                !root
                    .join(p)
                    .metadata()
                    .is_ok_and(|m| m.is_file() && m.len() > 1024)
            })
        {
            return Err(format!("Incomplete SDK at {}", root.display()).into());
        }
        run(Command::new("git")
            .arg("-C")
            .arg(root)
            .args(["diff", "--quiet", NGX.commit, "--"])
            .args(files))
    };
    install(&dest, |temp| {
        eprintln!(
            "Downloading NVIDIA DLSS SDK {} for local use under https://github.com/NVIDIA/DLSS/blob/{}/LICENSE.txt",
            NGX.tag, NGX.tag
        );
        NGX.checkout(temp, &files)?;
        verify(temp)
    })?;
    verify(&dest)?;
    Ok(dest)
}

fn windows_shaders() -> Result<PathBuf> {
    let complete = |dir: &Path| {
        ["glslang.dll", "glslang-default-resource-limits.dll"]
            .iter()
            .all(|name| dir.join("Bin").join(name).is_file())
    };
    if let Some(dir) = env::var_os("VULKAN_SDK")
        .map(PathBuf::from)
        .filter(|p| complete(p))
    {
        return Ok(dir);
    }
    let dest = cache()?.join(format!("glslang-{}-x64", SHADERS.tag));
    install(&dest, |temp| {
        let source = temp.join("source");
        let build = temp.join("build");
        SHADERS.checkout(&source, &["."])?;
        run(Command::new("cmake")
            .arg("-S")
            .arg(&source)
            .arg("-B")
            .arg(&build)
            .args([
                "-A",
                "x64",
                "-DBUILD_SHARED_LIBS=ON",
                "-DGLSLANG_TESTS=OFF",
                "-DENABLE_HLSL=OFF",
                "-DENABLE_OPT=OFF",
                "-DENABLE_GLSLANG_BINARIES=OFF",
                "-DGLSLANG_ENABLE_INSTALL=OFF",
            ])
            .arg(format!(
                "-DCMAKE_RUNTIME_OUTPUT_DIRECTORY_RELEASE={}",
                temp.join("Bin").display()
            )))?;
        run(Command::new("cmake").arg("--build").arg(&build).args([
            "--config",
            "Release",
            "--parallel",
            "4",
        ]))?;
        if !complete(temp) {
            return Err("glslang build did not produce both x64 runtime libraries".into());
        }
        fs::copy(source.join("LICENSE.txt"), temp.join("LICENSE.txt"))?;
        fs::remove_dir_all(build)?;
        fs::remove_dir_all(source)?;
        Ok(())
    })?;
    if !complete(&dest) {
        return Err(format!("Incomplete Vulkan shader runtime at {}", dest.display()).into());
    }
    Ok(dest)
}

const USAGE: &str =
    "Use --setup-dlss [--windows] or --play-dlss [--renderer gl|vulkan|d3d11|d3d12] [-- GAME_ARGS]";

struct Launch<'a> {
    renderer: Option<&'static str>,
    game_args: &'a [OsString],
}

fn launch(args: &[OsString], windows: bool) -> Result<Launch<'_>> {
    let (options, game_args) = match args.iter().position(|a| a == "--") {
        Some(n) => (&args[..n], &args[n + 1..]),
        None => (args, &[][..]),
    };
    let custom_config = game_args.iter().any(|a| a == "-c" || a == "--config");
    let renderer = match options {
        [] if custom_config => None,
        [] => Some(if windows { "d3d12" } else { "vulkan" }),
        [flag, value] if flag == "--renderer" => {
            if custom_config {
                return Err(
                    "Set renderer in the custom game config or use --renderer by itself.".into(),
                );
            }
            Some(match value.to_str() {
                Some("gl" | "opengl") => "gl",
                Some("vulkan") => "vulkan",
                Some("d3d11" | "dx11") if windows => "d3d11",
                Some("d3d12" | "dx12") if windows => "d3d12",
                Some("d3d11" | "dx11" | "d3d12" | "dx12") => {
                    return Err("DirectX requires Windows. Choose gl or vulkan.".into());
                }
                _ => return Err(USAGE.into()),
            })
        }
        _ => return Err(USAGE.into()),
    };
    Ok(Launch {
        renderer,
        game_args,
    })
}

pub(super) fn command(project: &Path, args: Vec<OsString>) -> Result<()> {
    let play = match args.first().and_then(|value| value.to_str()) {
        Some("--play-dlss") => Some(launch(&args[1..], cfg!(windows))?),
        Some("--setup-dlss") if args.len() == 1 || (args.len() == 2 && args[1] == "--windows") => {
            None
        }
        _ => return Err(USAGE.into()),
    };
    let windows = cfg!(windows) || (play.is_none() && args.len() == 2);
    if play.is_some()
        && !cfg!(all(
            target_arch = "x86_64",
            any(
                all(windows, target_env = "msvc"),
                all(target_os = "linux", target_env = "gnu")
            )
        ))
    {
        return Err(
            "Run --play-dlss with the x64 MSVC Rust toolchain on Windows or x64 GNU Rust on Linux"
                .into(),
        );
    }
    let sdk = sdk(windows)?;
    println!("DLSS_SDK={}", sdk.display());
    let shaders = cfg!(windows).then(windows_shaders).transpose()?;
    if let Some(path) = &shaders {
        println!("VULKAN_SDK={}", path.display());
    }
    let Some(launch) = play else {
        return Ok(());
    };
    let mut cargo = Command::new(env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
    cargo
        .current_dir(project)
        .env("DLSS_SDK", sdk)
        .env_remove("LICH_RELOCATABLE");
    if let Some(path) = shaders {
        cargo.env("VULKAN_SDK", path);
    }
    cargo.args([
        "run",
        "--locked",
        "--release",
        "-p",
        "overgrowth-port",
        "--",
    ]);
    if let Some(renderer) = launch.renderer {
        cargo.arg("-c").arg(format!(
            "renderer: {renderer}\nupscaler: 1\nupscaler_quality: 1\nmultisample: 1\n"
        ));
    }
    run(cargo.args(launch.game_args))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_renderer_selection_is_checked_before_sdk_setup() {
        assert_eq!(launch(&[], true).unwrap().renderer, Some("d3d12"));
        assert_eq!(launch(&[], false).unwrap().renderer, Some("vulkan"));
        for backend in ["gl", "vulkan", "d3d11", "d3d12"] {
            let args =
                ["--renderer", backend, "--", "--game-data", "game path"].map(OsString::from);
            let choice = launch(&args, true).unwrap();
            assert_eq!(choice.renderer, Some(backend));
            assert_eq!(choice.game_args, &args[3..]);
            assert_eq!(launch(&args, false).is_ok(), !backend.starts_with("d3d"));
        }
        let overrides = ["--renderer", "gl", "--", "-c", "renderer: vulkan"].map(OsString::from);
        assert!(launch(&overrides, false).is_err());
        assert!(launch(&overrides[2..], false).unwrap().renderer.is_none());
        assert!(launch(&["--renderer".into(), "invalid".into()], true).is_err());
    }

    #[test]
    fn setup_cannot_be_combined_with_a_package_or_a_source_export() {
        for opt in ["--sources", "--nrd", "--check", "--target-dir"] {
            for flag in ["--setup-dlss", "--play-dlss"] {
                assert!(command(Path::new("."), vec![flag.into(), opt.into()]).is_err());
            }
        }
    }

    #[test]
    fn failed_and_repeated_installations_leave_no_partial_tree() {
        let cache = env::temp_dir().join(format!("lich-sdk-test-{}", std::process::id()));
        fs::create_dir(&cache).unwrap();
        let path = cache.join("test-revision");
        let result = install(&path, |dir| {
            fs::write(dir.join("partial"), b"partial")?;
            Err("intentional".into())
        });
        assert!(result.is_err());
        assert_eq!(fs::read_dir(&cache).unwrap().count(), 0);
        install(&path, |dir| Ok(fs::write(dir.join("done"), b"done")?)).unwrap();
        install(&path, |_| panic!("cache hit")).unwrap();
        assert_eq!(fs::read(path.join("done")).unwrap(), b"done");
        fs::remove_dir_all(cache).unwrap();
    }
}
