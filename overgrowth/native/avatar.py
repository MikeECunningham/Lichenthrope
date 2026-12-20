from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Game/avatar_control_manager.cpp"


def patch(source):
    if sha256(source.encode()).hexdigest() != "a5d60eb4faf32aca9427fe957d1b26c8df91ae57f9f3a3afbc54ac463bd6b884":
        raise ValueError("Review the avatar assignment rules against upstream changes")
    return (source[:source.index("std::vector<Possession> AvatarControlManager::GeneratePossessionList()")] +
            Path(__file__).with_suffix(".inc").read_text())
