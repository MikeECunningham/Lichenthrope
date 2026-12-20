"""Run synchronized animation group sampling and cadence through Rust."""
from hashlib import sha256
from pathlib import Path
import re

SOURCE = "Source/Asset/Asset/syncedanimation.cpp"
_UPSTREAM = "5d3a4cc14776eb42953c7d0951722b9bcdfad9c30cfc9aabd7a34274c827c0ee"


def patch(source: str) -> str:
    if sha256(source.encode()).hexdigest() != _UPSTREAM:
        raise ValueError(f"{SOURCE} changed, review synchronized pose sampling before building")
    # All existing method definitions and overloads must survive the splice.
    signatures = re.compile(r"\bSyncedAnimationGroup::\w+\(")
    expected = sorted(signatures.findall(source))
    # Keep XML loading, asset references and event storage in the native manager.
    left = source.index("float SyncedAnimationGroup::GetGroundSpeed(")
    right = source.index("std::vector<NormalizedAnimationEvent> SyncedAnimationGroup::GetEvents(", left)
    source = source[:left] + source[right:]
    left = source.index("int SyncedAnimationGroup::GetActiveID(")
    right = source.index("float SyncedAnimationGroup::AbsoluteTimeFromNormalized(", left)
    source = source[:left] + source[right:]
    left = source.index("PrevNext SyncedAnimationGroup::NearestAnimations(")
    right = source.index("int SyncedAnimationGroup::Load(", left)
    result = source[:left] + Path(__file__).with_suffix(".inc").read_text() + "\n" + source[right:]
    if sorted(signatures.findall(result)) != expected:
        raise ValueError(f"{SOURCE} replacement changed the available animation group methods")
    return result
