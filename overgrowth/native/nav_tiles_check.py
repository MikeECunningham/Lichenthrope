"""Load and re-save installed Overgrowth .nav files through both Detour paths."""
from pathlib import Path
import argparse
import os
import shlex
import subprocess
import zipfile
import struct
import tempfile
import nav_tiles

HERE = Path(__file__).resolve().parents[1]
ROOT = Path(os.environ.get("OVERDONE_SOURCE",HERE.parents[1]/"overgrowth-online")).resolve()
BUILD = Path(os.environ.get("OVERDONE_BUILD",ROOT/"Build")).resolve()
OUT = HERE.parent/"target/nav-tiles"
OUT.mkdir(parents=True,exist_ok=True)
cpp = shlex.split(os.environ.get("CXX","c++"))
pre = r"""
#include <DetourNavMesh.h>
#include <iostream>
#include <cstring>
#include <cassert>
#include <cstdio>
#include <vector>
#define LOGE std::cerr
#define LOG_ASSERT assert
using std::endl;
#define my_fopen fopen
struct TileMesh {
    dtNavMesh* loadAllMem(const char*,size_t);
    dtNavMesh* loadAll(const char*);
    bool saveAll(const char*,const dtNavMesh*);
};
"""
post = r"""
int main(int argc,char** argv) {
    TileMesh mesh;
    dtNavMesh* nav=mesh.loadAll(argv[1]);
    if (!nav) return 1;
    bool saved = mesh.saveAll(argv[2],nav);
    dtFreeNavMesh(nav);
    return saved ? 0 : 2;
}
"""
subprocess.run(["rustc","--edition=2024","--crate-type=staticlib","-O","-C","panic=abort",
                HERE/"game/checks/tiles.rs","-o",OUT/"tiles.a"],check=True)


def driver(port):
    source = (ROOT/nav_tiles.SOURCE).read_text()
    if port:
        source = nav_tiles.patch(source)
    body = source[source.index("// Detour owns" if port else "static const int NAVMESHSET_MAGIC"):source.index("bool TileMesh::Save(")]
    output = OUT/("port" if port else "original")
    link = [OUT/"tiles.a","-ldl","-lpthread"] if port else []
    subprocess.run([*cpp,"-std=c++14","-O2","-I",ROOT/"Libraries/recastnavigation/Detour/Include",
                    "-x","c++","-","-x","none",*link,BUILD/"recastnavigation/libDetour.a","-o",output],
                   input=pre+body+post,text=True,check=True)
    return output


def overlapping_references(data):
    # Detour encodes a polygon as tile_base | local_index. A few authored
    # grids exceed that field. The runtime rejects them and tries its cache.
    polygons = int.from_bytes(data[36:40], "little")
    limit = 1 << (polygons - 1).bit_length()
    at = 40
    for _ in range(int.from_bytes(data[8:12], "little")):
        ref, size = struct.unpack_from("<II", data, at)
        if not ref or not size:
            break
        if struct.unpack_from("<I", data, at + 8 + 24)[0] > limit:
            return True
        at += 8 + size
    return False


parser=argparse.ArgumentParser(description=__doc__)
parser.add_argument("data",type=Path,nargs="?",default=Path.home()/".local/share/Steam/steamapps/common/Overgrowth/Data")
parser.add_argument("--client", action="store_true", help="Also restore all reference archives into a live game NavMesh")
args=parser.parse_args()
original,port=driver(False),driver(True)
files=sorted(args.data.rglob("*.nav.zip"))
assert files, "No installed navigation caches found"
with tempfile.TemporaryDirectory(dir=OUT) as tmp:
    with (Path(tmp)/"archives.bin").open("wb") as cases:
        count=total=0
        for archive in files:
            with zipfile.ZipFile(archive) as zip:
                # The original engine reads the first member even when it has a legacy extension.
                data=zip.read(zip.namelist()[0])
            (OUT/"input.nav").write_bytes(data)
            for exe in [original,port]:
                dest=exe.with_suffix(".nav")
                dest.unlink(missing_ok=True)
                subprocess.run([exe,OUT/"input.nav",dest],check=True,timeout=25)
            a,b=[exe.with_suffix(".nav").read_bytes() for exe in [original,port]]
            assert a==b, (archive,len(a),len(b))
            count+=int.from_bytes(a[8:12],"little")
            total+=len(a)
            if args.client:
                if overlapping_references(data):
                    print(f"{archive.name} needs the fallback for overlapping polygon IDs")
                    a = b""
                cases.write(struct.pack("<II",len(data),len(a)))
                cases.write(data)
                cases.write(a)
        if args.client:
            cases.write(bytes(8))
    if args.client:
        subprocess.run(["cargo","test","--locked","-p","lichenthrope-game","--lib",
                        "installed_archives_match_the_native_mesh_writer","--","--ignored","--nocapture"],
                       cwd=HERE.parent, env=dict(os.environ, LICH_NAV_CASES=cases.name), check=True)
print(len(files),"navigation archives,",count,"tiles,",total,"output bytes match")
