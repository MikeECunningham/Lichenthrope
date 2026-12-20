"""Native reference fixture for Rust keyboard and controller naming."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/UserInput/keyTranslator.cpp"
_DIGEST = "d9c416b4bf80c0b2c2cc9e36af3485c2b170acb03d182ae55eb6b41b7319f2f9"


def patch(source):
    if sha256(source.encode()).hexdigest() != _DIGEST:
        raise ValueError("Review keymap.rs and SDL input aliases")
    return (source[:source.index('#include <UserInput/keyboard.h>')] +
            '#include <SDL.h>\n#include <cstddef>\n' +
            Path(__file__).with_suffix(".inc").read_text())
