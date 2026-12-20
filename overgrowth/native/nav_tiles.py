"""Keep Detour tile ownership, Recast rasterization and editor feedback."""
from pathlib import Path
from hashlib import sha256

SOURCE = "Source/AI/tilemesh.cpp"


def patch(source):
    if sha256(source.encode()).hexdigest() != "767bc610ab2743b45a85ece1467aeeb99b1716850f5ce9be5db30c387743f3bd":
        raise ValueError("Review tilemesh.cpp against the navigation cache port")

    def block(start,end,body,after=""):
        nonlocal source
        i = source.index(start,source.index(after))
        j = source.index(end,i)
        source = source[:i]+body+source[j:]

    block("static const int NAVMESHSET_MAGIC", "bool TileMesh::Save(",
          Path(__file__).with_suffix(".inc").read_text()+"\n")
    for method, end in [("buildTile(", "    int dataSize"), ("removeTile(", "    m_navMesh->removeTile")]:
        block("    const float ts =", end, """    const float ts=m_tileSize*m_cellSize;
    int tx,ty;
    lich_tile_pos(bmin,pos,ts,&tx,&ty);
    lich_tile_bounds(bmin,bmax,ts,tx,ty,m_tileBmin,m_tileBmax);
""", "void TileMesh::"+method)
    block("    const float ts =", "\n}", """    lich_tile_pos(bmin,pos,m_tileSize*m_cellSize,&tx,&ty);""",
          "void TileMesh::getTilePos")
    for method,end in [("buildAllTiles","    const float tcs"),("removeAllTiles","    for (int y")]:
        block("    int gw =",end,"""    const auto grid=lich_tile_grid(bmin,bmax,m_cellSize,m_tileSize);
    const int tw=grid.width, th=grid.height;
""","void TileMesh::"+method)
    block("            m_tileBmin[0]", "            int dataSize",
          "            lich_tile_bounds(bmin,bmax,tcs,x,y,m_tileBmin,m_tileBmax);\n",
          "void TileMesh::buildAllTiles")
    block("        char text[64]", "    } else {", """        const auto grid=lich_tile_grid(bmin,bmax,m_cellSize,m_tileSize);
        m_maxTiles=grid.tiles;
        m_maxPolysPerTile=grid.polys;
""","void TileMesh::handleSettings")
    return source
