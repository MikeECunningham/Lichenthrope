//! References to the current chapter's authored scene. The recipe or
//! variant is already identified by the command tape. These ranges point
//! into its verified, loaded state, never into a previous checkpoint.
use super::{
    Archive, LIMIT, Result,
    pages::{MAX_PAGES, Page},
};
use serde::{Deserialize, Serialize};

#[derive(Default)]
pub(super) struct Base {
    key: [u8; 32],
    pages: Vec<Page>,
    placements: usize,
    // Keep the original bytes addressable for earlier seeks. A broken
    // declaration only changes how we store *new* snapshots.
    active: Vec<bool>,
}

/// Absolute half-open intervals in the logical page list. An untouched
/// 50,000-prop landscape normally takes one range, regardless of tick.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub(super) struct Inherited {
    key: [u8; 32],
    spans: Vec<[u16; 2]>,
}

impl Inherited {
    pub(super) fn counts(&self) -> (usize, usize) {
        let pages = self.spans.iter().map(|[a, b]| usize::from(b - a)).sum();
        (pages, self.spans.len())
    }
}

impl Base {
    pub(super) fn size(&self) -> (usize, usize) {
        (self.pages.len(), self.pages.iter().map(|p| p.len()).sum())
    }

    pub(super) fn new(pages: Vec<Page>, placements: usize) -> Result<Self> {
        if placements > pages.len()
            || pages.len() > MAX_PAGES
            || pages.iter().map(|p| p.len()).sum::<usize>() > LIMIT
        {
            return Err("mounted scene exceeds budget");
        }
        let mut hash = blake3::Hasher::new_derive_key("Lichenthrope loaded scenery 1");
        hash.update(&(placements as u64).to_le_bytes());
        for page in &pages {
            hash.update(&(page.len() as u64).to_le_bytes());
            hash.update(page);
        }
        Ok(Self {
            key: *hash.finalize().as_bytes(),
            active: vec![true; pages.len()],
            placements,
            pages,
        })
    }

    /// Never match a new live table against bytes once supplied by a prop
    /// or one of its colliders, even when they happen to compare equal.
    pub(super) fn restrict(&mut self, authored: usize, total: usize, edited: &[usize]) {
        if authored != self.placements || total != self.placements {
            self.active[authored.min(self.placements)..].fill(false);
        }
        for &index in edited {
            if index < self.placements {
                self.active[index] = false;
            }
        }
    }

    /// Called after the captured archive passed all length checks.
    pub(super) fn compact(&mut self, archive: &mut Archive) {
        if self.pages.is_empty() {
            return;
        }
        if archive.pages.len() < self.active.len() {
            self.active[archive.pages.len()..].fill(false);
        }
        const _: () = assert!(MAX_PAGES < u16::MAX as usize);
        let mut spans: Vec<[u16; 2]> = Vec::new();
        let mut i = 0u16;
        archive.pages.retain(|page| {
            let index = i;
            i += 1;
            let Some(active) = self.active.get_mut(index as usize) else {
                return true;
            };
            if !*active {
                return true;
            }
            let baseline = &self.pages[index as usize];
            if !Page::ptr_eq(baseline, page) && baseline != page {
                *active = false;
                return true;
            }
            if let Some([_, end]) = spans.last_mut()
                && *end == index
            {
                *end = i;
            } else {
                spans.push([index, i]);
            }
            false
        });
        if !spans.is_empty() {
            archive.page_cursor = archive.pages.len();
            archive.inherited = Some(Inherited {
                key: self.key,
                spans,
            });
        }
    }

    /// Resolve the entire directory and validate the byte budget before
    /// touching any live actor, script handle or collision object.
    pub(super) fn expand(&self, archive: &mut Archive) -> Result<()> {
        let Some(ref inherited) = archive.inherited else {
            return Ok(());
        };
        if inherited.key != self.key
            || inherited.spans.is_empty()
            || inherited.spans.len() > MAX_PAGES
        {
            return Err("checkpoint requires different mounted scenery");
        }
        let mut literal = archive.pages.iter();
        let mut all = Vec::with_capacity((self.pages.len() + archive.pages.len()).min(MAX_PAGES));
        let mut bytes = archive.size_in_bytes();
        for &[first, end] in &inherited.spans {
            let (first, end) = (first as usize, end as usize);
            let gap = first
                .checked_sub(all.len())
                .ok_or("overlapping scenery references")?;
            if first >= end
                || end > self.pages.len()
                || gap > literal.len()
                || end + literal.len() - gap > MAX_PAGES
            {
                return Err("invalid scenery reference");
            }
            all.extend(literal.by_ref().take(gap).cloned());
            for page in &self.pages[first..end] {
                bytes += page.len();
                if bytes > LIMIT {
                    return Err("checkpoint exceeds budget");
                }
                all.push(page.clone());
            }
        }
        all.extend(literal.cloned());
        archive.pages = all;
        archive.inherited = None;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn scene() -> Vec<Page> {
        (0..32).map(|n| Page::from([n; 32])).collect()
    }

    #[test]
    fn eight_thousand_props_need_one_range_until_a_page_changes() {
        let mut base = Base::new(scene(), 32).unwrap();
        let mut anchor = Archive {
            pages: scene(),
            ..Default::default()
        };
        base.compact(&mut anchor);
        assert!(anchor.pages.is_empty());
        assert_eq!(anchor.inherited.as_ref().unwrap().spans, [[0, 32]]);
        base.expand(&mut anchor).unwrap();
        assert!(anchor.pages == scene());
        anchor.pages[9] = Page::from([50]);
        anchor.pages[17] = Page::from([51]);
        anchor.pages.push(Page::from([52]));
        let expected = anchor.pages.clone();
        base.compact(&mut anchor);
        assert_eq!(
            anchor.inherited.as_ref().unwrap().spans,
            [[0, 9], [10, 17], [18, 32]]
        );
        assert_eq!(anchor.pages.len(), 3);
        base.expand(&mut anchor).unwrap();
        assert!(anchor.pages == expected);
    }

    #[test]
    fn a_reused_object_id_cannot_inherit_even_byte_identical_rows() {
        let mut base = Base::new(scene(), 20).unwrap();
        base.restrict(19, 20, &[]);
        let mut a = Archive {
            pages: scene(),
            ..Default::default()
        };
        base.compact(&mut a);
        assert_eq!(a.inherited.as_ref().unwrap().spans, [[0, 19]]);
        assert_eq!(a.pages.len(), 13);
        base.expand(&mut a).unwrap();
        assert!(a.pages == scene());
    }

    #[test]
    fn a_spring_settling_between_captures_still_counts_as_an_edit() {
        let mut base = Base::new(scene(), 32).unwrap();
        base.restrict(32, 32, &[9]);
        let mut a = Archive {
            pages: scene(),
            ..Default::default()
        };
        base.compact(&mut a);
        assert_eq!(a.inherited.unwrap().spans, [[0, 9], [10, 32]]);
        assert_eq!(a.pages, vec![Page::from([9; 32])]);
    }

    #[test]
    fn a_moving_prop_retires_its_page_even_if_it_returns_to_the_start() {
        let mut base = Base::new(scene(), 32).unwrap();
        let frame = || Archive {
            pages: scene(),
            ..Default::default()
        };
        let mut before = frame();
        base.compact(&mut before);
        let mut moved = frame();
        moved.pages[3] = Page::from([42]);
        base.compact(&mut moved);
        assert_eq!(moved.pages.as_slice(), &[Page::from([42])]);
        let mut after = frame();
        base.compact(&mut after);
        assert_eq!(after.pages.len(), 1);
        assert_eq!(after.inherited.as_ref().unwrap().spans, [[0, 3], [4, 32]]);
        base.expand(&mut before).unwrap();
        assert!(before.pages == scene());
    }

    #[test]
    fn different_variant_and_invalid_spans_are_rejected_before_restore() {
        let mut base = Base::new(scene(), 32).unwrap();
        let mut a = Archive {
            pages: scene(),
            ..Default::default()
        };
        base.compact(&mut a);
        let mut other = scene();
        other[0] = Page::from([99]);
        assert!(Base::new(other, 32).unwrap().expand(&mut a).is_err());
        for spans in [
            vec![],
            vec![[0, 33]],
            vec![[3, 4]],
            vec![[0, 1], [0, 3]],
            vec![[0, 0]],
            vec![[0, 2], [2, 1]],
        ] {
            a.inherited.as_mut().unwrap().spans = spans;
            assert!(base.expand(&mut a).is_err());
            assert!(a.pages.is_empty());
        }
    }
}
