//! Immutable geometry shared by snapshots. The flattened XZ bounds tree
//! accelerates broad-phase queries, never fixes the order of a tie. Mutating
//! a map detaches it from existing snapshots and discards the derived tree.
use crate::model::{Block, V};
use serde::{Deserialize, Serialize};
use std::{
    ops::{Deref, DerefMut},
    sync::{Arc, OnceLock},
};
#[derive(Default, Clone)]
pub struct Blocks {
    data: Arc<Vec<Block>>,
    tree: OnceLock<Arc<Vec<Node>>>,
}
impl std::fmt::Debug for Blocks {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.data.fmt(f)
    }
}
impl PartialEq for Blocks {
    fn eq(&self, b: &Self) -> bool {
        Arc::ptr_eq(&self.data, &b.data) || self.data == b.data
    }
}
impl Eq for Blocks {}
impl Serialize for Blocks {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        self.data.as_ref().serialize(s)
    }
}
impl<'de> Deserialize<'de> for Blocks {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Ok(Vec::<Block>::deserialize(d)?.into())
    }
}
impl From<Vec<Block>> for Blocks {
    fn from(v: Vec<Block>) -> Self {
        Self {
            data: Arc::new(v),
            tree: OnceLock::new(),
        }
    }
}
impl Deref for Blocks {
    type Target = Vec<Block>;
    fn deref(&self) -> &Self::Target {
        &self.data
    }
}
impl DerefMut for Blocks {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.tree.take();
        Arc::make_mut(&mut self.data)
    }
}
impl<'a> IntoIterator for &'a Blocks {
    type Item = &'a Block;
    type IntoIter = std::slice::Iter<'a, Block>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

#[derive(Clone, Copy)]
struct Bounds {
    left: i32,
    right: i32,
    near: i32,
    far: i32,
}
impl Bounds {
    fn new(p: V, q: V, r: i32) -> Self {
        Self {
            left: p.x.min(q.x).saturating_sub(r),
            right: p.x.max(q.x).saturating_add(r),
            near: p.z.min(q.z).saturating_sub(r),
            far: p.z.max(q.z).saturating_add(r),
        }
    }
    fn overlaps(self, b: Self) -> bool {
        self.left <= b.right && self.right >= b.left && self.near <= b.far && self.far >= b.near
    }
}
struct Node {
    bounds: Bounds,
    end: usize,
    leaf: Option<usize>,
}
fn build(tree: &mut Vec<Node>, data: &[Block], ids: &mut [usize]) {
    let first = tree.len();
    let mut bounds = Bounds {
        left: i32::MAX,
        right: i32::MIN,
        near: i32::MAX,
        far: i32::MIN,
    };
    for &i in ids.iter() {
        let b = &data[i];
        let r = Bounds::new(b.min, b.max, 0);
        bounds.left = bounds.left.min(r.left);
        bounds.right = bounds.right.max(r.right);
        bounds.near = bounds.near.min(r.near);
        bounds.far = bounds.far.max(r.far);
    }
    tree.push(Node {
        bounds,
        end: first + 1,
        leaf: (ids.len() == 1).then_some(ids[0]),
    });
    if ids.len() > 1 {
        let mid = ids.len() / 2;
        let by_x = bounds.right.abs_diff(bounds.left) >= bounds.far.abs_diff(bounds.near);
        ids.select_nth_unstable_by_key(mid, |&k| {
            let b = &data[k];
            let sum = if by_x {
                i64::from(b.min.x) + i64::from(b.max.x)
            } else {
                i64::from(b.min.z) + i64::from(b.max.z)
            };
            (sum, k)
        });
        let (left, right) = ids.split_at_mut(mid);
        build(tree, data, left);
        build(tree, data, right);
        tree[first].end = tree.len();
    }
}
impl Blocks {
    // Only consumers that reduce by min, max, any, all, or sort the results
    // may use this iterator. Tree traversal differs from level file order.
    pub(crate) fn region(&self, a: V, b: V, margin: i32) -> impl Iterator<Item = &Block> {
        let q = Bounds::new(a, b, margin);
        let nodes = self.tree.get_or_init(|| {
            let mut tree = Vec::with_capacity(self.len() * 2);
            if !self.is_empty() {
                build(&mut tree, self, &mut (0..self.len()).collect::<Vec<_>>());
            }
            Arc::new(tree)
        });
        let mut i = 0;
        std::iter::from_fn(move || {
            while let Some(node) = nodes.get(i) {
                if !node.bounds.overlaps(q) {
                    i = node.end;
                    continue;
                }
                i += 1;
                if let Some(id) = node.leaf {
                    return Some(&self.data[id]);
                }
            }
            None
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Arena, M, rng};
    #[test]
    fn spatial_queries_preserve_serialization_and_detach_on_edits() {
        let a = Arena::training();
        let before = rmp_serde::to_vec(&a.blocks).unwrap();
        let mut b = a.clone();
        let point = |id| {
            V::new(
                (rng(45, 0, id, 0) % 60) as i32 * M - 30 * M,
                0,
                (rng(45, 0, id, 1) % 60) as i32 * M - 30 * M,
            )
        };
        for i in 0..1000 {
            let p = point(i);
            let q = point(i + 1000);
            let r = i as i32 * 6;
            let mut found = a
                .blocks
                .region(p, q, r)
                .map(|b| b.min.x)
                .collect::<Vec<_>>();
            let mut brute = a
                .blocks
                .iter()
                .filter(|b| {
                    b.max.x >= p.x.min(q.x) - r
                        && b.min.x <= p.x.max(q.x) + r
                        && b.max.z >= p.z.min(q.z) - r
                        && b.min.z <= p.z.max(q.z) + r
                })
                .map(|b| b.min.x)
                .collect::<Vec<_>>();
            found.sort_unstable();
            brute.sort_unstable();
            assert_eq!(found, brute);
        }
        assert_eq!(a, b);
        assert_eq!(before, rmp_serde::to_vec(&a.blocks).unwrap());
        assert_eq!(a.floor(V::ZERO), Some(0));
        assert_eq!(b.floor(V::ZERO), Some(0));
        b.blocks[0].max.x = -M;
        assert_eq!(a.floor(V::ZERO), Some(0));
        assert_eq!(b.floor(V::ZERO), None);
    }
}
