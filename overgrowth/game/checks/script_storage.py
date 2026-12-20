"""Compare the in-process recompile codec to Overdone scalar and handle records."""
import os
from pathlib import Path
import subprocess
import tempfile

from geometry import HERE, ROOT, SOURCE


def original(work):
    api = SOURCE / "Scripting/angelscript"
    header = (api / "asmodule.h").read_text()
    unit = (api / "asmodule.cpp").read_text()
    types = header[header.index("enum VarStorageType {"):header.index("class ASModule {")]
    ctor = unit[unit.index("VarStorage::VarStorage()"):unit.index("void ScriptObjectInstance::destroy()")]
    fill = unit[unit.index("    new_var.name = name;", unit.index("void FillVar(")):]
    load = unit[unit.index("    if (vs.type == _vs_bool)", unit.index("void ASModule::LoadVar(")):]
    drop = unit[unit.index("void VarStorage::destroy()"):]
    (work / "snapshot.inc").write_text(
        types + ctor +
        "void save_scalar(VarStorage& new_var, const char* name, int type_id, void* ptr) {\n" +
        fill[:fill.index("        default:")] + "    default: abort(); }}\n" +
        "void restore_scalar(const VarStorage& vs, void* ptr) {\n" +
        load[:load.index("} else if (vs.type == _vs_enum)")] + "} else abort(); }\n" +
        drop[:drop.index("        case _vs_enum:")] + "default: abort(); }}\n")
    sdk = SOURCE.parent / "Projects/angelscript_2_32_0_sdk/angelscript/include"
    subprocess.run([os.environ.get("CXX", "c++"), "-std=c++17", "-O2", "-fPIC", "-shared",
                    "-Wl,-z,defs", "-I", sdk, "-I", work, HERE / "script_storage.cpp",
                    "-o", work / "snapshot.so"], check=True)


def main():
    with tempfile.TemporaryDirectory() as folder:
        work = Path(folder)
        original(work)
        run = subprocess.run(["cargo", "test", "--release", "--locked", "--offline",
                              "-p", "lichenthrope-game", "--lib", "--", "--exact", "--nocapture",
                              "scripting::angelscript::asmodule::saved::tests::compare_records"],
                             cwd=ROOT, env={**os.environ, "LICH_COMPAT_RECORDS": str(work / "snapshot.so")},
                             capture_output=True, text=True)
        if run.returncode or "1 passed" not in run.stdout:
            raise RuntimeError(run.stderr[-2600:] + run.stdout[-1600:])
        print(next(line for line in run.stdout.splitlines() if line.startswith("Compared ")))


if __name__ == "__main__":
    main()
