//! Lichenthrope. The native portions run in this process on the SDL thread.
//! Original Overgrowth game loop © 2022 Wolfire Games LLC, Apache-2.0.
use lichenthrope_game::{Launch, Mode};
// Native parity fixtures. The client uses owned scratch buffers and the
// snapshot playback clock, so neither legacy ABI is linked into releases.
#[cfg(test)]
mod arena_memory;
mod assets;
mod audio;
mod awareness;
mod body;
mod byte_text;
mod camera;
mod chronicle;
mod combat;
mod commands;
mod connection;
mod defense;
mod dictionary;
mod engine;
mod engine_math;
mod file_hash;
mod flags;
mod frame;
mod geometry_queries;
mod host_abi;
mod host_time;
mod installation;
mod inventory;
mod keymap;
mod ledge;
use lichenthrope_game::movement;
use lichenthrope_game::roster as lobby;
mod nav_chunks;
mod nav_input;
mod navigation;
mod pcg;
use lichenthrope_physics::physics;
mod player;
mod portable;
mod presentation;
use lichenthrope_game::profiles;
use lichenthrope_game::{precision, random};
mod registry;
mod regroup;

#[allow(unused_imports, unused_macros, dead_code)]
#[path = "../game/src/class.rs"]
mod class;
mod script_vm;
// Export the compiler and engine entry points required by the plugin ABI.
use lichenthrope_language as _;
mod scripts;
mod self_test;
mod session_mods;
pub(crate) use lichenthrope_game::session_saves;
mod shop;
mod skeleton_tree;
mod soundtrack;
#[cfg(test)]
mod time_interpolator;

use physics::collision;
use std::{
    env,
    ffi::{CString, OsString},
    path::PathBuf,
};

#[derive(Default)]
struct Options {
    work: Option<OsString>,
    write: Option<OsString>,
    data: Option<OsString>,
    lobby: OsString,
    seed: Option<u32>,
    timeline: chronicle::Options,
    port: u16,
    config: OsString,
    level: OsString,
    manifest: OsString,
    flags: Vec<&'static str>,
    debug: bool,
    spam: bool,
    clear_log: bool,
    disable_render: bool,
    clear_cache: bool,
    dry_run: bool,
    dds: bool,
    tests: bool,
    help: bool,
    version: bool,
}

const HELP: &str = "Lichenthrope · Overgrowth

  -l, --level PATH          Load a level directly
  -c, --config TEXT         Apply Overgrowth config entries
      --game-data PATH      Steam installation or its Data/ directory (auto-detected)
      --working-dir PATH    Game root containing Overdone scripts and mods
      --write-dir PATH      Save, settings and cache directory
      --seed N              Pin clock and gameplay RNGs for comparison
      --match MODE          Run the mode in a private local simulation on --level
      --players N           Logical human seats for a local match (default 1)
      --bots N              Fill additional positions with simulated bots
      --teams N             Divide slots among teams
      --layout NAME         original, bare, pvp or weapons
      --setting KEY=VALUE   Select a registered integer match option (repeatable)
      --campaign ID         Enter the installed story before recording its level
      --record FILE         Record a level and its human input stream
      --follow-levels       Keep an offline campaign recording open across map changes
      --rollback-check SPEC Test --verify with rollbacks at START:DEPTH[:INTERVAL]
      --replay FILE         Play a recorded session, reporting divergence
      --verify FILE         Fail at the first divergent recorded observation
      --checksum-every N    Local replay checks every N ticks (0 off, 1 every tick)
      --ticks N             Stop after N simulation ticks
      --resume FILE         Take control at the end or --seek N, optionally --record a new branch
      --seek N              Start viewing or playing after N simulation ticks
      --checkpoint-every N  Index completed worlds every N ticks (default 1200)
      --checkpoint-cache D  Override the local timeline cache directory
      --step-batch N        Run N simulation ticks per render frame, unpaced
      --command-host IP:PORT   Host a command session on this level
      --command-join HOST:PORT Join a command session on this level
      --command-peers N    Wait for N guest computers (host, default 1)
      --local-seats N      First N input devices on this machine (1..16)
      --command-delay N    Buffer N ticks on all peers (host, default 4)
      --prediction N       Predict up to N late ticks locally (0..24, default 6)
      --commands FILE       Drive a recording with timed JSON inputs
      --trace FILE          Write per-tick object diagnostics as JSON lines
      --test-bridge PORT    Enable the local automated test bridge
      --ogda-manifest PATH  Asset manifest

  --quit-after-load   --no-dialogues       --disable-rendering
  --load-all-levels   --level-load-stress  --ddsconvert
  --clear-log         --clear-cache        --clear-cache-dry-run
  --debug-output      --spam-output        --run-unit-tests
  --version           --help";

impl Options {
    fn parse(args: &[OsString]) -> Result<Self, String> {
        let mut o = Self::default();
        let mut args = args.iter().skip(1);
        while let Some(key) = args.next() {
            let key = key.to_str().ok_or("invalid option name")?;
            let mut value = || {
                args.next()
                    .cloned()
                    .ok_or_else(|| format!("{key} needs a value"))
            };
            match key {
                "-h" | "--help" => o.help = true,
                "--version" => o.version = true,
                "-d" | "--debug-output" => o.debug = true,
                "-s" | "--spam-output" => o.spam = true,
                "-ds" | "-sd" => {
                    o.debug = true;
                    o.spam = true;
                }
                "-c" | "--config" => o.config = value()?,
                "-l" | "--level" => o.level = value()?,
                "--ogda-manifest" => o.manifest = value()?,
                "--working-dir" => o.work = Some(value()?),
                "--write-dir" => o.write = Some(value()?),
                "--game-data" => o.data = Some(value()?),
                "--seed" => {
                    o.seed = Some(
                        value()?
                            .to_str()
                            .and_then(|v| v.parse().ok())
                            .ok_or("invalid 32-bit seed")?,
                    )
                }
                "--match" | "--bots" | "--players" | "--teams" | "--layout" | "--setting"
                | "--resume" | "--seek" | "--checksum-every" | "--checkpoint-every"
                | "--checkpoint-cache" | "--campaign" | "--record" | "--replay" | "--verify"
                | "--ticks" | "--step-batch" | "--commands" | "--trace" | "--command-host"
                | "--command-join" | "--command-peers" | "--local-seats" | "--command-delay"
                | "--prediction" | "--rollback-check" => o.timeline.option(key, value()?)?,
                "--test-bridge" => {
                    o.port = value()?
                        .to_str()
                        .and_then(|v| v.parse().ok())
                        .ok_or("invalid port")?
                }
                "--follow-levels" => o.timeline.follow_levels = true,
                "--no-dialogues" => o.flags.push("no_dialogues"),
                "--quit-after-load" => o.flags.push("quit_after_load"),
                "--load-all-levels" => o.flags.push("load_all_levels"),
                "--level-load-stress" => o.flags.push("level_load_stress"),
                "--ddsconvert" => o.dds = true,
                "--clear-cache" => o.clear_cache = true,
                "--clear-cache-dry-run" => o.dry_run = true,
                "--clear-log" => o.clear_log = true,
                "--disable-rendering" => o.disable_render = true,
                "--run-unit-tests" => o.tests = true,
                "+connect_lobby" => o.lobby = args.next().cloned().unwrap_or_default(),
                "-NSDocumentRevisionsDebugMode" => {
                    let _ = args.next();
                }
                _ => return Err(format!("Unknown option {key}. See --help.")),
            }
        }
        Ok(o)
    }

    fn configs(&self) -> Vec<OsString> {
        let mut result = vec![self.config.clone()];
        if !self.level.is_empty() {
            let mut line = OsString::from("debug_load_level: ");
            line.push(&self.level);
            line.push("\nmain_menu: false\n");
            result.push(line);
        }
        if !self.manifest.is_empty() {
            let mut line = OsString::from("ogda_manifest: ");
            line.push(&self.manifest);
            line.push("\n");
            result.push(line);
        }
        for name in &self.flags {
            result.push(format!("{name}: true\n").into());
        }
        result
    }
}

fn path_string(value: OsString) -> Result<CString, String> {
    #[cfg(windows)]
    let value = {
        value.to_str().ok_or("Invalid Unicode in path")?;
        OsString::from(lichenthrope_storage::game_path(std::path::Path::new(
            &value,
        )))
    };
    argument_string(value)
}

fn argument_string(value: OsString) -> Result<CString, String> {
    CString::new(value.into_encoded_bytes()).map_err(|_| "NUL byte in argument".to_owned())
}

// The engine changes the current directory during setup. Resolve any
// caller-relative paths before that happens.
fn directory(name: OsString, kind: &str) -> Result<PathBuf, String> {
    let path = std::path::absolute(&name).map_err(|e| format!("{kind}: {e}"))?;
    if !path.is_dir() {
        return Err(format!("{kind} is not a directory: {}", path.display()));
    }
    Ok(path)
}

fn content_root(explicit: Option<OsString>) -> Result<PathBuf, String> {
    if let Some(root) = explicit {
        return directory(root, "Game root");
    }
    // A relocated build can carry only the freely distributed Overdone
    // scripts and patches. It still reads the art from the Steam install.
    if let Ok(exe) = env::current_exe()
        && let Some(dir) = exe.parent()
        && dir.join("Data/Scripts/multiplayer_lobby.as").is_file()
    {
        return Ok(dir.to_path_buf());
    }
    match env!("OVERDONE_ROOT") {
        "" => Err("Missing Data/Scripts/multiplayer_lobby.as beside the client. Restore the game folder or provide --working-dir.".into()),
        root => directory(root.into(), "Overdone checkout"),
    }
}

fn game_root(name: Option<OsString>) -> Result<OsString, String> {
    let Some(name) = name.filter(|v| !v.is_empty()) else {
        // An empty explicit path still allows the build-time fallback below.
        return Ok(OsString::new());
    };
    let mut root = directory(name, "Overgrowth install")?;
    if root.ends_with("Data") {
        root.pop();
    }
    Ok(root.into_os_string())
}

fn save_dir(explicit: Option<OsString>) -> Result<OsString, String> {
    let dir = if let Some(name) = explicit {
        let name = PathBuf::from(name);
        if name.as_os_str().is_empty() {
            return Err("empty save directory".into());
        }
        std::path::absolute(name).map_err(|e| e.to_string())?
    } else {
        #[cfg(windows)]
        let root = env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .ok_or("Pass --write-dir when LOCALAPPDATA is unset")?;
        #[cfg(not(windows))]
        let root = env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
            .ok_or("Pass --write-dir when HOME is unset")?;
        root.join("Lichenthrope")
    };
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    Ok(dir.join("").into_os_string())
}

fn main() -> Result<(), String> {
    let build = std::ffi::CStr::from_bytes_with_nul(
        concat!("Lichenthrope-", env!("CARGO_PKG_VERSION"), "\0").as_bytes(),
    ).expect("valid Cargo version");
    lichenthrope_game::set_client_build(build);
    session_saves::install_writer(chronicle::save_prefix);
    lichenthrope_game::install_script_processor(scripts::adapt);
    let args: Vec<_> = env::args_os().collect();
    let mut options = Options::parse(&args)?;
    if options.help {
        println!("{HELP}");
        return Ok(());
    }
    if options.version {
        let source = lichenthrope_game::version();
        println!(
            "Lichenthrope {} (Overdone {source})",
            env!("CARGO_PKG_VERSION")
        );
        if !env!("LICH_BUILD_KIND").is_empty() {
            println!("{}", env!("LICH_BUILD_KIND"));
        }
        return Ok(());
    }
    chronicle::setup(&mut options)?;
    if let Some(seed) = options.seed {
        random::restore_seed(seed);
    }
    for config in options.configs() {
        let text = argument_string(config)?;
        unsafe {
            lichenthrope_game::load_config(&text);
        }
    }
    let write = path_string(save_dir(options.write)?)?;
    let work = content_root(options.work)?;
    let work = path_string(work.join("").into_os_string())?;
    let root = game_root(
        options
            .data
            .or_else(|| env::var_os("OVERGROWTH_DATA"))
            .or_else(|| installation::data().map(PathBuf::into_os_string)),
    )?;
    // As in SetUpEnvironment, the path configured at build time is an
    // optional search directory. It may no longer exist on this machine.
    let data = path_string(if root.is_empty() {
        OsString::from(option_env!("LICH_CONFIGURED_CONTENT").unwrap_or_default())
    } else {
        root
    })?;
    let lobby = argument_string(options.lobby)?;
    let launch = Launch {
        write: &write,
        work: &work,
        data: &data,
        lobby: &lobby,
        port: options.port,
        debug: options.debug,
        spam: options.spam,
        clear_log: options.clear_log,
        clear_cache: options.clear_cache,
        dry_run: options.dry_run,
    };
    let mode = if options.dds {
        Mode::ConvertTextures
    } else if options.tests {
        Mode::Diagnostics(self_test::run)
    } else {
        Mode::Game
    };
    // The Unix environment code calls dirname(argv[0]), which may mutate it.
    let mut backing: Vec<_> = args
        .into_iter()
        .map(|os| {
            let mut bytes = os.into_encoded_bytes();
            bytes.push(0);
            bytes
        })
        .collect();
    // SAFETY: this is the only platform session in the process. All option
    // strings and the argument buffer outlive the callback and its teardown.
    let code = unsafe {
        lichenthrope_game::launch(launch, mode, &mut backing, |runtime| {
            frame::run(runtime, options.disable_render)
        })
    }?;
    if code != 0 {
        std::process::exit(code);
    }
    chronicle::finish()
}

#[test]
fn game_flags_override_config_without_consuming_steam_invites() {
    let args = [
        "game",
        "+connect_lobby",
        "123",
        "-c",
        "main_menu: true",
        "-l",
        "a map",
        "--no-dialogues",
        "--seed",
        "0",
    ]
    .map(OsString::from);
    let options = Options::parse(&args).unwrap();
    assert_eq!(options.seed, Some(0));
    assert_eq!(options.lobby, "123");
    assert_eq!(
        options.configs(),
        [
            "main_menu: true",
            "debug_load_level: a map\nmain_menu: false\n",
            "no_dialogues: true\n"
        ]
        .map(OsString::from)
    );
}

#[test]
fn reject_missing_or_invalid_parameters() {
    for arg in ["-l", "--seed", "--test-bridge", "--typo"] {
        assert!(Options::parse(&["game".into(), arg.into()]).is_err());
    }
    assert!(Options::parse(&["game".into(), "--test-bridge".into(), "65536".into()]).is_err());
}

#[test]
fn data_path_survives_the_working_directory_change() {
    let original = std::env::current_dir().unwrap();
    let root = env::temp_dir().join(format!("lich-path-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    std::fs::create_dir(root.join("Data")).unwrap();
    assert_eq!(
        game_root(Some(root.join("Data").into())).unwrap(),
        root.as_os_str()
    );
    std::fs::remove_dir(root.join("Data")).unwrap();
    std::fs::remove_dir(root).unwrap();
    assert_eq!(game_root(Some(".".into())).unwrap(), original.as_os_str());
    assert!(game_root(None).unwrap().is_empty());
    assert!(directory("Cargo.toml".into(), "work").is_err());
}
