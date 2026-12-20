// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
//! Overgrowth .anm versions 0 through 11. Decode a frame at a time and borrow
//! its vectors only until the engine has copied the frame into a pending clip.
//! A malformed clip never replaces the previous asset with a partial pose.
use crate::movement::affine::point;
use crate::movement::{BoneTransform, Vec3};
use crate::physics::scalar;
use std::borrow::Cow;

use std::f32::consts::PI;

type Matrix = [f32; 16];

#[derive(Debug, PartialEq)]
#[repr(i32)]
pub(crate) enum Error {
    Version = 1,
    FrameCount,
    Corrupt,
}
type Result<T> = std::result::Result<T, Error>;

struct Reader<'a>(&'a [u8]);
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let (bytes, tail) = self.0.split_at_checked(n).ok_or(Error::Corrupt)?;
        self.0 = tail;
        Ok(bytes)
    }
    fn flag(&mut self) -> Result<bool> {
        Ok(self.take(1)?[0] != 0)
    }
    fn int(&mut self) -> Result<i32> {
        Ok(i32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn float(&mut self) -> Result<f32> {
        Ok(f32::from_bits(self.int()? as u32))
    }
    fn matrix(&mut self) -> Result<Matrix> {
        let bytes = self.take(64)?;
        Ok(std::array::from_fn(|i| {
            f32::from_le_bytes(bytes[i * 4..i * 4 + 4].try_into().unwrap())
        }))
    }
    fn bone(&mut self) -> Result<BoneTransform> {
        Ok(transform(&self.matrix()?))
    }
    // Bound each allocation by the remaining bytes before reserving storage.
    fn count(&mut self, min_bytes: usize) -> Result<usize> {
        let n = self.int()? as usize;
        if n > self.0.len() / min_bytes {
            return Err(Error::Corrupt);
        }
        Ok(n)
    }
    fn label(&mut self) -> Result<&'a [u8]> {
        let len = self.count(1)?;
        let bytes = self.take(len)?;
        // Original strings are copied from a zero-terminated scratch buffer.
        Ok(bytes.split(|&c| c == 0).next().unwrap_or_default())
    }
    fn values<T>(
        &mut self,
        enabled: bool,
        size: usize,
        mut read: impl FnMut(&mut Self) -> Result<T>,
    ) -> Result<Vec<T>> {
        let count = if enabled { self.count(size)? } else { 0 };
        (0..count).map(|_| read(self)).collect()
    }
}

fn transform(m: &Matrix) -> BoneTransform {
    BoneTransform::from_matrix(m)
}

#[derive(Default)]
struct Motion {
    base: Vec3,
    previous: Option<f32>,
    last_offset: Vec3,
    offset: Vec3,
}
impl Motion {
    // The original processes the whole clip in four passes. Only the first
    // frame's offset and the previous frame's raw and rotated offsets carry
    // between frames. Keep those separate, including the two rounding points
    // when subtracting a frame's center and adding the initial offset.
    fn center(
        &mut self,
        bones: &mut [BoneTransform],
        items: &mut [BoneTransform],
        mobility: Option<&Matrix>,
    ) -> (f32, Vec3) {
        let (angle, center) = if let Some(m) = mobility {
            let dir = |i: usize| m[i] * 0.0 + m[i + 4] * 0.0 + m[i + 8];
            let mut yaw = scalar::atan2(dir(0), dir(2));
            if let Some(previous) = self.previous {
                if yaw > previous + PI {
                    yaw -= PI * 2.0
                } else if yaw < previous - PI {
                    yaw += PI * 2.0
                }
            }
            (yaw, Vec3(-m[12], m[13], -m[14]))
        } else {
            let mut center = Vec3::ZERO;
            for bone in bones.iter() {
                center = center + bone.origin
            }
            if !bones.is_empty() {
                center = center / bones.len() as f32
            }
            if self.previous.is_none() {
                self.base = center
            }
            (0.0, center)
        };
        let (c, s) = (scalar::cos(-angle), scalar::sin(-angle));
        let matrix = [c, 0., -s, 0., 0., 1., 0., 0., s, 0., c, 0., 0., 0., 0., 1.];
        let rotation = transform(&matrix);
        for bone in bones.iter_mut().chain(items) {
            bone.origin = bone.origin - center + self.base;
            *bone = rotation.compose(*bone);
        }
        let offset = center - self.base;
        self.offset = if self.previous.is_none() {
            offset
        } else {
            self.offset + point(&matrix, offset - self.last_offset)
        };
        self.previous = Some(angle);
        self.last_offset = offset;
        (angle, self.offset)
    }
}

pub(crate) struct Event<'a> {
    pub name: &'a [u8],
    pub bone: i32,
}
pub(crate) struct Key<'a> {
    pub name: &'a [u8],
    pub weight: f32,
}
pub(crate) struct Ik<'a> {
    pub name: &'a [u8],
    pub path: Cow<'a, [i32]>,
}

/// Numeric tracks borrow either the decoder's per-key buffers or the
/// editor's live vectors. Labels point directly into the input. Decoded
/// IK paths are owned, editor paths are borrowed.
pub(crate) struct Frame<'a> {
    pub time: i32,
    pub rotation: f32,
    pub center: Vec3,
    pub mobility: Option<&'a Matrix>,
    pub bones: &'a [BoneTransform],
    pub inverse: &'a [BoneTransform],
    pub weights: &'a [f32],
    pub items: &'a [BoneTransform],
    pub ids: &'a [i32],
    pub relative: &'a [f32],
    pub events: Vec<Event<'a>>,
    pub ik: Vec<Ik<'a>>,
    pub uses_ik: &'a [u8],
    pub shapes: Vec<Key<'a>>,
    pub status: Vec<Key<'a>>,
}

pub(crate) fn decode<'a>(
    bytes: &'a [u8],
    mut append: impl FnMut(&Frame<'_>),
) -> Result<(i32, bool, usize)> {
    let mut r = Reader(bytes);
    let version = r.int()?;
    if !(0..=11).contains(&version) {
        return Err(Error::Version);
    }
    let centered = version >= 10 && r.flag()?;
    let looping = version == 0 || r.flag()?;
    let start = if (1..11).contains(&version) {
        r.int()?
    } else {
        0
    };
    let length = r.int()?.checked_sub(start).ok_or(Error::Corrupt)?;
    let frames = r.int()?;
    if frames <= 0 {
        return Err(Error::FrameCount);
    }
    let mut motion = Motion::default();
    for _ in 0..frames {
        let time = r.int()?.checked_sub(start).ok_or(Error::Corrupt)?;
        let weights = r.values(version >= 4, 4, Reader::float)?;
        let mut bones = r.values(true, 64, Reader::bone)?;
        let mut ids = Vec::new();
        let mut relative = Vec::new();
        let mut items = r.values(version >= 7, 64, |r| {
            let bone = r.bone()?;
            ids.push(if version >= 8 { r.int()? } else { -1 });
            relative.push(if version >= 8 { r.float()? } else { 0. });
            Ok(bone)
        })?;
        let mobility = if version >= 9 && r.flag()? {
            let mut m = r.matrix()?;
            crate::movement::affine::swap_axes(&mut m, false);
            Some(m)
        } else {
            None
        };
        let events = r.values(version >= 2, 8, |r| {
            Ok(Event {
                bone: r.int()?,
                name: r.label()?,
            })
        })?;
        let mut uses_ik = vec![0u8; bones.len()];
        let ik = r.values(version >= 3, 32, |r| {
            r.take(24)?; // Legacy path endpoints
            let path = r.values(true, 4, Reader::int)?;
            for &index in &path {
                *uses_ik.get_mut(index as usize).ok_or(Error::Corrupt)? = 1;
            }
            Ok(Ik {
                name: r.label()?,
                path: Cow::Owned(path),
            })
        })?;
        let key = |r: &mut Reader<'a>| {
            Ok(Key {
                weight: r.float()?,
                name: r.label()?,
            })
        };
        let shapes = r.values(version >= 5, 8, key)?;
        let status = r.values(version >= 6, 8, key)?;
        let (rotation, center) = if centered {
            (r.float()?, Vec3(r.float()?, r.float()?, r.float()?))
        } else {
            motion.center(&mut bones, &mut items, mobility.as_ref())
        };
        let mut inverse = vec![BoneTransform::IDENTITY; bones.len()];
        for (bone, out) in bones.iter().zip(&mut inverse) {
            *out = bone.inverse()
        }
        append(&Frame {
            time,
            rotation,
            center,
            mobility: mobility.as_ref(),
            bones: &bones,
            inverse: &inverse,
            weights: &weights,
            items: &items,
            ids: &ids,
            relative: &relative,
            events,
            ik,
            uses_ik: &uses_ik,
            shapes,
            status,
        });
    }
    Ok((length, looping, bytes.len() - r.0.len()))
}

// The editor always writes version 11 centered frames. Append to a per-frame
// buffer so the file handle and its write errors stay on the native side.
#[derive(Default)]
pub(crate) struct Writer(pub Vec<u8>);
impl Writer {
    fn int(&mut self, value: i32) {
        self.0.extend(value.to_le_bytes())
    }
    fn float(&mut self, value: f32) {
        self.0.extend(value.to_le_bytes())
    }
    fn count(&mut self, n: usize) -> Result<()> {
        self.int(n.try_into().map_err(|_| Error::Corrupt)?);
        Ok(())
    }
    fn label(&mut self, name: &[u8]) -> Result<()> {
        self.count(name.len())?;
        self.0.extend(name);
        Ok(())
    }
    fn matrix(&mut self, m: Matrix) {
        for value in m {
            self.float(value)
        }
    }
    fn bone(&mut self, pose: &BoneTransform) {
        self.matrix(pose.matrix());
    }
    pub(crate) fn header(&mut self, length: i32, looping: bool, frames: usize) -> Result<()> {
        self.int(11);
        self.0.extend([1, u8::from(looping)]);
        self.int(length);
        self.count(frames)
    }
    // Only called with views backed by live vectors and a valid optional
    // mobility matrix from the editor adapter or the in-place decoder.
    pub(crate) fn frame(&mut self, f: &Frame<'_>) -> Result<()> {
        self.int(f.time);
        self.count(f.weights.len())?;
        for &value in f.weights {
            self.float(value)
        }
        self.count(f.bones.len())?;
        for pose in f.bones {
            self.bone(pose)
        }
        self.count(f.items.len())?;
        for (i, pose) in f.items.iter().enumerate() {
            self.bone(pose);
            self.int(*f.ids.get(i).ok_or(Error::Corrupt)?);
            self.float(*f.relative.get(i).ok_or(Error::Corrupt)?);
        }
        self.0.push(u8::from(f.mobility.is_some()));
        if let Some(mut m) = f.mobility.copied() {
            crate::movement::affine::swap_axes(&mut m, true);
            self.matrix(m);
        }
        self.count(f.events.len())?;
        for event in &f.events {
            self.int(event.bone);
            self.label(event.name)?
        }
        self.count(f.ik.len())?;
        for chain in &f.ik {
            self.0.extend([0; 24]);
            self.count(chain.path.len())?;
            for &id in chain.path.iter() {
                self.int(id)
            }
            self.label(chain.name)?;
        }
        for keys in [&f.shapes, &f.status] {
            self.count(keys.len())?;
            for key in keys {
                self.float(key.weight);
                self.label(key.name)?
            }
        }
        self.float(f.rotation);
        for coordinate in [f.center.0, f.center.1, f.center.2] {
            self.float(coordinate)
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clip(version: i32) -> Vec<u8> {
        let mut data = version.to_le_bytes().to_vec();
        if version >= 10 {
            data.push(1)
        }
        if version >= 1 {
            data.push(0)
        }
        let start = if (1..11).contains(&version) {
            data.extend(42_i32.to_le_bytes());
            42
        } else {
            0
        };
        for n in [100_i32 + start, 1, 30 + start] {
            data.extend(n.to_le_bytes());
        }
        if version >= 4 {
            data.extend([0; 4])
        }
        data.extend(1_i32.to_le_bytes());
        let matrix = BoneTransform {
            origin: Vec3(3., 2., 1.),
            ..BoneTransform::IDENTITY
        }
        .matrix();
        for f in matrix {
            data.extend(f.to_le_bytes());
        }
        if version >= 7 {
            data.extend([0; 4])
        }
        if version >= 9 {
            data.push(0)
        }
        for introduced in [2, 3, 5, 6] {
            if version >= introduced {
                data.extend([0; 4])
            }
        }
        if version >= 10 {
            for f in [0.5_f32, 1., 1., 1.] {
                data.extend(f.to_le_bytes())
            }
        }
        data
    }

    #[test]
    fn all_header_versions_preserve_time_and_center() {
        for version in 0..=11 {
            let mut data = clip(version);
            let n = data.len();
            data.extend(b"unused");
            let mut frames = 0;
            let header = decode(&data, |f| {
                frames += 1;
                assert_eq!(f.time, 30);
                assert_eq!(f.bones[0].origin, Vec3(3., 2., 1.));
                assert_eq!(f.inverse[0].origin, Vec3(-3., -2., -1.));
                assert_eq!(
                    f.center,
                    if version >= 10 {
                        Vec3(1., 1., 1.)
                    } else {
                        Vec3::ZERO
                    }
                );
                assert_eq!(f.rotation, if version >= 10 { 0.5 } else { 0.0 });
            });
            assert_eq!(frames, 1);
            assert_eq!(header, Ok((100, version == 0, n)));
        }
    }

    #[test]
    fn every_truncated_prefix_and_out_of_range_length_fails() {
        let mut data = clip(11);
        for end in 0..data.len() {
            assert_eq!(
                decode(&data[..end], |_| panic!("unexpected frame")),
                Err(Error::Corrupt)
            );
        }
        data[18..22].copy_from_slice(&i32::MAX.to_le_bytes());
        assert_eq!(decode(&data, |_| unreachable!()), Err(Error::Corrupt));
        data[10..14].copy_from_slice(&0_i32.to_le_bytes());
        assert_eq!(decode(&data, |_| unreachable!()), Err(Error::FrameCount));
        data[..4].copy_from_slice(&12_i32.to_le_bytes());
        assert_eq!(decode(&data, |_| unreachable!()), Err(Error::Version));
    }

    #[test]
    fn motion_unwraps_yaw_and_rotates_each_step_separately() {
        let mut motion = Motion::default();
        let mut mob = [0.0; 16];
        mob[8] = 0.001;
        mob[10] = -1.;
        let (first, _) = motion.center(&mut [], &mut [], Some(&mob));
        mob[8] = -0.001;
        mob[12] = -2.0;
        let (second, offset) = motion.center(&mut [], &mut [], Some(&mob));
        assert!((second - first - 0.002).abs() < 0.00001);
        assert!((offset.0 + 2.0).abs() < 0.00001);
        mob[12] = -3.0;
        let (_, offset) = motion.center(&mut [], &mut [], Some(&mob));
        assert!((offset.0 + 3.0).abs() < 0.00001);
    }

    #[test]
    fn writing_legacy_clips_upgrades_them_to_centered_v11() {
        for version in 0..=11 {
            let data = clip(version);
            let mut writer = Writer::default();
            writer.header(100, version == 0, 1).unwrap();
            decode(&data, |frame| writer.frame(frame).unwrap()).unwrap();
            assert_eq!(writer.0[0..5], [11, 0, 0, 0, 1]);
            let header = decode(&writer.0, |frame| {
                assert_eq!(frame.time, 30);
                assert_eq!(frame.bones[0].origin, Vec3(3., 2., 1.));
            });
            assert_eq!(header, Ok((100, version == 0, writer.0.len())));
        }
    }
}
