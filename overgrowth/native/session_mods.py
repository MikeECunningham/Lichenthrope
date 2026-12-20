"""Rust-owned mod session state with existing card migration and native providers."""
from pathlib import Path

import session_migration

SOURCE = session_migration.SOURCE


def patch(source: str) -> str:
    source = session_migration.patch(source)
    header = source[:source.index("#include <map>")]
    migrate = source[source.index("struct MigrationBytes"):source.index("void KeepLobbyEdits(")]
    return header + Path(__file__).with_suffix(".inc").read_text() + migrate + "\n} // namespace SessionMods\n"
