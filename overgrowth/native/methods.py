"""Verify Rust dispatch slots against the unlinked SDK probes on Linux x86-64."""
import os
from pathlib import Path
import re
import struct
import subprocess


class AuditError(ValueError):
    pass


def require(test, message):
    if not test:
        raise AuditError(message)


def inspect_methods(objects, sources=(), *, names=()):
    """Verify virtual member constants before trusting a newly built SDK.

    On x86-64 a direct function reference would have a relocation at an
    even address. A virtual entry has an offset plus one and a signed
    adjustment to the receiver. Check the original, unlinked objects.
    """
    expected = {}

    def register(group, name, index):
        key = f"lich_vmethod_{group}_{name}"
        require(key not in expected, f"Duplicate Rust method slot {key}")
        expected[key] = int(index), 0

    for source in sources:
        text = source.read_text()
        for group, entries in re.findall(r'dispatch!\s*\{\s*"(\w+)";(.*?)\}', text, re.S):
            for name, index in re.findall(r'^\s*(\w+)\[(\d+)\]\s*\(', entries, re.M):
                register(group, name, index)
        # Hidden return storage and the debugger have handwritten call signatures.
        for entry in re.findall(r'member!\("(\w+)",\s*(\w+),\s*(\d+)\)', text):
            register(*entry)
    required = set(names) | expected.keys()
    require(required and objects, 'No virtual method declarations or binding objects')
    methods = {}
    for name, raw in read_constants(objects, 'lich_vmethod_').items():
        require(len(raw) == 16, f'Unexpected SDK method storage {name}')
        slot, adjustment = struct.unpack('<Qq', raw)
        require(slot % 8 == 1, f'{name} is not a virtual member')
        methods[name] = (slot // 8, adjustment)
    require(methods.keys() == required,
            f'Missing dispatch constants {sorted(required-methods.keys())[:4]}, '
            f'unused constants {sorted(methods.keys()-required)[:4]}')
    for name, declaration in expected.items():
        require(methods[name] == declaration,
                f'{name}: Rust slot and adjustment {declaration}, SDK {methods[name]}')
    return methods


def read_constants(objects, prefix):
    """Read fixed-width contract data from Linux object files without running target code."""
    result = subprocess.run([os.environ.get('OBJDUMP', 'objdump'), '-ht', *objects],
                            text=True, errors='replace', capture_output=True)
    require(result.returncode == 0, f'Unable to inspect SDK data: {result.stderr[:512]}')
    section = re.compile(r'^\s*\d+\s+(\S+)\s+([\da-f]+)\s+[\da-f]+\s+[\da-f]+\s+([\da-f]+)\s+')
    symbol = re.compile(r'^([\da-f]+)\s+g\s+O\s+(\S+)\s+([\da-f]+)\s+(' + re.escape(prefix) + r'\w+)$')
    constants = {}
    data = None
    offsets = {}
    path = None
    for line in result.stdout.splitlines():
        if line.endswith('file format elf64-x86-64'):
            path = Path(line.rsplit(':', 1)[0])
            offsets = {}
            data = None
        elif match := section.match(line):
            offsets[match[1]] = int(match[3], 16), int(match[2], 16)
        elif match := symbol.match(line):
            name = match[4]
            require(name not in constants, f'Duplicate SDK constant {name}')
            require(path and match[2].startswith('.rodata') and match[2] in offsets,
                    f'Unexpected SDK constant storage {name}')
            if data is None:
                data = path.read_bytes()
            start, size = offsets[match[2]]
            index, length = int(match[1], 16), int(match[3], 16)
            require(0 < length <= size - index and start + size <= len(data),
                    f'Invalid SDK constant span {name}')
            constants[name] = data[start + index:start + index + length]
    return constants


def emit_checkpoint(probe, source, destination):
    """Generate Rust constants from the checked types, with no lookup at run time."""
    prefix = 'lich_checkpoint_'
    data = read_constants([probe], prefix)
    rows = ['// Generated from the SDK layout probe.\n']
    for line in source.read_text(encoding='utf-8').splitlines():
        fields = line.partition('#')[0].split()
        if not fields:
            continue
        view, _, *members = fields
        raw = data.pop(prefix + view, None)
        require(raw is not None and len(raw) == 16 * len(members),
                f'Missing or incomplete checkpoint layout for {view}')
        rows.append(f'pub(super) const {view.upper()}: [Member; {len(members)}] = [\n')
        for member, (offset, width) in zip(members, struct.iter_unpack('<QQ', raw)):
            require(0 < width and offset + width <= 1 << 32,
                    f'Invalid checkpoint layout for {view}.{member}')
            _, expected_offset, expected_width = member.rsplit(':', 2)
            require((offset, width) == (int(expected_offset), int(expected_width)),
                    f'Checkpoint member layout changed for {view}.{member}: {offset}/{width}')
            rows.append(f'    Member {{offset:{offset}, width:{width}}},\n')
        rows.append('];\n')
    require(not data and len(rows) > 1, f'Inconsistent checkpoint layouts: {list(data)}')
    contents = ''.join(rows)
    if not destination.exists() or destination.read_text(encoding='utf-8') != contents:
        destination.write_text(contents, encoding='utf-8')
