#!/usr/bin/env python3
"""Audit the Rust client source manifest and the inputs Cargo actually received.

This is a translation-unit inventory, not a measure of source or gameplay parity.
It intentionally checks the external SDK and reference tests separately.
"""
import argparse
import collections
import csv
import json
import os
from pathlib import Path
import re
import shlex
import subprocess
import sys

from native.methods import inspect_methods, require
from native.script_vm import contracts

HERE = Path(__file__).resolve().parent
NATIVE = HERE / 'native'
GAME = HERE / 'game'
LANGUAGE = HERE / 'language'
SHIMS = ("exceptions",)
STORAGE_CHECKS = ("vm", "collections", "checkpoint", "jobs", "host", "edit_message", "membership", "data_message",
                  "param_message", "object_message", "session", "sound", "attack")



def rows(path):
    with path.open(newline='') as source:
        result = {}
        for row in csv.DictReader(source, delimiter='\t'):
            name = row.pop('source')
            require(name not in result, f'Duplicate source {name} in {path}')
            result[name] = row
        return result


def sources():
    units = rows(NATIVE / 'sources.tsv')
    bindings = rows(GAME / 'units.tsv')
    for key, entry in bindings.items():
        require(key not in units, f'Two implementations for {key}')
        if entry['rust'].startswith('fixture:'):
            require(entry['bindings'] == '-', f'Unexpected runtime binding for fixture {key}')
            units[key] = dict(implementation='fixture', unit=entry['rust'].removeprefix('fixture:'))
            continue
        kind = 'rust' if entry['bindings'] == '-' else 'rust+abi'
        units[key] = dict(implementation=kind, unit='game/src/' + entry['rust'])
    order = [line for line in (NATIVE / 'sdk/order.txt').read_text().splitlines()
             if line and not line.startswith('#')]
    libraries = [key for key in order if key.startswith('Libraries/')]
    require(collections.Counter(order) == collections.Counter([*units, *libraries])
            and len(set(libraries)) == len(libraries), 'SDK order differs from source manifests')
    expected = {key: {'implementation': row['implementation'],
                      'unit': ('src/' if row['implementation'] in ('rust', 'fixture') and key not in bindings else '') + row['unit']}
                for key, row in units.items()}
    return expected, bindings, libraries


def inspect_sources(units, bindings):
    language_contracts = contracts()
    kinds = collections.Counter()
    rust_files = set()
    exports = 0
    shims = 0
    for key, entry in units.items():
        kind, name = entry['implementation'], entry['unit']
        kinds[kind] += 1
        if kind in ('rust', 'rust+abi', 'fixture'):
            path = (HERE / name).resolve()
            require(path.is_relative_to(HERE) and path.suffix == '.rs' and path.is_file(),
                    f'Missing Rust implementation {path} for {key}')
            if kind != 'fixture':
                rust_files.add(path)
        elif kind == 'reference':
            require(key.startswith('UnitTests/'), f'Non-test reference source {key}')
        else:
            require(kind == 'inactive' and name == '-', f'Unknown implementation for {key}')
    names = [row['bindings'] for row in bindings.values() if row['bindings'] != '-']
    require(not names,
            'Unexpected external game implementation')
    layouts = [row['layout'] for row in bindings.values() if row['layout'] != '-']
    require(all(row['bindings'] == '-' or row['layout'] == '-' for row in bindings.values()),
            'A validation-only object must not be a linked dependency')
    names.extend(layouts)
    # The optional C++ standard library layout check belongs only to the reference tree.
    names.append('layout.cpp')
    require(sorted(names) == sorted(p.name for p in (GAME / 'abi').glob('*.cpp')),
            'Duplicate, missing or orphaned game bindings')
    for entry in bindings.values():
        if entry['bindings'] == '-':
            continue
        text = (GAME / 'abi' / entry['bindings']).read_text()
        shims += len(re.findall(r'^extern "C" [^\n;]+?\)\s*\{', text, re.M))
    for path in (GAME / 'src').rglob('*.rs'):
        rust = path.read_text()
        require(not re.search(r'\(\s*\d+i32 as Ptr\)\s*\.add\(', rust),
                f'Invalid pointer used for a property offset in {path}')
        exports += len(re.findall(r'#\[unsafe\(export_name\s*=', rust))
    return dict(units=dict(sorted(kinds.items())), rust_entry_files=len(rust_files),
                game_rust_exports=exports, game_cpp_c_wrappers=shims, layout_checks=len(layouts),
                language_checks=len(language_contracts))


# Header-only templates can silently reintroduce a native implementation even
# when the source manifest and every .cpp dependency are unchanged. Inspect the
# game ABI objects themselves, before section GC. The upstream reference tests
# are deliberately separate as they exercise the original headers.
OWNED = (
    'BotFollowAssignments::Assign(',
    'FallbackAssetLoader<',
    'Simplify::simplify_mesh(',
    'AssetManager::AllocateAsset<',
    'AssetManager::LoadSync<',
    'AssetManager::Reload<',
    'registerASIMElement<',
    'TokenIterator::GetToken(',
    'TokenIterator::FindNextToken(',
    'IMMouseClickBehavior::ASFactory(',
    'IMMouseOverBehavior::ASFactory(',
    'IMUpdateBehavior::ASFactory(',
    'IMGUI::getMain(',
    'IMGUI::getHeader(',
    'IMGUI::getFooter(',
    'IMElement::getParent()',
    'IMContainer::getContents(',
    'SphereCollision::NumContacts(',
    'SphereCollision::GetContact(',
    'OnlineMessageHandlerTemplate<',
    'Online::Send<',
    'Online::SendTo<',
    'SetScriptSetting<',
    'SettingsChanges::',
    'ConnectionClosedReasonUtil::',
    'DecalClusterBounds::Project',
    'DecalClusterBounds::ClipToGrid(',
    'DecalClusterBounds::Invertible(',
    'ActiveCameras::mSet(',
    'ActiveCameras::UpdatePrevViewMats(',
    'ActiveCameras::ResetLocalCameras(',
    'VkCompile::(anonymous namespace)::',
    'vkgl::(anonymous namespace)::ReadBack<',
    'FriendlyProgression::(anonymous namespace)::ForEachSeatWallet<',
)


def script_exports():
    """Collect direct and macro-generated SDK entry points from the compiler and VM."""
    names = set()
    for root in (LANGUAGE / 'src', HERE / 'src/script_vm'):
        for path in root.rglob('*.rs'):
            text = path.read_text()
            definitions = re.findall(r'#\[unsafe\(export_name\s*=\s*"([^"]+)"', text)
            for invocation in re.findall(r'\b(?:method|scalar|signed|unsigned)!\((.*?)\);', text, re.S):
                definitions.extend(re.findall(r'"(_Z[\w]+)"', invocation))
            for symbol in definitions:
                require(symbol not in names, f'Duplicate Rust SDK export {symbol} in {path}')
                names.add(symbol)
    for symbol in ('asCreateScriptEngine', 'asGetActiveContext', 'asAllocMem'):
        require(symbol in names, f'Missing Rust script implementation for {symbol}')
    return names


def guard_symbols(symbols):
    """The foreign unwinder is the only native SDK call in this link."""
    # Clang emits a weak inline terminate stub for noexcept functions.
    # A strong symbol of that name, or any other weak helper, is unexpected.
    functions = re.findall(r'^[0-9a-fA-F]+ ([TW]) (\S+)', symbols, re.M)
    exports = [(t, name) for t, name in functions if (t, name) != ('W', '__clang_call_terminate')]
    require(exports == [('T', 'lich_as_protect')],
            f'Unexpected native language support functions {exports[:10]}')
    return {name for _, name in exports}


def inspect_language(objects, probes):
    # Check the exact linked objects (stale bindings may be in Cargo's output
    # directory). A weak SDK header method can mask a missing Rust export.
    require(objects, 'No language adapters to inspect')
    result = subprocess.run([os.environ.get('NM', 'nm'), '-g', '--defined-only', *objects],
                            text=True, errors='replace', capture_output=True)
    require(result.returncode == 0, f'Unable to inspect language adapters {result.stderr[:512]}')
    native = guard_symbols(result.stdout)
    rust = script_exports()
    duplicates = sorted(rust & native)
    require(not duplicates, f'Native definition of Rust script code {duplicates[:6]}')
    return dict(objects=len(objects), rust_exports=len(rust), native_functions=len(native),
                virtual_methods=len(inspect_methods([*objects, *probes], [LANGUAGE / 'src/dispatch.rs'])),
                c_wrappers=sum(name.startswith('lich_as_') for name in native))


def inspect_abi(objects, probes):
    require(objects, 'No game binding objects to inspect')
    process = subprocess.run([os.environ.get('NM', 'nm'), '--defined-only', '--demangle',
                              '--print-file-name', *objects],
                             text=True, errors='replace', capture_output=True)
    require(process.returncode == 0, f'Unable to inspect the binding objects {process.stderr[:512]}')
    names = set()
    for line in process.stdout.splitlines():
        code = re.search(r' [tTwW] (.*)', line)
        if code:
            symbol = code[1]
            require(not any(owner in symbol for owner in OWNED),
                    f'Rust implementation duplicated in game bindings {line[:220]}')
            names.add(symbol)
    require(names, 'Game binding objects have no readable function symbols')
    return dict(game_objects=len(objects), unique_functions=len(names), forbidden=list(OWNED),
                virtual_methods=len(inspect_methods([*objects, *probes], (GAME / "src/dispatch").glob("*.rs"))))


def inspect_link(out, units, bindings, libraries):
    output = (out.parent / 'output').read_text().splitlines()
    roots = [Path(line.partition('=')[2]) for line in output if line.startswith('cargo:lich-audit-root=')]
    enabled = [line.partition('=')[2] for line in output if line.startswith('cargo:lich-audit-reference=')]
    require(enabled in (['0'], ['1']), f'Rebuild to identify the comparison test configuration in {out}')
    references = 0
    require(len(roots) == 1 and roots[0].is_dir(), f'Unknown Overdone root in {out}')
    upstream = roots[0]
    actual = rows(out / 'game-units.tsv')
    mismatch = sorted(k for k in actual.keys() | units.keys() if actual.get(k) != units.get(k))
    require(not mismatch, f'Build manifest does not match sources, rebuild {mismatch[:8]}')
    objects = {}

    def expect(root, key):
        name = '_'.join(Path(key).parts) + '.o'
        require(name not in objects, f'Binding name collision for {key}')
        objects[name] = (root / key).resolve()

    for key, row in units.items():
        if row['implementation'] == 'rust+abi':
            expect(HERE, 'game/abi/' + bindings[key]['bindings'])
        if row['implementation'] == 'reference' and enabled == ['1']:
            references += 1
            if row['unit'] == '-':
                expect(upstream, 'Source/' + key)
            else:
                expect(HERE, 'native/' + row['unit'])
    for key in libraries:
        expect(upstream, key)
    for name in STORAGE_CHECKS:
        probe = out / 'bindings' / f'native_{name}_abi.cpp.o'
        require(probe.is_file(), f'Missing SDK storage contract {name}')
    for shim in SHIMS:
        expect(HERE, 'native/' + shim + '_abi.cpp')
    probes = [out / 'bindings' / ('game_abi_' + row['layout'] + '.o')
              for row in bindings.values() if row['layout'] != '-']
    game_objects = []
    language_objects = []
    language_probes = [out / 'bindings' / ('language_abi_' + p.name + '.o') for p in contracts()]
    for probe in language_probes:
        require(probe.is_file(), f'Missing compiler layout check {probe.name}')
    require((HERE / 'language/src/as_compiler.rs').is_file(),
            'Missing Rust compiler or its bindings')
    sdk_archives = []
    for line in output:
        if not line.startswith('cargo:rustc-link-arg='):
            continue
        arg = line.partition('=')[2]
        require(arg not in ('-rdynamic','-Wl,--export-dynamic','-Wl,-E'),
                'Do not export unused SDK and Bullet header instantiations')
        require(not re.search(r'Overgrowth\.dir/|(?:-l|lib)(?:Bullet|LinearMath|Overgrowth|angelscript|angel-compiler|Detour|Recast|trex|triangle|murmurhash3|binn|tinyxml|minizip)', arg),
                f'Unexpected native game, physics, navigation or script library in link {arg}')
        path = Path(arg)
        if path.suffix == '.a':
            require(path.name not in ('libangelscript.a', 'libangel-compiler.a'),
                    'Native AngelScript archive available to linker')
            sdk_archives.append(path.name)
        if path.suffix != '.o':
            continue
        require(path.is_file() and path.resolve().parent == out / 'bindings'
                and path.name in objects, f'Unexpected or missing link object {path}')
        source = objects.pop(path.name)
        if source.is_relative_to(GAME / 'abi'):
            game_objects.append(path)
        if source == NATIVE / 'exceptions_abi.cpp':
            language_objects.append(path)
        depends = path.with_suffix('.d').read_text().replace('\\\n', ' ').partition(':')[2]
        files = [Path(name) for name in shlex.split(depends)]
        require(files and files[0].resolve() == source and source.is_file(),
                f'Unexpected translation unit for {path.name}, expected {source}')
        for file in files[1:]:
            require(not ((file.is_relative_to(upstream / 'Source') or
                          file.is_relative_to(upstream / 'Projects/angelscript_2_32_0_sdk/angelscript/source')) and
                         file.suffix in ('.cpp', '.cc', '.cxx', '.c')),
                    f'Included engine source {file} in {path.name}')
    require(not objects, f'Missing objects {list(objects)[:5]}')
    return dict(out=str(out), verified=True, abi=inspect_abi(game_objects, probes), external_archives=sdk_archives,
                external_objects=len(libraries), native_support_objects=len(SHIMS), storage_checks=len(STORAGE_CHECKS),
                language_bindings=0, language_layouts=len(language_probes),
                language=inspect_language(language_objects, language_probes),
                reference_objects=references)


def language_bytes():
    """Read the same two inventories produced by the Rust exporter."""
    import sdk

    data = subprocess.check_output([
        "cargo", "run", "--quiet", "--locked", "--manifest-path", HERE / "package/Cargo.toml",
        "--", "--languages", "--source", sdk.reference()
    ], text=True)
    counts = {"Rust workspace": collections.Counter(),
              "Workspace and runtime overrides": collections.Counter()}
    for row in csv.DictReader(data.splitlines(), delimiter="\t"):
        for report, column in zip(counts.values(), ("Workspace", "With overrides")):
            if n := int(row[column]):
                report[row["Language"]] = n
    return counts


def inspect_client(client):
    """Inspect the actual ELF dependencies, independently of any reference build cache."""
    env = dict(os.environ, LC_ALL="C")
    table = subprocess.check_output(["readelf", "-d", client], text=True, env=env)
    needed = re.findall(r"\(NEEDED\).*?\[([^\]]+)\]", table)
    require(needed, f"No ELF dependencies found for {client}")
    old = re.compile(r"^lib(stdc\+\+|c\+\+|gnustl|SDL|openal|freetype|vulkan|protobuf|"
                     r"vorbis|ogg|zstd|GameNetworkingSockets|gtk|Bullet|Recast|Detour|angelscript)")
    forbidden = [name for name in needed if old.match(name)]
    require(not forbidden, f"Native client library dependencies: {forbidden}")
    symbols = subprocess.check_output(["nm", "-D", "--undefined-only", client], text=True, env=env)
    cpp = [s.strip() for s in symbols.splitlines() if re.search(r"GLIBCXX|CXXABI|\s_Z", s)]
    require(not cpp, f"Unresolved C++ symbols: {cpp[:5]}")
    # The dynamic table alone misses both statically linked objects and
    # Rust code that accidentally kept a reference-only C++ export.
    defined = subprocess.check_output(["nm", "--defined-only", "--format=posix", client],
                                      text=True, errors="replace", env=env)
    cpp = [s.split()[0] for s in defined.splitlines() if s.startswith("_Z")]
    require(not cpp, f"C++ definitions in the game binary: {cpp[:5]}")
    return dict(binary=str(client), verified=True, dynamic_libraries=needed,
                checked_local_symbols=bool(defined.strip()))


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    group = cli.add_mutually_exclusive_group()
    group.add_argument('--out', type=Path, help='Inspect an explicit reference-tests OUT_DIR')
    group.add_argument('--client', type=Path, help='Inspect this built client instead of target/release')
    group.add_argument('--sources', action='store_true', help='Only check the source tree')
    cli.add_argument('--json', action='store_true')
    cli.add_argument('--languages', action='store_true',
                     help='Count programming and shader source bytes by extension, including the runtime overrides')
    args = cli.parse_args()
    units, bindings, libraries = sources()
    report = inspect_sources(units, bindings)
    if args.out:
        report['link'] = inspect_link(args.out.resolve(), units, bindings, libraries)
    elif not args.sources:
        target = Path(os.environ.get("CARGO_TARGET_DIR", HERE.parent / "target"))
        report["elf"] = inspect_client((args.client or target / "release/lichenthrope-client").resolve())
    if args.languages:
        report["language_bytes"] = language_bytes()
    if args.json:
        print(json.dumps(report, indent=2))
        return
    for label, counts in report.get("language_bytes", {}).items():
        total = sum(counts.values())
        print(f"{label} ({total:,} source bytes)")
        for language, size in counts.most_common():
            percent = 100 * size / total
            share = f"{percent:.2f}%" if percent >= 0.01 else "<0.01%"
            print(f"  {language:16} {size:11,}  {share:>7}")
    numbers = report['units']
    print(f"{sum(numbers.values())} source entries")
    for label, count in numbers.items():
        print(f'  {count:4}  {label}')
    print(f"{report['layout_checks']} game and {report['language_checks']} script SDK layout checks excluded from the game link")
    print(f"{report['game_rust_exports']} game crate Rust export attributes")
    print(f"{report['game_cpp_c_wrappers']} game binding C++ wrapper definitions")
    if "elf" in report:
        print("Direct dynamic dependencies", ", ".join(report["elf"]["dynamic_libraries"]))
        print("No dynamic C++ runtime imports.")
        if report["elf"]["checked_local_symbols"]:
            print("No C++-mangled definitions in the ELF symbol table.")
        else:
            print("Local symbol table unavailable (stripped binary).")
        print("Runtime-loaded drivers and SDKs are outside this check.")
    if 'link' in report:
        print('Verified the source of each object linked by overgrowth-port and '
              'checked for native Bullet, Recast, Detour, TRex, Triangle, MurmurHash3, Binn, TinyXML, Minizip, game and AngelScript archives.')
        print(f"Linked {report['link']['reference_objects']} native test objects.")
        script = report['link']['language']
        print(f"Checked {script['rust_exports']} Rust script exports and "
              f"{report['link']['language_layouts']} compiler layout probes. "
              f"Linked {script['native_functions']} native plugin exception handler.")
        abi = report['link']['abi']
        print(f"Inspected {abi['game_objects']} binding objects for duplicate native implementations.")
        print(f"Verified {abi['virtual_methods'] + script['virtual_methods']} Rust virtual method slots against the SDK.")


if __name__ == '__main__':
    try:
        main()
    except (ValueError, OSError) as error:
        sys.exit(str(error))
