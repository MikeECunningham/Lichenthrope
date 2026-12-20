//! Reproducible client build information. The wire protocol, Overdone version
//! and content compatibility tags are independent of the local package build.
use std::ffi::c_char;

#[unsafe(no_mangle)]
pub static phoenix_build_id: i32 = -1;
#[unsafe(no_mangle)]
pub static mut phoenix_platform: *const c_char =
    if cfg!(windows) { c"Windows" } else { c"Linux" }.as_ptr();
#[unsafe(no_mangle)]
pub static mut phoenix_arch: *const c_char = c"amd64".as_ptr();
#[unsafe(no_mangle)]
pub static mut phoenix_git_version_string: *const c_char =
    concat!("Lichenthrope-", env!("CARGO_PKG_VERSION"), "\0")
        .as_ptr()
        .cast();
#[unsafe(no_mangle)]
pub static mut phoenix_build_timestamp: *const c_char = c"source build".as_ptr();
