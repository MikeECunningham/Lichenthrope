"""Bridge the mod loader and Steam persona to the Rust browser and wire policy."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Online/online_utility.cpp"
_UPSTREAM = "741921df7ef362c9f20c4d5f4db00914f414bd5db0e5725104a1c231e32a0efb"


def patch(source: str) -> str:
    if sha256(source.encode()).hexdigest() != _UPSTREAM:
        raise ValueError(f"{SOURCE} changed, review the online identity before building")
    names = source[source.index("std::string OnlineUtility::GetDefaultPlayerName"):source.index("// Overgrowth Online: the stock")]
    versions = source[source.index("std::string OnlineUtility::GetOvergrowthOnlineVersion"):source.index("std::string OnlineUtility::GetActiveModsDigest")]
    return source[:source.index("using std::stringstream;")] + names + versions + Path(__file__).with_suffix(".inc").read_text()
