"""Extract just the IMUI class declarations and reference math from Overdone."""
import os
from pathlib import Path
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
SOURCE = Path(os.getenv("OVERDONE_SOURCE", HERE.parents[2].parent / "overgrowth-online")).resolve() / "Source"


def main():
    ui = SOURCE / "GUI/IMUI"
    support = (ui / "im_support.cpp").read_text()
    text = (ui / "im_text.h").read_text()
    policy = (ui / "im_container.h").read_text()
    init = (ui / "im_container.cpp").read_text()
    # Keep the SDK color parser separate from the Rust exports. The new
    # FontSetup comparison intentionally exercises the original constructor.
    header = support[support.index("int64_t parseInt("):support.index("void IMDisplayError(")]
    header += text[text.index("struct FontSetup {"):text.index("static void FontSetup_ASconstructor_default")]
    header = header.replace("HexColor", "reference_color").replace("parseInt", "reference_parse")
    header += "const float UNDEFINEDSIZE = -1.f;\n"
    header += policy[policy.index("enum ExpansionPolicy {"):policy.index("static void SizePolicy_ASfactory_noparams")]
    header += init[init.index("SizePolicy::SizePolicy()"):init.index("SizePolicy SizePolicy::expand")]
    with tempfile.TemporaryDirectory() as directory:
        tmp = Path(directory)
        (tmp / "reference.h").write_text(header)
        lib = tmp / "libstyle.a"
        binary = tmp / "check"
        subprocess.run(["rustc", "--edition=2024", "-O", "--crate-type=staticlib",
                        HERE / "style.rs", "-o", lib], check=True)
        subprocess.run([os.environ.get("CXX", "c++"), "-O2", "-std=c++14", "-ffp-contract=off",
                        "-fno-fast-math", "-fwrapv", "-I", SOURCE, "-I", tmp, HERE / "style.cpp",
                        lib, "-ldl", "-lm", "-pthread", "-o", binary], check=True)
        subprocess.run([binary], check=True)


if __name__ == "__main__":
    main()
