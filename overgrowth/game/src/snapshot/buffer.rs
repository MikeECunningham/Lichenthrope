//! Two clocks share the bounded stream of poses. Only the simulation may
//! advance the cursor. Rendering can project it to any intermediate time
//! without popping a pose, changing a vital or shifting the hit history.
use super::{
    Bone, History, MAX_BONES, Playback, ReceivedRoot, Root, Vec3, View, delay, interval,
    position_at, render, step, store,
};
use crate::Ptr;
use std::{
    collections::VecDeque,
    mem::{align_of, size_of},
};

#[derive(Clone)]
struct Pose {
    root: Root,
    bones: Vec<Bone>,
}

impl Pose {
    fn view(&self) -> View<'_> {
        View {
            root: self.root,
            bones: &self.bones,
            morphs: &[],
        }
    }
}

/// Both a character and a loose weapon own this field. No heap storage
/// is allocated for offline actors or items that never receive a packet.
#[derive(Default)]
pub(crate) struct Buffer {
    poses: VecDeque<Pose>,
    roots: Vec<ReceivedRoot>,
    timing: Option<Box<History>>,
    spare: Vec<Bone>,
    target_offset: f64,
    clock: Playback,
}

// Both actor layouts still reserve the same space for their embedded
// stream. Nothing outside this module reads its internal offsets.
const _: () = {
    assert!(size_of::<Buffer>() <= 464);
    assert!(align_of::<Buffer>() <= 8);
};

impl Buffer {
    pub(crate) fn interval(&self) -> f64 {
        self.timing
            .as_ref()
            .map_or(33., |h| interval(&mut h.gaps.clone()))
    }
    pub(crate) fn target(&self) -> f64 {
        self.target_offset
    }
    pub(crate) fn delay(&self) -> f64 {
        self.timing
            .as_ref()
            .map_or(0., |h| delay(&h.lags, self.clock.play_offset))
    }
    pub(crate) fn frames(&self) -> usize {
        self.poses.len()
    }
    pub(crate) fn extrapolating(&self) -> bool {
        self.clock.extrapolating
    }
    pub(crate) fn source_ms(&self) -> f64 {
        self.clock.render_src
    }
    pub(crate) fn range(&self) -> Option<(u32, u32)> {
        Some((self.roots.first()?.source, self.roots.last()?.source))
    }
    pub(crate) fn position(&self, at: u32) -> Option<Vec3> {
        position_at(&self.roots, at)
    }

    fn retire(&mut self, count: usize) {
        for pose in self.poses.drain(..count) {
            self.spare = pose.bones;
        }
    }

    pub(crate) fn push(&mut self, frame: &View, arrival: f64) {
        let mut root = frame.root;
        if frame.bones.len() > MAX_BONES || !arrival.is_finite() {
            return;
        }
        let h = self.timing.get_or_insert_with(Box::default);
        h.frames = self.poses.len();
        h.roots = self.roots.len();
        h.last = self.poses.back().map_or(0, |pose| pose.root.src_ms);
        let next = store(h, root.src_ms, root.resumed, root.vitals.valid, arrival);
        if !next.event.accept {
            return;
        }
        self.retire(usize::from(next.prune_frames));
        if let Some(last) = self.poses.back() {
            if next.inherit_vitals {
                root.vitals = last.root.vitals;
            }
            if next.event.hold {
                // A pause holds the old pose but is never a hit-test sample.
                let mut hold = last.clone();
                hold.root.src_ms = next.event.hold_at;
                hold.root.velocity = Vec3::ZERO;
                self.poses.push_back(hold);
            }
        }
        let mut bones = std::mem::take(&mut self.spare);
        bones.clear();
        bones.extend_from_slice(frame.bones);
        self.poses.push_back(Pose { root, bones });
        if next.prune_root {
            self.roots.remove(0);
        }
        self.roots.push(ReceivedRoot {
            source: root.src_ms,
            position: root.position,
            velocity: root.velocity,
        });
        self.target_offset = next.offset;
    }

    fn project<'a>(&self, now: f64, dest: &'a mut [Bone]) -> Option<(View<'a>, Playback, usize)> {
        let newest = &self.poses.back()?.root;
        let mut clock = self.clock;
        let first = step(
            &mut clock,
            self.target_offset,
            now,
            newest.src_ms,
            self.poses.len(),
            |i| self.poses[i].root.src_ms,
        );
        let a = self.poses[first].view();
        let b = self.poses.get(first + 1).map(Pose::view);
        if a.bones.len() > dest.len() || b.as_ref().is_some_and(|f| f.bones.len() > dest.len()) {
            return None;
        }
        let mut root = a.root;
        let mut count = 0;
        render(&mut clock, &a, b.as_ref(), newest, &mut root, |n| {
            count = n;
            &mut dest[..n]
        });
        Some((
            View {
                root,
                bones: &dest[..count],
                morphs: &[],
            },
            clock,
            first,
        ))
    }

    /// The output borrows the caller's scratch, never the actor. Reentrant
    /// script callbacks may replace or free a rig after sampling it.
    pub(crate) fn sample<'a>(&mut self, now: f64, dest: &'a mut [Bone]) -> Option<View<'a>> {
        let (sample, clock, discard) = self.project(now, dest)?;
        self.retire(discard);
        self.clock = clock;
        Some(sample)
    }

    pub(crate) fn display<'a>(&self, now: f64, dest: &'a mut [Bone]) -> Option<&'a [Bone]> {
        if !self.clock.started {
            return None;
        }
        let (view, _, _) = self.project(now.max(self.clock.last_now), dest)?;
        Some(view.bones)
    }

    pub(crate) fn clear(&mut self) {
        if self.timing.is_some() {
            *self = Self::default();
        }
    }
}

// SAFETY: these two calls are paired by the item/character constructors and
// destructors, before any buffer access and after the final one respectively.
pub(crate) unsafe fn init(dst: Ptr) {
    unsafe { dst.cast::<Buffer>().write(Buffer::default()) }
}
pub(crate) unsafe fn release(dst: Ptr) {
    unsafe { dst.cast::<Buffer>().drop_in_place() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn add(b: &mut Buffer, stamp: u32, x: f32) {
        let position = Vec3(x, 0., 0.);
        let root = Root {
            src_ms: stamp,
            position,
            velocity: Vec3(10., 0., 0.),
            ..Default::default()
        };
        let bones = [Bone {
            translation: position,
            ..Default::default()
        }];
        b.push(
            &View {
                root,
                bones: &bones,
                morphs: &[],
            },
            f64::from(stamp) + 7.,
        );
    }

    #[test]
    fn display_crosses_brackets_without_consuming_or_moving_hit_history() {
        let mut a = Buffer::default();
        let mut b = Buffer::default();
        let mut scratch = [Bone::default(); 1];
        for s in [&mut a, &mut b] {
            for i in 0..5 {
                add(s, 100 + 30 * i, i as f32 * 0.3);
            }
            assert!(s.display(145., &mut scratch).is_none());
            s.sample(146., &mut scratch).unwrap();
        }
        let prior = a.source_ms();
        let mut last = 0.;
        for now in [147., 152., 165., 180., 192., 205., 220., 249., 270.] {
            let x = a.display(now, &mut scratch).unwrap()[0].translation.0;
            assert!(x > last, "{now} {x} {last}");
            last = x;
        }
        assert!(!a.extrapolating());
        assert_eq!(a.frames(), 5);
        assert_eq!(a.source_ms(), prior);
        assert_eq!(a.position(160), Some(Vec3(0.6, 0., 0.)));
        let x = a.sample(270., &mut scratch).unwrap().bones[0].translation;
        let y = b.sample(270., &mut scratch).unwrap().bones[0].translation;
        assert_eq!(x, y);
        assert_eq!(x.0, last);
        assert!(a.extrapolating());
        assert_eq!(a.frames(), 1);
        assert_eq!(a.range(), Some((100, 220)));
    }

    #[test]
    fn pause_duplicate_recycle_and_reassignment_keep_streams_separate() {
        let mut b = Buffer::default();
        for i in 1..=80 {
            add(&mut b, i * 30, i as f32);
        }
        add(&mut b, 2400, -1.);
        assert_eq!(b.frames(), 64);
        assert_eq!(b.range(), Some((510, 2400)));
        add(&mut b, 3750, 125.);
        assert_eq!(b.frames(), 64);
        assert_eq!(b.range(), Some((540, 3750)));
        assert_eq!(b.position(2400), Some(Vec3(80., 0., 0.)));
        assert_eq!(b.interval(), 30.);
        assert_eq!(b.target(), 41.);
        let mut bones = [Bone::default(); 1];
        assert_eq!(b.sample(3500., &mut bones).unwrap().root.position.0, 80.);
        b.clear();
        assert!(b.sample(3510., &mut bones).is_none());
        assert!(b.range().is_none());
        assert_eq!(b.source_ms(), 0.);
        assert_eq!(b.delay(), 0.);
        assert_eq!(b.interval(), 33.);
        add(&mut b, 3, -5.);
        assert_eq!(b.sample(10., &mut bones).unwrap().root.position.0, -5.);
    }
}
