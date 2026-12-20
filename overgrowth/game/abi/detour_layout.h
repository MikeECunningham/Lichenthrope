#pragma once
// Mirrored by navigation_mesh.rs. Verify the allocator-owned tile view
// against the exact headers used by the SDK.
static_assert(sizeof(dtPolyRef)==4 && sizeof(dtStatus)==4 && DT_MAX_AREAS==64 &&
              DT_VERTS_PER_POLYGON==6 && DT_NULL_LINK==0xffffffffu &&
              DT_POLYTYPE_OFFMESH_CONNECTION==1 && DT_STRAIGHTPATH_OFFMESH_CONNECTION==4 &&
              DT_OUT_OF_NODES==32 && DT_BUFFER_TOO_SMALL==16, "Review Detour constants");
static_assert(sizeof(dtNavMesh) == 104 &&
              offsetof(dtNavMesh, m_orig) == 28 &&
              offsetof(dtNavMesh, m_tileWidth) == 40 &&
              offsetof(dtNavMesh, m_tileHeight) == 44 &&
              offsetof(dtNavMesh, m_maxTiles) == 48 &&
              offsetof(dtNavMesh, m_tileLutSize) == 52 &&
              offsetof(dtNavMesh, m_tileLutMask) == 56 &&
              offsetof(dtNavMesh, m_posLookup) == 64 &&
              offsetof(dtNavMesh, m_tiles) == 80 &&
              offsetof(dtNavMesh, m_saltBits) == 88 &&
              offsetof(dtNavMesh, m_tileBits) == 92 &&
              offsetof(dtNavMesh, m_polyBits) == 96, "Review dtNavMesh layout");
static_assert(sizeof(dtMeshTile) == 104 &&
              offsetof(dtMeshTile, salt) == 0 &&
              offsetof(dtMeshTile, header) == 8 &&
              offsetof(dtMeshTile, polys) == 16 &&
              offsetof(dtMeshTile, verts) == 24 &&
              offsetof(dtMeshTile, links) == 32 &&
              offsetof(dtMeshTile, detailMeshes) == 40 &&
              offsetof(dtMeshTile, detailVerts) == 48 &&
              offsetof(dtMeshTile, detailTris) == 56 &&
              offsetof(dtMeshTile, bvTree) == 64 &&
              offsetof(dtMeshTile, next) == 96, "Review dtMeshTile layout");
static_assert(sizeof(dtMeshHeader) == 100 &&
              offsetof(dtMeshHeader, x) == 8 &&
              offsetof(dtMeshHeader, y) == 12 &&
              offsetof(dtMeshHeader, polyCount) == 24 &&
              offsetof(dtMeshHeader, vertCount) == 28 &&
              offsetof(dtMeshHeader, maxLinkCount) == 32 &&
              offsetof(dtMeshHeader, detailMeshCount) == 36 &&
              offsetof(dtMeshHeader, detailVertCount) == 40 &&
              offsetof(dtMeshHeader, detailTriCount) == 44 &&
              offsetof(dtMeshHeader, bvNodeCount) == 48 &&
              offsetof(dtMeshHeader, walkableClimb) == 68 &&
              offsetof(dtMeshHeader, bmin) == 72 &&
              offsetof(dtMeshHeader, bmax) == 84 &&
              offsetof(dtMeshHeader, bvQuantFactor) == 96, "Review dtMeshHeader layout");
static_assert(sizeof(dtPoly) == 32 &&
              offsetof(dtPoly, firstLink) == 0 &&
              offsetof(dtPoly, verts) == 4 &&
              offsetof(dtPoly, flags) == 28 &&
              offsetof(dtPoly, vertCount) == 30 &&
              offsetof(dtPoly, areaAndtype) == 31, "Review dtPoly layout");
static_assert(sizeof(dtPolyDetail) == 12 &&
              offsetof(dtPolyDetail, vertBase) == 0 &&
              offsetof(dtPolyDetail, triBase) == 4 &&
              offsetof(dtPolyDetail, vertCount) == 8 &&
              offsetof(dtPolyDetail, triCount) == 9, "Review dtPolyDetail layout");
static_assert(sizeof(dtLink) == 12 &&
              offsetof(dtLink, ref) == 0 &&
              offsetof(dtLink, next) == 4 &&
              offsetof(dtLink, edge) == 8 &&
              offsetof(dtLink, side) == 9 &&
              offsetof(dtLink, bmin) == 10 &&
              offsetof(dtLink, bmax) == 11, "Review dtLink layout");
static_assert(sizeof(dtBVNode) == 16 &&
              offsetof(dtBVNode, bmin) == 0 &&
              offsetof(dtBVNode, bmax) == 6 &&
              offsetof(dtBVNode, i) == 12, "Review dtBVNode layout");
static_assert(sizeof(dtNavMeshParams)==28 && offsetof(dtNavMeshParams,maxTiles)==20 &&
              offsetof(dtNavMesh,m_params)==0 && offsetof(dtNavMesh,m_nextFree)==72 &&
              offsetof(dtMeshTile,linksFreeList)==4 && offsetof(dtMeshTile,offMeshCons)==72 &&
              offsetof(dtMeshTile,data)==80 && offsetof(dtMeshTile,dataSize)==88 &&
              offsetof(dtMeshTile,flags)==92 && offsetof(dtPoly,neis)==16 &&
              offsetof(dtMeshHeader,offMeshConCount)==52 && offsetof(dtMeshHeader,offMeshBase)==56,
              "Review navigation_tiles.rs layout");
static_assert(sizeof(dtOffMeshConnection)==36 && offsetof(dtOffMeshConnection,poly)==28 &&
              offsetof(dtOffMeshConnection,side)==31 && offsetof(dtOffMeshConnection,userId)==32,
              "Review jump connection layout");
