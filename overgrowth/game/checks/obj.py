"""Compare exported mesh text with the unmodified Overdone exporter."""
from pathlib import Path
import os
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = Path(os.environ.get("OVERDONE_SOURCE", HERE.parents[3] / "overgrowth-online")).resolve()


def main():
    impl = HERE.parent / "src/utility/waveform_obj_serializer/obj.rs"
    source = ROOT / "Source"
    with tempfile.TemporaryDirectory() as directory:
        output = Path(directory)
        lib = output / "libobj.a"
        runner = output / "check"
        module = f'#[path="{impl}"] mod obj;\n' + """
use std::{fs::File, io::BufWriter, slice};
#[unsafe(no_mangle)]
unsafe extern "C" fn write_mesh(v:*const f32,n:usize,f:*const u32,m:usize) {
    let out = BufWriter::new(File::create("port.obj").unwrap());
    unsafe { obj::write_mesh(out,slice::from_raw_parts(v,n),slice::from_raw_parts(f,m)).unwrap() }
}
"""
        subprocess.run(["rustc", "--edition=2024", "--crate-type=staticlib", "-O", "-", "-o", lib],
                       input=module, text=True, check=True)
        subprocess.run([os.environ.get("CXX", "c++"), "-O2", "-std=c++14", "-I", source,
                        HERE / "obj.cpp", source / "Utility/waveform_obj_serializer.cpp",
                        lib, "-lm", "-ldl", "-pthread", "-o", runner], check=True)
        subprocess.run([runner], cwd=output, check=True)
        a, b = [(output / name).read_bytes() for name in ("reference.obj", "port.obj")]
        if a != b:
            for i, (expected, actual) in enumerate(zip(a.splitlines(), b.splitlines()), start=1):
                if expected != actual:
                    raise AssertionError((i, expected, actual))
            raise AssertionError((len(a), len(b)))
        print(f"Compared 32768 vertices and 8192 faces, {len(a)} identical OBJ bytes")


if __name__ == "__main__":
    main()
