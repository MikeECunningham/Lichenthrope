// SPDX-License-Identifier: Apache-2.0
//! Entry points for the C++ collision comparison driver only. The production
//! game connects the same Rust functions to typed callback tables directly.
use crate::{
    Ptr,
    physics::{bulletcollision as query, bulletworld as world},
    view::Components,
};

#[unsafe(export_name = "_ZN11BulletWorldC1Ev")]
unsafe extern "C" fn initialize(this: Ptr) {
    unsafe { world::initialize_bullet_world_bullet_world(this) }
}

#[unsafe(export_name = "_ZN11BulletWorld16ApplySphereSlideERK4vec3fR18SlideCollisionInfo")]
unsafe extern "C" fn slide(this: Ptr, pos: Ptr, radius: f32, info: Ptr) -> Components<3> {
    unsafe { world::bullet_world_apply_sphere_slide(this, pos, radius, info) }
}

#[unsafe(export_name = "_ZN11BulletWorld22ApplyScaledSphereSlideERK4vec3fS2_R18SlideCollisionInfo")]
unsafe extern "C" fn scaled(
    this: Ptr,
    pos: Ptr,
    radius: f32,
    scale: Ptr,
    info: Ptr,
) -> Components<3> {
    unsafe { world::bullet_world_apply_scaled_sphere_slide(this, pos, radius, scale, info) }
}

#[unsafe(export_name = "_ZNK11BulletWorld9RayMayHitERK4vec3S2_")]
unsafe extern "C" fn ray(this: Ptr, a: Ptr, b: Ptr) -> bool {
    unsafe { world::bullet_world_ray_may_hit(this, a, b) }
}

#[unsafe(export_name = "_ZN20ContactSlideCallback15addSingleResultER15btManifoldPointPK24btCollisionObjectWrapperiiS4_ii")]
unsafe extern "C" fn contact(
    this: Ptr,
    point: Ptr,
    a: Ptr,
    i: i32,
    j: i32,
    b: Ptr,
    k: i32,
    l: i32,
) -> f32 {
    unsafe { query::contact_slide_callback_add_single_result(this, point, a, i, j, b, k, l) }
}

#[unsafe(export_name = "_ZN18SweptSlideCallback15addSingleResultERN16btCollisionWorld17LocalConvexResultEb")]
unsafe extern "C" fn sweep(this: Ptr, hit: Ptr, world_normal: bool) -> f32 {
    unsafe { query::swept_slide_callback_add_single_result(this, hit, world_normal) }
}

#[unsafe(export_name = "_ZN23SimpleRayResultCallback15addSingleResultERN16btCollisionWorld14LocalRayResultEb")]
unsafe extern "C" fn simple(this: Ptr, hit: Ptr, world_normal: bool) -> f32 {
    unsafe { query::simple_ray_result_callback_add_single_result(this, hit, world_normal) }
}

#[unsafe(export_name = "_ZN26SimpleRayTriResultCallback15addSingleResultERN16btCollisionWorld14LocalRayResultEb")]
unsafe extern "C" fn triangle(this: Ptr, hit: Ptr, world_normal: bool) -> f32 {
    unsafe { query::simple_ray_tri_result_callback_add_single_result(this, hit, world_normal) }
}
