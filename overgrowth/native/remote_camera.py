"""Use transport.rs for CameraTransformMessage wire messages."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Online/Message/camera_transform_message.cpp"
_UPSTREAM = "5060d76a9997cb936397c0d026ab23ffec7b301a5258505baaed747cd8acde1f"


def patch(source):
    if sha256(source.encode()).hexdigest() != _UPSTREAM:
        raise ValueError(f"{SOURCE} changed, review transport.rs before building")
    begin = source.index("binn* CameraTransformMessage::Serialize")
    end = source.index("void CameraTransformMessage::Execute", begin)
    return source[:begin] + Path(__file__).with_suffix(".inc").read_text() + "\n" + source[end:]
