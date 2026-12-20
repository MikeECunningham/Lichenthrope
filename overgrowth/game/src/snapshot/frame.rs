//! Short-lived wire frames at the script and transport boundary. The
//! playback queue copies bones into its own Rust storage. It never owns
//! these packet headers or repeats facial animation events.
use super::{Bone, Link, ReceivedRoot, Vitals};
use crate::{
    NULL, Ptr,
    rig::morph::Morph,
    view::{owners, vector::Ops},
};
use std::mem::{offset_of, size_of};

#[repr(C)]
struct Layout {
    id: i32,
    stamp: u32,
    skeleton: u32,
    position: super::Vec3,
    velocity: super::Vec3,
    facing: super::Vec3,
    bones: [Ptr; 3],
    has_morphs: bool,
    morphs: [Ptr; 3],
    resumed: bool,
    vitals: Vitals,
}

pub(crate) const BONES_AT: usize = offset_of!(Layout, bones);
pub(crate) const MORPHS_AT: usize = offset_of!(Layout, morphs);
pub(crate) const WIDTH: usize = size_of::<Layout>();
const _: () = {
    assert!(WIDTH == 192 && BONES_AT == 48 && MORPHS_AT == 80);
    assert!(offset_of!(Layout, vitals) == 108);
    assert!(size_of::<ReceivedRoot>() == 28 && size_of::<Bone>() == 36 && size_of::<Link>() == 28);
    assert!(size_of::<Vitals>() == 80);
};

unsafe extern "C" fn init_bone(dst: Ptr) {
    unsafe {
        dst.cast::<Bone>().write(Bone::default());
    }
}
unsafe extern "C" fn init_link(dst: Ptr) {
    unsafe {
        dst.cast::<Link>().write(Link {
            parent: -1,
            joint_in_parent: super::Vec3::ZERO,
            joint_in_child: super::Vec3::ZERO,
        });
    }
}

pub(crate) const BONES: Ops = Ops::initialized(size_of::<Bone>(), init_bone);
pub(crate) const LINKS: Ops = Ops::initialized(size_of::<Link>(), init_link);
pub(crate) const MORPHS: Ops = Ops::plain(size_of::<Morph>());

pub(crate) unsafe extern "C" fn init(dst: Ptr) {
    unsafe {
        dst.write_bytes(0, WIDTH);
        dst.cast::<i32>().write(-1);
        dst.add(offset_of!(Layout, vitals))
            .cast::<Vitals>()
            .write(Vitals::default());
    }
}

pub(crate) unsafe extern "C" fn drop_frame(object: Ptr) {
    unsafe {
        owners::free(object.add(MORPHS_AT));
        owners::free(object.add(BONES_AT));
    }
}

/// Used only with distinct live objects. The bytes between the arrays
/// include padding, so keep them opaque throughout a copy.
unsafe fn fields(dst: Ptr, src: Ptr) {
    unsafe {
        dst.copy_from_nonoverlapping(src, BONES_AT);
        for (start, end) in [(BONES_AT + 24, MORPHS_AT), (MORPHS_AT + 24, WIDTH)] {
            dst.add(start)
                .copy_from_nonoverlapping(src.add(start), end - start);
        }
    }
}
unsafe extern "C" fn take(dst: Ptr, src: Ptr) {
    unsafe {
        fields(dst, src);
        owners::take(dst.add(BONES_AT), src.add(BONES_AT));
        owners::take(dst.add(MORPHS_AT), src.add(MORPHS_AT));
    }
}
pub(crate) unsafe extern "C" fn assign(dst: Ptr, src: Ptr) -> Ptr {
    if dst != src {
        unsafe {
            fields(dst, src);
            BONES.assign(dst.add(BONES_AT), src.add(BONES_AT));
            MORPHS.assign(dst.add(MORPHS_AT), src.add(MORPHS_AT));
        }
    }
    dst
}

use super::{Packet, Reader, Rig, Root, View};
use crate::view::{elements, records::BYTE};

impl Layout {
    fn root(&self) -> Root {
        Root {
            id: self.id,
            src_ms: self.stamp,
            skeleton: self.skeleton,
            position: self.position,
            velocity: self.velocity,
            facing: self.facing,
            has_morphs: self.has_morphs,
            resumed: self.resumed,
            vitals: self.vitals,
        }
    }
    fn set(&mut self, root: Root) {
        self.id = root.id;
        self.stamp = root.src_ms;
        self.skeleton = root.skeleton;
        self.position = root.position;
        self.velocity = root.velocity;
        self.facing = root.facing;
        self.has_morphs = root.has_morphs;
        self.resumed = root.resumed;
        self.vitals = root.vitals;
    }
}

/// The source owns both arrays for as long as the view is used.
pub(crate) unsafe fn borrow<'a>(f: Ptr) -> View<'a> {
    unsafe {
        View {
            root: root(f),
            bones: elements::<36>(f.add(BONES_AT)).read_slice(),
            morphs: elements::<12>(f.add(MORPHS_AT)).read_slice(),
        }
    }
}

/// The actor owns both arrays. A missing skeleton or incomplete traversal
/// order disables compression for that record.
pub(crate) unsafe fn rig<'a>(f: Ptr) -> Rig<'a> {
    if f.is_null() {
        return Rig::default();
    }
    unsafe {
        Rig {
            links: elements::<28>(f).read_slice(),
            order: elements::<4>(f.add(24)).read_slice(),
        }
    }
}

pub(crate) unsafe fn root(f: Ptr) -> Root {
    unsafe { (*f.cast::<Layout>()).root() }
}
pub(crate) unsafe fn apply(f: Ptr, root: Root) {
    unsafe { (*f.cast::<Layout>()).set(root) }
}
pub(crate) unsafe fn resize<'a>(f: Ptr, n: usize) -> &'a mut [Bone] {
    unsafe {
        BONES.resize(f.add(BONES_AT), n as u64);
        elements::<36>(f.add(BONES_AT)).write_slice()
    }
}

unsafe fn update(f: Ptr, root: Root, bones: &[Bone], morphs: &[Morph]) {
    unsafe {
        apply(f, root);
        for (to, from) in resize(f, bones.len()).iter_mut().zip(bones) {
            // A compressed joint doesn't carry a position. Keep the old one
            // until the character has a matching skeleton for reconstruction.
            let previous = to.translation;
            *to = *from;
            if from.derived {
                to.translation = previous
            }
        }
        let dst = f.add(MORPHS_AT);
        MORPHS.resize(dst, morphs.len() as u64);
        elements::<12>(dst)
            .write_slice::<Morph>()
            .copy_from_slice(morphs);
    }
}

pub(crate) unsafe fn publish(f: Ptr, view: &View) {
    unsafe { update(f, view.root, view.bones, view.morphs) }
}

pub(crate) unsafe fn decode(data: Ptr, size: usize, offset: &mut usize, f: Ptr) -> bool {
    if data.is_null() || *offset >= size {
        return false;
    }
    // On failure Read consumes the valid prefix and leaves the destination
    // alone, even if both arrays have already been decoded.
    let mut reader = Reader {
        bytes: unsafe { std::slice::from_raw_parts(data, size) },
        cursor: *offset,
    };
    let result = reader.read();
    *offset = reader.cursor;
    let Some((root, bones, morphs)) = result else {
        return false;
    };
    unsafe { update(f, root, &bones, &morphs) }
    true
}

pub(crate) unsafe fn encode(f: Ptr, links: Ptr, full: Ptr, lite: Ptr) -> i32 {
    unsafe {
        let frame = borrow(f);
        let mut packet = Packet(Vec::with_capacity(
            64 + frame.bones.len().min(super::MAX_BONES) * 8,
        ));
        let sent = packet.body(&frame.root, frame.bones, frame.morphs, &rig(links));
        if !lite.is_null() {
            BYTE.append_bytes(lite, &packet.0)
        }
        packet.vitals(&frame.root.vitals);
        BYTE.append_bytes(full, &packet.0);
        sent
    }
}

pub(crate) unsafe fn reconstruct(f: Ptr, links: Ptr) -> bool {
    unsafe { super::resolve(elements::<36>(f.add(BONES_AT)).write_slice(), &rig(links)) }
}

#[doc(hidden)]
pub use tests::CHECKS;
mod tests {
    use super::*;
    use crate::view;
    crate::diagnostics::suite!(
        "Snapshot storage",
        independent_frames_survive_growth_and_oldest_removal,
        assignment_reuses_capacity_and_move_transfers_both_allocations,
    );

    // Temporary wire frames use two aligned vector headers.
    struct Value([usize; WIDTH / 8]);
    impl Value {
        fn new() -> Self {
            let mut f = Self([0; WIDTH / 8]);
            unsafe {
                init(f.ptr());
            }
            f
        }
        fn ptr(&mut self) -> Ptr {
            self.0.as_mut_ptr().cast()
        }
    }
    impl Drop for Value {
        fn drop(&mut self) {
            unsafe { drop_frame(self.ptr()) }
        }
    }

    #[cfg_attr(test, test)]
    fn independent_frames_survive_growth_and_oldest_removal() {
        let mut buffer = crate::snapshot::buffer::Buffer::default();
        let mut packet = Value::new();
        let mut scratch = [Bone::default(); 64];
        for i in 1..=192 {
            unsafe {
                let p = packet.ptr();
                let mut r = root(p);
                r.src_ms = i * 30;
                apply(p, r);
                let bones = resize(p, (1 + i % 64) as usize);
                bones[0].translation.0 = i as f32;
                buffer.push(&borrow(p), f64::from(r.src_ms));
            }
        }
        drop(packet);
        assert_eq!(buffer.frames(), 64);
        for i in 129..=192 {
            let frame = buffer
                .sample(f64::from(i * 30) + 34., &mut scratch)
                .unwrap();
            assert_eq!(frame.bones.len(), (1 + i % 64) as usize);
            assert_eq!(frame.bones[0].translation.0, i as f32);
        }
    }

    #[cfg_attr(test, test)]
    fn assignment_reuses_capacity_and_move_transfers_both_allocations() {
        unsafe {
            let mut f = Value::new();
            let mut g = Value::new();
            let mut moved = Value::new();
            let a = f.ptr();
            let b = g.ptr();
            let out = moved.ptr();
            BONES.resize(a.add(BONES_AT), 7);
            MORPHS.resize(a.add(MORPHS_AT), 15);
            assign(b, a);
            let bones = view::elements::<36>(b.add(BONES_AT)).first;
            let morphs = view::elements::<12>(b.add(MORPHS_AT)).first;
            BONES.resize(a.add(BONES_AT), 1);
            MORPHS.resize(a.add(MORPHS_AT), 3);
            assign(b, a);
            assign(b, b);
            take(out, b);
            assert_eq!(view::elements::<36>(out.add(BONES_AT)).first, bones);
            assert_eq!(view::elements::<12>(out.add(MORPHS_AT)).first, morphs);
            assert_eq!(view::elements::<36>(out.add(BONES_AT)).len(), 1);
            assert_eq!(view::elements::<12>(out.add(MORPHS_AT)).len(), 3);
            for offset in [BONES_AT, MORPHS_AT] {
                assert_eq!(b.add(offset).cast::<[Ptr; 3]>().read(), [NULL; 3]);
            }
        }
    }
}
