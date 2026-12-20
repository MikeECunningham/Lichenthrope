"""Exercise original Vulkan record functions against the game crate's codec."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
SOURCE = Path(os.getenv("OVERDONE_SOURCE", ROOT.parent / "overgrowth-online")).resolve()


def extract(text, first, end="\n};"):
    start = text.index(first)
    stop = text.index(end, start)
    return text[start:stop + len(end)] + "\n"


def main():
    vk = SOURCE / "Source/Graphics/Vulkan"
    header = (vk / "vk_draw.h").read_text()
    impl = (vk / "vk_draw.cpp").read_text()
    with tempfile.TemporaryDirectory() as directory:
        work = Path(directory)
        (work / "pipeline.inc").write_text(
            extract(header, "struct VertexAttrib {") +
            extract(header, "struct VertexInput {") +
            extract(impl, "struct Key {") +
            extract(impl, "uint64_t Fnv(", "\n}") +
            impl[impl.index("uint64_t VertexHash("):impl.index("void LoadRecordFile(")])
        lib = work / "records.a"
        binary = work / "compare"
        subprocess.run(["rustc", "--edition=2024", "-O", "--crate-type=staticlib",
                        HERE / "pipelines.rs", "-o", lib], check=True)
        subprocess.run([os.environ.get("CXX", "c++"), "-O2", "-std=c++17", "-I", work,
                        HERE / "pipelines.cpp", lib, "-lm", "-ldl", "-pthread", "-o", binary],
                       check=True)
        subprocess.run([binary, *sys.argv[1:]], check=True)


if __name__ == "__main__":
    main()
