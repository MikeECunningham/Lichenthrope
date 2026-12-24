// Altered Rust port of Bullet 2.89 joint management for Lichenthrope.
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
//! The skeleton owns its articulation, but BulletWorld can also attach
//! constraints from scripts. In a cold scene none of those necessarily exist.
//! During rollback, a different set may exist. Never persist a pointer, never
//! remove a skeleton joint, and decode both replacement lists before unlinking.
use super::*;
use crate::physics::{
    dynamics::Vector,
    game,
    joints::{api, six},
};
use std::ptr::{from_mut, null_mut};

const LIMIT: usize = 65536;
const EMPTY: u32 = 0;
const POINT: u32 = 1;
const PIN: u32 = 2;
const TWIST: u32 = 3;

#[derive(Clone, Copy)]
#[repr(C)]
struct Entry {
    owner: *mut Object,
    joint: *mut Joint,
}

#[repr(C)]
pub(super) struct Registry {
    data: *mut Entry,
    end: *mut Entry,
    capacity: *mut Entry,
}

impl Registry {
    pub(super) fn len(&self) -> Result<usize> {
        let bytes = self.end.addr().wrapping_sub(self.data.addr());
        if self.end.addr() > self.capacity.addr()
            || bytes > LIMIT * size_of::<Entry>()
            || !bytes.is_multiple_of(size_of::<Entry>())
            || (bytes != 0 && self.data.is_null())
        {
            return Err("invalid runtime joint list");
        }
        Ok(bytes / size_of::<Entry>())
    }

    unsafe fn replace(&mut self, physics: &Physics, scene: *mut Discrete, mut staged: Staged) {
        unsafe {
            for index in 0..self.len().expect("validated joint list") {
                let p = (*self.data.add(index)).joint;
                if !p.is_null() {
                    game::remove_joint(scene.cast(), p.cast());
                    game::delete(p.cast());
                }
            }
            (physics.resize_pairs)(from_mut(self).cast(), staged.0.len());
            for (index, entry) in staged.0.drain(..).enumerate() {
                if !entry.joint.is_null() {
                    // All three constructors leave collision filtering unchanged.
                    game::add_colliding_joint(scene.cast(), entry.joint.cast());
                }
                self.data.add(index).write(entry);
            }
        }
    }
}

// Only owns newly constructed constraints. A rejected or truncated record
// must free them without touching the live world's existing constraints.
#[derive(Default)]
struct Staged(Vec<Entry>);
impl Drop for Staged {
    fn drop(&mut self) {
        for entry in self.0.drain(..) {
            unsafe { game::delete(entry.joint.cast()) }
        }
    }
}

struct Owners(Vec<*mut Object>);

impl Owners {
    unsafe fn body(&self, index: u32) -> Result<*mut Rigid> {
        let &obj = self.0.get(index as usize).ok_or("unknown joint owner")?;
        let body = unsafe { (*obj).body };
        if body.is_null() {
            return Err("missing joint body");
        }
        Ok(body)
    }

    unsafe fn index(&self, body: *mut Rigid) -> Result<u32> {
        self.0
            .iter()
            .position(|&o| unsafe { (*o).body == body })
            .map(|i| i as u32)
            .ok_or("unregistered runtime joint body")
    }

    unsafe fn save(&self, arc: &mut impl Archive, item: Entry, temporary: bool) -> Result<()> {
        unsafe {
            let Some(j) = item.joint.as_ref() else {
                // Removal clears the constraint but can leave a stale owner
                // pointer in the slot until the next sweep.
                arc.word(EMPTY)?;
                return Ok(());
            };
            let (tag, owner) = match j.kind {
                3 if j.b == api::fixed() => (POINT, self.index(j.a)?),
                6 if j.a == api::fixed() && !temporary => (PIN, self.index(j.b)?),
                6 if item.owner.is_null() && temporary => {
                    arc.word(TWIST)?;
                    arc.word(self.index(j.a)?)?;
                    arc.word(self.index(j.b)?)?;
                    return Ok(());
                }
                _ => return Err("unsupported runtime joint"),
            };
            if self.0[owner as usize] != item.owner {
                return Err("wrong runtime joint owner");
            }
            arc.word(tag)?;
            arc.word(owner)?;
            Ok(())
        }
    }

    unsafe fn load(&self, arc: &mut impl Archive, temporary: bool) -> Result<Entry> {
        let tag = arc.word(0)?;
        if tag == EMPTY {
            return Ok(Entry {
                owner: null_mut(),
                joint: null_mut(),
            });
        }
        let index = arc.word(0)?;
        let body = unsafe { self.body(index)? };
        let mut owner = self.0[index as usize];
        let mut frame = INITIAL;
        let mut other = INITIAL;
        let mut position = Vector::new([0.; 3]);
        let joint = unsafe {
            match tag {
                POINT => game::point_anchor(body.cast(), from_mut(&mut position).cast()),
                PIN if !temporary => {
                    game::six_anchor(body.cast(), from_mut(&mut frame).cast(), true)
                }
                TWIST if temporary => {
                    let b = self.body(arc.word(0)?)?;
                    if b == body {
                        return Err("invalid twist bodies");
                    }
                    owner = null_mut();
                    game::six_pair(
                        body.cast(),
                        b.cast(),
                        from_mut(&mut frame).cast(),
                        from_mut(&mut other).cast(),
                        true,
                    )
                }
                _ => return Err("invalid runtime joint type"),
            }
        };
        Ok(Entry {
            owner,
            joint: joint.cast(),
        })
    }
}

impl Physics {
    unsafe fn entries(
        &mut self,
        arc: &mut impl Archive,
        live: &Registry,
        n: usize,
        owners: &Owners,
        temporary: bool,
    ) -> Result<Staged> {
        let mut staged = Staged::default();
        for index in 0..n {
            unsafe {
                let entry = if arc.loading() {
                    let entry = owners.load(arc, temporary)?;
                    staged.0.push(entry);
                    entry
                } else {
                    let entry = *live.data.add(index);
                    owners.save(arc, entry, temporary)?;
                    entry
                };
                if let Some(j) = entry.joint.as_ref() {
                    let kind = j.kind;
                    self.joint(arc, entry.joint)?;
                    if kind == 3 {
                        api::point_joint::checkpoint(arc, entry.joint)?;
                    } else if arc.loading() {
                        six::public::rebuild_axes(entry.joint);
                    }
                }
            }
        }
        Ok(staged)
    }

    pub(super) unsafe fn runtime(
        &mut self,
        arc: &mut impl Archive,
        world: &mut World,
    ) -> Result<()> {
        let a = world.transient.len()?;
        let b = world.attached.len()?;
        let temporary = arc.size(a, LIMIT)?;
        let fixed = arc.size(b, LIMIT)?;
        if a | b | temporary | fixed == 0 {
            return Ok(());
        }
        unsafe {
            // The dynamic list has already been restored in saved order.
            // These constraints attach only to dynamics, never map geometry.
            let owners = Owners(
                world
                    .dynamic
                    .nodes()?
                    .into_iter()
                    .map(|node| (*node).value)
                    .collect(),
            );
            let transient = self.entries(arc, &world.transient, temporary, &owners, true)?;
            let attached = self.entries(arc, &world.attached, fixed, &owners, false)?;
            if arc.loading() {
                world.transient.replace(self, world.simulation, transient);
                world.attached.replace(self, world.simulation, attached);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::physics::dynamics::bodies::Info;

    #[derive(Default)]
    struct Buffer {
        bytes: Vec<u8>,
        cursor: Option<usize>,
    }
    impl Buffer {
        fn from_words(words: &[u32]) -> Self {
            Self {
                bytes: words.iter().flat_map(|x| x.to_le_bytes()).collect(),
                cursor: Some(0),
            }
        }
    }
    impl Archive for Buffer {
        fn loading(&self) -> bool {
            self.cursor.is_some()
        }
        fn data(&mut self, slice: &mut [u8]) -> Result<()> {
            if let Some(pos) = &mut self.cursor {
                let end = *pos + slice.len();
                slice.copy_from_slice(self.bytes.get(*pos..end).ok_or("truncated joint")?);
                *pos = end;
            } else {
                self.bytes.extend_from_slice(slice);
            }
            Ok(())
        }
        unsafe fn field(&mut self, ptr: Raw, len: usize) -> Result<()> {
            unsafe { self.data(std::slice::from_raw_parts_mut(ptr.cast(), len)) }
        }
    }

    // A standalone, unlinked dynamic body. No scene, graphics, or registration
    // callbacks are needed to exercise the solver's actual constraint objects.
    struct Body(Object);
    impl Body {
        fn new() -> Self {
            let mut info = Info::new(1., null_mut(), null_mut(), &Vector::new([1.; 3]));
            // Object's remaining fields have valid zero values.
            let mut object: Object = unsafe { std::mem::zeroed() };
            object.body = unsafe { game::new_body(from_mut(&mut info).cast()).cast() };
            Self(object)
        }
    }
    impl Drop for Body {
        fn drop(&mut self) {
            unsafe { game::delete(self.0.body.cast()) }
        }
    }

    #[test]
    fn runtime_point_pin_and_pair_preserve_ownership_and_saved_parameters() {
        let (mut a, mut b) = (Body::new(), Body::new());
        let owners = Owners(vec![from_mut(&mut a.0), from_mut(&mut b.0)]);
        for (words, temporary) in [
            (&[POINT, 1][..], false),
            (&[POINT, 0], true),
            (&[PIN, 0], false),
            (&[TWIST, 1, 0], true),
            (&[EMPTY], true),
        ] {
            let mut src = Buffer::from_words(words);
            let mut saved = Buffer::default();
            let mut state = unsafe {
                Physics::new(
                    |_, _| unreachable!(),
                    |_, _| unreachable!(),
                    |_, _, _| unreachable!(),
                )
            };
            unsafe {
                let mut live = Staged(vec![owners.load(&mut src, temporary).unwrap()]);
                if let Some(j) = live.0[0].joint.as_mut() {
                    j.applied = 13.5;
                    j.enabled = false;
                }
                let data = live.0.as_mut_ptr();
                let table = Registry {
                    data,
                    end: data.add(1),
                    capacity: data.add(1),
                };
                state
                    .entries(&mut saved, &table, 1, &owners, temporary)
                    .unwrap();
                assert!(saved.bytes.starts_with(&src.bytes));
                for cut in 0..saved.bytes.len() {
                    let mut broken = Buffer {
                        bytes: saved.bytes[..cut].to_vec(),
                        cursor: Some(0),
                    };
                    state.joints = Ids::default();
                    assert!(
                        state
                            .entries(&mut broken, &table, 1, &owners, temporary)
                            .is_err()
                    );
                }
                state.joints = Ids::default();
                saved.cursor = Some(0);
                let copy = state
                    .entries(&mut saved, &table, 1, &owners, temporary)
                    .unwrap();
                assert_eq!(saved.cursor, Some(saved.bytes.len()));
                assert_eq!(copy.0[0].owner, live.0[0].owner);
                if let Some(j) = copy.0[0].joint.as_ref() {
                    assert_ne!(copy.0[0].joint, live.0[0].joint);
                    let source = &*live.0[0].joint;
                    assert_eq!((j.a, j.b, j.kind), (source.a, source.b, source.kind));
                    assert!(!j.enabled);
                    assert_eq!(j.applied, 13.5);
                } else {
                    assert_eq!(words, [EMPTY]);
                }
            }
        }
    }

    #[test]
    fn split_world_reorders_an_interleaved_restore_and_protects_a_reused_prefix() {
        let mut cells = [1, 2, 3, 4];
        let [a, b, c, d] = cells.each_mut().map(from_mut);
        let mut ids = Ids::default();
        for p in [a, b, c, d] {
            assert!(ids.register(p));
        }
        let mut props = [0; 256];
        let scenery = props
            .iter_mut()
            .enumerate()
            .map(|(i, p)| (from_mut(p).addr(), i as u32))
            .collect();
        ids.attach(Scenery(Arc::new(scenery))).unwrap();
        let mut values = [a, c, b, d];
        let mut fixed = Buffer::from_words(&[1, 0]);
        let mut live = Buffer::from_words(&[4, 3, 2]);
        let mut array = unsafe { Array::borrowed(values.as_mut_ptr(), 4) };
        unsafe {
            ids.array_parts(
                &mut live,
                &mut array,
                true,
                &mut Terrain::Separate(2, &mut fixed),
            )
            .unwrap();
        }
        assert_eq!(values, [b, a, d, c]);
        let mut live = Buffer::from_words(&[4, 2, 3]);
        unsafe {
            ids.array_parts(&mut live, &mut array, true, &mut Terrain::Reused(2))
                .unwrap();
        }
        assert_eq!(values, [b, a, c, d]);
        let mut bad = Buffer::from_words(&[4, 1, 2]);
        assert!(
            unsafe { ids.array_parts(&mut bad, &mut array, true, &mut Terrain::Reused(2)) }
                .is_err()
        );
        assert_eq!(values, [b, a, c, d]);
    }

    #[test]
    fn solver_order_uses_registered_identities_and_rejects_unknown_or_duplicate_entries() {
        let (mut a, mut b, mut c) = (1u32, 2u32, 3u32);
        let (p, q, unknown) = (from_mut(&mut a), from_mut(&mut b), from_mut(&mut c));
        let mut ids = Ids::default();
        ids.register(p);
        ids.register(q);
        let mut values = [q, p];
        let mut array = unsafe { Array::borrowed(values.as_mut_ptr(), 2) };
        let mut saved = Buffer::default();
        unsafe { ids.array(&mut saved, &mut array, false).unwrap() };
        assert_eq!(saved.bytes, Buffer::from_words(&[2, 1, 0]).bytes);
        for (mut src, original) in [
            (Buffer::from_words(&[2, 0, 0]), [p, q]),
            (Buffer::from_words(&[2, 0, 4]), [p, q]),
            (Buffer::from_words(&[2, 0, 1]), [p, unknown]),
            (Buffer::from_words(&[2, 0, 1]), [p, p]),
        ] {
            values = original;
            let mut array = unsafe { Array::borrowed(values.as_mut_ptr(), 2) };
            assert!(unsafe { ids.array(&mut src, &mut array, false) }.is_err());
            assert_eq!(values, original);
            assert_eq!(ids.len(), 2);
        }
        values = [p, q];
        let mut array = unsafe { Array::borrowed(values.as_mut_ptr(), 2) };
        saved.cursor = Some(0);
        unsafe { ids.array(&mut saved, &mut array, false).unwrap() };
        assert_eq!(values, [q, p]);
    }

    #[test]
    fn reject_invalid_indices_and_cross_registry_substitutions() {
        let mut a = Body::new();
        let owners = Owners(vec![from_mut(&mut a.0)]);
        for (words, temporary) in [
            (&[POINT, 1][..], false),
            (&[TWIST, 0, 0], true),
            (&[TWIST, 0, 1], true),
            (&[PIN, 0], true),
            (&[TWIST, 0, 0], false),
            (&[7, 0], true),
        ] {
            let mut src = Buffer::from_words(words);
            assert!(unsafe { owners.load(&mut src, temporary) }.is_err());
        }
    }
}
