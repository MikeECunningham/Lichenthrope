"""Read-only differential test for the installed Wavefront assets."""
import os
from pathlib import Path
import shlex
import subprocess

HERE = Path(__file__).resolve().parent.parent
ROOT = Path(os.environ.get("OVERDONE_SOURCE", HERE.parent.parent / "overgrowth-online")).resolve()
DATA = Path(os.environ.get("OVERGROWTH_DATA", Path.home() / ".local/share/Steam/steamapps/common/Overgrowth/Data"))
OUT = HERE.parent / "target" / "obj-check"


def main():
    data = DATA if DATA.name == "Data" else DATA / "Data"
    files = sorted(os.fsencode(f) for f in data.rglob("*")
                   if f.suffix.lower() in (".obj", ".obj_uv2") and f.is_file())
    if not files:
        raise SystemExit(f"No OBJ files under {data}")
    OUT.mkdir(parents=True, exist_ok=True)
    source = (ROOT / "Source/Graphics/model.cpp").read_text()
    start = source.index("struct ObjFileStats {")
    end = source.index("void Model::SaveObj(", start)
    (OUT / "model_reader.inc").write_text(source[start:end])
    subprocess.run(["rustc", "--edition=2024", "--crate-type=staticlib", "-O", "-C", "panic=abort",
                    HERE / "tests/fixtures/obj_trace.rs", "-o", OUT / "obj.a"], check=True)
    cxx = shlex.split(os.environ.get("CXX", "c++"))
    subprocess.run([*cxx, "-std=c++17", "-O2", "-I", OUT,
                    HERE / "tests/obj_trace.cpp", OUT / "obj.a", "-lm", "-ldl", "-lpthread",
                    "-o", OUT / "compare"], check=True)
    subprocess.run([OUT / "compare"], input=b"\0".join(files) + b"\0", check=True)


if __name__ == "__main__":
    main()
