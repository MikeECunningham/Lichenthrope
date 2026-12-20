//! Level overlap memory for trigger enter/leave events. A contact map
//! is an ordered map from signed actor IDs to ordered sets of IDs. Keep
//! its exact old wire order and reject duplicate keys before publication.
use crate::{
    NULL, Ptr, Storage,
    view::{
        owners,
        tree::{self, lookup::Key, mutation::Ops},
    },
};

unsafe extern "C" fn id(dst: Ptr, src: Ptr, _: Ptr) {
    unsafe {
        dst.cast::<i32>().write(src.cast::<i32>().read());
    }
}
unsafe extern "C" fn trivial(_: Ptr) {}
unsafe extern "C" fn row(dst: Ptr, key: Ptr, _: Ptr) {
    unsafe {
        id(dst, key, NULL);
        owners::tree(dst.add(8));
    }
}
unsafe extern "C" fn drop_row(pair: Ptr) {
    unsafe { SET.free(pair.add(8)) }
}
unsafe extern "C" fn drop_table(owner: Ptr) {
    unsafe { TABLE.free(owner) }
}

const SET: Ops = Ops::owned(40, 0, id, trivial);
const TABLE: Ops = Ops::owned(88, 8, row, drop_row);

type Result<T> = std::result::Result<T, &'static str>;
const LIMIT: usize = 1 << 20;

fn count(n: u64, word: &mut impl FnMut(u32) -> Result<u32>) -> Result<usize> {
    let n = word(u32::try_from(n).map_err(|_| "contact count overflow")?)? as usize;
    if n > LIMIT {
        return Err("invalid contact count");
    }
    Ok(n)
}

unsafe fn save(table: Ptr, outer: bool, word: &mut impl FnMut(u32) -> Result<u32>) -> Result<()> {
    unsafe {
        let n = tree::size(table);
        count(n, word)?;
        let mut cursor = NULL;
        let it = (&raw mut cursor).cast();
        tree::begin(it, table);
        for _ in 0..n {
            let pair = tree::value(it);
            word(pair.cast::<u32>().read())?;
            if outer {
                save(pair.add(8), false, word)?;
            }
            tree::next(it);
        }
        Ok(())
    }
}

/// Save or restore the prior tick's overlap set using one little-endian word
/// per count and ID. An invalid or truncated read leaves the old map intact.
///
/// # Safety
/// The map belongs to a live level and must remain exclusively accessible
/// for the call. The word callback must not execute gameplay code.
pub unsafe fn transfer(
    map: *mut std::ffi::c_void,
    loading: bool,
    mut word: impl FnMut(u32) -> Result<u32>,
) -> Result<()> {
    unsafe {
        if !loading {
            return save(map.cast(), true, &mut word);
        }
        let owner = std::pin::pin!(Storage::<48>::new(Some(drop_table)));
        let staged = owner.create(|p| owners::tree(p));
        for i in 0..count(0, &mut word)? {
            let mut actor = word(0)?;
            let others = TABLE.access(Key::Signed, staged, (&raw mut actor).cast());
            if tree::size(staged) != i as u64 + 1 {
                return Err("duplicate contact owner");
            }
            for j in 0..count(0, &mut word)? {
                let mut target = word(0)?;
                SET.insert(
                    Key::Signed,
                    NULL,
                    others,
                    (&raw mut target).cast(),
                    NULL,
                    false,
                );
                if tree::size(others) != j as u64 + 1 {
                    return Err("duplicate contact target");
                }
            }
        }
        TABLE.move_assign(map.cast(), staged);
        Ok(())
    }
}

/// The abstract physics world reports one pair per *body manifold*. A single
/// pair of scene objects can own several such manifolds in either orientation.
/// Reduce them to one unordered overlap before comparing ticks.
#[derive(Default, Debug, PartialEq, Eq)]
pub(crate) struct Overlaps(Vec<(i32, i32)>);

impl FromIterator<(i32, i32)> for Overlaps {
    fn from_iter<I: IntoIterator<Item = (i32, i32)>>(iter: I) -> Self {
        let mut pairs: Vec<_> = iter
            .into_iter()
            .map(|(a, b)| (a.min(b), a.max(b)))
            .collect();
        pairs.sort_unstable();
        pairs.dedup();
        Self(pairs)
    }
}

impl Overlaps {
    pub(crate) fn pairs(&self) -> impl Iterator<Item = (i32, i32)> + '_ {
        self.0.iter().copied()
    }

    pub(crate) unsafe fn snapshot(map: Ptr) -> Self {
        unsafe {
            let mut entries = Vec::with_capacity(tree::size(map) as usize);
            tree::visit(map, |row| {
                let a = row.cast::<i32>().read();
                tree::visit(row.add(8), |p| entries.push((a, p.cast::<i32>().read())));
            });
            // A manifold can arrive in either order. Compare canonical pairs.
            entries.into_iter().collect()
        }
    }

    /// No script may observe an incomplete set. Stage the replacement in a
    /// temporary owner just like a checkpoint restore.
    pub(crate) unsafe fn publish(&self, map: Ptr) {
        unsafe {
            let owner = std::pin::pin!(Storage::<48>::new(Some(drop_table)));
            let staged = owner.create(|p| owners::tree(p));
            for row in self.0.chunk_by(|a, b| a.0 == b.0) {
                let mut actor = row[0].0;
                let others = TABLE.access(Key::Signed, staged, (&raw mut actor).cast());
                for &(_, mut target) in row {
                    SET.insert(
                        Key::Signed,
                        NULL,
                        others,
                        (&raw mut target).cast(),
                        NULL,
                        false,
                    );
                }
            }
            TABLE.move_assign(map, staged);
        }
    }

    pub(crate) fn neighbors(&self, id: i32) -> impl Iterator<Item = i32> + '_ {
        self.pairs().filter_map(move |(a, b)| {
            if a == id {
                Some(b)
            } else if b == id {
                Some(a)
            } else {
                None
            }
        })
    }
}
