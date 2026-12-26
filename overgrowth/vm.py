"""Run one script through the original SDK and the Rust VM and compare traces.

Compares independent compiler and execution implementations in standalone fixtures.
No engine assets, graphical display or networking are needed.
"""
import argparse
import hashlib
import os
from pathlib import Path
import struct
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE / "native"))
import script_vm


def run(*args):
    subprocess.run(args, check=True)


def test(folder, root, sdk):
    cxx = os.environ.get("CXX", "c++")
    source = script_vm.context(root, folder, Path.read_text)
    addon = source.parent.parent / "add_on" / "scriptarray"
    library = sdk / "angelscript" / "libangelscript.a"
    if not library.is_file():
        library = next(sdk.rglob("libangelscript.a"), None)
        if library is None:
            raise SystemExit("Run python3 overgrowth/sdk.py --reference-scripts or set OVERDONE_BUILD to an SDK build with libangelscript.a")
    flags = ["-std=c++14", "-O2", "-ffp-contract=off", "-fno-strict-aliasing",
             "-I", source.parent / "include", "-I", addon, "-I", folder]
    probe = folder / "fixture.o"
    array = folder / "array.o"
    abi = folder / "vm.o"
    run(cxx, *flags, "-fno-access-control", "-iquote", source, "-c", HERE / "tests/vm_trace.cpp", "-o", probe)
    run(cxx, *flags, "-DNDEBUG", "-c", addon / "scriptarray.cpp", "-o", array)
    run(cxx, *flags, "-fno-access-control", "-iquote", source, "-DNDEBUG",
        "-DANGELSCRIPT_EXPORT", "-D_LIB", "-c", HERE / "native/vm_abi.cpp", "-o", abi)
    rust = script_vm.standalone_vm(folder)
    cycles = folder / "cycles.o"
    run(cxx, *flags, "-c", HERE / "tests/vm_gc.cpp", "-o", cycles)
    host = folder / "behavior.o"
    archive = folder / "archive.o"
    memory = folder / "memory.o"
    run(cxx, *flags, "-DNDEBUG", "-iquote", source, "-c", HERE / "tests/vm_memory.cpp", "-o", memory)
    run(cxx, *flags, "-fno-access-control", "-iquote", source, "-c", HERE / "tests/vm_behavior.cpp", "-o", host)
    run(cxx, *flags, "-c", HERE / "tests/vm_archive.cpp", "-o", archive)
    numbers = folder / "numbers.o"
    run(cxx, *flags, "-DNDEBUG", "-iquote", source, "-c", HERE / "tests/vm_numbers.cpp", "-o", numbers)
    numeric = []
    workers = folder / "workers.o"
    run(cxx, *flags, "-DNDEBUG", "-iquote", source, "-c", HERE / "tests/vm_threads.cpp", "-o", workers)
    threads = []
    scanner = folder / "scanner.o"
    run(cxx, *flags, "-fno-access-control", "-DNDEBUG", "-iquote", source,
        "-c", HERE / "tests/vm_tokens.cpp", "-o", scanner)
    scripts = sorted((root / "Data/Scripts").rglob("*.as"))
    scanned = []
    language = script_vm.standalone(source, folder, cxx)
    allocations = []
    behaviors = []
    archives = []
    results = []
    execution = {}
    collections = []
    for name, vm in (("sdk", []), ("rust", [rust])):
        app = folder / name
        # All plugin and SDK symbols must resolve independently on each side.
        runtime = (["-Wl,--start-group", *vm, *language, "-Wl,--end-group"] if vm else [library])
        def link(binary, *objects):
            run(cxx, *objects, *runtime, "-lpthread", "-ldl", "-o", binary)

        link(app, probe, array)
        if vm:
            arguments = folder / "arguments"
            link(arguments, *flags, HERE / "tests/vm_arguments.cpp")
            run(arguments)
        lexer = folder / ("scanner-" + name)
        link(lexer, scanner)
        scanned.append(subprocess.check_output([lexer, *scripts], cwd=folder, timeout=30))
        threaded = folder / ("threads-" + name)
        link(threaded, workers)
        threads.append(subprocess.check_output([threaded, *(["cold"] if vm else [])], cwd=folder, timeout=30))
        tokens = folder / ("numbers-" + name)
        link(tokens, numbers)
        numeric.append(subprocess.check_output([tokens], cwd=folder, timeout=15).splitlines())
        allocator = folder / ("allocator-" + name)
        link(allocator, memory)
        allocations.append(subprocess.check_output([allocator], cwd=folder, timeout=15).splitlines())
        guard = folder / ("behavior-" + name)
        link(guard, host)
        behaviors.append(subprocess.check_output([guard, *(["format"] if vm else [])], cwd=folder, timeout=15))
        writer = folder / ("writer-" + name)
        link(writer, archive)
        archives.append(subprocess.check_output([writer, *(["parallel"] if vm else [])], cwd=folder, timeout=20))
        result = subprocess.check_output([app, HERE / "tests" / "vm_trace.as"], cwd=folder, timeout=60)
        (folder / (name + ".txt")).write_bytes(result)
        results.append(result)
        # Line callbacks deliberately suppress native entry. Run the same
        # faults, imports, nested calls and arithmetic without a debugger.
        for tier in (("off", "eager", "auto") if vm else ("sdk",)):
            env = dict(os.environ, LICH_AS_NATIVE=tier, LICH_AS_TRACE="native")
            run_tier = subprocess.run(
                [app, HERE / "tests" / "vm_trace.as", "no-debugger"],
                cwd=folder, timeout=60, check=True, capture_output=True, env=env)
            execution[tier] = run_tier.stdout.splitlines()
            if tier == "eager" and b"AngelScript native mapped" not in run_tier.stderr:
                raise SystemExit("The native code path was not exercised")
        gc = folder / ("cycles-" + name)
        link(gc, cycles)
        for args in ([], ["reverse"]):
            log = subprocess.check_output([gc, *args], cwd=folder, timeout=30)
            order = [line.split()[1:] for line in log.splitlines() if line.startswith(b"order ")]
            if len(order) != 1 or sorted(map(int, order[0])) != list(range(48)):
                raise SystemExit(f"Missing or repeated finalizers in {gc}")
            if vm and list(map(int, order[0])) != list(range(48)):
                raise SystemExit(f"Allocation-dependent destructor order in {gc}")
            # Only the original SDK's finalizer order may vary. Everything
            # else, including each incremental collection, must agree.
            collections.append([row for row in log.splitlines() if not row.startswith(b"order ")])
    if any(trace != collections[0] for trace in collections[1:]):
        from itertools import zip_longest
        for i, rows in enumerate(zip_longest(*collections), 1):
            if len(set(rows)) > 1:
                raise SystemExit(f"Collector trace {i}: {rows!r}")
    for label, traces in (("Allocator", allocations), ("Strings, numbers and Unicode", numeric)):
        if not traces[0] or traces[0] != traces[1]:
            from itertools import zip_longest
            for i, pair in enumerate(zip_longest(*traces), 1):
                if pair[0] != pair[1]:
                    raise SystemExit(f"{label} trace {i}: {pair!r}")
            raise SystemExit(f"Empty {label} trace")
        print(f"{label} observations:", len(traces[0]))
    if not scanned[0] or scanned[0] != scanned[1]:
        from itertools import zip_longest
        for pair in zip_longest(*(struct.iter_unpack("<4I", data) for data in scanned)):
            if pair[0] != pair[1]:
                index = (pair[0] or pair[1])[0]
                name = scripts[index-1] if index else "token samples"
                raise SystemExit(f"Token mismatch in {name}: {pair}")
        raise SystemExit("Empty scanner comparison")
    print(f"Matched {len(scanned[0])//16} tokens including {len(scripts)} scripts")
    if not threads[0] or threads[0] != threads[1]:
        raise SystemExit(f"Thread manager traces differ: {threads!r}")
    print("Thread manager:", threads[0].decode().strip())
    if not behaviors[0] or behaviors[0] != behaviors[1]:
        raise SystemExit(f"Host behavior traces differ: {behaviors!r}")
    if not archives[0] or archives[0] != archives[1]:
        raise SystemExit("Compiled modules differ from the SDK's bytecode")
    print("Host callbacks and constructor failures matched")
    print("Matched archive bytes:", len(archives[0]), "including concurrent writers")
    print("GC observations:", len(collections[0]), "with both address orders")
    if not results[0] or results[0] != results[1]:
        from itertools import zip_longest
        for i, (a, b) in enumerate(zip_longest(*(x.splitlines() for x in results)), 1):
            if a != b:
                raise SystemExit(f"Trace {i}: SDK {a!r}, Rust {b!r}")
        raise SystemExit("Missing or incomplete trace")
    from itertools import zip_longest
    for i, rows in enumerate(zip_longest(*execution.values()), 1):
        if len(set(rows)) != 1:
            raise SystemExit(f"Execution trace {i}: {dict(zip(execution, rows))!r}")
    print("Undebugged observations:", len(execution["sdk"]), ", ".join(execution))
    print("Matching observations:", len(results[0].splitlines()), hashlib.sha256(results[0]).hexdigest())


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", type=Path, default=os.environ.get("OVERDONE_SOURCE", HERE.parents[1] / "overgrowth-online"))
    parser.add_argument("--sdk", type=Path, default=os.environ.get("OVERDONE_BUILD", HERE.parent / "target/lich-sdk"))
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="script-vm-") as folder:
        test(Path(folder), args.source.resolve(), args.sdk.resolve())


if __name__ == "__main__":
    main()
