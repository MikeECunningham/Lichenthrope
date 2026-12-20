"""Compare the shipping Rust texture ownership code with Overdone."""
import os
from pathlib import Path
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
SOURCE = Path(os.getenv("OVERDONE_SOURCE", HERE.parents[3] / "overgrowth-online")) / "Source/Graphics"


def main():
    header = (SOURCE / "textureref.h").read_text()
    impl = (SOURCE / "textureref.cpp").read_text()
    graphics = (SOURCE / "graphics.h").read_text()
    start = graphics.index("struct RenderTarget {")
    state = graphics.index("struct RenderTargetState {")
    actual = "\n".join([
        header[header.index("class TextureRef {"):],
        impl[impl.index("void TextureRef::clear()"):],
        graphics[start:graphics.index("\n};", start) + 3],
        graphics[state:graphics.index("\n    };", state) + 7],
    ])
    with tempfile.TemporaryDirectory() as directory:
        dst = Path(directory)
        (dst / "upstream.h").write_text(actual)
        library = dst / "libtargets.a"
        binary = dst / "check"
        subprocess.run(["rustc", "--edition=2024", "-O", "--crate-type=staticlib",
                        HERE / "targets.rs", "-o", library], check=True)
        subprocess.run([os.environ.get("CXX", "c++"), "-std=c++14", "-O2", "-I", dst,
                        HERE / "targets.cpp", library, "-lm", "-ldl", "-pthread", "-o", binary],
                       check=True)
        subprocess.run([binary], check=True)


if __name__ == "__main__":
    main()
