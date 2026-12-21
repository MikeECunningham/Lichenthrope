"""Compare height samples, triangulation, patch IDs, materials' UVs and terrain cleanup."""
from pathlib import Path
import os
import shlex
import subprocess
import sys
import terrain
import heightmap

HERE = Path(__file__).resolve().parents[1]
ROOT = Path(os.environ.get("OVERDONE_SOURCE", HERE.parents[1] / "overgrowth-online")).resolve()
BUILD = Path(os.environ.get("OVERDONE_BUILD", ROOT / "Build")).resolve()
OUT = HERE.parent / "target/terrain-check"
OUT.mkdir(exist_ok=True, parents=True)
cpp = shlex.split(os.environ.get("CXX", "c++"))

sys.path.insert(0, str(HERE / "game/checks"))
from geometry import game_library

source = (ROOT / terrain.SOURCE).read_text()
height = (ROOT / heightmap.SOURCE).read_text()
def run(rust):
    exe = OUT/("rust" if rust else "native")
    if rust:
        glue = (HERE / "native/heightmap.inc").read_text()
        impl = 'extern "C" float lich_height_sample(const float*,size_t,int,int,int,int,float,float,bool);\n'
        impl += glue[glue.index("float HeightmapImage::GetHeight("):]
        text = terrain.patch(source)
        objects = [game_library(OUT, reference=True), "-ldl", "-lm", "-lpthread"]
    else:
        impl = height[height.index("float HeightmapImage::GetHeight("):]
        text = source
        impl += text[text.index("void TextureTerrainModel("):text.index("void Terrain::CalculateSimplifiedTerrain(")]
        objects = [ROOT/"Source/Internal/collisiondetection.cpp", ROOT/"Source/Math/vec3math.cpp"]
    impl += text[text.index("const int _down_sample"):text.index("bool Terrain::LoadCachedSimplifiedTerrain")]
    impl += text[text.index("const float terrain_size"):text.index("vec4 Terrain::SampleWeightMapAtPoint")]
    (OUT/"impl.inc").write_text(impl)
    subprocess.run([*cpp, "-std=c++17", "-fno-access-control", "-Wl,--gc-sections", "-I", ROOT/"Source", "-I", OUT, "-ffunction-sections", "-fdata-sections", "-O3", "-ffp-contract=off",
                    HERE/"tests/terrain_trace.cpp", ROOT/"Source/Internal/modid.cpp", *objects, "-o", exe], check=True)
    return subprocess.check_output([exe],timeout=30)


native, rust = run(False), run(True)
assert len(native)==len(rust)>0,(len(native),len(rust))
if native != rust:
    i=next(i for i,(x,y) in enumerate(zip(native,rust)) if x!=y)
    raise AssertionError(f"First difference at byte {i}: {native[i:i+8].hex()} vs {rust[i:i+8].hex()}")
print("128 terrain meshes, 32,768 height queries and 16,384 UV lookups match,", len(rust), "bytes")
