// SPDX-License-Identifier: Apache-2.0
use super::{CRATES, Result, driver, output, run};
use std::{
    env,
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

const SOURCE: &str = env!("CARGO_MANIFEST_DIR");
const USAGE: &str = "lichenthrope-verify [--offline] [-j JOBS] [--target-dir DIRECTORY]
lichenthrope-verify --archive BITCODE_ARCHIVE --tools DIRECTORY
Build an integer reference client, or lower the physics trace fixture in place.";

// Cargo does not fingerprint an external linker's contents. Keep the toolchain,
// arithmetic implementation and compiler driver together under one key.
fn signature() -> Result<String> {
    let mut digest = blake3::Hasher::new();
    digest.update(output(Command::new("rustc").arg("-vV"))?.as_bytes());
    for file in [
        "src/main.rs",
        "src/build.rs",
        "src/driver.rs",
        "Cargo.toml",
        "../language/src/binary.rs",
        "lower.rs",
        "ops.rs",
        "llvm.rs",
    ] {
        digest.update(&blake3::hash(&fs::read(Path::new(SOURCE).join(file))?).as_bytes()[..]);
    }
    let variant = if env::var("LICH_RELOCATABLE").as_deref() == Ok("1") {
        "-local"
    } else {
        ""
    };
    Ok(format!("{}{variant}", &digest.finalize().to_hex()[..20]))
}

fn compile(tools: &Path) -> Result<()> {
    let lib =
        Path::new(output(Command::new("rustc").args(["--print", "sysroot"]))?.trim()).join("lib");
    let llvm = fs::read_dir(&lib)?
        .filter_map(|entry| {
            let item = entry.ok()?;
            let name = item.file_name();
            let name = name.to_str()?;
            (name.starts_with("libLLVM.so.") && name.contains("-rust-")).then(|| item.path())
        })
        .collect::<Vec<_>>();
    let [llvm] = llvm.as_slice() else {
        return Err(format!("Expected rustc's matching shared LLVM in {}", lib.display()).into());
    };
    fs::create_dir_all(tools)?;
    let rustc = || {
        let mut c = Command::new("rustc");
        c.current_dir(SOURCE).args([
            "--edition=2024",
            "-Dwarnings",
            "-Copt-level=3",
            "-Ccodegen-units=1",
        ]);
        c
    };
    run(rustc()
        .arg("lower.rs")
        .arg("-o")
        .arg(tools.join("lower"))
        .arg(format!("-Clink-arg={}", llvm.display()))
        .arg(format!("-Clink-arg=-Wl,-rpath={}", lib.display())))?;
    run(rustc()
        .args([
            "ops.rs",
            "--crate-type=lib",
            "--emit=obj",
            "-Cpanic=abort",
            "-o",
        ])
        .arg(tools.join("ops.o")))?;
    Ok(())
}

fn build(root: &Path, home: &Path, jobs: usize, offline: bool) -> Result<()> {
    // Installation of the wrappers precedes Cargo's own target lock.
    fs::create_dir_all(home)?;
    let home = home.canonicalize()?;
    let lock = fs::File::options()
        .append(true)
        .create(true)
        .open(home.join(".build.lock"))?;
    lock.lock()?;
    let tools = home.join("tools");
    let compiler = tools.join("compiler");
    if !["compiler", "numeric-link", "lower", "ops.o"]
        .iter()
        .all(|p| tools.join(p).is_file())
    {
        compile(&tools)?;
        for name in ["compiler", "numeric-link"] {
            let temp = tools.join("install.tmp");
            fs::copy(env::current_exe()?, &temp)?;
            fs::rename(temp, tools.join(name))?;
        }
    }
    let mut cargo = Command::new(env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
    cargo
        .current_dir(root)
        .env_remove("RUSTC_WORKSPACE_WRAPPER")
        .env("RUSTC_WRAPPER", compiler)
        .env("CARGO_INCREMENTAL", "0")
        // The driver requests bitcode for the selected crates, then replaces
        // those archive members with native objects. A second LTO pass at the
        // final link would try to read bitcode from the converted objects.
        .env("CARGO_PROFILE_RELEASE_LTO", "off")
        .args([
            "build",
            "--locked",
            "--release",
            "-p",
            "overgrowth-port",
            "--target-dir",
        ])
        .arg(&home)
        .arg("-j")
        .arg(jobs.to_string());
    if offline {
        cargo.arg("--offline");
    }
    run(&mut cargo)?;
    for &name in CRATES {
        let report: serde_json::Value =
            serde_json::from_slice(&fs::read(tools.join(format!("{name}.json")))?)?;
        let sites = report["instructions"]
            .as_object()
            .ok_or("missing operation counts")?
            .values()
            .filter_map(|count| count.as_u64())
            .sum::<u64>();
        if sites == 0 {
            return Err(format!("empty arithmetic report for {name}").into());
        }
        println!("{name}  {sites} integer operations");
    }
    println!("Details in {}", tools.display());
    println!("{}", home.join("release/lichenthrope-client").display());
    Ok(())
}

pub(crate) fn execute(mut args: impl Iterator<Item = OsString>) -> Result<()> {
    let root = Path::new(SOURCE)
        .ancestors()
        .nth(2)
        .ok_or("missing project root")?;
    let mut jobs = std::thread::available_parallelism().map_or(1, |n| n.get().min(4));
    let mut offline = false;
    let (mut archive, mut tools, mut target) = (None, None, None);
    while let Some(arg) = args.next() {
        let mut value = || {
            args.next()
                .ok_or_else(|| format!("missing value for {arg:?}"))
        };
        match arg.to_str() {
            Some("--offline") => offline = true,
            Some("--target-dir") => target = Some(PathBuf::from(value()?)),
            Some("--archive") => archive = Some(PathBuf::from(value()?)),
            Some("--tools") => tools = Some(PathBuf::from(value()?)),
            Some("-j" | "--jobs") => {
                jobs = value()?.to_str().ok_or("invalid number of jobs")?.parse()?;
                if jobs == 0 {
                    return Err("expected at least one build worker".into());
                }
            }
            Some("-h" | "--help") => {
                println!("{USAGE}");
                return Ok(());
            }
            _ => return Err(format!("unknown option {arg:?}\n{USAGE}").into()),
        }
    }
    match (archive, tools, target) {
        (Some(path), Some(tools), None) => {
            fs::create_dir_all(&tools)?;
            let tools = tools.canonicalize()?;
            let lock = fs::File::options()
                .append(true)
                .create(true)
                .open(tools.join(".build.lock"))?;
            lock.lock()?;
            compile(&tools)?;
            driver::archive(&tools, &path, "physics")
        }
        (None, None, dir) => build(
            root,
            &dir.unwrap_or_else(|| root.join("target/software"))
                .join(signature()?),
            jobs,
            offline,
        ),
        _ => Err(USAGE.into()),
    }
}
