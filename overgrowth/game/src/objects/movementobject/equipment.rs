//! Attachment edges are part of the scene graph, including wearables that
//! use named sockets. Validate the whole ownership change before detaching
//! any reader. Release across all actors first, then rebuild each changed
//! suffix in its original order. Callback invalidation cannot steal an item
//! from a newly restored reader on another rig.
use super::*;
use crate::objects::{itemobjectscriptreader as reader, riggedobject as rig};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

const CONSTRAINT: usize = 16;
const VELOCITY: usize = 24;
const CHAR_ID: usize = 92;
const CREATED: usize = 88;
const BONE: usize = 152;
const LOCAL: usize = 156;
type Matrix = [u32; 16];
#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
pub(crate) struct Slot {
    item: i32,
    mode: u32,
    mirrored: bool,
    socket: Vec<u8>,
    bone: i32,
    created: bool,
    velocity: Matrix,
    local: Matrix,
    #[serde(default)]
    embedded: Option<Embedded>,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
struct Embedded {
    character: i32,
    linked: bool,
}
unsafe fn socket_key(reader: Ptr) -> (u32, Vec<u8>) {
    unsafe {
        let mode = reader
            .add(ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_TYPE)
            .cast::<u32>()
            .read();
        let reference = reader.add(ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_REF);
        let socket = if mode == AT_ATTACHMENT && ffi::asset_ref_valid(reference) {
            let name = view::characters(ffi::asset_ref_get_5(reference).add(ASSET_PATH));
            if name.is_empty() {
                vec![]
            } else {
                std::slice::from_raw_parts(name.first, name.len() as usize).to_vec()
            }
        } else {
            vec![]
        };
        (mode, socket)
    }
}
unsafe fn with_socket(path: &[u8], apply: impl FnOnce(Ptr)) -> Result<(), &'static str> {
    unsafe {
        let name = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let socket = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_7)));
        let reference = if path.is_empty() {
            NULL
        } else {
            let path = std::ffi::CString::new(path).map_err(|_| "invalid attachment path")?;
            let text =
                name.create(|dst| ffi::init_basic_string(dst, path.as_ptr().cast_mut().cast()));
            let r = socket.create(|dst| {
                ffi::asset_manager_load_sync_7(
                    dst,
                    ffi::engine_get_asset_manager(ffi::engine_instance()),
                    text,
                )
            });
            if !ffi::asset_ref_valid(r) {
                return Err("attachment socket no longer exists");
            }
            r
        };
        apply(reference);
        Ok(())
    }
}
fn validate_socket(mode: u32, socket: &[u8]) -> Result<(), &'static str> {
    if mode > AT_UNSPECIFIED {
        return Err("invalid attachment type");
    }
    if !socket.is_empty()
        && (mode != AT_ATTACHMENT
            || !socket.starts_with(b"Data/")
            || socket.len() > 1024
            || socket.contains(&0)
            || socket
                .split(|b| *b == b'/')
                .any(|c| c == b".." || c.is_empty()))
    {
        return Err("invalid attachment socket");
    }
    Ok(())
}

mod connections;
pub(crate) use connections::Connections;
pub(super) use connections::remember;

impl Slot {
    fn same_reader(&self, other: &Self) -> bool {
        self.item == other.item
            && self.mode == other.mode
            && self.mirrored == other.mirrored
            && self.socket == other.socket
            && self.embedded == other.embedded
            && (self.embedded.is_none() || self.bone == other.bone)
    }
    unsafe fn capture(entry: Ptr, embedded: bool) -> Option<Self> {
        unsafe {
            let reader = entry.add(ATTACHED_ITEM_ITEM);
            let obj = reader
                .add(ITEM_OBJECT_SCRIPT_READER_OBJ)
                .cast::<Ptr>()
                .read();
            if obj.is_null() {
                return None;
            }
            let (mode, socket) = socket_key(reader);
            Some(Self {
                item: ffi::object_get_id(obj),
                mode,
                mirrored: !embedded
                    && reader
                        .add(ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_MIRROR)
                        .cast::<bool>()
                        .read(),
                socket,
                bone: entry.add(BONE).cast::<i32>().read(),
                created: reader.add(CREATED).cast::<bool>().read(),
                velocity: reader.add(VELOCITY).cast::<Matrix>().read(),
                local: entry.add(LOCAL).cast::<Matrix>().read(),
                embedded: embedded.then(|| Embedded {
                    character: reader.add(CHAR_ID).cast::<i32>().read(),
                    linked: !reader.add(CONSTRAINT).cast::<Ptr>().read().is_null(),
                }),
            })
        }
    }
    unsafe fn bone_body(&self, rig: Ptr) -> Result<Ptr, &'static str> {
        unsafe {
            let bones =
                view::elements::<112>(rig.add(RIGGED_OBJECT_SKELETON).add(SKELETON_PHYSICS_BONES));
            if self.bone < 0 || self.bone as u64 >= bones.len() {
                return Err("invalid embedded item bone");
            }
            let body = bones
                .get(self.bone as u64)
                .add(PHYSICS_BONE_BULLET_OBJECT)
                .cast::<Ptr>()
                .read();
            if body.is_null() {
                return Err("embedded item bone has no rigid body");
            }
            Ok(body)
        }
    }
    unsafe fn bind(&self, actor: Ptr, item: Ptr) -> Result<(), &'static str> {
        unsafe {
            if let Some(state) = &self.embedded {
                // Add the reader without emitting an online stick event, changing
                // the saved position or taking ownership of the world body.
                let rig = movement_object_rigged_object(actor);
                rig::attached_items_add(
                    rig.add(RIGGED_OBJECT_STUCK_ITEMS),
                    item,
                    self.bone,
                    self.local.as_ptr().cast_mut().cast(),
                    state.character,
                    NULL,
                    rig.add(RIGGED_OBJECT_SKELETON),
                );
                return Ok(());
            }
            with_socket(&self.socket, |reference| {
                // Reestablish the local reader without emitting network actions.
                movement_object_attach_item_to_slot_attachment_ref(
                    actor,
                    self.item,
                    self.mode,
                    self.mirrored,
                    reference,
                    true,
                );
            })?;
            Ok(())
        }
    }
    unsafe fn apply(&self, entry: Ptr) {
        unsafe {
            let reader = entry.add(ATTACHED_ITEM_ITEM);
            reader.add(CREATED).cast::<bool>().write(self.created);
            reader.add(VELOCITY).cast::<Matrix>().write(self.velocity);
            entry.add(BONE).cast::<i32>().write(self.bone);
            entry.add(LOCAL).cast::<Matrix>().write(self.local);
        }
    }
}
unsafe fn entries(actor: Ptr, mut visit: impl FnMut(Ptr, Slot)) {
    unsafe {
        for (offset, embedded) in [
            (RIGGED_OBJECT_ATTACHED_ITEMS, false),
            (RIGGED_OBJECT_STUCK_ITEMS, true),
        ] {
            readers(actor, offset, |entry| {
                if let Some(slot) = Slot::capture(entry, embedded) {
                    visit(entry, slot);
                }
            });
        }
    }
}

// The attachment list and the embedded-item list are independent. Their
// readers have the same storage but different detach callbacks.
unsafe fn readers(actor: Ptr, offset: usize, mut visit: impl FnMut(Ptr)) {
    unsafe {
        let rig = movement_object_rigged_object(actor);
        if rig.is_null() {
            return;
        }
        let list = rig.add(offset).add(ATTACHED_ITEMS_ITEMS);
        let cursor = std::pin::pin!(Storage::<8>::new(None));
        let last = std::pin::pin!(Storage::<8>::new(None));
        let current = cursor.create(|dst| ffi::list_begin(dst, list));
        let end = last.create(|dst| ffi::list_end(dst, list));
        while ffi::std_different(current, end) {
            let p = ffi::list_iterator_star(current);
            visit(p);
            ffi::list_iterator_next(current);
        }
    }
}
/// Joints owned by embedded item readers in stable attachment order.
///
/// # Safety
/// The actor and its rig must be live and the scene stopped for a checkpoint.
pub unsafe fn embedded_joints(actor: *mut std::ffi::c_void) -> Vec<*mut std::ffi::c_void> {
    let mut joints = Vec::new();
    unsafe {
        readers(actor.cast(), RIGGED_OBJECT_STUCK_ITEMS, |entry| {
            let p = entry
                .add(ATTACHED_ITEM_ITEM)
                .add(CONSTRAINT)
                .cast::<Ptr>()
                .read();
            if !p.is_null() {
                joints.push(p.cast());
            }
        });
    }
    joints
}

pub(crate) unsafe fn capture(actor: Ptr) -> Vec<Slot> {
    let mut values = vec![];
    unsafe { entries(actor, |_, slot| values.push(slot)) };
    values
}
pub(crate) type Gear = BTreeMap<i32, Vec<Slot>>;
pub(crate) fn validate(gear: &Gear, actors: &[i32], items: &[i32]) -> Result<(), &'static str> {
    if gear.len() != actors.len() {
        return Err("wrong equipment owner count");
    }
    let mut available = items.iter().copied().collect::<BTreeSet<_>>();
    for actor in actors {
        let mut embedded = false;
        for slot in gear.get(actor).ok_or("missing equipment owner")? {
            if !available.remove(&slot.item) {
                return Err("missing or multiply equipped item");
            }
            if slot.embedded.is_some() {
                embedded = true;
                if slot.bone < 0 || slot.mode != AT_UNSPECIFIED || slot.mirrored {
                    return Err("invalid embedded attachment");
                }
            } else if embedded {
                return Err("invalid attachment order");
            }
            validate_socket(slot.mode, &slot.socket)?;
        }
    }
    Ok(())
}
fn shared_prefix(old: &[Slot], new: &[Slot]) -> usize {
    old.iter()
        .zip(new)
        .take_while(|(a, b)| a.same_reader(b))
        .count()
}

pub(crate) unsafe fn restore(
    gear: &Gear,
    actors: &[i32],
    at: impl Fn(i32) -> Ptr,
) -> Result<(), &'static str> {
    let mut tasks = Vec::with_capacity(actors.len());
    unsafe {
        for &id in actors {
            let actor = at(id);
            let want = &gear[&id];
            if actor.is_null()
                || (!want.is_empty() && movement_object_rigged_object(actor).is_null())
            {
                return Err("equipment owner has no rig");
            }
            for slot in want {
                if at(slot.item).is_null() {
                    return Err("missing equipment target");
                }
                if slot.embedded.is_some() {
                    slot.bone_body(movement_object_rigged_object(actor))?;
                }
            }
            let old = capture(actor);
            let keep = shared_prefix(&old, want);
            tasks.push((actor, want, old, keep));
        }
        for (actor, _, old, keep) in &tasks {
            for slot in old[*keep..].iter().rev() {
                if slot.embedded.is_some() {
                    let rig = movement_object_rigged_object(*actor);
                    rig::attached_items_remove(rig.add(RIGGED_OBJECT_STUCK_ITEMS), slot.item);
                } else {
                    movement_object_as_detach_item(*actor, slot.item);
                }
            }
        }
        for (actor, want, _, keep) in tasks {
            for slot in &want[keep..] {
                slot.bind(actor, at(slot.item))?;
            }
            let mut remaining = want.iter();
            let mut exact = true;
            entries(actor, |entry, slot| match remaining.next() {
                Some(expected) => {
                    // New embedded readers are constructed without a joint.
                    // A ragdoll needs its fixed relation back before restoring
                    // constraint frames, collision filters and solver order.
                    if let Some(state) = &expected.embedded
                        && state.linked
                        && slot.embedded.as_ref().is_some_and(|seen| !seen.linked)
                        && slot.item == expected.item
                        && let Ok(body) = expected.bone_body(movement_object_rigged_object(actor))
                    {
                        reader::item_object_script_reader_add_constraint(
                            entry.add(ATTACHED_ITEM_ITEM),
                            body,
                        );
                    }
                    if Slot::capture(entry, slot.embedded.is_some())
                        .is_some_and(|s| expected.same_reader(&s))
                    {
                        expected.apply(entry)
                    } else {
                        exact = false
                    }
                }
                _ => exact = false,
            });
            if !exact || remaining.next().is_some() {
                return Err("equipment reader layout changed");
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn slot(item: i32) -> Slot {
        Slot {
            item,
            mode: 0,
            mirrored: false,
            socket: vec![],
            bone: 0,
            created: false,
            velocity: [0; 16],
            local: [0; 16],
            embedded: None,
        }
    }
    fn embedded(item: i32) -> Slot {
        Slot {
            mode: AT_UNSPECIFIED,
            bone: 4,
            embedded: Some(Embedded {
                character: 8,
                linked: true,
            }),
            ..slot(item)
        }
    }
    #[test]
    fn embedded_reader_changes_invalidate_only_the_affected_suffix() {
        let previous = [slot(1), embedded(2), embedded(3)];
        let mut next = previous.clone();
        next[0].bone += 1;
        next[1].local[12] = 1;
        assert_eq!(shared_prefix(&previous, &next), 3);
        next[2].bone += 1;
        assert_eq!(shared_prefix(&previous, &next), 2);
        next[1].embedded.as_mut().unwrap().linked = false;
        assert_eq!(shared_prefix(&previous, &next), 1);
        next[1].embedded = Some(Embedded {
            character: 7,
            linked: true,
        });
        assert_eq!(shared_prefix(&previous, &next), 1);
    }

    #[test]
    fn reject_impossible_embedded_ownership_before_detach() {
        let check = |slots| validate(&Gear::from([(8, slots)]), &[8], &[1, 2, 3]);
        assert!(check(vec![slot(1), embedded(2), embedded(3)]).is_ok());
        assert!(check(vec![embedded(2), slot(1)]).is_err());
        assert!(check(vec![slot(1), embedded(1)]).is_err());
        assert!(
            check(vec![Slot {
                bone: -1,
                ..embedded(2)
            }])
            .is_err()
        );
        assert!(
            check(vec![Slot {
                mode: AT_ATTACHMENT,
                ..embedded(2)
            }])
            .is_err()
        );
        assert!(
            check(vec![Slot {
                mirrored: true,
                ..embedded(2)
            }])
            .is_err()
        );
    }
    #[test]
    fn ownership_is_exclusive_even_across_avatars() {
        let mut slots = Gear::from([(4, vec![slot(3)]), (5, vec![slot(6), slot(7)])]);
        assert!(validate(&slots, &[4, 5], &[6, 3, 7]).is_ok());
        assert!(validate(&slots, &[4, 5], &[6, 3]).is_err());
        slots.get_mut(&4).unwrap().push(slot(7));
        assert!(validate(&slots, &[4, 5], &[6, 3, 7]).is_err());
    }
    #[test]
    fn changing_pose_keeps_readers_but_order_and_slot_changes_rebind() {
        let old = vec![slot(5), slot(8), slot(7)];
        let mut new = old.clone();
        new[0].velocity[2] = 43;
        assert_eq!(shared_prefix(&old, &new), 3);
        new[2].mirrored = true;
        assert_eq!(shared_prefix(&old, &new), 2);
        new.swap(1, 2);
        assert_eq!(shared_prefix(&old, &new), 1);
        new[0].mode = AT_ATTACHMENT;
        new[0].socket = b"Data/Attachments/test.xml".to_vec();
        assert_eq!(shared_prefix(&old, &new), 0);
        assert!(validate(&Gear::from([(4, new)]), &[4], &[5, 8, 7]).is_ok());
    }
}
