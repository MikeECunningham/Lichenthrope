"""Compare every translated easing with the unchanged Overdone implementation."""
from pathlib import Path
import os
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = Path(os.environ.get("OVERDONE_SOURCE", HERE.parents[3] / "overgrowth-online")).resolve()


def main():
    source = ROOT / "Source"
    with tempfile.TemporaryDirectory() as folder:
        output = Path(folder)
        lib = output / "libcurve.a"
        exe = output / "check"
        src = HERE.parent / "src"
        tween = src / "gui/imui/im_tween"
        modules = (f'#![allow(dead_code,unused_imports,unused_macros)]\n'
                   f'type Ptr = *mut u8;\n'
                   f'#[path="{src / "class.rs"}"] mod class;\n'
                   f'#[path="{tween / "curve.rs"}"] mod curve;\n'
                   f'#[path="{tween / "instances.rs"}"] mod instances;\n')
        subprocess.run(["rustc", "--edition=2024", "--crate-type=staticlib", "-O", "-", "-o", lib],
                       input=modules, text=True, check=True)
        subprocess.run([os.environ.get("CXX", "c++"), "-O2", "-std=c++14", "-ffp-contract=off",
                        "-I", source, "-I", source / "GUI/IMUI", "-I", source / "Math",
                        HERE / "tween.cpp", source / "GUI/IMUI/im_tween.cpp",
                        HERE.parent / "abi/gui_imui_im_tween.cpp",
                        lib, "-lm", "-ldl", "-pthread", "-o", exe], check=True)
        subprocess.run([exe], check=True)


if __name__ == "__main__":
    main()
