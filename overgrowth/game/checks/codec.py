"""Compare native and Rust image loading on independent worker threads."""
from pathlib import Path
import os
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
SOURCE = Path(os.getenv("OVERDONE_SOURCE", ROOT.parent / "overgrowth-online")).resolve()


def main():
    with tempfile.TemporaryDirectory() as directory:
        out = Path(directory)
        cpp = SOURCE / "Source/Images/stbimage_wrapper.cpp"
        files = [out / "灰.png", out / "odd_rgb.bmp", out / "pattern.tga", out / "missing.jpg"]
        # The same memory buffers are decoded to both 8-bit RGBA and the
        # native-channel 16-bit format requested by Overgrowth's heightmaps.
        for variant in ("reference", "rust"):
            obj = out / f"{variant}.o"
            subprocess.run([os.getenv("CXX", "c++"), "-std=c++14", "-O2",
                            "-I", SOURCE / "Libraries/stb", "-c",
                            cpp if variant == "reference" else HERE.parent / "abi/images_stbimage_wrapper.cpp",
                            "-o", obj], check=True)
            exe = out / variant
            subprocess.run(["rustc", "--edition=2024", "-O", "--cfg", variant, HERE / "codec.rs",
                            "-C", f"link-arg={obj}", "-lstdc++", "-o", exe], check=True)
            data = subprocess.check_output([exe, *files], timeout=30)
            if variant == "reference":
                expected = data
            elif expected != data:
                raise SystemExit("Concurrent texture or height field decode differed")
        print(f"Matched {len(expected)} decoded image bytes and dimensions with eight workers")


if __name__ == "__main__":
    main()
