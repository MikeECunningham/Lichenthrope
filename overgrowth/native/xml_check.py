"""Exercise the Rust node operations against TinyXML with real SDK objects."""
from pathlib import Path
import subprocess
from check_crates import workspace_crate
import tempfile

from game_trace import HERE, ROOT, BUILD, reference_cxx


def main():
    with tempfile.TemporaryDirectory() as folder:
        work = Path(folder)
        lib = work / "xml.a"
        exe = work / "xml"
        subprocess.run(["rustc", *workspace_crate("lichenthrope-storage"),  "--edition=2024", "--crate-type=staticlib", "-O",
                        HERE / "tests/fixtures/xml_trace.rs", "-o", lib], check=True)
        subprocess.run([*reference_cxx(), "-iquote", ROOT / "Source/XML",
                        HERE / "tests/xml_trace.cpp", HERE / "game/abi/xml_xml_helper.cpp",
                        lib, BUILD / "libtinyxml.a", "-Wl,--gc-sections",
                        "-ldl", "-lm", "-lpthread", "-o", exe], check=True)
        subprocess.run([exe], cwd=work, timeout=30, check=True)


if __name__ == "__main__":
    main()
