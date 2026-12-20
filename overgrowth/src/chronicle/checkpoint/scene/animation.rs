//! Rebuild the clip bindings before the event cursor and movement deltas.
//! The next frame can reuse the previous translation after a seek, and all
//! three blend buffers can contribute to the next root motion.
use super::*;

fn reader(a: &mut Archive, p: Handle) -> Result<()> {
    unsafe {
        let clip = Clip::get(p);
        let base = table::clip_path(clip.anim, a)?;
        let extra = table::clip_path(clip.blend_anim, a)?;
        read!(a, clip, mobile, super_mobile, mirrored, speed_mult);
        if a.loading() {
            table::rebind_clips(p, clip.blend_anim, &base, &extra)?;
        }
        if !base.is_empty() {
            read!(
                a,
                clip,
                normalized_time,
                next_event,
                last_offset,
                last_rotation,
                skip_offset
            );
        }
        a.text(&mut *clip.callback_string)?;
        read!(a, clip, id0, id1, id2, id3);
        table::events(clip.events, a)
    }
}

fn fades(a: &mut Archive, p: Handle) -> Result<()> {
    unsafe { Fades::get(p) }.fade_out.list(a, |a, p| {
        let fade = unsafe { Fade::get(p) };
        reader(a, fade.reader)?;
        unsafe { table::blend(fade.blendmap, a)? };
        read!(a, fade, opac, fade_speed, overshoot);
        Ok(())
    })
}

fn player(a: &mut Archive, p: Handle) -> Result<()> {
    let c = unsafe { Playback::get(p) };
    fades(a, c.fades)?;
    c.layers.list(a, |a, p| {
        let l = unsafe { Layer::get(p) };
        fades(a, l.fade_out)?;
        reader(a, l.reader)?;
        read!(a, l, fade_opac, opac, opac_mult, fade_speed, fading, id);
        Ok(())
    })?;
    reader(a, c.reader)?;
    unsafe { table::blend(c.blendmap, a)? };
    unsafe {
        a.text(&mut *c.current_anim)?;
    }
    read!(
        a,
        c,
        previous_offset,
        temp_offset,
        alternate_offset,
        rotation_matrix,
        delta_offset_overflow,
        delta_rotation_overflow,
        special_rotation,
        flags
    );
    Ok(())
}

fn skeleton(
    a: &mut Archive,
    physics: &mut Physics,
    sk: Handle,
    animated: bool,
    was_animated: bool,
) -> Result<()> {
    let s = unsafe { SkeletonState::get(sk) };
    a.matches(s.bones.len as u32)?;
    a.matches(s.joints.len as u32)?;
    if a.loading() && !was_animated {
        unsafe { table::link(sk, false) }
    }
    s.joints.visit(|p| unsafe {
        let j = JointState::get(p);
        read!(a, j, fixed_joint_enabled);
        physics.constraint(a, j.joint)?;
        physics.constraint(a, j.fixed)
    })?;
    a.matches(s.extra.len as u32)?;
    s.extra
        .visit(|slot| unsafe { physics.constraint(a, slot.cast::<Handle>().read()) })?;
    s.bones.visit(|p| unsafe {
        let b = BoneState::get(p);
        physics.object(a, b.body)?;
        physics.object(a, b.proxy)
    })?;
    if a.loading() && !animated {
        unsafe { table::link(sk, true) }
    }
    unsafe { physics.scene(a, s.collision) }
}

pub(super) unsafe fn rig(a: &mut Archive, physics: &mut Physics, p: Handle) -> Result<()> {
    unsafe {
        let r = Rig::get(p);
        let was_animated = r.animated.flag()?;
        pose(a, ObjectState::get(p))?;
        read!(
            a,
            r,
            old_root_bone,
            velocity,
            old_time,
            current_pos,
            next_pos,
            last_pos,
            primary_weapon_id,
            first_ragdoll_frame,
            ragdoll_strength,
            animated,
            total_ik_offset,
            ik_enabled,
            total_center_offset,
            total_rotation,
            anim_update_period,
            max_time_until_next_anim_update,
            time_until_next_anim_update,
            curr_anim_update_time,
            prev_anim_update_time,
            char_anim_flags,
            floor_height,
            camera_translation,
            pose_step_,
            pose_compute_,
            twist_done_
        );
        a.text(&mut *r.char_anim_override)?;
        a.text(&mut *r.char_anim)?;
        r.animation_frame_bone_matrices.flat(a)?;
        r.cached_animation_frame_bone_matrices.flat(a)?;
        r.unmodified_transforms.flat(a)?;
        r.ik_offset.flat(a)?;
        // Foot planting can run before the next evaluated pose. It reads
        // the preceding sample, including the last bone of each named path.
        let count = SkeletonState::get(r.skeleton).bones.len;
        r.blended_bone_paths.list(a, |a, p| {
            let mut path = BonePath::get(p);
            a.text(&mut *path.label)?;
            path.path.resize(a)?;
            if path.path.stride != 4 {
                return Err("unexpected bone index width");
            }
            path.path.visit(|k| {
                a.field(k, 4)?;
                if k.cast::<u32>().read() as usize >= count {
                    return Err("invalid IK path");
                }
                Ok(())
            })?;
            read!(a, path, weight, transform, unmodified_transform);
            Ok(())
        })?;
        table::soft_bones(r.soft_ik_bones, a)?;
        table::blend(r.status_keys, a)?;
        table::weapon_pose(r.weap_anim_info_map, a)?;
        table::offsets(r.weapon_offset, a)?;
        table::offsets(r.weapon_offset_retarget, a)?;
        player(a, r.anim_client)?;
        skeleton(a, physics, r.skeleton, r.animated.flag()?, was_animated)?;
        if a.loading() {
            // Rebind the selected item after restoring equipment, then
            // invalidate renderer-only caches for the first visible pose.
            if !r.character_script_getter.is_null() {
                table::primary(p, r.primary_weapon_id.ptr.cast::<i32>().read());
            }
            r.needs_matrix_update.ptr.cast::<bool>().write(true);
            r.taa_bones_frame_.ptr.cast::<u64>().write(u64::MAX);
        }
    }
    Ok(())
}
