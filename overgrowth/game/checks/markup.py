"""Compare the live document model with TinyXML across installed game files.

The original library is a test dependency only. Every save goes inside a
temporary directory. The input game and mod files are never edited.
"""
import argparse
import os
from pathlib import Path
import subprocess
import tempfile

from geometry import HERE, ROOT, SOURCE

CASES = ['',
 ' ',
 'abcdef',
 '<',
 '<a>',
 '<a> ',
 '<a>\n',
 '<a><b>',
 '<a></b>',
 '<a></a >',
 '<bad a="x" a="y"/>',
 '<x a',
 '<x b="missing',
 '<a b=1 />',
 '<a>\tOne   here  \n &amp; &#x61; &foo; </a>',
 '<a>t&#32;t</a>',
 '<?xml version="1.0" encoding="utf-8"?><a>é中&#x1f329;</a>',
 '<!--x--><a/>',
 '<![CDATA[abc]]>',
 '<t><![CDATA[abc]]></t>',
 '<a><!-- hi --><b/> x </a>',
 '<a> <![CDATA[xx]]> </a>',
 '<t> hi',
 '<x y="z"/><b/>',
 '<?xml version="1.0"?><a> &#xA; &#9;</a>',
 '<a>\r\nb\r \tq </a>',
 '<!--hi',
 '<!DOCTYPE child SYSTEM "x"><a />',
 '<a b="">z</a>',
 '<a b="&amp;&#10;"/>',
 '<a/>tail',
 ' <a x="☃" y="🎯"/> <b/>',
 '<a><1tag></a>',
 '<a></a><a/><b c="one\ntwo"/>',
 '<a>\x00x</a>',
 '<c>unescaped&;</c>',
 '<a>1.0<b/>tail<!--hi-->z</a>',
 '<r a="x">x<y  a="x"  c="y"/></r>',
 '<a b="/>"/>',
 "<a b='x &quot;y&quot;'/>",
 '<x><![CDATA[missing',
 '<x><![CDATA[abc]]></x>\n\r   <x/>',
 '\ufeff<?xml version="1.0"?><a>字</a>']


def compare(work, roots):
    sdk = SOURCE.parent / "Libraries"
    original = Path(os.environ.get("OVERDONE_BUILD", SOURCE.parent / "Build")) / "libtinyxml.a"
    compiler = os.getenv("CXX", "c++")
    cpp = [compiler, "-std=c++17", "-O2", "-DLINUX", "-DTIXML_USE_STL", "-fno-exceptions",
           "-I", sdk / "tinyxml", "-I", SOURCE, "-I", sdk]
    if "clang" not in compiler:
        cpp.extend(["-fno-devirtualize", "-fno-devirtualize-speculatively"])
    subprocess.run([*cpp, "-c", HERE / "markup.cpp", "-o", "caller.o"], cwd=work, check=True)
    subprocess.run(["rustc", "--edition=2024", "--crate-type=staticlib", "-O",
                    "-Cdebug-assertions=yes", ROOT / "overgrowth/tests/fixtures/markup.rs",
                    "-o", "rust.a"], cwd=work, check=True)
    inputs = sorted(p for root in roots for p in root.rglob("*")
                    if p.is_file() and p.suffix.lower() == ".xml")
    if roots and not inputs:
        raise SystemExit("No XML documents found")
    for i, case in enumerate(CASES):
        path = work / f"fixture-{i}.xml"
        path.write_bytes(case.encode())
        inputs.append(path)
    files = b"".join(os.fsencode(p)+b"\n" for p in inputs)
    results, edits = [], []
    for driver, library in (("original", original), ("rust", "rust.a")):
        exe = work / driver
        subprocess.run([compiler, "caller.o", library, "-ldl", "-lm", "-lpthread",
                        "-Wl,--gc-sections", "-o", exe], cwd=work, check=True)
        edits.append((subprocess.check_output([exe, "edit"], cwd=work),
                      (work / "out.xml").read_bytes()))
        data = subprocess.check_output([exe], input=files, cwd=work, timeout=300)
        results.append(data.splitlines())
    assert edits[0] == edits[1], "cloning, inserting and editing documents"
    nodes = attrs = 0
    for path, a, b in zip(inputs, *results, strict=True):
        if a != b:
            raise AssertionError(f"{path}\nOriginal: {a}\nRust: {b}")
        values = a.split()
        nodes += int(values[4])
        attrs += int(values[5])
    print(f"Matched {len(inputs):,} XML inputs with {nodes:,} nodes, {attrs:,} attributes, "
          "positions, errors, serialized digests and edited copies")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--only-fixtures", action="store_true")
    parser.add_argument("directories", type=Path, nargs="*")
    args = parser.parse_args()
    roots = args.directories or [SOURCE.parent / "Data", Path(os.environ.get(
        "OVERGROWTH_DATA", Path.home() / ".local/share/Steam/steamapps/common/Overgrowth/Data"))]
    with tempfile.TemporaryDirectory() as folder:
        compare(Path(folder), [] if args.only_fixtures else [r.resolve() for r in roots])
