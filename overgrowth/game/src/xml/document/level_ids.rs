//! Repair IDs exported as arbitrary signed integers by older editors.
//! Matches Overdone's LevelObjectIDs::Repair, including forward references.
use super::{Link, first_element, named, next_element};
use crate::Ptr;
use std::collections::{HashMap, HashSet};

/// The first section and its siblings must belong to a live, exclusively
/// borrowed document. Only attribute values change, never the tree or file.
pub(crate) unsafe fn repair(first: Ptr) -> usize {
    let mut reserved = HashSet::new();
    let mut pending = Vec::new();
    let mut stack = Vec::new();
    let mut section: Link = first.cast();
    // SAFETY: the document owns all nodes and attributes throughout both
    // passes. No attribute is inserted, removed or moved while pointers live.
    unsafe {
        while !section.is_null() {
            if matches!(
                (*section).value.bytes(),
                b"ActorObjects" | b"Decals" | b"EnvObjects" | b"Groups" | b"Hotspots"
            ) {
                stack.push(first_element(section));
            }
            section = next_element(section);
            while let Some(node) = stack.pop() {
                if node.is_null() {
                    continue;
                }
                stack.push(next_element(node));
                stack.push(first_element(node));
                for key in [b"id".as_slice(), b"obj_id", b"other_object_id"] {
                    let Some(field) = named(node, key).as_ref() else {
                        continue;
                    };
                    let id = std::str::from_utf8(field.value.bytes())
                        .ok()
                        .and_then(|s| s.trim().parse::<i32>().ok());
                    match id {
                        None | Some(-1) => {} // no attachment
                        Some(id) if (0..1 << 23).contains(&id) => {
                            reserved.insert(id);
                        }
                        Some(id) => pending.push((node, key, id)),
                    }
                }
            }
        }
        // Zero is reserved for terrain. Only document order (never hash
        // iteration) determines the replacement, including on a cold replay.
        let mut replacements = HashMap::new();
        let mut next = 1;
        for (node, key, id) in pending {
            let value = replacements.entry(id).or_insert_with(|| {
                while reserved.contains(&next) {
                    next += 1;
                }
                next += 1;
                next - 1
            });
            (*named(node, key)).value.set(value.to_string().as_bytes());
        }
        replacements.len()
    }
}

#[test]
fn nested_level_ids_repair_forward_links_and_keep_sentinels() {
    use super::{DOC, Position, create, delete, file};
    let xml = c"<Level><ActorObjects><Group id='1'><Hotspot id='-17'>\
               <Connection id='2147483647'/><Connection id='-1'/></Hotspot></Group>\
               <Actor id='3' obj_id='-17'/></ActorObjects><EnvObjects>\
               <Object id='2147483647' other_object_id='-17' bone_id='-17'/></EnvObjects>\
               <Unrelated id='-17'/></Level>";
    unsafe {
        let doc = create(DOC, &[], Position::ABSENT);
        file::parse_document(doc, xml.as_ptr().cast_mut().cast(), std::ptr::null_mut(), 0);
        let actors = first_element(first_element(doc));
        assert_eq!(repair(actors.cast()), 2);
        let field = |node, key: &[u8]| (*named(node, key)).value.bytes().to_vec();
        let spot = first_element(first_element(actors));
        let object = first_element(next_element(actors));
        assert_eq!(field(spot, b"id"), b"2");
        assert_eq!(field(next_element(first_element(actors)), b"obj_id"), b"2");
        assert_eq!(field(object, b"id"), b"4");
        assert_eq!(field(first_element(spot), b"id"), b"4");
        assert_eq!(field(next_element(first_element(spot)), b"id"), b"-1");
        assert_eq!(field(object, b"other_object_id"), b"2");
        assert_eq!(field(object, b"bone_id"), b"-17");
        assert_eq!(field(next_element(next_element(actors)), b"id"), b"-17");
        assert_eq!(repair(actors.cast()), 0);
        delete(doc);
    }
}
