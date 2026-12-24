//! Editor connections describe the original loadout. They survive drops and
//! can coexist with a live slot on an entirely different rig. Calling the
//! usual AttachItem path during a seek would take the weapon back, invalidate
//! the current reader and invoke gameplay scripts a second time.
use super::*;
use crate::view::records::attachments::READERS;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Connection {
    item: i32,
    mode: u32,
    mirrored: bool,
    socket: Vec<u8>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Connections(BTreeMap<i32, Vec<Connection>>);

unsafe fn original(actor: Ptr) -> Vec<Connection> {
    let mut out = Vec::new();
    unsafe {
        view::list::visit(actor.add(MOVEMENT_OBJECT_ITEM_CONNECTIONS), |reader| {
            let item = reader
                .add(ITEM_OBJECT_SCRIPT_READER_OBJ)
                .cast::<Ptr>()
                .read();
            if !item.is_null() {
                let (mode, socket) = socket_key(reader);
                out.push(Connection {
                    item: ffi::object_get_id(item),
                    mode,
                    socket,
                    mirrored: reader
                        .add(ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_MIRROR)
                        .cast::<bool>()
                        .read(),
                });
            }
        });
    }
    out
}

/// Append only the non-holding reader. Its owner notification and asset
/// lifetime must be identical for a fresh attachment and a restored one.
pub(in crate::objects::movementobject) unsafe fn remember(
    actor: Ptr,
    item: Ptr,
    mode: u32,
    mirrored: bool,
    attachment: Ptr,
) {
    unsafe {
        let list = actor.add(MOVEMENT_OBJECT_ITEM_CONNECTIONS);
        ffi::list_resize(list, ffi::list_size_2(list) + 1);
        let reader = ffi::list_back(list);
        ffi::item_object_script_reader_attach_to_item_object(reader, item);
        reader
            .add(ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_TYPE)
            .cast::<u32>()
            .write(mode);
        reader
            .add(ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_MIRROR)
            .cast::<bool>()
            .write(mirrored);
        if !attachment.is_null() {
            ffi::asset_ref_assign(
                reader.add(ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_REF),
                attachment,
            );
        }
        ffi::item_object_script_reader_set_invalidate_callback(
            reader,
            movement_object_invalidated_item_callback as *const () as Ptr,
            actor,
        );
    }
}

impl Connections {
    pub(crate) unsafe fn capture(&mut self, id: i32, actor: Ptr) {
        let connections = unsafe { original(actor) };
        if !connections.is_empty() {
            self.0.insert(id, connections);
        }
    }

    pub(crate) fn validate(&self, actors: &[i32], items: &[i32]) -> Result<(), &'static str> {
        if self.0.is_empty() {
            return Ok(());
        }
        // Original ownership is exclusive within this table, independent
        // of the current hand, sheath and embedded readers.
        let mut available = items.iter().copied().collect::<BTreeSet<_>>();
        for (owner, saved) in &self.0 {
            if !actors.contains(owner) || saved.is_empty() {
                return Err("invalid equipment connection owner");
            }
            for link in saved {
                if !available.remove(&link.item) {
                    return Err("missing or duplicate equipment connection");
                }
                validate_socket(link.mode, &link.socket)?;
            }
        }
        Ok(())
    }

    pub(crate) unsafe fn restore(
        &self,
        actors: &[i32],
        at: impl Fn(i32) -> Ptr,
    ) -> Result<(), &'static str> {
        let mut changes = Vec::new();
        unsafe {
            for &id in actors {
                let actor = at(id);
                let want = self.0.get(&id).map_or(&[][..], Vec::as_slice);
                if actor.is_null() || want.iter().any(|link| at(link.item).is_null()) {
                    return Err("missing equipment connection endpoint");
                }
                if original(actor) != want {
                    changes.push((actor, want));
                }
            }
            for &(actor, _) in &changes {
                READERS.list_resize(actor.add(MOVEMENT_OBJECT_ITEM_CONNECTIONS), 0);
            }
            for (actor, want) in changes {
                for link in want {
                    with_socket(&link.socket, |socket| {
                        remember(actor, at(link.item), link.mode, link.mirrored, socket);
                    })?;
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dropped_and_reclaimed_items_keep_a_distinct_original_owner() {
        let grip = Connection {
            item: 295,
            mode: AT_GRIP,
            mirrored: false,
            socket: vec![],
        };
        let mut saved = Connections(BTreeMap::from([(294, vec![grip.clone()])]));
        assert!(saved.validate(&[294, 277], &[295]).is_ok());
        assert!(saved.validate(&[277], &[295]).is_err());
        assert!(saved.validate(&[294, 277], &[]).is_err());
        saved.0.insert(277, vec![grip]);
        assert!(saved.validate(&[294, 277], &[295]).is_err());
        saved.0.remove(&294);
        saved.0.get_mut(&277).unwrap()[0].socket = b"Data/../bad".to_vec();
        assert!(saved.validate(&[277], &[295]).is_err());
    }
}
