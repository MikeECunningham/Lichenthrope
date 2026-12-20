//! Sequence storage belongs to the game. Fixed scene lists may be observed
//! but not resized. Animation records require the same constructors and
//! relocation semantics as the animation player's own lists.
use super::{Ptr, Result, c_void};
use crate::blend::output::PATHS;
use crate::view::vector::Ops;

#[derive(Copy, Clone)]
pub enum SequenceKind {
    Fixed,
    Plain,
    BonePaths,
    Layers,
    Fades,
}

use crate::view::records::animation::{FADES, LAYERS};

impl SequenceKind {
    /// # Safety
    /// The owner is a valid vector of the specified kind and element width.
    /// Borrowed data expires when the vector is modified.
    pub unsafe fn borrow(self, owner: *mut c_void, stride: usize) -> (*mut c_void, usize) {
        unsafe {
            let count = Ops::plain(stride).len(owner.cast());
            (owner.cast::<*mut c_void>().read(), count)
        }
    }

    /// # Safety
    /// The owner must satisfy `borrow` and be exclusively borrowed. The
    /// archive has checked the byte limit. No references into it can remain.
    pub unsafe fn resize(
        self,
        owner: *mut c_void,
        stride: usize,
        count: usize,
    ) -> Result<*mut c_void> {
        unsafe {
            let ops = match self {
                Self::Fixed => return Err("fixed table changed size"),
                Self::Plain => &Ops::plain(stride),
                Self::BonePaths => &PATHS,
                Self::Layers => &LAYERS,
                Self::Fades => &FADES,
            };
            if ops.element_size() != stride {
                return Err("unexpected scene vector element width");
            }
            let p: Ptr = owner.cast();
            ops.resize(p, count as u64);
            Ok(p.cast::<*mut c_void>().read())
        }
    }
}
