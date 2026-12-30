"""Build isolated C++ callers with the same objects and flags as the game.

The entry point is replaced at link time. The fixture never starts SDL,
listens on a socket, opens a window or reads a player profile.
"""
from pathlib import Path
import os
import re
import shlex
import subprocess
if __package__:
    from .check_crates import libraries, links
else:
    from check_crates import libraries, links

HERE = Path(__file__).resolve().parents[1]
ROOT = Path(os.environ.get("OVERDONE_SOURCE", HERE.parents[1]/"overgrowth-online")).resolve()
BUILD = Path(os.environ.get("OVERDONE_BUILD", ROOT/"Build")).resolve()
TARGET = BUILD/"CMakeFiles/Overgrowth.dir"


def packet_wrappers():
    """Bind only the Rust trace's C++ callers to its packet handles."""
    return ["-Wl,--wrap=binn_" + name for name in (
        "object", "list", "free", "count", "ptr", "size", "object_set", "list_add",
        "object_get", "list_get")]


def fixture_deps(*names):
    """Use Cargo's active dependency graph, including transitive crates.
    Old hashed artifacts may coexist after a profile or feature change.
    """
    packages = {"zstd_native": "zstd-native"}
    deps = links(libraries("lichenthrope-storage"), "lichenthrope_storage")
    for name in names:
        deps.extend(links(libraries(packages.get(name, name)), name))
    return deps


def packet_interfaces():
    """Adapt native comparison callers to the same typed methods as the game."""
    module = HERE / "game/src/online/message"
    codec = (module / "handler/codec.rs").read_text()
    packets = re.findall(r"packet!\(\s*\d+,\s*(\w+)::(\w+),", codec)
    if len(set(packets)) != 60:
        raise ValueError("Check the typed message table and the four custom packet codecs")
    methods = [f'compare_packet!("{len(ty)}{ty}", {sub}, {ty});' for sub, ty in packets]
    return f"""
#[path="{HERE}/tests/support/receivers.rs"] mod receivers;
pub use receivers::main;
pub mod online {{
    pub use super::receivers::{{online, online_utility}};
    pub mod message {{
        #[path="{module}/handler/payload.rs"] mod handler;
        include!("{HERE}/src/transport.rs");
        include!("{HERE}/tests/support/methods.rs");
        #[path="{HERE}/tests/support/constructors.rs"] mod constructors;
        {" ".join(methods)}
    }}
}}
"""


def game_interfaces(with_paths=False, packets=False):
    """Use the shipping types without importing a second full engine."""
    game = HERE / "game/src"
    modules = ('extern crate self as lichenthrope_game;\n'
               f'#[path="{game}/online/message/kind.rs"] mod kind;\n'
               'pub use kind::PacketKind;\n'
               f'#[path="{game}/mod_validity.rs"] mod mod_validity;\n'
               'pub use mod_validity::ModValidity;\n'
               f'#[path="{game}/text/buffer.rs"] mod text;\n'
               'pub use text::Buffer as EngineText;\n'
               f'#[path="{HERE}/tests/support/streams.rs"] pub mod stream;\n')
    # Exercise the exact Rust packet and host array owners in both the
    # small ABI comparisons and the game. No native vector adapter here.
    modules += ("type Ptr = *mut u8; const NULL: Ptr = std::ptr::null_mut();\n"
                "#[allow(unused_imports,unused_macros,dead_code)] mod view {\n"
                "use crate::Ptr; unsafe fn cursor(it: Ptr) -> Ptr { unsafe { it.cast::<Ptr>().read() } }\n")
    modules += f'#[path="{game}/view/contiguous.rs"] mod contiguous; use contiguous::Elements;\n'
    for module in ["element","owners","tree","deque","vector","iter","buffers"]:
        modules += f'#[path="{game}/view/{module}.rs"] pub(crate) mod {module};\n'
    modules += "}\n"
    if packets:
        modules += packet_interfaces()
    if with_paths:
        # Only the foundation comparison replaces Internal/path.cpp.
        modules += (f'#[path="{game}/internal/path/record.rs"] mod asset_path;\n'
                    'pub use asset_path::AssetPath;\n'
                    'extern crate self as lichenthrope_platform;\n'
                    f'#[path="{HERE}/platform/src/clock.rs"] mod clock; pub use clock::{{nanos, ticks}};\n'
                    f'#[path="{game}/internal/asset_io.rs"] mod asset_io;\n'
                    f'include!("{HERE}/tests/support/foundation.rs");\n')
    return modules


def reference_cxx():
    """Flags for isolated API callers compiled against the reference headers."""
    cpp = shlex.split(os.getenv("CXX", "c++"))
    for line in (TARGET / "flags.make").read_text().splitlines():
        if line.startswith(("CXX_INCLUDES =", "CXX_DEFINES =")):
            cpp.extend(shlex.split(line.partition("=")[2]))
    cpp.extend(["-std=c++17", "-O2", "-ffunction-sections", "-fdata-sections",
                "-fno-access-control", "-ffp-contract=off", "-fno-strict-aliasing",
                "-Wno-invalid-offsetof", "-iquote", HERE / "game/abi", "-UNDEBUG"])
    return cpp


def build_args():
    cmd = shlex.split((TARGET/"link.txt").read_text())
    cmd = [a for a in cmd if not a.startswith("-Wl,--dependency-file=")]
    opts = []
    for line in (TARGET/"flags.make").read_text().splitlines():
        key, _, value = line.partition(" = ")
        if key in ("CXX_DEFINES", "CXX_INCLUDES", "CXX_FLAGS"):
            opts.extend(shlex.split(value))
    return cmd,opts


def compare(suite, units, *, extra=(), modules=(), sources=(), args=(), sanitize=False, nested=(), wrap=(), isolated=()):
    out = HERE.parent / "target" / f"{suite}-check"
    out.mkdir(parents=True,exist_ok=True)
    command, flags = build_args()
    def compile_object(src, name, *options):
        output = out / f"{name}.o"
        extra_flags = ["-fsanitize=address,undefined","-fno-sanitize-recover=all"] if sanitize else []
        subprocess.run([command[0],*flags,"-g0","-UNDEBUG","-Wno-stringop-truncation",
                        *extra_flags,*options,"-c",src,"-o",output],cwd=BUILD,check=True)
        return output

    caller = compile_object(HERE/"tests"/f"{suite}_trace.cpp","fixture")
    helpers = [compile_object(HERE/"native"/f"{src}.cpp",src) for src in sources]
    if "sound_abi" in sources:
        helpers.append(compile_object(HERE/"tests/sound_abi.cpp", "reference_sound_abi"))
    if "param_message_abi" in sources:
        helpers.append(compile_object(HERE/"tests/param_message_abi.cpp", "reference_param_message_abi"))
    if "edit_message_abi" in sources:
        helpers.append(compile_object(HERE/"tests/edit_message_abi.cpp", "reference_edit_message_abi"))
    if "data_message_abi" in sources:
        helpers.append(compile_object(HERE/"tests/data_message_abi.cpp", "reference_data_message_abi"))
    if "object_message_abi" in sources:
        helpers.append(compile_object(HERE/"tests/object_message_abi.cpp", "reference_object_message_abi"))
    if "attack_abi" in sources:
        helpers.append(compile_object(HERE/"tests/attack_abi.cpp", "reference_attack_abi"))
    if "host_abi" in sources:
        helpers.append(compile_object(HERE/"tests/host_abi.cpp", "reference_host_abi"))
    if "membership_abi" in sources:
        helpers.append(compile_object(HERE/"tests/admission.cpp", "admission"))
    if "session_abi" in sources:
        # Packet fixtures run without the game crate that owns outbound delivery.
        helpers.append(compile_object(HERE/"tests/session_sender.cpp", "session_sender"))
    rs=out/"lib.rs"
    # Standalone fixtures have no live replay timeline. Keep rand() on
    # the reference path, including the original stagger for script ticks.
    context = ""
    if "random" in modules:
        context += f'include!("{HERE}/tests/support/random.rs");\n'
        modules = [item for item in modules if item != "random"]
        extra = [*extra, *links(libraries("getrandom@0.3.4"), "getrandom")]
    if "host_abi" in sources:
        packets = "transport" in modules
        context += game_interfaces("host_files" in units, packets)
        deps = ("serde_json", "zstd_native", "bytemuck") if packets else ()
        extra = [*extra, *fixture_deps(*deps)]
    if "registry" in units:
        context += f'#[path="{HERE}/game/src/asset/kinds.rs"] mod asset_kinds;\n'
    if "playback" in units:
        context += f'include!("{HERE}/tests/support/audio_host.rs");\n'
    # Only the standalone drivers need the C++ symbol adapters.
    drivers = {name: HERE / "tests/support" / filename for name, filename in (
        ("host_abi", "host_abi.rs"), ("attack_script", "attack.rs"), ("mod_identity", "mod_identity.rs")
    )}
    for name in [*modules, *units]:
        if name not in nested and name != "transport":
            path = drivers.get(name, HERE / "src" / f"{name}.rs")
            context += f'#[path="{path}"] mod {name};\n'
    rs.write_text("#![allow(dead_code)]\n" + context)
    lib=out/f"{suite}.a"
    subprocess.run(["rustc","--edition=2024","--crate-type=staticlib","-Cpanic=abort",
                    "-O",rs,"-o",lib,*extra],check=True)
    results=[]
    for kind in ("native","rust"):
        cmd = command.copy()
        if kind=="native":
            # LTO can inline a method before the linker sees --wrap. Isolate
            # only the translation units that call fixture-provided methods.
            for name in isolated:
                obj, = [p for p in cmd if p.endswith(f"/Source/{name}.cpp.o")]
                cmd[cmd.index(obj)] = compile_object(ROOT / "Source" / f"{name}.cpp",
                                                     Path(name).name, "-fno-lto")
        if kind=="rust":
            for paths in units.values():
                for name in paths:
                    obj,=[a for a in cmd if a.endswith(f"/Source/{name}.cpp.o")]
                    cmd.remove(obj)
        exe=out/kind
        cmd[cmd.index("-o")+1] = str(exe)
        cmd[1:1] = ["-Wl,--wrap=main","-s",str(caller),*(f"-Wl,--wrap={s}" for s in wrap)]
        if nested:
            cmd[1:1] = ["-Wl,--gc-sections","-Wl,--no-export-dynamic"]
        if sanitize:
            cmd[1:1]=["-fsanitize=address,undefined"]
        if kind=="rust":
            if "transport" in modules:
                cmd[1:1] = packet_wrappers()
            cmd[cmd.index("-o"):cmd.index("-o")]=[*helpers,"-Wl,--whole-archive",lib,"-Wl,--no-whole-archive"]
        result=subprocess.run(cmd,cwd=BUILD,capture_output=True)
        if result.returncode:
            raise SystemExit(result.stderr.decode(errors="replace")[-3500:])
        work=out/"data"
        work.mkdir(exist_ok=True)
        result=subprocess.run([exe,*args],cwd=work,stdout=subprocess.PIPE,timeout=90,check=True,
            env=dict(os.environ,HOME=str(work),XDG_DATA_HOME=str(work),ASAN_OPTIONS="detect_leaks=0"))
        trace=result.stdout
        if b"\nBEGIN TRACE\n" not in trace:
            raise AssertionError(f"{kind} did not execute the trace fixture")
        trace=trace.split(b"\nBEGIN TRACE\n",1)[1].split(b"\nEND TRACE\n",1)[0]
        (out/f"{kind}.trace").write_bytes(trace)
        results.append(trace)
    original,translated=results
    if not original or original!=translated:
        offset=next((i for i,(x,y) in enumerate(zip(original,translated)) if x!=y),
                    min(len(original),len(translated)))
        raise SystemExit(f"Mismatch at {offset}: {original[offset:offset+60]!r} vs {translated[offset:offset+60]!r}")
    print(f"{suite} matched {len(original):,} bytes across {sum(map(len,units.values()))} translation units.")
