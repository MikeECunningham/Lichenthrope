//! Physics snapshots for knocked-out actors whose skeleton may never have
//! been animated at the moment the level is restored.
use super::{
    Ptr, Quaternion, RIGGED_OBJECT_ANIMATED, RIGGED_OBJECT_NETWORK_SKELETON_ID, Vec3, body,
    physical,
};
use crate::json::jsoncpp::Value;
use crate::quaternions::{lich_q_from_matrix, lich_q_to_mat4};

// Bone ID, translation relative to the actor, rotation, linear and angular velocity.
fn decode(sample: &Value, index: u64) -> Option<[f32; 13]> {
    let mut fields = sample.elements()?;
    if index > 1023 || fields.len() != 14 || fields.next()?.uint64()? != index {
        return None;
    }
    let mut out = [0.0; 13];
    for (i, field) in fields.enumerate() {
        let v = field.number()? as f32;
        if !v.is_finite() || v.abs() > if i < 3 { 64.0 } else { 1000.0 } {
            return None;
        }
        out[i] = v;
    }
    let norm = out[3..7].iter().map(|v| v * v).sum::<f32>();
    if (norm - 1.0).abs() > 0.01 {
        return None;
    }
    for v in &mut out[3..7] {
        *v /= norm.sqrt();
    }
    Some(out)
}

pub(crate) unsafe fn capture(rig: Ptr, origin: [f32; 3], row: &mut Value) {
    unsafe {
        if rig.is_null() || rig.add(RIGGED_OBJECT_ANIMATED).read() != 0 {
            return;
        }
        let mut pose = Value::array();
        for (index, _, b) in physical(rig) {
            let mut mat = [0.0; 16];
            body::bullet_object_get_transform(mat.as_mut_ptr().cast(), b);
            let q = lich_q_from_matrix(&mat);
            let v = body::bullet_object_get_linear_velocity(b).0;
            let w = body::bullet_object_get_angular_velocity(b).0;
            let mut sample = Value::array();
            sample.push(Value::unsigned(index));
            for f in [
                mat[12] - origin[0],
                mat[13] - origin[1],
                mat[14] - origin[2],
                q.axis.0,
                q.axis.1,
                q.axis.2,
                q.w,
                v[0],
                v[1],
                v[2],
                w[0],
                w[1],
                w[2],
            ] {
                sample.push(Value::real(f.into()));
            }
            if decode(&sample, index).is_none() {
                return;
            }
            pose.push(sample);
        }
        if pose.elements().is_some_and(|p| p.len() > 0) {
            let skeleton = rig
                .add(RIGGED_OBJECT_NETWORK_SKELETON_ID)
                .cast::<u32>()
                .read();
            *row.member(b"skeleton") = Value::unsigned(skeleton.into());
            *row.member(b"pose") = pose;
        }
    }
}

pub(crate) unsafe fn restore(rig: Ptr, origin: [f32; 3], row: &Value) -> bool {
    unsafe {
        if rig.is_null()
            || rig.add(RIGGED_OBJECT_ANIMATED).read() != 0
            || row.field(b"skeleton").uint()
                != Some(
                    rig.add(RIGGED_OBJECT_NETWORK_SKELETON_ID)
                        .cast::<u32>()
                        .read(),
                )
        {
            return false;
        }
        let Some(mut pose) = row.field(b"pose").elements() else {
            return false;
        };
        if !(1..=1024).contains(&pose.len()) {
            return false;
        }
        // Reject partial captures or a different skeleton before touching any body.
        let mut validated = Vec::with_capacity(pose.len());
        for (index, _, b) in physical(rig) {
            let Some(values) = pose.next().and_then(|p| decode(p, index)) else {
                return false;
            };
            validated.push((b, values));
        }
        if pose.len() != 0 {
            return false;
        }
        for (b, mut v) in validated {
            let mut mat = [0.0; 16];
            let q = Quaternion {
                axis: Vec3(v[3], v[4], v[5]),
                w: v[6],
            };
            lich_q_to_mat4(&q, &mut mat);
            for i in 0..3 {
                mat[12 + i] = origin[i] + v[i];
            }
            body::bullet_object_set_transform_2(b, mat.as_mut_ptr().cast());
            body::bullet_object_set_linear_velocity(b, v[7..10].as_mut_ptr().cast());
            body::bullet_object_set_angular_velocity(b, v[10..13].as_mut_ptr().cast());
            body::bullet_object_fix_discontinuity(b);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pose_samples_require_an_exact_index_and_physical_transform() {
        let sample = |x: f64, w: f64| {
            let mut p = Value::array();
            p.push(Value::unsigned(3));
            for n in [x, 0., 0., 0., 0., 0., w, 1., 2., 3., 4., 5., 6.] {
                p.push(Value::real(n));
            }
            p
        };
        let mut p = sample(2., 1.);
        assert_eq!(decode(&p, 3).unwrap()[7..], [1., 2., 3., 4., 5., 6.]);
        assert!(decode(&p, 2).is_none());
        assert!(decode(&sample(f64::INFINITY, 1.), 3).is_none());
        assert!(decode(&sample(65., 1.), 3).is_none());
        assert!(decode(&sample(0., 0.), 3).is_none());
        p.push(Value::integer(0));
        assert!(decode(&p, 3).is_none());
    }
}
