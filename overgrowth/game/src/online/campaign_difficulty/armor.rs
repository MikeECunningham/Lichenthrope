// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
//! Resolve overlapping authored gear one actor at a time. Generated campaign
//! armor has its own pass. Never let a rejected multi-region piece occupy
//! any part of its footprint, or enable a piece hidden by a level script.
use super::*;
use crate::text;
use std::{cmp::Reverse, collections::BTreeSet, ffi::CStr};

struct Piece {
    object: Ptr,
    id: i32,
    original: i32,
    regions: u32,
    material: u32,
    purchased: bool,
    path: Vec<u8>,
}

fn has(path: &[u8], part: &[u8]) -> bool {
    path.windows(part.len()).any(|s| s == part)
}

// Some stock suits use several separate meshes on one joint. The chitin
// segments share a filename, so compare the fit before allowing an overlap.
fn assembly(a: &Piece, b: &Piece, region: u32, equal_fit: impl FnOnce() -> bool) -> bool {
    if a.purchased || b.purchased || a.material != b.material || equal_fit() {
        return false;
    }
    match (a.material, region) {
        (CHITIN, BACK) => [a, b]
            .iter()
            .all(|p| has(&p.path, b"/chitinarmour/backplate.xml")),
        (DOG | GREY, LEFT_SHOULDER | RIGHT_SHOULDER) => {
            let layers = |a: &Piece, b: &Piece| {
                has(&a.path, b"shoulder_a.xml") && has(&b.path, b"shoulder_b.xml")
            };
            layers(a, b) || layers(b, a)
        }
        _ => false,
    }
}

// Use logical object IDs, never process addresses, for tie breaks. The same
// physical item can be reached through more than one attachment.
fn choose(
    candidates: &mut [Piece],
    present: &mut BTreeSet<i32>,
    same: impl Fn(&Piece, &Piece) -> bool,
    mut decide: impl FnMut(&Piece, bool),
) {
    candidates.sort_by_key(|p| (Reverse(p.purchased), Reverse(p.material), p.original));
    let mut occupied: [Vec<&Piece>; 9] = Default::default();
    for piece in candidates.iter() {
        if !present.insert(piece.id) {
            continue;
        }
        let fits = occupied.iter().enumerate().all(|(i, winners)| {
            let region = 1 << i;
            piece.regions & region == 0
                || winners
                    .iter()
                    .all(|winner| assembly(piece, winner, region, || same(piece, winner)))
        });
        if fits {
            for (i, winners) in occupied.iter_mut().enumerate() {
                if piece.regions & (1 << i) != 0 {
                    winners.push(piece);
                }
            }
        }
        decide(piece, fits);
    }
}

unsafe fn matches_fit(a: &Piece, b: &Piece) -> bool {
    unsafe {
        if a.path != b.path {
            return false;
        }
        let scale = |object| view::Components::<3>::load(ffi::object_get_scale(object));
        if scale(a.object).sub(scale(b.object)).length_squared() > 1e-8 {
            return false;
        }
        let lhs = ffi::object_get_transform(a.object);
        let rhs = ffi::object_get_transform(b.object);
        !(0..16).any(|i| {
            let read = |p| ffi::mat4_at_2(p, i).cast::<f32>().read();
            (read(lhs) - read(rhs)).abs() > 0.0001
        })
    }
}
unsafe fn key<R>(name: &'static CStr, read: impl FnOnce(Ptr) -> R) -> R {
    unsafe {
        let storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        read(storage.create(|dst| {
            ffi::init_basic_string(dst, c_text(name));
        }))
    }
}
unsafe fn active(object: Ptr) -> bool {
    unsafe { object.add(OBJECT_ENABLED).cast::<bool>().read() }
}
unsafe fn suppressed(object: Ptr) -> bool {
    unsafe { ffi::anonymous_namespace_armor_slot_suppressed(object) }
}

struct Outfit {
    online: Ptr,
    actor: Ptr,
    pieces: Vec<Piece>,
}
impl Outfit {
    unsafe fn push(
        &mut self,
        object: Ptr,
        regions: i32,
        material: u32,
        purchased: bool,
        path: Vec<u8>,
    ) {
        unsafe {
            let id = ffi::object_get_id(object);
            let original = ffi::online_get_original_id(self.online, id);
            self.pieces.push(Piece {
                object,
                id,
                original,
                regions: regions as u32,
                material,
                purchased,
                path,
            });
        }
    }
    unsafe fn collect(&mut self, object: Ptr, attachment: Ptr, depth: u8) {
        unsafe {
            if object.is_null() || depth > 5 || (!active(object) && !suppressed(object)) {
                return;
            }
            if ffi::object_is_group_derived(object) {
                let storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
                let children = storage.create(|dst| {
                    ffi::init_vector_6(dst);
                });
                ffi::object_get_children(object, children);
                for p in view::elements::<8>(children).iter() {
                    self.collect(p.cast::<Ptr>().read(), attachment, depth + 1);
                }
                return;
            }
            let params = ffi::object_get_script_params(object);
            let has = |name| key(name, |k| ffi::script_params_has_param(params, k));
            if has(c"Campaign Armor Region") {
                return;
            }
            let mut coverage = [0i32; 9];
            let mask = ffi::anonymous_namespace_authored_piece_regions(
                self.actor,
                object,
                attachment,
                0,
                coverage.as_mut_ptr().cast(),
                true,
            );
            if mask == 0 {
                return;
            }
            let mut path = text::bytes(object.add(OBJECT_OBJ_FILE)).to_vec();
            path.make_ascii_lowercase();
            for ch in &mut path {
                if *ch == b'\\' {
                    *ch = b'/';
                }
            }
            self.push(
                object,
                mask,
                *coverage.iter().max().unwrap() as u32,
                has(c"Progression Armor Region"),
                path,
            );
        }
    }
    unsafe fn wearable(&mut self, attachment: Ptr) {
        unsafe {
            let item = attachment.add(ATTACHED_ITEM_ITEM);
            let regions = ffi::anonymous_namespace_wearable_item_regions_2(item, true);
            if regions == 0 {
                return;
            }
            let object = ffi::item_object_script_reader_get_attached(item);
            let reader = ffi::item_object_script_reader_get(item);
            if object.is_null() || reader.is_null() || (!active(reader) && !suppressed(object)) {
                return;
            }
            let path =
                ffi::item_get_obj_path(ffi::asset_ref_get_4(ffi::item_object_item_ref(reader)));
            self.push(object, regions, WOOD, false, text::bytes(path).to_vec());
        }
    }
}

unsafe fn change(online: Ptr, piece: Ptr, owner: i32, enabled: bool) {
    unsafe {
        let params = ffi::object_get_script_params(piece);
        key(c"Armor Slot Suppressed", |k| {
            ffi::script_params_as_set_int(params, k, owner)
        });
        ffi::object_set_enabled(piece, enabled);
        ffi::online_send_3(online, ffi::object_get_id(piece), enabled);
    }
}
unsafe fn forget(table: Ptr, mut id: i32) {
    unsafe {
        ffi::set_erase(table, (&raw mut id).cast());
    }
}
pub(super) unsafe fn reconcile(online: Ptr, graph: Ptr, table: Ptr) {
    unsafe {
        let mut present = BTreeSet::new();
        for entry in view::elements::<8>(graph.add(SCENE_GRAPH_MOVEMENT_OBJECTS)).iter() {
            let actor = entry.cast::<Ptr>().read();
            if !active(actor) {
                continue;
            }
            let rig = ffi::movement_object_rigged_object(actor);
            if rig.is_null() {
                continue;
            }
            let mut outfit = Outfit {
                online,
                actor,
                pieces: Vec::new(),
            };
            for a in view::elements::<312>(rig.add(RIGGED_OBJECT_CHILDREN)).iter() {
                outfit.collect(
                    a.add(ATTACHED_ENV_OBJECT_DIRECT_PTR).cast::<Ptr>().read(),
                    a,
                    0,
                );
            }
            view::list::visit(
                rig.add(RIGGED_OBJECT_ATTACHED_ITEMS + ATTACHED_ITEMS_ITEMS),
                |a| outfit.wearable(a),
            );
            choose(
                &mut outfit.pieces,
                &mut present,
                |a, b| matches_fit(a, b),
                |p, fits| {
                    if fits {
                        if suppressed(p.object) {
                            change(online, p.object, 0, true);
                        }
                        forget(table, p.id);
                    } else {
                        if active(p.object) {
                            let owner =
                                ffi::online_get_original_id(online, ffi::object_get_id(actor));
                            change(online, p.object, owner.wrapping_add(1), false);
                        }
                        let mut result = [0u64; 2];
                        let mut id = p.id;
                        ffi::set_insert(result.as_mut_ptr().cast(), table, (&raw mut id).cast());
                    }
                },
            );
        }

        // A script might detach an assembly. Only restore the objects
        // hidden here, and wait for an inactive owner to be enabled.
        let mut ids = Vec::with_capacity(view::tree::size(table) as usize);
        view::tree::visit(table, |p| ids.push(p.cast::<i32>().read()));
        for id in ids {
            let piece = ffi::scene_graph_get_object_from_id(graph, id);
            if piece.is_null() || !suppressed(piece) {
                forget(table, id);
                continue;
            }
            if present.contains(&id) {
                continue;
            }
            let params = ffi::object_get_script_params(piece);
            let orig = key(c"Armor Slot Suppressed", |k| {
                ffi::script_params_as_get_int(params, k)
            });
            let owner = ffi::scene_graph_get_object_from_id(
                graph,
                ffi::online_get_object_id(online, orig.wrapping_sub(1)),
            );
            if !owner.is_null() && !active(owner) {
                continue;
            }
            change(online, piece, 0, true);
            forget(table, id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn part(id: i32, regions: u32, material: u32, path: &str) -> Piece {
        Piece {
            object: NULL,
            id,
            original: id,
            regions,
            material,
            purchased: false,
            path: path.as_bytes().to_vec(),
        }
    }
    #[test]
    fn no_partial_slots_and_no_second_visit_through_a_group() {
        let mut bought = part(7, BACK, WOOD, "wood");
        bought.purchased = true;
        let mut pieces = [
            part(42, LEFT_SHOULDER, CHITIN, "arm"),
            part(12, LEFT_SHOULDER | BACK, GREY, "vest"),
            bought,
            part(42, LEFT_SHOULDER, CHITIN, "arm"),
        ];
        let mut order = Vec::new();
        choose(
            &mut pieces,
            &mut BTreeSet::new(),
            |_, _| false,
            |p, ok| order.push((p.id, ok)),
        );
        assert_eq!(order, [(7, true), (12, false), (42, true)]);
    }
    #[test]
    fn preserve_separate_stock_plates_and_reject_identical_fits() {
        let back = "/armor/chitinarmour/backplate.xml";
        let mut pieces = [
            part(2, BACK, CHITIN, back),
            part(3, BACK, CHITIN, back),
            part(4, BACK, CHITIN, back),
            part(6, LEFT_SHOULDER, DOG, "shoulder_b.xml"),
            part(5, LEFT_SHOULDER, DOG, "shoulder_a.xml"),
            part(7, LEFT_SHOULDER, DOG, "shoulder_a.xml"),
        ];
        let mut wins = Vec::new();
        choose(
            &mut pieces,
            &mut BTreeSet::new(),
            |a, b| a.id == 4 && b.id == 3,
            |p, ok| {
                if ok {
                    wins.push(p.id)
                }
            },
        );
        assert_eq!(wins, [5, 6, 2, 3]);
    }
    #[test]
    fn ties_use_the_same_logical_id_when_local_ids_change() {
        for (a, b) in [(1, 7), (12, 4)] {
            let mut pieces = [part(a, BACK, DOG, "a"), part(b, BACK, DOG, "b")];
            pieces[0].original = 9;
            pieces[1].original = 3;
            let mut seen = BTreeSet::new();
            let mut result = Vec::new();
            choose(
                &mut pieces,
                &mut seen,
                |_, _| false,
                |p, ok| result.push((p.id, ok)),
            );
            choose(
                &mut pieces,
                &mut seen,
                |_, _| false,
                |_, _| panic!("item attached twice"),
            );
            assert_eq!(result, [(b, true), (a, false)]);
        }
    }
}
