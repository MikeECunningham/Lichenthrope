// SPDX-License-Identifier: Apache-2.0
//! Preserve rustc's archive metadata and convert just the Rust LLVM bitcode
//! objects. LLVM runs out of process and never becomes a client dependency.
use super::{CLIENT, CRATES, Result, output, run};
use std::{
    collections::{BTreeMap, HashSet},
    ffi::{OsStr, OsString},
    fs,
    io::Read,
    os::unix::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
    thread,
};

type Counts = BTreeMap<String, u64>;

fn metrics(text: &str) -> Result<[Counts; 2]> {
    let mut rows = text.lines();
    let mut next = || {
        Ok::<Counts, Box<dyn std::error::Error + Send + Sync>>(serde_json::from_str(
            rows.next().ok_or("missing arithmetic report")?,
        )?)
    };
    let reports = [next()?, next()?];
    if rows.next().is_some() {
        return Err("unexpected extra report".into());
    }
    Ok(reports)
}

fn lower(tools: &Path, group: &[PathBuf]) -> Result<[Counts; 2]> {
    let mut result = [Counts::new(), Counts::new()];
    for path in group {
        let obj = path.with_extension("native");
        let text = output(Command::new(tools.join("lower")).arg(path).arg(&obj))?;
        for (source, total) in metrics(&text)?.into_iter().zip(&mut result) {
            for (key, n) in source {
                *total.entry(key).or_default() += n;
            }
        }
        fs::rename(obj, path)?;
    }
    Ok(result)
}

fn convert(tools: &Path, paths: impl Iterator<Item = PathBuf>, name: &str) -> Result<Vec<PathBuf>> {
    let mut parts = Vec::new();
    for path in paths {
        let mut magic = [0; 4];
        fs::File::open(&path)?.read_exact(&mut magic)?;
        if &magic == b"BC\xc0\xde" {
            parts.push(path);
        }
    }
    if parts.is_empty() {
        return Err(format!("no LLVM bitcode for {name}").into());
    }
    // Memory use peaks in LLVM code generation. Limit concurrency even when
    // the outer Cargo jobserver has many tokens.
    let [instructions, other] = thread::scope(|scope| -> Result<_> {
        let (first, second) = parts.split_at(parts.len().div_ceil(2));
        let worker = scope.spawn(|| lower(tools, second));
        let mut a = lower(tools, first)?;
        let b = worker.join().map_err(|_| "arithmetic worker panicked")??;
        for (total, source) in a.iter_mut().zip(b) {
            for (key, n) in source {
                *total.entry(key).or_default() += n;
            }
        }
        Ok(a)
    })?;
    let count = instructions.values().sum::<u64>();
    if count == 0 {
        return Err(format!("no operations rewritten for {name}").into());
    }
    if name == "physics" {
        eprintln!(
            "Integer arithmetic in physics  {} objects  {count} operations",
            parts.len()
        );
    }
    let report = serde_json::json!({"instructions": instructions,"other_intrinsics": other});
    let temp = tools.join(format!(".{name}.{}.tmp", std::process::id()));
    fs::write(&temp, serde_json::to_vec_pretty(&report)?)?;
    fs::rename(temp, tools.join(format!("{name}.json")))?;
    Ok(parts)
}

fn members(names: &str) -> Result<Vec<&str>> {
    let mut seen = HashSet::new();
    let mut members = Vec::new();
    for name in names.lines().filter(|m| m.ends_with(".rcgu.o")) {
        if Path::new(name).file_name() != Some(OsStr::new(name))
            || name.starts_with(['-', '@'])
            || !seen.insert(name)
        {
            return Err(format!("invalid or duplicate object {name:?}").into());
        }
        members.push(name);
    }
    if members.is_empty() {
        return Err("no Rust archive members".into());
    }
    Ok(members)
}

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub(crate) fn archive(tools: &Path, path: &Path, name: &str) -> Result<()> {
    let path = path.canonicalize()?;
    let names = output(Command::new("ar").arg("t").arg(&path))?;
    let files = members(&names)?;
    let dir = path.with_extension(format!("lower-{}", std::process::id()));
    fs::create_dir(&dir)?;
    let dir = Scratch(dir);
    run(Command::new("ar")
        .current_dir(&dir.0)
        .arg("x")
        .arg(&path)
        .args(&files))?;
    let parts = convert(tools, files.into_iter().map(|p| dir.0.join(p)), name)?;
    run(Command::new("ar")
        .current_dir(&dir.0)
        .arg("rs")
        .arg(&path)
        .args(parts))
}

pub(crate) fn linker(tools: &Path, args: Vec<OsString>) -> Result<()> {
    let inputs = args
        .iter()
        .map(PathBuf::from)
        .filter(|f| f.as_os_str().as_encoded_bytes().ends_with(b".rcgu.o") && f.is_file());
    convert(tools, inputs, CLIENT)?;
    Err(Command::new("cc")
        .arg(tools.join("ops.o"))
        .args(args)
        .exec()
        .into())
}

fn option<'a>(args: &'a [OsString], key: &str) -> Option<&'a OsStr> {
    args.windows(2)
        .find(|p| p[0] == key)
        .map(|p| p[1].as_os_str())
}

pub(crate) fn compiler(tools: &Path, args: Vec<OsString>) -> Result<()> {
    let (rustc, flags) = args.split_first().ok_or("missing rustc")?;
    let mut cmd = Command::new(rustc);
    cmd.args(flags);
    let name = option(flags, "--crate-name")
        .and_then(OsStr::to_str)
        .unwrap_or("");
    // Preserve Cargo's jobserver descriptors through compilation and linking.
    if !CRATES.contains(&name) {
        return Err(cmd.exec().into());
    }
    cmd.arg("-Clinker-plugin-lto=yes");
    if name == "lichenthrope_language" {
        // Generated instructions do not pass through the LLVM replacement
        // step. Always interpret this build's numerically checked bytecode.
        cmd.arg("--cfg").arg("lich_verify_arithmetic");
    }
    if name == CLIENT {
        let mut linker = OsString::from("-Clinker=");
        linker.push(tools.join("numeric-link"));
        return Err(cmd.arg(linker).exec().into());
    }
    let out = Path::new(option(flags, "--out-dir").ok_or("missing rlib output directory")?);
    let suffix = flags
        .iter()
        .find_map(|s| s.to_str()?.strip_prefix("extra-filename="))
        .ok_or("missing rlib suffix")?;
    let file = out.join(format!("lib{name}{suffix}.rlib"));
    run(&mut cmd)?;
    archive(tools, &file, name)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_rust_objects_are_extracted() {
        assert_eq!(
            members("lib.rmeta\nfile.rcgu.o\nlibc.o\n").unwrap(),
            ["file.rcgu.o"]
        );
        for names in [
            "",
            "x.rcgu.o\nx.rcgu.o",
            "/x.rcgu.o",
            "sub/x.rcgu.o",
            "../x.rcgu.o",
            "-T.rcgu.o",
            "@opt.rcgu.o",
        ] {
            assert!(members(names).is_err());
        }
    }
    #[test]
    fn reports_cannot_be_silently_truncated() {
        assert_eq!(metrics("{\"add32\":9}\n{}\n").unwrap()[0]["add32"], 9);
        for report in ["{}\n", "{}\n{}\n{}", "{\"a\":-2}\n{}", "{}\nillegal"] {
            assert!(metrics(report).is_err());
        }
    }
}
