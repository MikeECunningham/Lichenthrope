"""Use transport.rs for PlayerInputMessage wire messages."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Online/Message/player_input_message.cpp"
_UPSTREAM = "487edf0194dc56e69db6252240ec19c7230a20e567b6f77628b6a5c31311033e"


def patch(source):
    if sha256(source.encode()).hexdigest() != _UPSTREAM:
        raise ValueError(f"{SOURCE} changed, review transport.rs before building")
    begin = source.index("binn* PlayerInputMessage::Serialize")
    end = source.index("void* PlayerInputMessage::Construct", begin)
    return source[:begin] + Path(__file__).with_suffix(".inc").read_text() + "\n" + source[end:]
