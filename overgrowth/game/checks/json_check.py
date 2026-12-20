"""Check the game JSON interface and exact serialized bytes with both backends."""
import os
import subprocess
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
SOURCE = Path(os.getenv("OVERDONE_SOURCE", ROOT.parent / "overgrowth-online")).resolve() / "Source"


def main():
    with tempfile.TemporaryDirectory() as directory:
        out = Path(directory)
        archive = out / "libjson.a"
        subprocess.run(["rustc", "--edition=2024", "-O", "--crate-type=staticlib",
                        HERE / "json.rs", "-o", archive], check=True)
        for variant in ("original", "rust"):
            exe = out / variant
            link = (["-DREFERENCE", SOURCE / "JSON/jsoncpp.cpp"] if variant == "original"
                    else [archive, "-lpthread", "-lm", "-ldl"])
            subprocess.run([os.getenv("CXX", "c++"), "-std=c++17", "-O2",
                            "-fno-strict-aliasing", "-I", SOURCE,
                            HERE / "json.cpp", *link, "-o", exe], check=True)
            result = subprocess.check_output([exe], timeout=50).splitlines()
            if variant == "original":
                expected = result
            else:
                for n, (a,b) in enumerate(zip(expected,result)):
                    if a != b:
                        pos = next((i for i, (x,y) in enumerate(zip(a,b)) if x!=y), min(len(a),len(b)))
                        s = slice(max(0,pos-60),pos+60)
                        raise SystemExit(f"JSON difference on line {n+1}, byte {pos}\n{a[s]!r}\n{b[s]!r}")
                if len(expected)!=len(result):
                    raise SystemExit(f"JSON output lengths differ {len(expected)} vs {len(result)}")
        print(f"Matched {len(result)} observations from the original JSON implementation")


if __name__ == "__main__":
    main()
