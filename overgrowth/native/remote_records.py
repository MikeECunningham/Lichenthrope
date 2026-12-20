"""Use transport.rs for CharacterSnapshots wire messages."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Online/Message/character_snapshots.cpp"
_UPSTREAM = "8d5dbedc7f5b3df49717b8740c407863145acd2b169e4230d2295d8a95b2dc8d"


def patch(source):
    if sha256(source.encode()).hexdigest() != _UPSTREAM:
        raise ValueError(f"{SOURCE} changed, review transport.rs before building")
    begin = source.index("binn* CharacterSnapshots::Serialize")
    end = source.index("void CharacterSnapshots::Execute", begin)
    return source[:begin] + Path(__file__).with_suffix(".inc").read_text() + "\n" + source[end:]
