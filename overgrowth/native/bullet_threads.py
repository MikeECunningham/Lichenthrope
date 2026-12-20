"""Guard C++ calls into the Rust physics layer."""
from pathlib import Path


def guard(source, *functions):
    for signature in functions:
        if source.count(signature) != 1:
            raise ValueError(f"Check physics entry {signature}")
        at = source.index("{", source.index(signature)) + 1
        source = source[:at] + "\n    BulletFpScope fp_scope;" + source[at:]
    return Path(__file__).with_name("fp_scope.inc").read_text() + "\n" + source
