"""Bind the transport-owned actor map and retain typed package decoders."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Online/online_client_connection_manager.cpp"
_UPSTREAM = "d0b4a1ffe6398e2a4c50d544d348c2647d93cfd0592a425db81cb6176b75ed29"


def patch(source: str) -> str:
    if sha256(source.encode()).hexdigest() != _UPSTREAM:
        raise ValueError(f"{SOURCE} changed, review pending connection handling before building")
    prefix=source[:source.index("void ClientConnectionManager::Update(")]
    packages=source[source.index("void ClientConnectionManager::ApplyPackage("):]
    return prefix + Path(__file__).with_suffix(".inc").read_text() + packages
