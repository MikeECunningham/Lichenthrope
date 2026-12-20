"""Check the detached SDK boundary without requiring a graphics context."""
from pathlib import Path
import json
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import sdk_files as sdk
from native.script_vm import CONTRACTS, contracts
from port_inventory import guard_symbols


class RuntimeBoundary(unittest.TestCase):
    def test_compiler_sources_must_be_declared_probes(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for name in CONTRACTS:
                (root / f'{name}.cpp').touch()
            self.assertEqual({p.stem for p in contracts(root)}, CONTRACTS)
            (root / 'extra.cpp').touch()
            with self.assertRaisesRegex(ValueError, 'extra'):
                contracts(root)
            (root / 'extra.cpp').unlink()
            (root / 'module.cpp').unlink()
            with self.assertRaisesRegex(ValueError, 'module'):
                contracts(root)

    def test_exception_guard_allows_only_compiler_unwind_stub(self):
        guard = '0000000000000000 T lich_as_protect\n'
        stub = '0000000000000000 W __clang_call_terminate\n'
        for compiler in [guard, stub + guard]:
            self.assertEqual(guard_symbols(compiler), {'lich_as_protect'})
        for broken in [stub, guard + guard, guard + stub.replace(' W ', ' T '),
                       guard + '00000000000001a0 W asCreateScriptEngine\n']:
            with self.assertRaisesRegex(ValueError, 'support functions'):
                guard_symbols(broken)


class Snapshot(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.workspace = Path(tmp.name).resolve()
        self.root = self.workspace / "checkout"
        self.dest = self.workspace / "snapshot"

    def checkout(self, *, test_tools=False):
        keep = ["LICENSE", "VERSION", "Source/Version/overgrowth_version.h.in",
                "Source/Main/engine.h", "Libraries/binn-3.0/src/binn.h",
                "Projects/cmake/OvergrowthGameNetworkingSockets.cmake",
                "Projects/bullet3-2.89/src/LinearMath/btVector3.h",
                "Libraries/tinyxml/tinyxml.h", "Data/Mods/og-online-survival/mod.xml",
                "Data/Scripts/multiplayer_lobby.as"]
        omit = ["Data/Mods/example/mod.xml", "Libraries/minizip/zip.c", "Source/Math/triangle.c", "Libraries/binn-3.0/src/binn.c",
                "Libraries/murmurhash3/MurmurHash3.cpp", "Libraries/tinyxml/tinyxml.cpp",
                "Source/Main/engine.cpp", "Source/UnitTests/game.cpp",
                "Libraries/Linux/lib64/libopenal.so",
                "Projects/bullet3-2.89/src/LinearMath/btVector3.cpp",
                "Data/Screenshots/private.png", "Data/Models/character.obj"]
        drivers = ["Tools/ogmp/instance.py", "Tools/ogmp/linux_window_isolation.c",
                   "test/mods/session-rules/mod.xml"]
        (keep if test_tools else omit).extend(drivers)
        omit.extend(["Tools/ogmp/__pycache__/instance.pyc", "Tools/ogmp/linux_window_isolation.so",
                     "Tools/ogmp/run/private.py", "test/run/logfile.txt", "test/mods/local/mod.xml"])
        for name in [*keep, *omit, "Data/Scripts/local.as"]:
            path = self.root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(name)
        with patch.object(sdk, "tracked", return_value=map(Path, keep + omit)), \
                patch.object(sdk.subprocess, "check_output", return_value="abcdef\n"):
            sdk.snapshot(self.root, self.dest, test_tools=test_tools)
        return set(map(Path, keep))

    def test_detached_tests_stay_out_of_runtime(self):
        expected = self.checkout(test_tools=True)
        self.assertEqual(set(sdk.recorded(self.dest)), expected)
        self.assertEqual(set(sdk.runtime_files(self.dest)), {p for p in expected if sdk.runtime(p)})
        (self.dest / "Tools/ogmp/instance.py").write_bytes(b"unexpected modification")
        with self.assertRaisesRegex(ValueError, "Modified SDK input"):
            list(sdk.recorded(self.dest))

    def test_retains_only_selected_tracked_inputs(self):
        expected = self.checkout()
        self.assertEqual(set(sdk.recorded(self.dest)), expected)
        self.assertEqual(set(sdk.runtime_files(self.dest)),
                         {p for p in expected if p.parts[0] == "Data"})
        with self.assertRaises(FileExistsError):
            sdk.snapshot(self.root, self.dest)

    def test_modified_files_and_traversal_fail_closed(self):
        self.checkout()
        (self.dest / "Data/Scripts/multiplayer_lobby.as").write_text("changed")
        with self.assertRaisesRegex(ValueError, "Modified SDK"):
            list(sdk.runtime_files(self.dest))
        index = self.dest / sdk.INDEX
        for name in ("Data/Scripts/../../LICENSE", "Source/Main/engine.cpp", "/tmp/outside"):
            with self.subTest(name):
                index.write_text(json.dumps({"format": 1, "files": {name: "invalid"}}))
                with self.assertRaises(ValueError):
                    list(sdk.recorded(self.dest))

    def test_rejects_symlink_even_for_identical_contents(self):
        self.checkout()
        link = self.dest / "Source/Main/engine.h"
        link.unlink()
        link.symlink_to(self.root / "Source/Main/engine.h")
        with self.assertRaisesRegex(ValueError, "regular file"):
            list(sdk.recorded(self.dest))


if __name__ == "__main__":
    unittest.main()
