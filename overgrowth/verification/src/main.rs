// SPDX-License-Identifier: Apache-2.0
//! Build an independent arithmetic reference. This executable also serves as
//! the compiler and linker driver in the isolated reference target directory.
#![forbid(unsafe_code)]

#[cfg(unix)]
mod build;
#[cfg(unix)]
mod driver;

use std::{error::Error, process::Command};

type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;

const CLIENT: &str = "lichenthrope_client";
const CRATES: &[&str] = &[
    "libm",
    "lichenthrope_physics",
    "lichenthrope_language",
    "lichenthrope_game",
    CLIENT,
];

fn run(command: &mut Command) -> Result<()> {
    let status = command.status()?;
    if !status.success() {
        return Err(format!("{:?} failed with {status}", command.get_program()).into());
    }
    Ok(())
}

fn output(command: &mut Command) -> Result<String> {
    let result = command.stderr(std::process::Stdio::inherit()).output()?;
    if !result.status.success() {
        return Err(format!("{:?} failed with {}", command.get_program(), result.status).into());
    }
    Ok(String::from_utf8(result.stdout)?)
}

#[cfg(unix)]
fn dispatch() -> Result<()> {
    use std::{env, path::Path};
    let mut args = env::args_os();
    let program = args.next().ok_or("missing invocation path")?;
    let exe = Path::new(&program);
    match exe.file_name().and_then(|s| s.to_str()) {
        Some("compiler") => driver::compiler(exe.parent().unwrap(), args.collect()),
        Some("numeric-link") => driver::linker(exe.parent().unwrap(), args.collect()),
        _ => build::execute(args),
    }
}

fn main() -> std::process::ExitCode {
    #[cfg(unix)]
    if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        return match dispatch() {
            Ok(()) => std::process::ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("arithmetic reference: {e}");
                std::process::ExitCode::FAILURE
            }
        };
    }
    eprintln!("The arithmetic reference tool requires Linux x86-64.");
    std::process::ExitCode::FAILURE
}
