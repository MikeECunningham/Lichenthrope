"""Keep the engine's Recast class storage and file access."""
from hashlib import sha256

SOURCE = "Source/AI/input_geom.cpp"


def patch(source):
    if sha256(source.encode()).hexdigest() != "f1be012e41d22fe809201966c125824e329b94cc8910fc90172940487aacb340":
        raise ValueError("Reconcile {} with nav_input.rs".format(SOURCE))
    return (source[:source.index("static bool intersectSegmentTriangle")] +
            source[source.index("InputGeom::InputGeom()"):source.index("static bool isectSegAABB")] +
            """
static_assert(sizeof(rcChunkyTriMeshNode) == 24 && sizeof(rcChunkyTriMesh) == 32, "Recast mesh layout changed");
extern "C" bool lich_nav_raycast(const rcChunkyTriMesh*,const float*,int,const float*,const float*,const float*,const float*,float*);
bool InputGeom::raycastMesh(float* src, float* dst, float& tmin) {
    if (!m_mesh || !m_chunkyMesh) return false;
    return lich_nav_raycast(m_chunkyMesh, m_mesh->getVerts(), m_mesh->getVertCount(), m_meshBMin, m_meshBMax, src, dst, &tmin);
}

""" + source[source.index("void InputGeom::addOffMeshConnection"):])
