"""Keep Config's public maps, stream handles, and monitor/engine calls native."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Internal/config.cpp"
_UPSTREAM = "c15f3238d45aaad739421bb8a263d2585630cb6fd8db8d0cbc3c95e81d9b287e"


def patch(source: str) -> str:
    if sha256(source.encode()).hexdigest() != _UPSTREAM:
        raise ValueError(f"{SOURCE} changed, review config syntax and presets before building")

    def section(left, right):
        return source[source.index(left):source.index(right)]

    return "".join((
        source[:source.index("// Utility function to trim")],
        section("Config::Config()", "bool Config::Load(std::istream&"),
        Path(__file__).with_suffix(".inc").read_text(),
        section("static void AddResolution(", "Config* Config::GetPresets()"),
        section("void Config::ReloadDynamicSettings()", "class ConfigValCompare"),
        source[source.index("const StringVariant& Config::operator[]"):],
    ))
