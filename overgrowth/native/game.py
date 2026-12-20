"""Keep the platform's RAII setup. Rust owns startup and the game loop."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Main/main.cpp"


def patch(source):
    if sha256(source.encode()).hexdigest() != "0f5a5e58dd0d4298854aee7f8652631f6108b6c924f11008ea85a1c2f8bfda07":
        raise ValueError("Review the new upstream main.cpp against the Linux startup adapter")
    # Retain the original header, native allocation callbacks and globals.
    includes = source[:source.index("static bool debug_output")].replace("#include <tclap/CmdLine.h>", "")
    alloc = source[source.index("Allocation alloc;"):source.index("#if defined PLATFORM_WINDOWS")]
    return includes + alloc + Path(__file__).with_suffix(".inc").read_text() + "\n#endif\n"
