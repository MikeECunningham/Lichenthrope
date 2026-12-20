"""Native reference fixture for the Rust key dispatcher."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/UserInput/keycommands.cpp"


def patch(source):
    if sha256(source.encode()).hexdigest() != "f4459c7e97d915aaff1621bd50e08c32fe03fe3ee6483eaa39e84dc43debfac8":
        raise ValueError("Review commands.rs against keycommands.cpp")
    return source[:source.index("static Command commands")] + Path(__file__).with_suffix(".inc").read_text()
