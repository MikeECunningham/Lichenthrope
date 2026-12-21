// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
//! PHXBN skeleton import from Source/Asset/Asset/skeletonasset.cpp.
//! The renderer needs the skin data in the final, optimized vertex order.
//! Bone matrices are always rebuilt from the joints, even when the file
//! contains the old editor matrices. Decode first and publish one whole rig.
use crate::movement::Vec3;
type Matrix = [f32; 16];
type Quad = [f32; 4];

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(i32)]
pub(crate) enum Error {
    Asymmetric = 3,
    VertexCount = 4,
    Corrupt = 5,
}
type Result<T> = std::result::Result<T, Error>;
struct Reader<'a>(&'a [u8]);
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let (b, next) = self.0.split_at_checked(n).ok_or(Error::Corrupt)?;
        self.0 = next;
        Ok(b)
    }
    fn int(&mut self) -> Result<i32> {
        Ok(i32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn float(&mut self) -> Result<f32> {
        Ok(f32::from_bits(self.int()? as u32))
    }
    fn point(&mut self) -> Result<Vec3> {
        Ok(Vec3(self.float()?, self.float()?, self.float()?))
    }
    fn count(&mut self, stride: usize) -> Result<usize> {
        let n = self.int()? as usize;
        if n > self.0.len() / stride {
            Err(Error::Corrupt)
        } else {
            Ok(n)
        }
    }
    fn ints(&mut self, n: usize) -> Result<Vec<i32>> {
        (0..n).map(|_| self.int()).collect()
    }
    fn joints(&mut self, bones: usize) -> Result<Vec<Joint>> {
        let count = self.count(12)?;
        let mut joints = Vec::with_capacity(count);
        for _ in 0..count {
            let mut j = Joint {
                kind: self.int()?,
                ..Joint::default()
            };
            let angles = match j.kind {
                0 => 2,
                1 => 6,
                2 => 0,
                _ => return Err(Error::Corrupt),
            };
            for value in &mut j.stops[..angles] {
                *value = self.float()?;
            }
            if j.kind == 1 {
                // The editor's last angular interval has the opposite sign.
                let [low, high] = [j.stops[4], j.stops[5]];
                j.stops[4] = -high;
                j.stops[5] = -low;
            }
            j.bones = [self.int()?, self.int()?];
            if j.bones.iter().any(|&b| b as usize >= bones) {
                return Err(Error::Corrupt);
            }
            if j.kind == 0 {
                j.axis = self.point()?;
            }
            joints.push(j);
        }
        Ok(joints)
    }
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
pub(crate) struct Joint {
    pub kind: i32,
    pub bones: [i32; 2],
    pub stops: [f32; 6],
    pub axis: Vec3,
}
pub(crate) struct Binding<'a> {
    pub original: i32,
    pub vertices: &'a [Vec3],
    pub collapse: &'a [i32],
    pub optimize: &'a [i32],
    pub mass: &'a [f32],
}
#[derive(Default)]
pub(crate) struct Rig<'a> {
    pub stage: i32,
    pub points: Vec<Vec3>,
    pub ends: Vec<i32>,
    pub hierarchy: Vec<i32>,
    pub point_parents: Vec<i32>,
    pub bone_parents: Vec<i32>,
    pub mass: Vec<f32>,
    pub centers: Vec<Vec3>,
    pub matrices: Vec<Matrix>,
    pub joints: Vec<Joint>,
    pub chains: Vec<(&'a [u8], i32, i32)>,
    pub weights: Vec<Quad>,
    pub ids: Vec<Quad>,
    pub symmetry: Vec<i32>,
}

// GetBoneMat from Source/Physics/bulletworld.cpp. Avoid a nearly parallel
// reference axis for bones pointing down the model Z axis.
fn frame([a, b]: [Vec3; 2]) -> Matrix {
    let z = (b - a).normalized();
    let mut up = Vec3(0., 0., 1.);
    if up.dot(z).abs() > 0.95 {
        up = Vec3(1., 0., 0.);
    }
    let x = up.cross(z).normalized();
    let y = z.cross(x).normalized();
    let c = (a + b) * 0.5;
    [
        x.0, x.1, x.2, 0., y.0, y.1, y.2, 0., z.0, z.1, z.2, 0., c.0, c.1, c.2, 1.,
    ]
}

fn squared(v: Vec3) -> f32 {
    v.dot(v)
}
fn distance([a, b]: [Vec3; 2], p: Vec3) -> f32 {
    let len = squared(b - a).sqrt();
    let dir = (b - a) / len;
    let t = (p - a).dot(dir);
    if t < 0. {
        squared(a - p).sqrt()
    } else if t > len {
        squared(b - p).sqrt()
    } else {
        squared(a - (p - dir * t)).sqrt()
    }
}
fn closest(bones: &[[Vec3; 2]], p: Vec3) -> i32 {
    let mut selected = -1;
    let mut best = 0.;
    for (i, &bone) in bones.iter().enumerate() {
        let d = distance(bone, p);
        if selected == -1 || d < best {
            selected = i as i32;
            best = d;
        }
    }
    selected
}

fn symmetry(bones: &[[Vec3; 2]]) -> Vec<i32> {
    let mut indices = vec![-1; bones.len()];
    let mirror = |Vec3(x, y, z)| Vec3(-x, y, z);
    // Preserve the original ordered all-pairs overwrite for coincident
    // segments. Matching one endpoint alone is insufficient.
    for (i, &[a, b]) in bones.iter().enumerate() {
        for (j, &[x, y]) in bones.iter().enumerate().skip(i) {
            if squared(a - mirror(x)) < 0.0001 && squared(b - mirror(y)) < 0.0001 {
                indices[i] = j as i32;
                indices[j] = i as i32;
            }
        }
    }
    indices
}

fn quad(bytes: &[u8], index: usize) -> Result<Quad> {
    let offset = index.checked_mul(16).ok_or(Error::VertexCount)?;
    let data = bytes
        .get(offset..)
        .and_then(|v| v.first_chunk::<16>())
        .ok_or(Error::VertexCount)?;
    Ok(std::array::from_fn(|i| {
        f32::from_le_bytes(data[i * 4..i * 4 + 4].try_into().unwrap())
    }))
}

fn skin(
    r: &mut Reader<'_>,
    model: &Binding<'_>,
    bones: &[[Vec3; 2]],
    out: &mut Rig<'_>,
) -> Result<()> {
    let size = usize::try_from(model.original)
        .ok()
        .and_then(|n| n.checked_mul(16))
        .ok_or(Error::VertexCount)?;
    let weights = r.take(size)?;
    let ids = r.take(size)?;
    if model.vertices.len() > model.optimize.len() || model.vertices.len() > model.collapse.len() {
        return Err(Error::VertexCount);
    }
    for (i, &p) in model.vertices.iter().enumerate() {
        let intermediate = model.optimize[i] as usize;
        // Discarding degenerate faces can remove vertices during
        // optimization. The intermediate index addresses the larger
        // collapse table, not the final, compact vertex buffer.
        let original = *model.collapse.get(intermediate).ok_or(Error::VertexCount)? as usize;
        let mut weight = quad(weights, original)?;
        let mut id = quad(ids, original)?;
        if weight[0] + weight[1] + weight[2] + weight[3] < 0.99 {
            // Legacy authoring fallback only replaces the first influence.
            weight[0] = 1.;
            id[0] = closest(bones, p) as f32;
        }
        out.weights.push(weight);
        out.ids.push(id);
    }
    Ok(())
}

pub(crate) fn decode<'a>(bytes: &'a [u8], model: &Binding<'_>) -> Result<Rig<'a>> {
    let mut r = Reader(bytes);
    let first = r.int()?;
    let (version, stage) = if first >= 6 {
        (first, r.int()?)
    } else {
        (5, first)
    };
    let stage = match stage {
        2 => 1,
        -1..=1 | 3 => stage,
        _ => return Err(Error::Corrupt),
    };
    let mut rig = Rig {
        stage,
        ..Rig::default()
    };
    let points = r.count(12)?;
    rig.points = (0..points).map(|_| r.point()).collect::<Result<_>>()?;
    if version >= 8 {
        rig.point_parents = r.ints(points)?;
    }
    let count = r.count(8)?;
    rig.ends = r.ints(count * 2)?;
    let bones = rig
        .ends
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&[a, b]| {
            let point = |i: i32| rig.points.get(i as usize).copied().ok_or(Error::Corrupt);
            Ok([point(a)?, point(b)?])
        })
        .collect::<Result<Vec<_>>>()?;
    rig.matrices = bones.iter().copied().map(frame).collect();
    if version >= 8 {
        rig.bone_parents = r.ints(count)?;
    }
    if version >= 6 {
        rig.mass = (0..count).map(|_| r.float()).collect::<Result<_>>()?;
        let shared = count.min(model.mass.len());
        rig.mass[..shared].copy_from_slice(&model.mass[..shared]);
    }
    rig.centers = if version >= 7 {
        (0..count).map(|_| r.point()).collect::<Result<_>>()?
    } else {
        bones.iter().map(|&[a, b]| (a + b) * 0.5).collect()
    };
    if version >= 9 {
        r.take(count * 64)?;
    }
    if stage == 1 {
        if version >= 11 && r.int()? != model.original {
            return Err(Error::VertexCount);
        }
        skin(&mut r, model, &bones, &mut rig)?;
        rig.hierarchy = r.ints(count)?;
        if rig
            .hierarchy
            .iter()
            .any(|&v| v != -1 && v as usize >= count)
        {
            return Err(Error::Corrupt);
        }
        rig.joints = r.joints(count)?;
    }
    if version >= 10 {
        let n = r.count(12)?;
        for _ in 0..n {
            let bone = r.int()?;
            let length = r.int()?;
            if bone as usize >= count || length < 0 {
                return Err(Error::Corrupt);
            }
            let bytes = r.count(1)?;
            rig.chains.push((r.take(bytes)?, bone, length));
        }
    }
    rig.symmetry = symmetry(&bones);
    Ok(rig)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn empty() -> Binding<'static> {
        Binding {
            original: 0,
            vertices: &[],
            collapse: &[],
            optimize: &[],
            mass: &[],
        }
    }
    fn old() -> Vec<u8> {
        [0, 2, 0, 0, 0, 0, 0, 1f32.to_bits() as i32, 1, 0, 1]
            .into_iter()
            .flat_map(i32::to_le_bytes)
            .collect()
    }
    #[test]
    fn unversioned_file_rebuilds_midpoint_and_vertical_basis() {
        let file = old();
        let rig = decode(&file, &empty()).unwrap();
        assert_eq!(rig.centers, [Vec3(0., 0., 0.5)]);
        assert_eq!(rig.symmetry, [0]);
        assert_eq!(&rig.matrices[0][..3], &[0., -1., 0.]);
        assert!(rig.mass.is_empty());
    }
    #[test]
    fn every_truncated_prefix_and_bad_endpoint_fails() {
        let mut file = old();
        for n in 0..file.len() {
            assert!(decode(&file[..n], &empty()).is_err());
        }
        *file.last_mut().unwrap() = 0x40;
        assert!(decode(&file, &empty()).is_err());
        file[4..8].copy_from_slice(&i32::MAX.to_le_bytes());
        assert!(decode(&file, &empty()).is_err());
    }
    #[test]
    fn pruned_mesh_keeps_influences_from_the_full_collapse_table() {
        let model = Binding {
            original: 2,
            vertices: &[Vec3::ZERO],
            collapse: &[0, 1],
            optimize: &[1],
            mass: &[],
        };
        let mut bytes = [0; 64];
        bytes[16..20].copy_from_slice(&1f32.to_le_bytes());
        bytes[48..52].copy_from_slice(&4f32.to_le_bytes());
        let mut out = Rig::default();
        skin(&mut Reader(&bytes), &model, &[], &mut out).unwrap();
        assert_eq!(out.weights[0][0], 1.);
        assert_eq!(out.ids[0][0], 4.);
    }
    #[test]
    fn invalid_collapse_and_optimization_indices_fail_before_binding() {
        let mut model = Binding {
            original: 1,
            vertices: &[Vec3::ZERO],
            collapse: &[1],
            optimize: &[0],
            mass: &[],
        };
        for indices in [(&[1][..], &[0][..]), (&[0], &[-1]), (&[0], &[1])] {
            model.collapse = indices.0;
            model.optimize = indices.1;
            let mut out = Rig::default();
            let bytes = [0; 32];
            assert_eq!(
                skin(&mut Reader(&bytes), &model, &[], &mut out),
                Err(Error::VertexCount)
            );
            assert!(out.weights.is_empty());
        }
    }
    #[test]
    fn missing_and_repeated_mirrors_follow_ordered_assignment() {
        let x = Vec3(1., 0., 0.);
        let a = [x, x + Vec3::UP];
        let b = [x * -1., Vec3::UP - x];
        assert_eq!(symmetry(&[a]), [-1]);
        assert_eq!(symmetry(&[a, b, b]), [2, 0, 0]);
        assert_eq!(closest(&[a, b], Vec3::ZERO), 0);
    }
}
