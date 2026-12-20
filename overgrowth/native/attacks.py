from pathlib import Path
from hashlib import sha256

SOURCE = "Source/Asset/Asset/attacks.cpp"

def patch(source):
    if sha256(source.encode()).hexdigest() != "a8182ba8850a3ca44f1bd93ece9cf58311c3f2e15d1a9726ef3869349772c945":
        raise ValueError("Reconcile attacks with assets.rs")
    return (source[:source.index("int Attack::Load(")] +
            Path(__file__).with_suffix(".inc").read_text() +
            source[source.index("const char* Attack::GetLoadErrorString"):])
