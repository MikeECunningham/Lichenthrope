"""Keep ownership of std::string and singleton initialization in the C++ ABI."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Utility/binn_util.cpp"
_UPSTREAM = "7f8d4e714bcf57764852ca58af488af7d565565959ba3c258992ce21b1ac2d81"


def patch(source):
    if sha256(source.encode()).hexdigest() != _UPSTREAM:
        raise ValueError(f"{SOURCE} changed, review messages.rs")
    return source + "\n" + Path(__file__).with_suffix(".inc").read_text()
