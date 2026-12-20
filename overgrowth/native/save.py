"""Replace the v3 save codec and keep the fork's file and script interfaces."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Game/savefile.cpp"
_UPSTREAM = "af3e3fb24035210f3394152a265257258e03be2c7070e6cc0dec391e147b1c05"


def patch(source: str) -> str:
    if sha256(source.encode()).hexdigest() != _UPSTREAM:
        raise ValueError(f"{SOURCE} changed, review the save port before building")

    def cut(begin, end, code=""):
        nonlocal source
        left = source.index(begin)
        right = source.index(end, left)
        source = source[:left] + code + source[right:]

    cut("bool SaveFile::LoadFromRAM(", "void SaveFile::SetWriteFile(")
    cut("bool SaveFile::WriteToFile(", "bool SaveFile::WriteInPlace(")
    cut("bool SavedLevel::SerializeToRAM(", "void SavedLevel::ClearData(")
    cut("namespace {\n// Read a 128-bit", "SavedLevel &SaveFile::GetSavedLevelDeprecated(",
        "#include <climits>\n" + Path(__file__).with_suffix(".inc").read_text() + "\n")
    source='extern "C" bool lich_timeline_read_only();\n'+source.replace(
        "bool SaveFile::WriteInPlace() {","bool SaveFile::WriteInPlace() {\n    if (lich_timeline_read_only()) return true;")
    # Value-initialize the previously uninitialized opaque digest on new levels.
    return source.replace("SavedLevel new_level;", "SavedLevel new_level{};")
