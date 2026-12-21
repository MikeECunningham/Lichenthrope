//! Identity of nested entities in an asset. IDs are assigned to the actual
//! objects before AddEntity visits children, including children of the same
//! type. No ambient reservation can escape into a script's initialization.
use super::*;

const PREFAB: u32 = 43;
const GROUP_CHILDREN: usize = 648;
const MAX_NODES: usize = 16_384;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub(crate) struct Part {
    index: u32,
    count: u32,
}
impl Default for Part {
    fn default() -> Self {
        Self { index: 0, count: 1 }
    }
}

/// Index within the original descriptor is stable. Scene IDs are recycled
/// after unlinking and must then be released by the old owner. Keep the
/// deletion order because Group::ChildLost moves the last child into the gap.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
enum Member {
    Live(i32),
    Removed(u32),
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub(super) struct Child {
    member: Member,
    parent: u32, // Index into the preorder walk, with the root at 0.
    kind: u32,
}

fn group(kind: u32) -> bool {
    matches!(kind, GROUP | PREFAB)
}

impl Source {
    pub(super) fn ids(&self, root: i32) -> impl Iterator<Item = i32> + '_ {
        std::iter::once(root).chain(self.children.iter().filter_map(|child| match child.member {
            Member::Live(id) => Some(id),
            Member::Removed(_) => None,
        }))
    }

    pub(super) fn forget_child(&mut self, id: i32) {
        let mut order = 0;
        let mut found = None;
        for (index, child) in self.children.iter().enumerate() {
            match child.member {
                Member::Live(current) if current == id => found = Some(index),
                Member::Removed(_) => order += 1,
                _ => {}
            }
        }
        if let Some(index) = found {
            self.children[index].member = Member::Removed(order);
        }
    }

    // DuplicateObject serializes the live tree, after deletions have already
    // swapped some siblings. Keep the file's descriptor order and removal
    // history, but map surviving IDs using the two live preorder walks.
    pub(super) fn duplicated(mut self, before: &[Child], after: &[Child]) -> Option<Self> {
        if before.len() != after.len() {
            return None;
        }
        let mut copies = BTreeMap::new();
        let mut seen = BTreeSet::new();
        for (old, new) in before.iter().zip(after) {
            let (Member::Live(a), Member::Live(b)) = (old.member, new.member) else {
                return None;
            };
            if old.kind != new.kind
                || old.parent != new.parent
                || copies.insert(a, b).is_some()
                || !seen.insert(b)
            {
                return None;
            }
        }
        for child in &mut self.children {
            if let Member::Live(id) = &mut child.member {
                *id = copies.remove(id)?;
            }
        }
        copies.is_empty().then_some(self)
    }

    // Asset constructors need a complete tree. Give retired children short-
    // lived IDs outside both rosters, then use normal unlinking in the saved
    // order. No retained entity is ever deleted just to make room.
    pub(super) fn stage(
        &self,
        mut next: impl FnMut() -> Option<i32>,
    ) -> Result<Option<(Self, Vec<i32>)>, &'static str> {
        let count = self
            .children
            .iter()
            .filter(|c| matches!(c.member, Member::Removed(_)))
            .count();
        if count == 0 {
            return Ok(None);
        }
        let mut source = self.clone();
        let mut order = vec![0; count];
        for child in &mut source.children {
            if let Member::Removed(index) = child.member {
                let slot = order
                    .get_mut(index as usize)
                    .ok_or("invalid child deletion order")?;
                if *slot != 0 {
                    return Err("duplicate child deletion");
                }
                *slot = next().ok_or("no free ID to restore a partial group")?;
                child.member = Member::Live(*slot);
            }
        }
        Ok(Some((source, order)))
    }

    pub(super) fn validate_tree(&self) -> Result<(), &'static str> {
        if self.part.index >= self.part.count
            || self.part.count as usize > MAX_NODES
            || self.children.len() >= MAX_NODES
        {
            return Err("invalid scene descriptor size");
        }
        let mut removed = BTreeSet::new();
        for (index, child) in self.children.iter().enumerate() {
            if child.parent as usize > index {
                return Err("invalid scene parent");
            }
            if let Member::Removed(order) = child.member
                && !removed.insert(order)
            {
                return Err("duplicate child deletion");
            }
            let parent = if child.parent == 0 {
                self.kind
            } else {
                let ancestor = &self.children[child.parent as usize - 1];
                if let Member::Removed(parent_order) = ancestor.member
                    && !matches!(child.member, Member::Removed(i) if i < parent_order)
                {
                    return Err("child outlived its scene parent");
                }
                ancestor.kind
            };
            if !group(parent) && !(parent == MOVEMENT_OBJECT && child.kind == ENV_OBJECT) {
                return Err("invalid group type");
            }
        }
        if removed.iter().copied().ne(0..removed.len() as u32) {
            return Err("invalid child deletion order");
        }
        Ok(())
    }
}

enum Visit<'a> {
    BeforeSpawn,
    AfterSpawn,
    Live(&'a BTreeSet<i32>),
}

// The asset describes the original attachments before AddEntity. Scripts
// can detach props during initialization, so only follow pointers still in
// the live rig afterwards. Equipment added later has its own reservation.
unsafe fn walk(root: Ptr, visit: Visit<'_>) -> Option<Vec<(Ptr, u32, u32)>> {
    use crate::objects::movementobject::scene_children;
    let mut nodes = Vec::new();
    let mut stack = vec![(root, 0)];
    while let Some((object, parent)) = stack.pop() {
        if object.is_null() || nodes.len() >= MAX_NODES {
            return None;
        }
        let kind = unsafe { ffi::object_get_type(object) };
        let index = nodes.len() as u32;
        nodes.push((object, parent, kind));
        if group(kind) {
            let children = unsafe { view::elements::<48>(object.add(GROUP_CHILDREN)) };
            if children.len() > (MAX_NODES - nodes.len() - stack.len()) as u64 {
                return None;
            }
            for n in (0..children.len()).rev() {
                stack.push((unsafe { children.get(n).cast::<Ptr>().read() }, index));
            }
        } else if kind == MOVEMENT_OBJECT {
            let mut objects = unsafe { scene_children(object, !matches!(visit, Visit::Live(_))) };
            match visit {
                Visit::BeforeSpawn => {}
                Visit::AfterSpawn if !objects.is_empty() => {
                    let rig = unsafe { scene_children(object, false) };
                    if objects.iter().any(|item| !rig.contains(item)) {
                        return None;
                    }
                }
                Visit::AfterSpawn => {}
                Visit::Live(ids) => {
                    objects.retain(|&child| ids.contains(&unsafe { ffi::object_get_id(child) }));
                }
            }
            if objects.len() > MAX_NODES - nodes.len() - stack.len() {
                return None;
            }
            for child in objects.into_iter().rev() {
                stack.push((child, index));
            }
        }
    }
    Some(nodes)
}

pub(super) unsafe fn describe(object: Ptr, kind: u32) -> Option<Vec<Child>> {
    if !group(kind) && kind != MOVEMENT_OBJECT {
        return Some(Vec::new());
    }
    unsafe {
        Some(
            walk(object, Visit::AfterSpawn)?
                .into_iter()
                .skip(1)
                .map(|(object, parent, kind)| Child {
                    member: Member::Live(ffi::object_get_id(object)),
                    parent,
                    kind,
                })
                .collect(),
        )
    }
}

/// Compare live edges by ID. Deleted members no longer occupy an index in
/// the current group, and the remaining children may have moved.
pub(super) unsafe fn intact(root: Ptr, id: i32, source: &Source) -> bool {
    let owned = source.ids(id).collect::<BTreeSet<_>>();
    let Some(nodes) = (unsafe { walk(root, Visit::Live(&owned)) }) else {
        return false;
    };
    let mut edges = BTreeSet::new();
    for child in &source.children {
        if let Member::Live(current) = child.member {
            let parent = if child.parent == 0 {
                id
            } else if let Member::Live(parent) = source.children[child.parent as usize - 1].member {
                parent
            } else {
                return false;
            };
            edges.insert((current, parent, child.kind));
        }
    }
    for &(object, index, kind) in &nodes[1..] {
        let (child, parent) = unsafe {
            (
                ffi::object_get_id(object),
                ffi::object_get_id(nodes[index as usize].0),
            )
        };
        if !edges.remove(&(child, parent, kind)) {
            return false;
        }
    }
    edges.is_empty()
}

#[derive(Clone, Copy)]
pub(crate) struct Reservation<'a> {
    pub(super) id: i32,
    pub(super) source: &'a Source,
}
impl Reservation<'_> {
    /// Match the whole tree before assigning any of the IDs. The caller
    /// checks that all destinations are free in the graph.
    pub(crate) unsafe fn bind(self, root: Ptr) -> bool {
        unsafe {
            let Some(nodes) = walk(root, Visit::BeforeSpawn) else {
                return false;
            };
            if self.source.ids(self.id).count() != nodes.len()
                || nodes[0].2 != self.source.kind
                || nodes.len() != self.source.children.len() + 1
                || nodes[1..]
                    .iter()
                    .zip(&self.source.children)
                    .any(|(&(_, parent, kind), child)| child.parent != parent || child.kind != kind)
            {
                return false;
            }
            for ((object, _, _), id) in nodes.into_iter().zip(self.source.ids(self.id)) {
                ffi::object_set_id(object, id);
            }
            true
        }
    }
}

fn selection(count: u64, desired: Option<Part>) -> std::ops::Range<u64> {
    match desired {
        None => 0..count,
        Some(part) if u64::from(part.count) == count && part.index < part.count => {
            u64::from(part.index)..u64::from(part.index) + 1
        }
        Some(_) => 0..0,
    }
}

pub(crate) unsafe fn descriptors(
    list: Ptr,
    request: Option<Reservation<'_>>,
) -> impl Iterator<Item = (Ptr, Part)> + use<> {
    let rows = unsafe { view::elements::<48>(list) };
    selection(rows.len(), request.map(|r| r.source.part)).map(move |i| {
        (
            rows.get(i),
            Part {
                index: i as u32,
                count: rows.len() as u32,
            },
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn restoring_one_descriptor_does_not_recreate_its_neighbours() {
        let pick = Part { index: 2, count: 4 };
        assert_eq!(selection(4, None), 0..4);
        assert_eq!(selection(4, Some(pick)), 2..3);
        assert!(selection(5, Some(pick)).is_empty());
        assert!(selection(2, Some(Part { index: 2, count: 2 })).is_empty());
    }
    fn group_source() -> Source {
        Source {
            kind: GROUP,
            factory: Factory::Editor,
            path: "Data/Objects/lights/torch.xml".into(),
            placement: None,
            part: Part::default(),
            children: vec![
                Child {
                    member: Member::Live(22),
                    parent: 0,
                    kind: GROUP,
                },
                Child {
                    member: Member::Live(23),
                    parent: 1,
                    kind: 26,
                },
            ],
        }
    }
    #[test]
    fn duplicates_bind_the_survivors_after_sibling_swaps() {
        let mut root = group_source();
        let child = |id| Child {
            member: Member::Live(id),
            parent: 1,
            kind: 26,
        };
        root.children.extend([child(24), child(25)]);
        root.forget_child(23);
        let before = [root.children[0].clone(), child(25), child(24)];
        let mut after = [
            Child {
                member: Member::Live(2),
                parent: 0,
                kind: GROUP,
            },
            child(3),
            child(4),
        ];
        let new = root.clone().duplicated(&before, &after).unwrap();
        assert_eq!(new.ids(1).collect::<Vec<_>>(), [1, 2, 4, 3]);
        assert_eq!(new.children[1].member, Member::Removed(0));
        assert!(root.clone().duplicated(&before, &after[..2]).is_none());
        after[2].parent = 0;
        assert!(root.duplicated(&before, &after).is_none());
    }

    #[test]
    fn deleting_children_releases_their_ids_without_losing_the_group() {
        let mut live = Registry::default();
        live.insert((1, 24), group_source());
        live.insert((2, 24), group_source());
        live.forget(1, 23);
        live.forget(1, 22);
        let empty = &live.sources[&(1, 24)];
        assert_eq!(empty.ids(24).collect::<Vec<_>>(), [24]);
        assert_eq!(
            live.sources[&(2, 24)].ids(24).collect::<Vec<_>>(),
            [24, 22, 23]
        );
        assert!(empty.validate().is_ok());
        let mut ids = 71..;
        let (staged, order) = empty.stage(|| ids.next()).unwrap().unwrap();
        assert_eq!(staged.ids(24).collect::<Vec<_>>(), [24, 71, 72]);
        assert_eq!(order, [72, 71]);
        let mut restored = Registry::default();
        restored.insert((1, 24), staged);
        for child in order {
            restored.forget(1, child);
        }
        assert_eq!(restored.sources[&(1, 24)], *empty);
        // A replacement can claim 22 and 23 while root 24 is still present.
        restored.insert((1, 25), group_source());
        restored.forget(1, 24);
        assert_eq!(restored.parents[&(1, 22)], 25);
        assert_eq!(restored.parents[&(1, 23)], 25);
        restored.forget(1, 25);
        assert!(restored.parents.is_empty());
    }

    #[test]
    fn terrain_free_map_can_recycle_zero_exactly_once() {
        let mut have = Roster::default();
        let mut source = group_source();
        source.children[1].member = Member::Live(0);
        have.sources.insert(24, source);
        let empty = Roster::default();
        assert_eq!(plan(&empty, &have).unwrap().1.len(), 1);
        have.sources.get_mut(&24).unwrap().children[0].member = Member::Live(0);
        assert!(plan(&empty, &have).is_err());
    }

    #[test]
    fn actor_template_attachments_and_partial_groups_validate_before_creation() {
        let mut source = group_source();
        source.children[0].kind = MOVEMENT_OBJECT;
        assert!(source.validate().is_err());
        source.children[1].kind = ENV_OBJECT;
        assert!(source.validate().is_ok());
        source.forget_child(22);
        assert_eq!(source.validate(), Err("child outlived its scene parent"));
        source.children[0].member = Member::Removed(1);
        source.children[1].member = Member::Removed(0);
        assert!(source.validate().is_ok());
        assert!(source.stage(|| None).is_err());
        source.children[0].member = Member::Removed(2);
        assert_eq!(source.validate(), Err("invalid child deletion order"));
    }

    #[test]
    fn nested_triggers_retire_with_their_root_and_reserve_unique_ids() {
        let mut have = Roster::default();
        have.triggers.push(23);
        have.sources.insert(24, group_source());
        let empty = Roster::default();
        assert_eq!(plan(&have, &empty).unwrap().0, [24]);
        assert_eq!(plan(&empty, &have).unwrap().1[0].0, 24);
        have.sources.insert(25, group_source());
        assert!(plan(&empty, &have).is_err());
        have.sources.remove(&25);
        have.sources.get_mut(&24).unwrap().children[1].parent = 2;
        assert!(plan(&empty, &have).is_err());
    }
}
