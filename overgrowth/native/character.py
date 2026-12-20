from pathlib import Path
from hashlib import sha256
from engine import enum_from_rust

SOURCE = "Source/Asset/Asset/character.cpp"

def patch(source):
    if sha256(source.encode()).hexdigest() != "f65ff4ecb34110b925d0bedb9cc671946a66d155c2d12edb70fc0a1fa556c59e":
        raise ValueError("Reconcile character with assets.rs")
    return (source[:source.index("int Character::Load(")] +
            enum_from_rust(Path(__file__).with_name("assets.rs"), "CharacterField") +
            Path(__file__).with_suffix(".inc").read_text() +
            source[source.index("const char* Character::GetLoadErrorString"):])
