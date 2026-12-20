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

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub(super) struct Child {
    pub(super) id: i32,
    parent: u32, // Index into the preorder walk, with the root at 0.
    kind: u32,
}

fn group(kind: u32) -> bool {
    matches!(kind, GROUP | PREFAB)
}

impl Source {
    pub(super) fn ids(&self, root: i32) -> impl Iterator<Item = i32> + '_ {
        std::iter::once(root).chain(self.children.iter().map(|child| child.id))
    }

    pub(super) fn validate_tree(&self) -> Result<(), &'static str> {
        if self.part.index >= self.part.count
            || self.part.count as usize > MAX_NODES
            || self.children.len() >= MAX_NODES
        {
            return Err("invalid scene descriptor size");
        }
        for (index, child) in self.children.iter().enumerate() {
            if child.parent as usize > index {
                return Err("invalid scene parent");
            }
            let parent = if child.parent == 0 {
                self.kind
            } else {
                self.children[child.parent as usize - 1].kind
            };
            if !group(parent) {
                return Err("invalid group type");
            }
        }
        Ok(())
    }
}

// Borrow the pointers until insertion. Characters may acquire equipment at
// runtime. Only descriptor-owned groups represent permanent child links.
unsafe fn walk(root: Ptr) -> Option<Vec<(Ptr, u32, u32)>> {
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
        }
    }
    Some(nodes)
}

pub(super) unsafe fn describe(object: Ptr, kind: u32) -> Option<Vec<Child>> {
    if !group(kind) {
        return Some(Vec::new());
    }
    unsafe {
        Some(
            walk(object)?
                .into_iter()
                .skip(1)
                .map(|(object, parent, kind)| Child {
                    id: ffi::object_get_id(object),
                    parent,
                    kind,
                })
                .collect(),
        )
    }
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
            let Some(nodes) = walk(root) else {
                return false;
            };
            if nodes[0].2 != self.source.kind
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
                    id: 22,
                    parent: 0,
                    kind: GROUP,
                },
                Child {
                    id: 23,
                    parent: 1,
                    kind: 26,
                },
            ],
        }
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
