"""Game units with no remaining native object or adapter in the final link."""
from hashlib import sha256
from pathlib import Path
import re
import subprocess
import audio_units
import wire_units
import script_units
import foundation_units
import message_units
import presentation_units

# The export names live beside the Rust definitions. Before dropping a C++
# object, verify its source AND the ABI of every externally visible symbol.
UNITS = {
    **audio_units.UNITS,
    **wire_units.UNITS,
    **script_units.UNITS,
    **foundation_units.UNITS,
    **message_units.UNITS,
    **presentation_units.UNITS,
    "arena_memory": {
        "Memory/bitarray": "0816fc1ef17d36b34f722681de0f099de6e0ed58ba717c78648f3d7feaf53db1",
        "Memory/blockallocation": "76faebfa69ec8b6fc9516afba4d5093110739c78730bcf99b29b77a58a35e60e",
        "Memory/stack_allocator": "2f4b6713a3034b8f61ae556d062f4e3fffee1542faeff000922fece44cf180e1",
    },
    "audio": {
        "Sound/buffer_segment": "94de95bb96b92f2f60f385b777b399b4dbb381d746fdbe0db993b2c3db6630a8",
        "Sound/high_res_buffer_segment": "3a291ff092245f559f1d0f5cde4e993b14efa1e8765b76c4fd4c03d34558d11c",
        "Sound/AudioFilters/limiter_audio_filter": "df9b94a45000902507a559254595a0106fe37cedd26e4a30cf9f36df80ee1d63",
        "Sound/AudioFilters/transition_mixer": "f8c6e365b21bdda22961afacc21abde3765a8c8d4e652eb8340195588384b207",
    },
    "nav_chunks": {"AI/chunky_tri_mesh": "48e668d9e90ce133df6942979bd0635c3a30073efb66a3b8fae818ddfa744d92"},
    "engine_math": {
        "Physics/physics": "b176ce3e407b361c6acf03637c0cb9f5ec65cab137d3bdbe2caa8d8a75f520ef",
        "Math/enginemath": "40baae1d86ecbd842c97eac0d95b7feb0a57eda25d978f43b4d12320202c962e",
        "Math/vec2math": "21f5dba01f3d5310d06c6b2aca171892ef8530a0948e81b7042c289944c593f8",
        "Math/vec3math": "d41647e7a5830c8a1b66348d7b2184f8f2c33719c8985a3083e564ba9a9a2863",
        "Math/vec4math": "6b56e2b7cfe9c91a255a5c48bc01ca2fcc82520ade56f3053c534c26b1e6a9b6",
    },
    "flags": {
        "Utility/serialize": "b067ce81be93be004859215955a08ab94113486492b0fe17b5e92eb20cf2d303",
    },
    "pcg": {
        "Utility/pcg_basic": "11de91b3b20ce47ccb0e92a8654e3e0da9796cfaf0bf8871f9199d3835cc2bc6",
        "Threading/rand": "155079557dee0e02da09771d8f872ed37ed3395746f5d2a663eeabd635dc16a1",
    },
}


def translated(root, objects, watch):
    result = {}
    for module, entries in UNITS.items():
        base = Path(__file__).resolve().parents[1]
        directory = (base / "game/src/online/message/wire"
                     if module == "messages" or module.endswith("_messages") else base / "src")
        path = directory / (module + ".rs")
        watch(path)
        code = path.read_text()
        exported = set(re.findall(r'export_name\s*=\s*"([^"]+)"', code))
        exported.update(re.findall(r'unsafe\(no_mangle\)\]\s*extern "C" fn (\w+)', code))
        reference = set()
        for name, digest in entries.items():
            unit = f"Source/{name}.cpp"
            if sha256((root / unit).read_bytes()).hexdigest() != digest:
                raise ValueError(f"Reconcile {unit} with {path}")
            obj, = [o for o in objects if o.endswith("/" + unit + ".o")]
            symbols = subprocess.check_output(["nm", "-g", "--defined-only", obj], text=True)
            reference.update(row.split()[-1] for row in symbols.splitlines()
                             if len(row.split()) == 3 and row.split()[-2] in "TDBR")
            result[obj] = path.name
        if module == "jobs":
            # All Jobs functions are exported by Rust. InJob() is inlined
            # in legacy callers and still reads the native TLS data symbol.
            abi, = [o for o in objects if Path(o).name == "jobs_abi.o"]
            symbols = subprocess.check_output(["nm", "-g", "--defined-only", abi], text=True)
            exported.update(row.split()[-1] for row in symbols.splitlines()
                            if len(row.split()) == 3 and row.split()[-2] == "B")
        if exported != reference:
            raise ValueError(f"Review ABI of {path}: {sorted(exported ^ reference)}")
    return result
