"""Adapt Bullet's native contact buffers and broadphase trees for Rust."""
from hashlib import sha256
from pathlib import Path
from bullet_threads import guard
from contacts_joints import patch_joints
from game_bodies import patch_bodies

SOURCE = "Source/Physics/bulletworld.cpp"
_EXPECTED = "0166789ab1177d4b68db91d95c9038234406b1a8c7e0a844d806ea4003fd0123"

_QUERIES = """\
#include <Objects/object.h>
#include <cstddef>
#include <type_traits>

static_assert(std::is_same<btScalar, float>::value, "contact math requires single-precision Bullet");
extern "C" {
void lich_contact_triangle(const float*,const float*,const float*,const float*,const float*,const float*,float*);
void lich_contact_material(float, float, float, float, float *, float *);
int lich_contact_effect(const float *, const float *, float, int, float, float *);
int lich_contact_valid_sweep(const float *, const float *);
void lich_contact_capsule(const float *, const float *, float, float *);
void lich_contact_ray_point(const float *, const float *, float, float *);
}

static vec3 RayContactPoint(const vec3 &start, const vec3 &end, float fraction) {
    vec3 point;
    lich_contact_ray_point(start.entries, end.entries, fraction, point.entries);
    return point;
}

"""

_SLIDE = """\
static_assert(sizeof(int) == 4 && sizeof(float) == 4 &&
              sizeof(vec3) == 12 && offsetof(vec3, entries) == 0, "unexpected vector layout");
static_assert(std::is_standard_layout<SlideCollisionContact>::value &&
              alignof(SlideCollisionContact) == 4 && sizeof(SlideCollisionContact) == 44 &&
              offsetof(SlideCollisionContact, point) == 0 &&
              offsetof(SlideCollisionContact, normal) == 12, "contact layout changed");
extern "C" {
void lich_contact_slide(const float *, float, const float *, const SlideCollisionContact *,
                        std::size_t, float *);
}

vec3 BulletWorld::ApplySphereSlide(const vec3 &pos, float radius, SlideCollisionInfo &info) {
    vec3 result;
    lich_contact_slide(pos.entries, radius, nullptr, info.contacts.data(),
                       info.contacts.size(), result.entries);
    return result;
}

vec3 BulletWorld::ApplyScaledSphereSlide(const vec3 &pos, float radius,
                                         const vec3 &scale, SlideCollisionInfo &info) {
    vec3 result;
    lich_contact_slide(pos.entries, radius, scale.entries, info.contacts.data(),
                       info.contacts.size(), result.entries);
    return result;
}

"""

_TREE = """\
struct LichRayNode {
    float low[3], high[3];
    const void *children[2];
};
extern "C" {
static void ReadRayNode(const void *handle, LichRayNode *out) {
    const auto *node = static_cast<const btDbvtNode *>(handle);
    for (int i = 0; i < 3; ++i) {
        out->low[i] = node->volume.Mins()[i];
        out->high[i] = node->volume.Maxs()[i];
    }
    out->children[0] = node->isleaf() ? nullptr : node->childs[0];
    out->children[1] = node->isleaf() ? nullptr : node->childs[1];
}
int lich_contact_may_hit(const float *, const float *, const void *, const void *,
                         void (*)(const void *, LichRayNode *));
}

bool BulletWorld::RayMayHit(const vec3 &start, const vec3 &end) const {
    const auto *tree = static_cast<const btDbvtBroadphase *>(broadphase_interface_);
    if (!tree) return true;
    return lich_contact_may_hit(start.entries, end.entries, tree->m_sets[0].m_root,
                                tree->m_sets[1].m_root, ReadRayNode);
}

"""

_IMPACT = """\
    vec3 collision_point;
    bool true_impact = lich_contact_effect(&pt.getPositionWorldOnA()[0], &pt.getPositionWorldOnB()[0],
                                           pt.getDistance(), pt.getLifeTime(), pt.getAppliedImpulse(),
                                           collision_point.entries);

"""


def patch(source: str) -> str:
    if sha256(source.encode()).hexdigest() != _EXPECTED:
        raise RuntimeError(f"{SOURCE} has changed. Check the Rust contact port before updating its digest.")

    def span(begin, end, replacement):
        nonlocal source
        left = source.index(begin)
        right = source.index(end, left)
        source = source[:left] + replacement + source[right:]

    span("inline btScalar calculateCombinedFriction(", "static bool CustomMaterialCombinerCallback(", _QUERIES)
    span("        btVector3 tri_normal;", "    // Uncomment to draw collision normals", """
        const auto& basis=colObj1Wrap->getWorldTransform().getBasis();
        btVector3 normal(0,0,0);
        lich_contact_triangle(&tri_shape->getVertexPtr(0)[0],&tri_shape->getVertexPtr(1)[0],
                              &tri_shape->getVertexPtr(2)[0],&basis[0][0],&basis[1][0],&basis[2][0],&normal[0]);
        cp.m_normalWorldOnB=normal;
    }
""")
    span("void BulletWorld::HandleCollisionEffects() {", "void BulletWorld::UpdateBulletObjectTransforms() {", "")
    span("void BulletWorld::Update(float timestep)", "void BulletWorld::GetConvexHullCollisions(",
         Path(__file__).with_name("contact_frame.inc").read_text()+"\n")
    span("    cp.m_combinedFriction =", "    return true;", """\
    float friction = 0, restitution = 0;
    lich_contact_material(friction0, friction1, restitution0, restitution1, &friction, &restitution);
    cp.m_combinedFriction = friction;
    cp.m_combinedRestitution = restitution;
""")
    span("struct DepthWithID {", "vec3 BulletWorld::CheckSphereCollisionSlide(", _SLIDE)
    span("static bool SegmentCrossesBox(", "const btCollisionObject *BulletWorld::CheckRayCollision(", _TREE)
    span("    bool true_impact = false;", "    CollideInfo collide_info;", _IMPACT)
    span("    if (cb.true_closest_hit_fraction == 1.0f)", "\n}", """\
    vec3 result;
    lich_contact_capsule(start.entries, end.entries, cb.true_closest_hit_fraction, result.entries);
    return result;""")

    for old, new, count in (
        ("length_squared(start - end) > std::numeric_limits<float>::epsilon()",
         "lich_contact_valid_sweep(start.entries, end.entries)", 2),
        ("end * callback.m_closestHitFraction +\n                     start * (1.0f - callback.m_closestHitFraction)",
         "RayContactPoint(start, end, callback.m_closestHitFraction)", 1),
        ("end * callback.m_closestHitFraction +\n                 start * (1.0f - callback.m_closestHitFraction)",
         "RayContactPoint(start, end, callback.m_closestHitFraction)", 1),
        ("end * ci.hit_fraction + start * (1.0f - ci.hit_fraction)",
         "RayContactPoint(start, end, ci.hit_fraction)", 1),
        ("end * cb.m_closestHitFraction + start * (1.0f - cb.m_closestHitFraction)",
         "RayContactPoint(start, end, cb.m_closestHitFraction)", 1),
    ):
        if source.count(old) != count:
            raise RuntimeError(f"Unexpected ray or sweep math in {SOURCE}")
        source = source.replace(old, new)
    # Private character worlds can be initialized while another world
    # is live. Publish the sole game callback once, before creating a world.
    source = source.replace("gContactAddedCallback = CustomMaterialCombinerCallback;",
        """static const bool installed = []() {
        gContactAddedCallback = CustomMaterialCombinerCallback;
        return true;
    }();
    (void)installed;""")
    return guard(patch_bodies(patch_joints(source)), "void BulletWorld::Update(float timestep)", "BulletWorld::GetCollisions() {")
