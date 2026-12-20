// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
//! Display poses are interpolated for the active frame. A script can
//! replace a pose vector during DisplayMatrixUpdate, so each pass borrows
//! a fresh view and the second pass cannot exceed the original bone count.
use super::*;
use crate::movement::Vec3;
use crate::rig::draw;

type Matrix = [f32; 16];

pub(super) unsafe fn bind(bone: Ptr, scale: f32, rotation: &Matrix, position: Vec3) -> Matrix {
    unsafe {
        draw::bind(
            &*bone.add(PHYSICS_BONE_INITIAL_ROTATION).cast::<Matrix>(),
            bone.add(PHYSICS_BONE_INITIAL_POSITION)
                .cast::<Vec3>()
                .read(),
            scale,
            rotation,
            position,
        )
    }
}

unsafe fn sample(body: Ptr, weight: f32) -> (Matrix, Vec3) {
    unsafe {
        let mut rotation = [0.0f32; 16];
        let mut position = Vec3::ZERO;
        ffi::bullet_object_get_interp_weight_rotation(rotation.as_mut_ptr().cast(), body, weight);
        ffi::bullet_object_get_interp_weight_position(body, weight)
            .store((&raw mut position).cast());
        (rotation, position)
    }
}

pub(super) unsafe fn pose(rig: Ptr) {
    unsafe {
        let timer = ffi::global_game_timer();
        let weight = if rig.add(RIGGED_OBJECT_ANIMATED).read() != 0 {
            ffi::timer_get_interp_weight_x(
                timer,
                ffi::rigged_object_get_time_between_last_two_anim_updates(rig),
                ffi::rigged_object_get_time_since_last_anim_update(rig),
            )
        } else {
            ffi::timer_get_interp_weight(timer)
        };
        let bones =
            || view::elements::<112>(rig.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PHYSICS_BONES));
        let display = || view::elements::<64>(rig.add(RIGGED_OBJECT_DISPLAY_BONE_MATRICES));
        let scale = || rig.add(RIGGED_OBJECT_MODEL_CHAR_SCALE).cast::<f32>().read();
        let count = {
            let bodies = bones();
            let frames = display();
            for i in 0..bodies.len().min(frames.len()) {
                let bone = bodies.get(i);
                let body = bone.add(PHYSICS_BONE_BULLET_OBJECT).cast::<Ptr>().read();
                if body.is_null() {
                    continue;
                }
                let (rotation, position) = sample(body, weight);
                frames
                    .get(i)
                    .cast::<Matrix>()
                    .write(bind(bone, scale(), &rotation, position));
            }
            bodies.len()
        };
        {
            let _zone = crate::graphics::frame_timers::zone(c"Angelscript DisplayMatrixUpdate");
            ffi::as_context_call_script_function(
                rig.add(RIGGED_OBJECT_AS_CONTEXT).cast::<Ptr>().read(),
                rig.add(RIGGED_OBJECT_AS_FUNCS)
                    .add(DISPLAY_MATRIX_UPDATE)
                    .cast::<i32>()
                    .read(),
            );
        }
        let bodies = bones();
        let frames = display();
        let mounted = view::elements::<28>(rig.add(RIGGED_OBJECT_DISPLAY_BONE_TRANSFORMS));
        for i in 0..count.min(bodies.len()).min(frames.len()).min(mounted.len()) {
            let bone = bodies.get(i);
            let body = bone.add(PHYSICS_BONE_BULLET_OBJECT).cast::<Ptr>().read();
            if body.is_null() {
                continue;
            }
            let (rotation, position) = sample(body, weight);
            let factor = bone.add(PHYSICS_BONE_DISPLAY_SCALE).cast::<f32>().read();
            let m = &mut *frames.get(i).cast::<Matrix>();
            let anchor = draw::inflate(m, scale(), factor, &rotation, position);
            mounted.get(i).cast::<BoneTransform>().write(anchor);
        }
    }
}

pub(super) unsafe fn lod(rig: Ptr, online: Ptr) -> i32 {
    unsafe {
        let position = measure::average_position(rig);
        let active = ffi::active_cameras_get();
        let camera = Vec3::from(ffi::camera_get_pos(active));
        draw::lod(
            &position,
            &camera,
            ffi::camera_get_fov(active).cast::<f32>().read(),
            rig.add(RIGGED_OBJECT_CHAR_SCALE).cast::<f32>().read(),
            ffi::online_is_active(online),
            &*rig.add(RIGGED_OBJECT_MODEL_ID).cast::<[i32; 4]>(),
        )
    }
}

pub(super) unsafe fn vertex(rig: Ptr, id: i32) -> Vec3 {
    unsafe {
        let model = ffi::models_get_model(
            ffi::models_instance(),
            rig.add(RIGGED_OBJECT_MODEL_ID).cast::<i32>().read(),
        );
        let vertices = view::elements::<4>(model.add(MODEL_VERTICES))
            .read_slice::<f32>()
            .as_chunks::<3>()
            .0;
        let ids = view::elements::<16>(model.add(MODEL_BONE_IDS)).read_slice::<[f32; 4]>();
        let weights = view::elements::<16>(model.add(MODEL_BONE_WEIGHTS)).read_slice::<[f32; 4]>();
        let i = id as usize;
        let (Some(&[x, y, z]), Some(ids), Some(weights)) =
            (vertices.get(i), ids.get(i), weights.get(i))
        else {
            return Vec3::ZERO;
        };
        let bones = view::elements::<64>(rig.add(RIGGED_OBJECT_DISPLAY_BONE_MATRICES))
            .read_slice::<Matrix>();
        draw::skin(bones, Vec3(x, y, z), ids, weights)
    }
}

pub(super) unsafe fn remember(rig: Ptr, bones: Ptr) {
    unsafe {
        let frame = crate::main::engine::render::displayed_frame();
        let tag = rig.add(RIGGED_OBJECT_TAA_BONES_FRAME).cast::<u64>();
        let last = tag.read();
        if last == frame {
            return;
        }
        let previous = rig.add(RIGGED_OBJECT_TAA_BONES);
        let current = previous.add(24);
        ffi::vector_swap(previous, current);
        if last.checked_add(1) != Some(frame) {
            ffi::vector_clear(previous);
        }
        ffi::vector_assign(current, bones);
        tag.write(frame);
    }
}

pub(super) unsafe fn motion_blur(graphics: Ptr) -> bool {
    unsafe {
        graphics
            .add(GRAPHICS_CONFIG)
            .add(GRAPHICS_CONFIG_MOTION_BLUR_AMOUNT)
            .cast::<f32>()
            .read()
            > 0.01
    }
}

#[derive(Default)]
struct MotionScratch {
    output: Vec<Vec3>,
    joints: Vec<draw::BlurBone>,
    resolved: Vec<Vec3>,
}

// Static display scratch in the original client. Each render worker keeps
// its own allocation, and a nested draw cannot borrow the active buffer.
thread_local! {
    static VELOCITIES: std::cell::Cell<MotionScratch> = std::cell::Cell::default();
}

pub(super) unsafe fn velocity(rig: Ptr, model: Ptr, count: i32, graphics: Ptr) {
    unsafe {
        use crate::view::vector::bits;
        let Ok(n) = usize::try_from(count) else {
            return;
        };
        let Some(bytes) = n
            .checked_mul(size_of::<Vec3>())
            .and_then(|v| u32::try_from(v).ok())
        else {
            return;
        };
        let mut scratch = VELOCITIES.take();
        let MotionScratch {
            output,
            joints,
            resolved,
        } = &mut scratch;
        output.resize(n, Vec3::ZERO);
        let ids = view::elements::<16>(model.add(MODEL_BONE_IDS)).read_slice::<[f32; 4]>();
        let weights = view::elements::<16>(model.add(MODEL_BONE_WEIGHTS)).read_slice::<[f32; 4]>();
        if motion_blur(graphics) && ids.len() >= n && weights.len() >= n {
            let _zone = crate::graphics::frame_timers::zone(c"Calculate vertex velocities");
            let s = rig.add(RIGGED_OBJECT_SKELETON);
            let animated = rig.add(RIGGED_OBJECT_ANIMATED).read() != 0;
            let parents = view::elements::<4>(s.add(SKELETON_PARENTS)).read_slice::<i32>();
            let fixed = s.add(SKELETON_FIXED_OBJ);
            let active = bits::size(fixed);
            let physics = view::elements::<112>(s.add(SKELETON_PHYSICS_BONES));
            let proxy = rig.add(RIGGED_OBJECT_NETWORK_PROXY).cast::<bool>().read();
            let prev = rig.add(RIGGED_OBJECT_TAA_BONES);
            let previous = view::elements::<64>(prev).read_slice::<Matrix>();
            let current = view::elements::<64>(prev.add(24)).read_slice::<Matrix>();
            let dt = if proxy {
                crate::main::engine::render::display_delta()
            } else {
                0.
            };
            let scale = rig.add(RIGGED_OBJECT_MODEL_CHAR_SCALE).cast::<f32>().read();
            let continuous =
                previous.len() == physics.len() as usize && current.len() == previous.len();
            joints.clear();
            joints.extend((0..physics.len()).map(|i| {
                let bone = physics.get(i);
                let mut velocity = Vec3::ZERO;
                if proxy {
                    if continuous {
                        let pivot = bone
                            .add(PHYSICS_BONE_INITIAL_POSITION)
                            .cast::<Vec3>()
                            .read();
                        velocity = draw::stream_velocity(
                            &previous[i as usize],
                            &current[i as usize],
                            pivot,
                            scale,
                            dt,
                        );
                    }
                } else {
                    let body = bone.add(PHYSICS_BONE_BULLET_OBJECT).cast::<Ptr>().read();
                    if !body.is_null() {
                        ffi::bullet_object_get_linear_velocity(body)
                            .store((&raw mut velocity).cast());
                    }
                }
                let parent = if !animated && i < active && bits::value(fixed, i) {
                    parents.get(i as usize).copied().unwrap_or(-1)
                } else {
                    -1
                };
                draw::BlurBone { velocity, parent }
            }));
            draw::skin_velocities(joints, ids, weights, output, resolved);
        } else {
            output.fill(Vec3::ZERO);
        }
        let vbo = rig.add(RIGGED_OBJECT_VEL_VBO);
        ffi::vbo_ring_container_set_hint(vbo, bytes, K_VBO_DYNAMIC as i8);
        ffi::vbo_ring_container_fill(vbo, bytes, output.as_mut_ptr().cast());
        VELOCITIES.set(scratch);
    }
}
