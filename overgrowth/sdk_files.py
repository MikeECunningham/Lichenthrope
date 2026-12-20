"""The game-facing subset of a local Overdone checkout.

All copies stay local. A detached SDK contains headers, external library
sources, and the very same tracked overrides that go into the Linux package.
No Steam files, user mods, original game translation units or test executables.
"""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

INDEX = "lichenthrope-sdk.json"
BUILTINS = {"og-online-" + mode for mode in ("ctf", "deathmatch", "survival", "scaling", "progression")}
SHADERS = {".glsl", ".frag", ".vert", ".geom", ".comp", ".tess_ctrl", ".tess_eval"}
ROOT_FILES = {"core_reference_manifest.xml", "defaults.txt", "gamecontrollerdb.txt",
              "overhaul_online.txt", "preload.xml", "shader_preload.xml", "weapon_categories.xml"}
# These are the source dependencies of native/sdk and the C ABI. Do not
# grab entire platform SDKs, program binaries, or upstream sample content.
LIB_SOURCES = {
    "crunch-r319", "glad", "zstd-1.5.0", "freetype-2.12.1",
    "imgui-1.85",
    "SPIRV-Reflect-1.4.350", "volk-1.4.350",
}
LIB_HEADERS = {
    "binn-3.0", "tinyxml",
    "openvr-master", "Vulkan-Headers-1.4.350", "glslang-1.4.350", "vma-3.3.0",
    "nvapi", "glm-0.9.4.2", "tclap", "tut-framework", "utf8", "stb",
    "GameNetworkingSockets-1.4.0", "ovr_sdk_win_1.12.0_public",
}
HEADERS = {".h", ".inl", ".inc", ".hpp", ".ipp", ".hh", ".tcc"}
PREBUILT = {".o", ".obj", ".exe", ".bat", ".chm", ".pdb", ".dll", ".so", ".lib",
            ".a", ".dylib", ".zip", ".gz", ".7z", ".msi", ".class", ".jar"}


def runtime(path):
    if len(path.parts) < 2 or path.parts[0] != "Data":
        return False
    # A tracked editor save or local mod must not become part of an export.
    if len(path.parts) == 2:
        return path.name in ROOT_FILES
    if path.parts[1] == "Scripts":
        return path.suffix == ".as" or path.name in {
            "arena_level_paths.xml", "multi_arena_paths.xml", "CREDIT TO ELEGARO.txt",
            "CREDIT TO HALZOID.txt", "CREDIT TO THOMASON.txt"}
    if path.parts[1] == "GLSL":
        return path.suffix in SHADERS
    if path == Path("Data/Items/heavenly_blade.xml"):
        return True
    if path.parent == Path("Data/Objects/pvp"):
        return path.name in {"planted.xml", "plinth.xml", "ring.xml", "powerup.xml", "zone.xml"}
    if path.parts[1] != "Mods" or path.parts[2] not in BUILTINS:
        return False
    entry = Path(*path.parts[3:])
    mode = path.parts[2].removeprefix("og-online-")
    if entry == Path("mod.xml") or (entry.is_relative_to("Data/Scripts") and entry.suffix == ".as"):
        return True
    if entry.parent == Path("Data/Images"):
        return f"{mode}/{entry.name}" in {
            "ctf/ctf.jpg", "ctf/ctf-marker.png", "deathmatch/deathmatch.jpg",
            "progression/og-online-progression.jpg", "scaling/og-online-scaling.jpg",
            "survival/og-online-survival.jpg", "survival/survival-neutral.png"}
    return (mode == "ctf" and entry.parent == Path("Data/Objects/ctf") and entry.name in {
        "base.xml", "capture.xml", "combined.xml", "pedestal.xml", "pennant.xml", "scoring_ring.xml", "staff.xml"})


def tests(path):
    # Only the tracked Python drivers, hidden SDL test window helper and
    # isolated session mod. No run folders, profiles, logs or executables.
    parts = path.parts
    if len(parts) == 3 and parts[:2] == ("Tools", "ogmp"):
        return (path.suffix == ".py" or
                path.name in {"linux_window_isolation.c", "shader_manifest.txt"})
    return path.as_posix() in {
        "test/mods/session-rules/mod.xml",
        "test/mods/session-rules/Data/Images/session-rules.png",
    }


def dependency(path, *, reference_scripts=False):
    parts = path.parts
    if path.as_posix() in {"LICENSE", "VERSION", "Source/Version/overgrowth_version.h.in",
                          "Libraries/opengl.h"}:
        return True
    if len(parts) < 3 or path.suffix.lower() in PREBUILT:
        return False
    header = path.suffix.lower() in HEADERS
    notice = path.name.lower().startswith(("license", "copying", "notice", "authors", "copyright"))
    if parts[0] == "Source":
        return header
    if parts[0] == "Projects":
        if parts[1] == "bullet3-2.89":
            return notice or (parts[2] == "src" and header)
        if parts[1] == "angelscript_2_32_0_sdk":
            return notice or (parts[2] in {"angelscript", "add_on"} and (header or reference_scripts))
        return parts[1] in {"cmake", "LinuxInclude"}
    if parts[0] != "Libraries":
        return False
    if parts[1] == "Linux":
        return parts[2] == "include"
    if parts[1] == "trex":
        # Accept old indexes and explicit test-oracle snapshots.
        return reference_scripts
    if parts[1] == "recastnavigation":
        return notice or (
            header and parts[2] in {"Recast", "Detour", "DetourCrowd", "DetourTileCache"})
    if parts[1] == "ovr_sdk_win_1.12.0_public" and path.name in {
            "OVR_StereoProjection.cpp", "OVR_CAPI_Util.cpp", "OVR_CAPIShim.c"}:
        return True
    return parts[1] in LIB_SOURCES or (parts[1] in LIB_HEADERS and (header or notice))


def tracked(root, *paths):
    entries = subprocess.check_output(
        ["git", "-C", root, "ls-files", "-z", "--", *paths]).split(b"\0")
    for name in sorted(set(entries) - {b""}):
        yield Path(os.fsdecode(name))


def regular(root, path):
    file = root / path
    if (path.is_absolute() or ".." in path.parts or
            file.resolve(strict=True) != file or not file.is_file()):
        raise ValueError(f"Expected a regular file inside the checkout: {path}")
    return file


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def recorded(source, *, runtime_only=False):
    """Never trust paths supplied by an index, even in a local source tree."""
    manifest = json.loads(regular(source, Path(INDEX)).read_bytes())
    if manifest.get("format") != 1 or not isinstance(manifest.get("files"), dict):
        raise ValueError(f"Unsupported SDK index in {source}")
    for name, checksum in manifest["files"].items():
        path = Path(name)
        # Older snapshots and explicit reference builds can include the
        # source oracle. Normal builds never link that implementation.
        if path.as_posix() != name or not (runtime(path) or tests(path) or
                                            dependency(path, reference_scripts=True)):
            raise ValueError(f"Unexpected SDK file {name}")
        if runtime_only and not runtime(path):
            continue
        if digest(regular(source, path)) != checksum:
            raise ValueError(f"Modified SDK input {path}. Create a fresh snapshot.")
        yield path


def runtime_files(source):
    if (source / INDEX).is_file():
        yield from recorded(source, runtime_only=True)
        return
    for path in tracked(source, "Data"):
        if runtime(path):
            regular(source, path)
            yield path


def snapshot_files(root, *, reference_scripts=False, test_tools=False):
    """Tracked inputs to the detached SDK, shared by export and source audit."""
    inputs = ["Data", "LICENSE", "Libraries", "Projects", "Source", "VERSION"]
    if test_tools:
        inputs.extend(["Tools/ogmp", "test/mods/session-rules"])
    for path in tracked(root, *inputs):
        if runtime(path) or (test_tools and tests(path)) or dependency(path, reference_scripts=reference_scripts):
            yield path


def snapshot(root, dest, *, reference_scripts=False, test_tools=False):
    root = root.resolve(strict=True)
    dest = dest.absolute()
    if os.path.lexists(dest):
        raise FileExistsError(f"Choose an unused snapshot directory. Already exists: {dest}")
    if dest.resolve().is_relative_to(root):
        raise ValueError("Create the snapshot outside the Overdone checkout.")
    dest.parent.mkdir(exist_ok=True, parents=True)
    revision = subprocess.check_output(["git", "-C", root, "rev-parse", "HEAD"], text=True).strip()
    with tempfile.TemporaryDirectory(dir=dest.parent) as tmp:
        data = Path(tmp) / "sdk"
        files = {}
        for path in snapshot_files(root, reference_scripts=reference_scripts, test_tools=test_tools):
            file = regular(root, path)
            target = data / path
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(file, target)
            files[path.as_posix()] = digest(target)
        for name in ("Source/Version/overgrowth_version.h.in", "Data/Scripts/multiplayer_lobby.as",
                     "Libraries/tinyxml/tinyxml.h", "Projects/cmake/OvergrowthGameNetworkingSockets.cmake"):
            if name not in files:
                raise ValueError(f"Incomplete checkout, missing {name}")
        (data / INDEX).write_text(json.dumps(
            {"format": 1, "revision": revision, "files": files}, indent=2) + "\n")
        data.rename(dest)
    print(f"Copied {len(files)} SDK inputs from {revision[:12]} to {dest}", flush=True)
    return dest.resolve(strict=True)
