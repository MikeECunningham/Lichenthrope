"""Check the AngelScript SDK declarations used by the Rust compiler and VM."""
import concurrent.futures
import json
import os
from pathlib import Path
import re
import subprocess

PORT = Path(__file__).resolve().parent.parent
LANGUAGE = PORT / "language"


# Contract-only units contain SDK assertions and compiler-checked member
# pointers. They must compile even though they are absent at runtime.
CONTRACTS = frozenset("""bytecode compiler configgroup datatype globalproperty memory
                        outputbuffer parser restore scriptcode scriptnode string thread typeinfo builder objecttype module scriptfunction scriptengine variablescope""".split())


def contracts(root=LANGUAGE / "abi"):
    """Every SDK translation unit is a probe. Never infer link inputs from a glob."""
    present = {p.stem for p in root.glob("*.cpp")}
    if present != CONTRACTS:
        raise ValueError("Unexpected or missing script ABI checks " +
                         ", ".join(sorted(CONTRACTS ^ present)))
    return [root / (name + ".cpp") for name in sorted(CONTRACTS)]


def standalone(source, out, cxx):
    """Build the same language crate and ABI for comparison executables.

    Only tests link a reference SDK. The Rust binary has its own compiler
    and interpreter and resolves every execution path without the archive.
    """
    def compile_binding(file):
        target = out / ("language_" + file.stem + ".o")
        subprocess.run([cxx, "-std=c++14", "-O2", "-ffp-contract=off", "-fno-strict-aliasing",
                        "-fno-access-control", "-w", "-D_LARGEFILE64_SOURCE=1", "-DNDEBUG",
                        "-DANGELSCRIPT_EXPORT", "-D_LIB", "-I", PORT / "game/abi",
                        "-iquote", source, "-I", source.parent / "include",
                        "-c", file, "-o", target], check=True)
        return target

    with concurrent.futures.ThreadPoolExecutor(max_workers=3) as pool:
        checks = pool.map(compile_binding, contracts())
        guard = pool.submit(compile_binding, PORT / "native/exceptions_abi.cpp")
        list(checks)  # surface errors before linking the standalone tests
        return [guard.result()]


def instruction_layout(header):
    # The SDK type and stack fields use words of four bytes, including
    # 64-bit pointers in two words. The final five entries are compiler
    # directives, outside the set of executable instructions.
    kinds = dict(re.findall(r"asBCTYPE_(\w+)\s*=\s*(\d+)",
                            header.partition("enum asEBCType")[2].partition("};")[0]))
    widths = [int(n) for n in re.findall(
        r"^\s*(\d+)\s*,?\s*//", header.partition("const int asBCTypeSize")[2].partition("};")[0], re.M)]
    table = header.partition("const asSBCInfo asBCInfo[256]")[2].partition("};")[0]
    rows = re.findall(r"asBCINFO\((\w+),\s*(\w+),\s*([^)]+)\)|asBCINFO_DUMMY\((\d+)\)", table)
    if len(rows) != 256 or len(widths) != 21 or len(kinds) != len(widths):
        raise SystemExit("Unexpected AngelScript instruction table size")
    stack = {"-AS_PTR_SIZE": -2, "-AS_PTR_SIZE-1": -3, "AS_PTR_SIZE": 2,
             "1+AS_PTR_SIZE": 3, "0xFFFF": 65535, "0": 0, "1": 1, "2": 2}
    descriptors = []
    for i, (name, form, delta, unused) in enumerate(rows):
        if unused:
            if int(unused) != i or not 201 <= i <= 250:
                raise SystemExit("Unexpected reserved instruction in the AngelScript compiler")
            continue
        descriptors.append((i, int(kinds[form.replace("PTR", "QW")]), stack[delta.strip()], name))
    return widths, descriptors


def check_layout(header, rust):
    widths, descriptors = instruction_layout(header)
    declared = rust.partition("const WIDTHS: [u8; 21] = [")[2].partition("];")[0]
    rows = re.findall(r"result\[(\d+)\] = Layout::new\((\d+), (-?\d+)\); // (\w+)", rust)
    actual = [(int(i), int(form), int(delta), name) for i, form, delta, name in rows]
    if actual != descriptors or widths != list(map(int, re.findall(r"\d+", declared))):
        raise SystemExit("Rust compiler and SDK instruction layouts differ")


def check_tokens(source, load):
    header = load(source / "as_tokendef.h")
    body = header.partition("enum eTokenType")[2].partition("};")[0]
    names = re.findall(r"^\s+(tt\w+)\s*(?:,|//|$)", body, flags=re.M)
    entries = re.findall(r'asTokenDef\("([^"]+)"\s*,\s*(tt\w+)\)', header)
    # This is the double-precision build. The SDK declares both spellings
    # for the two compile-time configurations.
    expected = [(word, str(names.index(name))) for word, name in entries
                if (word, name) != ("double", "ttFloat")]
    rust = load(LANGUAGE / "src/as_tokenizer/words.rs")
    actual = re.findall(r'Word::new\(c"([^"]+)", (\d+)\)', rust)
    if not actual or actual != expected or len(names) != 109:
        raise SystemExit("Compiler token numbers or keyword order differ from the SDK")


def context(root, out, load):
    source = root / "Projects/angelscript_2_32_0_sdk/angelscript/source"
    check_tokens(source, load)
    header = load(source.parent / "include/angelscript.h")
    enum = load(Path(__file__).parent.parent / "src/script_vm/opcode.rs")
    expected = re.findall(r"asBC_(\w+)\s*=\s*(\d+)\s*,", header.partition("enum asEBCInstr")[2])
    actual = re.findall(r"^\s*(\w+)\s*=\s*(\d+)\s*,", enum, flags=re.MULTILINE)
    if (expected[:201] != actual or len(actual) != 201 or
            [int(op[1]) for op in actual] != list(range(201)) or
            expected[201] != ("MAXBYTECODE", "201")):
        raise SystemExit("AngelScript compiler and Rust executor opcodes differ")
    check_layout(header, load(PORT / "src/script_vm/forms.rs"))
    text = "// AngelScript 2.32 SDK checks for Lichenthrope. See src/script_vm/LICENSE.\n"
    # Check the very constants used to load SDK fields, in both the standalone
    # reference comparison and the shipping build. Reject unparsed rows.
    layout = load(Path(__file__).parent.parent / "src/script_vm/sdk.rs")
    declarations = layout.split("sdk! {", 1)[1].split("}", 1)[0].strip().splitlines()
    text += '\n#include <cstddef>\n#pragma GCC diagnostic push\n#pragma GCC diagnostic ignored "-Winvalid-offsetof"\n'
    for line in declarations:
        row = re.fullmatch(r'(\w+): (?:u32|usize) = (\d+) => "([^"]+)";', line.strip())
        if not row:
            raise SystemExit(f"Unrecognized AngelScript layout entry: {line}")
        name, size, expr = row.groups()
        text += f'static_assert(({expr})=={size}, "AngelScript {name} changed");\n'
    text += '#pragma GCC diagnostic pop\n'
    path = out / "as_host.inc"
    if not path.exists() or path.read_text() != text:
        path.write_text(text)
    return source


def standalone_vm(folder):
    """Link the actual language and storage crates once into the VM oracle."""
    source = folder / "fixture"
    source.mkdir()
    for name in ("script_vm.rs", "script_vm"):
        (source / name).symlink_to(PORT / "src" / name)
    (source / "class.rs").symlink_to(PORT / "game/src/class.rs")
    (source / "lib.rs").write_text(
        "#![allow(unused_macros,unused_imports,dead_code)]\n"
        "mod class; mod script_vm;\n"
        "#[unsafe(no_mangle)] pub extern \"C\" fn borrow_literals(factory: &'static u8) {\n"
        "    lichenthrope_language::binding::interned_literals(factory);\n}\n"
        "#[unsafe(no_mangle)] pub unsafe extern \"C\" fn mark_copy(engine: *mut u8, id: i32, bytes: usize) {\n"
        "    unsafe { lichenthrope_language::binding::plain_copy(engine, id, bytes) }\n}\n")
    (source / "Cargo.toml").write_text(f"""
[workspace]
[package]
name = "script-fixture"
version = "0.0.0"
edition = "2024"
[lib]
path = "lib.rs"
crate-type = ["staticlib"]
[dependencies]
lichenthrope-language = {{ path = {json.dumps(str(LANGUAGE))} }}
lichenthrope-storage = {{ path = {json.dumps(str(PORT / 'storage'))} }}
""")
    subprocess.run(["cargo", "build", "--release", "--offline",
                    "--target-dir", folder / "objects"], cwd=source, check=True,
                   env=dict(os.environ, RUSTFLAGS="--cfg lich_reference_abi"))
    return folder / "objects/release/libscript_fixture.a"
