"""Exercise Rust-owned CRN parameters against the real SDK, without a GPU."""
import os
from pathlib import Path
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
SOURCE = Path(os.getenv("OVERDONE_SOURCE", ROOT.parent / "overgrowth-online")).resolve()
DEFAULT = ROOT / "target/lich-sdk"
BUILD = Path(os.getenv("OVERDONE_BUILD", DEFAULT if (DEFAULT / "CMakeCache.txt").is_file()
                       else SOURCE / "Build")).resolve()


def main():
    lib = BUILD / "crnlib/libcrnlib.a"
    if not lib.is_file():
        raise SystemExit(f"Build the codec in {BUILD} first")
    path = HERE.parent / "src/images/crunch/parameters.rs"
    code = f'type Ptr = *mut u8;\n#[path="{path}"] mod params;\n'
    for function, name in (("mips", "init_generate_mipmap_params"), ("pack", "init_pack_params"),
                           ("comp", "init_crn_comp_params"), ("image", "init_image"),
                           ("drop_image", "drop_image")):
        code += (f'#[unsafe(no_mangle)] unsafe extern "C" fn rust_{function}(p:Ptr) {{'
                 f'unsafe{{params::{name}(p)}}}}\n')
    code += """#[unsafe(no_mangle)] unsafe extern "C" fn rust_stream(p:Ptr,data:Ptr,len:u32) {
        unsafe { params::init_buffer_stream(p,data,len) }
    }"""
    sdk = SOURCE / "Libraries/crunch-r319"
    with tempfile.TemporaryDirectory() as folder:
        out = Path(folder)
        rust = out / "libinputs.a"
        subprocess.run(["rustc", "--edition=2024", "--crate-type=staticlib", "-O", "-", "-o", rust],
                       input=code, text=True, check=True)
        check = out / "crunch"
        subprocess.run([os.getenv("CXX", "c++"), "-std=c++14", "-O2", "-I", SOURCE / "Source",
                        "-isystem", sdk / "crnlib", "-isystem", sdk / "inc", HERE / "crunch.cpp",
                        rust, lib, "-ldl", "-pthread", "-lm", "-o", check], check=True)
        subprocess.run([check], check=True)


if __name__ == "__main__":
    main()
