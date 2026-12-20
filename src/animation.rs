//! Integer metadata shared by content import and the presentation client.
//! Pose matrices and shape weights remain opaque here. Map import decodes
//! pose directions in integer space and event times become simulation ticks.
use crate::model::HZ;
use std::{fs::File, io::Read, path::Path};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Timing {
    pub duration_ms: u32,
    pub impact_ms: Option<u32>,
}

struct Stream<'a>(&'a [u8]);
impl<'a> Stream<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let (head, tail) = self.0.split_at_checked(n)?;
        self.0 = tail;
        Some(head)
    }
    fn int(&mut self) -> Option<i32> {
        Some(i32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }
    fn count(&mut self) -> Option<usize> {
        let n = self.int()?;
        (0..=65536).contains(&n).then_some(n as usize)
    }
    fn array(&mut self, width: usize) -> Option<&'a [u8]> {
        let n = self.count()?;
        self.take(n * width)
    }
}

/// Read a stock ANM stream. The visitor sees signed time relative to the
/// clip's start (preroll can be negative) and little-endian 4x4 matrices.
pub fn frames(bytes: &[u8], mut visitor: impl FnMut(i64, &[u8]) -> Option<()>) -> Option<Timing> {
    frames_with_shapes(bytes, |time, matrices, _| visitor(time, matrices))
}

/// A named ANM morph weight, kept as its original IEEE bit pattern for
/// consumers outside the simulation.
#[derive(Clone, Copy)]
pub struct Shape<'a> {
    pub name: &'a [u8],
    pub bits: u32,
}
pub fn frames_with_shapes(
    bytes: &[u8],
    mut visitor: impl FnMut(i64, &[u8], &[Shape<'_>]) -> Option<()>,
) -> Option<Timing> {
    frames_with_sockets(bytes, |time, matrices, shapes, _| {
        visitor(time, matrices, shapes)
    })
}

/// The primary item track. Relative weighting is kept as IEEE bits, like
/// shape data, and the client resolves the transform in its own rig space.
#[derive(Clone, Copy)]
pub struct Socket<'a> {
    pub matrix: &'a [u8],
    pub bone: i32,
    pub weight: u32,
}
pub fn frames_with_sockets(
    bytes: &[u8],
    mut visitor: impl FnMut(i64, &[u8], &[Shape<'_>], Option<Socket<'_>>) -> Option<()>,
) -> Option<Timing> {
    let mut data = Stream(bytes);
    let mut shapes = Vec::new();
    let version = data.int()?;
    if !(6..=11).contains(&version) {
        return None;
    }
    let centered = version >= 10 && data.take(1)?[0] != 0;
    data.take(1)?; // looping
    let start = if version < 11 {
        i64::from(data.int()?)
    } else {
        0
    };
    let duration = i64::from(data.int()?) - start;
    let n = data.count()?;
    if n == 0 || duration <= 0 {
        return None;
    }
    let mut impact = None;
    for _ in 0..n {
        let time = i64::from(data.int()?) - start;
        data.array(4)?; // blend weights
        let matrices = data.array(64)?;
        let socket = if version >= 7 {
            let raw = data.array(if version >= 8 { 72 } else { 64 })?;
            if raw.is_empty() {
                None
            } else {
                let mut slot = Stream(raw);
                let matrix = slot.take(64)?;
                Some(Socket {
                    matrix,
                    bone: if version >= 8 { slot.int()? } else { -1 },
                    weight: if version >= 8 { slot.int()? as u32 } else { 0 },
                })
            }
        } else {
            None
        };
        if version >= 9 && data.take(1)?[0] != 0 {
            data.take(64)?;
        }
        for _ in 0..data.count()? {
            data.take(4)?; // event bone
            if data.array(1)? == b"attackimpact" && (0..=duration).contains(&time) {
                let time = time as u32;
                impact = Some(impact.unwrap_or(time).min(time));
            }
        }
        for _ in 0..data.count()? {
            data.take(24)?; // IK endpoints
            data.array(4)?; // bone chain
            data.array(1)?;
        }
        shapes.clear();
        for _ in 0..data.count()? {
            shapes.push(Shape {
                bits: data.int()? as u32,
                name: data.array(1)?,
            });
        }
        visitor(time, matrices, &shapes, socket)?;
        for _ in 0..data.count()? {
            data.take(4)?;
            data.array(1)?;
        }
        if centered {
            data.take(16)?;
        }
    }
    Some(Timing {
        duration_ms: duration as u32,
        impact_ms: impact,
    })
}

fn ticks(ms: u32) -> u16 {
    (u64::from(ms) * u64::from(HZ))
        .div_ceil(1000)
        .clamp(1, u64::from(u16::MAX)) as u16
}

/// First impact and end of clip in ticks. A synchronized animation group
/// uses its neutral, same-name ANM sibling. No impact means no timing.
pub fn timing(path: &Path) -> Option<(u16, u16)> {
    let mut bytes = Vec::new();
    const CAP: u64 = 16 * 1024 * 1024;
    let file = File::open(path.with_extension("anm")).ok()?;
    if file.metadata().ok()?.len() > CAP {
        return None;
    }
    file.take(CAP).read_to_end(&mut bytes).ok()?;
    let meta = frames(&bytes, |_, _| Some(()))?;
    Some((ticks(meta.impact_ms?), ticks(meta.duration_ms)))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> Vec<u8> {
        let mut data = 9i32.to_le_bytes().to_vec();
        data.push(0);
        for value in [400i32, 900, 1, 650, 0, 0, 0] {
            data.extend(value.to_le_bytes());
        }
        data.push(0);
        for value in [1i32, -1, 12] {
            data.extend(value.to_le_bytes());
        }
        data.extend(b"attackimpact");
        data.extend([0; 12]);
        data
    }
    #[test]
    fn rejects_truncation_and_negative_counts() {
        let mut bytes = fixture();
        for i in 0..bytes.len() {
            assert_eq!(frames(&bytes[..i], |_, _| Some(())), None);
        }
        bytes[13..17].fill(255);
        assert_eq!(frames(&bytes, |_, _| Some(())), None);
    }
    #[test]
    fn start_offset_and_rounding() {
        assert_eq!(
            frames(&fixture(), |_, _| Some(())),
            Some(Timing {
                impact_ms: Some(250),
                duration_ms: 500
            })
        );
        assert_eq!(ticks(0), 1);
        assert_eq!(ticks(250), 30);
        assert_eq!(ticks(251), 31);
        assert_eq!(ticks(u32::MAX), u16::MAX);
    }
    #[test]
    #[ignore = "requires a local Overgrowth installation"]
    fn installed_event_times() {
        let dir = crate::scenery::data().unwrap().join("Animations");
        for (name, expected) in [
            ("r_jab.xml", (30, 60)),
            ("r_frontkick.anm", (39, 82)),
            ("r_legcannon.anm", (39, 66)),
            ("r_smallswordthrust.anm", (33, 57)),
            ("r_knifeslash.anm", (29, 42)),
        ] {
            assert_eq!(timing(&dir.join(name)), Some(expected), "{name}");
        }
        assert_eq!(timing(&dir.join("r_onback.anm")), None);
    }
}
