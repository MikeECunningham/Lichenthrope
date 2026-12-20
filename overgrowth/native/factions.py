"""Use Rust campaign faction profiles in the live Online session."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Online/campaign_factions.cpp"
_UPSTREAM = "f46af0cea1fb299bc161d00b9ff80d12e18a4586c0a6a3970ad14bd0b3cf3896"


def patch(source: str) -> str:
    if sha256(source.encode()).hexdigest() != _UPSTREAM:
        raise ValueError(f"{SOURCE} changed, review the faction port before building")
    return source[:source.index("struct CampaignFactionState")] + Path(__file__).with_suffix(".inc").read_text()
