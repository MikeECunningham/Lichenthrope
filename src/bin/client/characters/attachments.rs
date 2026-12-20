//! Read the local ANM item socket in palm or pelvis space. The static
//! grip is the fallback for clips without a keyed item track.
use super::*;
use lichenthrope::animation::{Socket, frames_with_sockets};

const HAND: usize = 24;
fn relative(bones: &[u8], socket: Socket<'_>, bone: usize) -> Option<Mat4> {
    let transform = Bytes(bones.get(bone * 64..)?).matrix()?;
    let item = Bytes(socket.matrix).matrix()?;
    let local = transform.inverse() * item;
    (local.is_finite()
        && local.w_axis.truncate().length() < 1.
        && (local.determinant() - 1.).abs() < 0.04)
        .then_some(local)
}

pub(super) fn track(bones: &[u8], socket: Option<Socket<'_>>) -> Option<Transform> {
    let socket = socket?;
    if socket.bone != HAND as i32 || !(0.5..=1.).contains(&f32::from_bits(socket.weight)) {
        return None;
    }
    Some(Transform::from_matrix(relative(bones, socket, HAND)?))
}

impl Clip {
    pub(super) fn socket(&self, progress: f32) -> Option<Mat4> {
        let (a, b, alpha) = self.pair(progress);
        let (a, b) = (a.socket?, b.socket?);
        Some(Mat4::from_rotation_translation(
            a.rotation.slerp(b.rotation, alpha),
            a.translation.lerp(b.translation, alpha),
        ))
    }
}

fn read(dir: &Path, name: &str, bone: usize) -> Option<Mat4> {
    let data = fs::read(dir.join(format!("Animations/r_{name}.anm"))).ok()?;
    let mut value = None;
    frames_with_sockets(&data, |_, bones, _, socket| {
        if value.is_none() && bones.len() == BASE * 64 {
            value = relative(bones, socket?, bone);
        }
        Some(())
    })?;
    value
}

#[derive(Default)]
pub(super) struct Sockets {
    grip: Option<Mat4>,
    staff: Option<Mat4>,
    sword: Option<Mat4>,
    hip: Option<Mat4>,
}
impl Sockets {
    pub fn read(dir: &Path) -> Self {
        Self {
            grip: read(dir, "dogweapongrip", HAND),
            staff: read(dir, "staffgrip", HAND),
            sword: read(dir, "rapiergrip", HAND),
            hip: read(dir, "dogweaponsheathed", 0),
        }
    }
}

pub(super) struct Pose<'a> {
    pub root: Transform,
    pub bones: &'a [Bone],
    pub skin: &'a [Mat4],
    pub authored: Option<Mat4>,
}

impl Cast {
    pub(super) fn mounted(&self, pose: &Pose<'_>, gear: Gear, slot: usize) -> Option<Transform> {
        let sockets = &self.sockets;
        let offset = match gear {
            Gear::Empty => return None,
            Gear::Sword => sockets.sword?,
            Gear::Staff => sockets.staff?,
            Gear::Dagger | Gear::Spear => sockets.grip?,
        };
        let (bone, reference, basis) = match slot {
            0 if pose.authored.is_some() => (
                HAND,
                HAND,
                pose.authored? * sockets.grip?.inverse() * offset,
            ),
            0 => (HAND, HAND, offset),
            1 => (11, HAND, offset),
            2 | 3 => (0, 0, sockets.hip? * sockets.grip?.inverse() * offset),
            _ => return None,
        };
        let mut local = Mat4::from_quat(self.reference[reference].axis)
            * basis
            * Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2);
        if matches!(slot, 1 | 2) {
            mirror(&mut local)
        }
        let mid = (pose.bones[bone].joint + pose.bones[bone].end) * 0.5;
        let frame = pose.skin[bone] * Mat4::from_translation(mid) * local;
        let rotation = pose.root.rotation * Quat::from_mat4(&frame).normalize();
        let translation = pose.root.transform_point(frame.w_axis.truncate());
        (translation.is_finite() && rotation.is_finite())
            .then(|| Transform::from_translation(translation).with_rotation(rotation))
    }
}

// Stock two-handed clips generally author only the main item track.
// Measure the other palm in *item* space at each key, preserving the
// slide along the shaft during e.g. a thrust, not a fixed hand spacing.
const SUPPORT: usize = 11;
pub(super) fn support(bones: &[u8], socket: Option<Socket<'_>>) -> Option<Vec3> {
    let socket = socket?;
    let p = relative(bones, socket, SUPPORT)?
        .inverse()
        .w_axis
        .truncate();
    (socket.bone == HAND as i32 && p.is_finite()).then_some(p)
}

impl Clip {
    fn palm_goal(&self, t: f32, pose: &[Mat4], bones: &[Bone], reference: &[Bone]) -> Option<Vec3> {
        let (a, b, alpha) = self.pair(t);
        let primary = (bones[HAND].joint + bones[HAND].end) * 0.5;
        let frame = pose[HAND]
            * Mat4::from_rotation_translation(reference[HAND].axis, primary)
            * self.socket(t)?;
        Some(frame.transform_point3(a.support?.lerp(b.support?, alpha)))
    }

    pub(super) fn align_support(
        &self,
        t: f32,
        pose: &mut [Mat4],
        bones: &[Bone],
        reference: &[Bone],
    ) {
        let Some(target) = self.palm_goal(t, pose, bones, reference) else {
            return;
        };
        let palm =
            pose[SUPPORT].transform_point3((bones[SUPPORT].joint + bones[SUPPORT].end) * 0.5);
        // Follow the keyed finger release, leaving the arm free during
        // throw follow-through. Do not stretch if a smaller rig can't reach.
        let weight = f32::from(self.shapes(t)[0]) / 255.;
        reach_limb(pose, bones, 6, 15, (target - palm) * weight);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires a local Overgrowth installation"]
    fn installed_secondary_grip_follows_keys_without_dislocating_elbow() {
        let mut cast = Cast::default();
        cast.begin(
            &mut Assets::default(),
            &mut Assets::default(),
            &mut Assets::default(),
        );
        for body in cast.bodies.iter().flatten() {
            let bones = &body.bones;
            let mut contacts = 0;
            let mut before = 0.;
            let mut after = 0.;
            for name in [
                "bigdogswordarmstance",
                "bigdogswordattackover",
                "spearrun",
                "spearstance",
                "spearcrouchstance",
                "spearblockright",
                "spearstab",
                "spearsweep",
            ] {
                let clip = &cast.clips[name];
                for f in 0..=16 {
                    let t = f as f32 / 16.;
                    let mut pose = clip.pose(t, bones);
                    let target = clip.palm_goal(t, &pose, bones, &cast.reference).unwrap();
                    let distance =
                        |pose: &[Mat4]| {
                            target.distance(pose[SUPPORT].transform_point3(
                                (bones[SUPPORT].joint + bones[SUPPORT].end) * 0.5,
                            ))
                        };
                    let right = pose[HAND];
                    before += distance(&pose);
                    clip.align_support(t, &mut pose, bones, &cast.reference);
                    assert_eq!(right, pose[HAND]);
                    for i in 6..16 {
                        let p = bones[i].joint;
                        assert!(
                            pose[i]
                                .transform_point3(p)
                                .abs_diff_eq(pose[bones[i].parent].transform_point3(p), 0.0001),
                            "{name} {i}"
                        );
                    }
                    after += distance(&pose);
                    contacts += usize::from(distance(&pose) < 0.005);
                }
            }
            assert!(
                after < before && contacts > 50,
                "{}: {contacts}, {before} => {after}",
                body.style.rig
            );
        }
    }
}
