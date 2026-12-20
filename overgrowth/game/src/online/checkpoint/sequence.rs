//! Rebuild variable-length game sequences off to the side. SDK vectors
//! keep the three-pointer layout, but entries must be visited individually.
//! A memcpy of e.g. a spawn plan would copy asset and player pointers.
use super::{Archive, Format, PhantomData, Result};
use crate::{
    Ptr, Storage,
    view::{element::Ops, owners},
};

pub(crate) struct List<T>(PhantomData<T>);

impl<T: Format> List<T> {
    // Raw storage only. Construction and destruction below belong to T.
    const ALLOC: Ops = Ops::plain(T::SIZE);
    unsafe extern "C" fn dispose(p: Ptr) {
        unsafe { Self::release(p) }
    }
}

impl<T: Format> Format for List<T> {
    const SIZE: usize = 24;
    const ALIGN: usize = 8;
    unsafe fn init(p: Ptr) {
        unsafe { owners::vector(p) }
    }
    unsafe fn release(p: Ptr) {
        unsafe {
            for i in 0..Self::ALLOC.len(p) {
                T::release(Self::ALLOC.at(p, i as u64));
            }
            owners::free(p);
        }
    }
    unsafe fn visit(p: Ptr, archive: &mut impl Archive) -> Result<()> {
        unsafe {
            let count = u32::try_from(Self::ALLOC.len(p)).map_err(|_| "rule sequence overflow")?;
            let n = archive.word(count)? as usize;
            if n > 1 << 20 || n.saturating_mul(T::SIZE) > 64 << 20 {
                return Err("oversized game rule sequence");
            }
            if !archive.reading() {
                for i in 0..count {
                    T::visit(Self::ALLOC.at(p, u64::from(i)), archive)?;
                }
                return Ok(());
            }
            let buffer = std::pin::pin!(Storage::<24>::new(Some(Self::dispose)));
            let next = buffer.create(|s| Self::init(s));
            Self::ALLOC.resize(next, n as u64);
            for i in 0..n {
                T::init(Self::ALLOC.at(next, i as u64));
            }
            for i in 0..n {
                T::visit(Self::ALLOC.at(next, i as u64), archive)?;
            }
            Self::release(p);
            owners::take(p, next);
        }
        Ok(())
    }
}
