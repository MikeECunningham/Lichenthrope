"""Bind scriptable_campaign to the Rust lifecycle and the native AngelScript API."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Game/scriptablecampaign.cpp"
_UPSTREAM = "223573652d0717a245d7b669d8255cf5989b68b97661f06c2a7841b071536570"


def patch(source: str) -> str:
    if sha256(source.encode()).hexdigest() != _UPSTREAM:
        raise ValueError(f"{SOURCE} changed, review the campaign port before building")
    includes = source[:source.index("ScriptableCampaign::ScriptableCampaign()")]
    send = source[source.index("static void ASSendLevelMessage"):source.index("void ScriptableCampaign::Initialize")]
    return includes + send + Path(__file__).with_suffix(".inc").read_text()
