// Copyright 2022 Wolfire Games LLC. Apache-2.0. Bullet callback adapters.
#include <cstddef>
#include <cstring>
#include <type_traits>

namespace {
struct RayHit {
    int triangle;
    bool accepted;
};
static_assert(sizeof(RayHit) == 8 && offsetof(RayHit, accepted) == 4, "Unexpected ray result layout");
struct ContactFace {
    float vertices[3][3], rotation[4];
};
struct SweepFace {
    float vertices[3][3], scale[3], rows[3][3], origin[3];
};
static_assert(std::is_same<btScalar, float>::value && sizeof(float) == 4 && sizeof(int) == 4,
              "Slide callbacks require single-precision Bullet and int mesh indices");
static_assert(sizeof(ContactFace) == 13 * sizeof(float) && sizeof(SweepFace) == 24 * sizeof(float),
              "Unexpected triangle layout");

extern "C" {
RayHit lich_solve_ray(float, float, const float *, const int *, float *);
void lich_solve_contact(const ContactFace *, const float *, const float *, float *, float *);
void lich_solve_sweep(const SweepFace *, const float *, const float *, const float *, const float *,
                      const float *, float, float *, float *, float *, float *);
}

void CopySurfaceOwner(const btCollisionObject *hit, int triangle, SlideCollisionContact &contact) {
    const auto *body = hit ? static_cast<const BulletObject *>(hit->getUserPointer()) : nullptr;
    if (!body || !body->owner_object) return;
    const auto *owner = body->owner_object;
    contact.obj_id = owner->GetID();
    if (owner->GetType() != _env_object) return;
    contact.tri = triangle;
    const auto &normals = static_cast<const EnvObject *>(owner)->normal_override_custom;
    if (static_cast<unsigned>(triangle) < normals.size()) contact.custom_normal = normals[triangle].xyz();
}

// Overgrowth generates these meshes with indexed float triples. Borrow the
// locked storage only long enough to copy the three local-space vertices.
bool ReadSweepFace(const btTriangleMeshShape &mesh, int triangle, const btVector3 &scale,
                   const btTransform &world, SweepFace &out) {
    const auto *data = mesh.getMeshInterface();
    if (!data || data->getNumSubParts() <= 0) return false;
    const unsigned char *vertices = nullptr, *indices = nullptr;
    int vertex_count = 0, face_count = 0, vertex_stride = 0, face_stride = 0;
    PHY_ScalarType vertex_type = PHY_FIXEDPOINT88, index_type = PHY_FIXEDPOINT88;
    data->getLockedReadOnlyVertexIndexBase(&vertices, vertex_count, vertex_type, vertex_stride,
                                           &indices, face_stride, face_count, index_type, 0);
    bool valid = vertices && indices && triangle >= 0 && triangle < face_count &&
                 vertex_type == PHY_FLOAT && index_type == PHY_INTEGER &&
                 vertex_stride >= 12 && face_stride >= 12;
    if (valid) {
        int ids[3];
        std::memcpy(ids, indices + std::size_t(triangle) * face_stride, sizeof(ids));
        for (int i = 0; i < 3; ++i) {
            if (ids[i] < 0 || ids[i] >= vertex_count) {
                valid = false;
                break;
            }
            std::memcpy(out.vertices[i], vertices + std::size_t(ids[i]) * vertex_stride, sizeof(out.vertices[i]));
        }
    }
    data->unLockReadOnlyVertexBase(0);
    if (!valid) return false;
    for (int i = 0; i < 3; ++i) {
        out.scale[i] = scale[i];
        out.origin[i] = world.getOrigin()[i];
        std::memcpy(out.rows[i], &world.getBasis()[i][0], sizeof(out.rows[i]));
    }
    return true;
}
}  // namespace

btScalar ContactSlideCallback::addSingleResult(
    btManifoldPoint &cp, const btCollisionObjectWrapper *, int, int,
    const btCollisionObjectWrapper *hit, int, int index) {
    collision_info.contacts.emplace_back();
    auto &contact = collision_info.contacts.back();
    ContactFace face;
    const ContactFace *surface = nullptr;
    if (single_sided && hit->getCollisionShape()->getShapeType() == TRIANGLE_SHAPE_PROXYTYPE) {
        const auto *tri = static_cast<const btTriangleShape *>(hit->getCollisionShape());
        for (int i = 0; i < 3; ++i)
            std::memcpy(face.vertices[i], &tri->getVertexPtr(i)[0], sizeof(face.vertices[i]));
        const auto q = hit->getWorldTransform().getRotation();
        std::memcpy(face.rotation, &q[0], sizeof(face.rotation));
        CopySurfaceOwner(hit->getCollisionObject(), index, contact);
        surface = &face;
    }
    lich_solve_contact(surface, &cp.m_normalWorldOnB[0], &cp.m_positionWorldOnB[0],
                       contact.normal.entries, contact.point.entries);
    return 1.0f;
}

btScalar SweptSlideCallback::addSingleResult(btCollisionWorld::LocalConvexResult &result, bool world_normal) {
    collision_info.contacts.emplace_back();
    auto &contact = collision_info.contacts.back();
    const auto *hit = result.m_hitCollisionObject;
    const auto *shape = hit->getCollisionShape();
    const auto &world = hit->getWorldTransform();
    const int type = shape->getShapeType();
    const bool scaled = type == SCALED_TRIANGLE_MESH_SHAPE_PROXYTYPE;
    SweepFace face;
    const SweepFace *surface = nullptr;
    if (single_sided && result.m_localShapeInfo && (scaled || type == TRIANGLE_MESH_SHAPE_PROXYTYPE)) {
        const auto *mesh = scaled ? static_cast<const btScaledBvhTriangleMeshShape *>(shape)->getChildShape()
                                  : static_cast<const btTriangleMeshShape *>(shape);
        const int triangle = result.m_localShapeInfo->m_triangleIndex;
        if (!ReadSweepFace(*mesh, triangle, shape->getLocalScaling(), world, face)) return 1.0f;
        CopySurfaceOwner(hit, triangle, contact);
        surface = &face;
    }
    // Bullet supplies world normals for scaled meshes even when its flag is false.
    btQuaternion rotation;
    const float *local_to_world = nullptr;
    if (!world_normal && !scaled) {
        rotation = world.getRotation();
        local_to_world = &rotation[0];
    }
    lich_solve_sweep(surface, local_to_world, &start_pos[0], &end_pos[0],
                     &result.m_hitNormalLocal[0], &result.m_hitPointLocal[0], result.m_hitFraction,
                     &true_closest_hit_fraction, &m_closestHitFraction, contact.normal.entries,
                     contact.point.entries);
    return 1.0f;
}

btScalar SimpleRayTriResultCallback::addSingleResult(btCollisionWorld::LocalRayResult &ray, bool) {
    const auto *info = ray.m_localShapeInfo;
    const auto hit = lich_solve_ray(ray.m_hitFraction, m_closestHitFraction, &ray.m_hitNormalLocal[0],
                                    info ? &info->m_triangleIndex : nullptr, m_hit_normal.entries);
    if (hit.accepted) {
        m_closestHitFraction = ray.m_hitFraction;
        m_collisionObject = ray.m_collisionObject;
        m_tri = hit.triangle;
        m_object = static_cast<BulletObject *>(ray.m_collisionObject->getUserPointer());
    }
    return m_closestHitFraction;
}

btScalar SimpleRayResultCallback::addSingleResult(btCollisionWorld::LocalRayResult &ray, bool) {
    const auto hit = lich_solve_ray(ray.m_hitFraction, m_closestHitFraction, &ray.m_hitNormalLocal[0],
                                    nullptr, m_hit_normal.entries);
    if (hit.accepted) {
        m_closestHitFraction = ray.m_hitFraction;
        m_collisionObject = ray.m_collisionObject;
    }
    return m_closestHitFraction;
}
