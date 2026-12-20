"""Run the same actual AngelScript program with the two array add-ons.
The reference source is compiled into the oracle executable only.
"""
import difflib
import os
import itertools
from pathlib import Path
import subprocess
import tempfile

from fixture import staticlib
import sys

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
SOURCE = Path(os.getenv("OVERDONE_SOURCE", ROOT.parent / "overgrowth-online")).resolve()
BUILD = Path(os.getenv("OVERDONE_BUILD", ROOT / "target/lich-sdk")).resolve()
SDK = SOURCE / "Projects/angelscript_2_32_0_sdk/angelscript"
ADDON = SOURCE / "Source/Scripting/angelscript/add_on/scriptarray"
STRINGS = ADDON.parent / "scriptstdstring"
ABI = HERE.parent / "abi"
NATIVE = ROOT / "overgrowth/native"
sys.path.insert(0, str(NATIVE))
import script_vm


def main():
    archives = [BUILD / folder / "libangelscript.a" for folder in ("angelscript", "angelscript_2_32_0_sdk")]
    engine = next((p for p in archives if p.is_file()), None)
    if engine is None:
        raise SystemExit("Run python3 overgrowth/sdk.py --reference-scripts or set OVERDONE_BUILD to an SDK build with libangelscript.a")
    with tempfile.TemporaryDirectory() as directory:
        out = Path(directory)
        rust = staticlib(out, "array")
        # Exercise the production Rust VM too, including optimized SDK
        # bool operators, for which the original call frame is unsafe.
        code = script_vm.context(SOURCE, out, Path.read_text)
        vm = script_vm.standalone_vm(out)
        bridge = out / "vm.o"
        subprocess.run([os.getenv("CXX", "c++"), "-std=c++14", "-O2", "-ffp-contract=off",
                        "-fno-access-control", "-fno-strict-aliasing", "-iquote", code,
                        "-DNDEBUG", "-DANGELSCRIPT_EXPORT", "-D_LIB", "-I", SDK / "include",
                        "-I", out, "-c", NATIVE / "vm_abi.cpp", "-o", bridge], check=True)
        language = script_vm.standalone(code, out, os.getenv("CXX", "c++"))
        results = {}
        for variant in ("reference", "rust", "vm", "combined"):
            test = out / variant
            files = (["-DREFERENCE"] if variant in ("reference", "vm") else [rust])
            if variant in ("vm", "combined"):
                files += ["-Wl,--start-group", vm, *language, "-Wl,--end-group"]
            else:
                files += [engine]
            # Stock x64 2.32 leaves stale bits above Boolean arguments.
            # An optimized Clang build of the unmodified stdstring add-on
            # can crash in AddAssignBoolToString. Use the same GCC oracle
            # with both compilers, and exercise the Rust side with CXX.
            cxx = (os.getenv("REFERENCE_CXX", "g++") if variant == "reference"
                   else os.getenv("CXX", "c++"))
            subprocess.run([cxx, "-O2", "-std=c++17", "-ffp-contract=off",
                            "-fno-strict-aliasing", "-fno-access-control", "-Wno-invalid-offsetof",
                            "-I", ADDON.parent / "debugger", "-I", ADDON.parent / "scripthelper", "-I", ADDON, "-I", STRINGS, "-I", SDK / "include", "-I", ABI, HERE / "array.cpp",
                            *files, "-ldl", "-lm", "-pthread", "-o", test], check=True)
            results[variant] = subprocess.check_output([test], text=True, timeout=60).splitlines()
            if results["reference"] != results[variant]:
                diff = difflib.unified_diff(results["reference"], results[variant], "original", variant, lineterm="")
                raise SystemExit("\n".join(itertools.islice(diff, 20)))
        print(f"Matched {len(results['rust'])} array, string, helper and debugger observations across both VMs and both add-on implementations")


if __name__ == "__main__":
    main()
