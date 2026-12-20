"""Compare game, map and script records with their original declarations."""
import os
from pathlib import Path
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
SOURCE = Path(os.getenv("OVERDONE_SOURCE", HERE.parents[2].parent / "overgrowth-online")).resolve() / "Source"


def main():
    online = (SOURCE / "Online/online_datastructures.h").read_text()
    gl = (SOURCE / "Graphics/graphics.h").read_text()
    header = online[online.index("struct PlayerState {"):]
    header = header[:header.index("\n};") + 3]
    header += "\n" + gl[gl.index("class VertexLayout {"):gl.index("class Graphics {")].replace("private:", "public:")
    entities = (SOURCE / "Game/EntityDescription.h").read_text()
    # The standalone fixture needs only the data declarations. The game
    # build checks these offsets and sizes against the complete headers.
    header += "\n" + entities[entities.index("struct EntityDescriptionField {"):entities.index("    void ReadBool(")] + "};\n"
    header += entities[entities.index("struct EntityDescription;"):entities.index("    void AddPath(")] + "};\n"
    with tempfile.TemporaryDirectory() as directory:
        tmp = Path(directory)
        (tmp / "reference.h").write_text(header)
        lib = tmp / "librecords.a"
        binary = tmp / "check"
        subprocess.run(["rustc", "--edition=2024", "-O", "--crate-type=staticlib",
                        HERE / "records.rs", "-o", lib], check=True)
        subprocess.run([os.environ.get("CXX", "c++"), "-O2", "-std=c++14", "-ffp-contract=off",
                        "-fno-fast-math", "-fwrapv", "-I", SOURCE, "-I", tmp,
                        "-I", SOURCE.parent / "Projects/angelscript_2_32_0_sdk/angelscript/include",
                        HERE / "records.cpp", SOURCE / "JSON/jsoncpp.cpp",
                        lib, "-ldl", "-lm", "-pthread", "-o", binary], check=True)
        subprocess.run([binary], check=True)


if __name__ == "__main__":
    main()
