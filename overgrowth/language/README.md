# AngelScript in Lichenthrope

This crate implements the AngelScript 2.32 compiler and engine in Rust. The game keeps its existing `.as` files, registered host types, add-on conventions and module bytecode format. Normal builds read the SDK headers and check the binary interface. Only the comparison program needs the original AngelScript library.

## Following a script

1. [Script input](src/as_scriptcode.rs) tracks source sections and line positions. The [tokenizer](src/as_tokenizer.rs) and [parser](src/as_parser.rs) build syntax trees. The SDK build checks the token table against the matching headers.
2. The [builder](src/as_builder.rs) resolves declarations through the [symbol table](src/symbols.rs). The [ordered map](src/map.rs) preserves cursors through erasure. Name lookup has to preserve the order of overloads when a declaration moves to fill a hole.
3. The [compiler](src/as_compiler.rs) generates [bytecode](src/as_bytecode.rs). [Data types](src/as_datatype.rs), [object types](src/as_objecttype.rs), [functions](src/as_scriptfunction.rs), [modules](src/as_module.rs) and the [engine](src/as_scriptengine.rs) manage registration and object ownership. [Archive handling](src/as_restore.rs) writes and relocates modules. Numeric parsing and constant folding use the active recording's [math policy](src/arithmetic.rs).
4. The [Rust VM](../src/script_vm.rs) executes the instructions. Its [host adapter](../src/script_vm/sysv/dispatch.rs) uses the Linux x86-64 calling convention for bound game methods. [Exceptions](../src/script_vm/unwind.rs), [script objects](../src/script_vm/object.rs) and [collection](../src/script_vm/gc.rs) use the same module and function descriptors.

## Ownership and deterministic execution

The compiler shares layouts with existing host code. [Storage](../game/src/storage.rs) constructs temporary values at stable addresses. Arrays can use inline storage. Swapping their contents must fix up pointers into that storage. Typed references must cover initialized fields only and must expire before reentry through a host callback.

Rust constructs and destroys [engine members](src/scriptengine/lifetime.rs), [script modules](src/module/lifetime.rs), [type metadata](src/typeinfo/lifetime.rs), [function descriptors](src/scriptfunction/lifetime.rs), [contexts](../src/script_vm/lifetime.rs) and [script objects](../src/script_vm/object.rs). A [complete destructor](src/dynamic.rs) releases members while the caller retains the storage. A deleting destructor also frees its allocation. Keeping the two paths distinct matters for pooled nodes and embedded objects.

Rust supplies the virtual tables, type information and host entry points. Linux x86-64 call plans belong to the functions that use them. In the development checkout, the reference fixtures (`abi/`) and VM contract (`../native/vm_abi.cpp`) compile against the original headers. Only those comparison builds need the C++ exception boundary (`../native/exceptions_abi.cpp`). The production engine calls Rust callbacks directly.

An address can identify a live allocation locally. It cannot decide simulation-visible order or appear in a replay. For example, the collector uses a registration sequence for finalizer order. The [checkpoint visitor](../src/chronicle/checkpoint/vm.rs) assigns graph IDs, preserves aliases and cycles, and restores finalization order even when the allocator chooses new addresses. A module's compiled bytecode and the state of a running game serve different purposes. A `.lct` recording stores the latter as commands with independently verified checkpoints.

## Numbers

[Scalar arithmetic](src/scalar.rs) uses hardware binary32 and binary64 instructions for ordinary operations. The compiler and [VM](../src/script_vm/execute.rs) share these implementations. The interpreter keeps the existing bytecodes, sizes, comparison rules, signed zero and conversion behavior. The [integer reference](src/binary.rs) resolves exceptional NaN payloads and provides a differential test oracle. The simulation selects round-to-nearest with gradual underflow on x86-64.

Conversions keep the SDK’s signed result for out-of-range inputs, including bytecodes that expose the result as unsigned. The separate Rust saturation rules are used by the [arithmetic comparison build](../verification/README.md). [Power operations](src/arithmetic.rs) select the same math policy during constant folding and play. The simulation uses pinned Rust math. Render and audio jobs can use platform math independently.

## Verification

From the workspace root, with the Overdone checkout on the standard path or selected by `OVERDONE_SOURCE`, run

```sh
cargo test --release --locked -p lichenthrope-language
python3 -B overgrowth/sdk.py --reference-scripts
python3 -B overgrowth/vm.py
python3 -B overgrowth/game/checks/array.py
```

The comparison runner (`../vm.py`) builds isolated programs against the original SDK and Lichenthrope. It checks tokenization over the game scripts, numerical conversion, bytecode archives, compiler diagnostics, host callbacks, constructor failures, threading, lifetime and collection, interpreter traces and finalizer order. A second comparison (`../game/checks/array.py`) crosses both VMs with both implementations of the array, string, helper and debugger add-ons. Use `CXX=clang++` to repeat with Clang. The release inventory (`../port_inventory.py`) checks which objects and archives actually entered the client link.

The compiler and VM are altered translations of Andreas Jonsson’s AngelScript library. See the [original license](LICENSE).
