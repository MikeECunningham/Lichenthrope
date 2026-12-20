//! Canonical table order is the order of the SDK key comparator. Restore
//! into a new tree, then transfer ownership. A bad key, count, or nested
//! entry cannot leave partially inserted rows in the live map.
use super::{Archive, Format, PhantomData, Result, Word};
use crate::{
    NULL, Ptr, Storage,
    view::{
        owners,
        tree::{self, lookup::Key, mutation::Ops},
    },
};

pub(crate) trait Index: Format {
    const ORDER: Key;
    unsafe fn copy(dst: Ptr, src: Ptr) {
        unsafe { dst.copy_from_nonoverlapping(src, Self::SIZE) };
    }
}

impl Index for super::Name {
    const ORDER: Key = Key::Text;
    unsafe fn copy(dst: Ptr, src: Ptr) {
        unsafe { crate::text::copy(dst, src) }
    }
}
impl Index for super::Unsigned {
    const ORDER: Key = Key::Unsigned;
}
impl Index for super::IntegerPair {
    const ORDER: Key = Key::IntPair;
}
impl Index for super::NumberName {
    const ORDER: Key = Key::NumberText;
    unsafe fn copy(dst: Ptr, src: Ptr) {
        unsafe {
            dst.cast::<u32>().write(src.cast::<u32>().read());
            crate::text::copy(dst.add(8), src.add(8));
        }
    }
}
impl Index for Word {
    const ORDER: Key = Key::Signed;
}

pub(crate) struct Map<K, V, const ORDERED: bool = false>(PhantomData<(K, V)>);

const fn align(n: usize, alignment: usize) -> usize {
    (n + alignment - 1) & !(alignment - 1)
}

impl<K: Index, V: Format, const ORDERED: bool> Map<K, V, ORDERED> {
    // A set contains the key itself instead of a pair.
    const VALUE: usize = if V::SIZE == 0 {
        0
    } else {
        align(K::SIZE, V::ALIGN)
    };
    const PAYLOAD: usize = if V::SIZE == 0 {
        K::SIZE
    } else {
        Self::VALUE + V::SIZE
    };
    const OPS: Ops = {
        assert!(K::SIZE <= 64 && K::ALIGN <= 8 && V::ALIGN <= 8);
        Ops::owned(
            align(32 + Self::PAYLOAD, 8),
            Self::VALUE,
            Self::make,
            Self::drop_pair,
        )
    };
    unsafe extern "C" fn make(pair: Ptr, key: Ptr, _: Ptr) {
        unsafe {
            // Fields deliberately omitted from the archive (for example a
            // borrowed actor cached by ID) stay null until their rebind pass.
            pair.write_bytes(0, Self::PAYLOAD);
            K::copy(pair, key);
            V::init(pair.add(Self::VALUE));
        }
    }
    pub(crate) unsafe fn entries(table: Ptr, mut f: impl FnMut(Ptr, Ptr)) {
        unsafe {
            let mut cursor = NULL;
            let it = (&raw mut cursor).cast();
            tree::begin(it, table);
            for _ in 0..tree::size(table) {
                let pair = tree::value(it);
                f(pair, pair.add(Self::VALUE));
                tree::next(it);
            }
        }
    }
    unsafe extern "C" fn drop_pair(pair: Ptr) {
        unsafe {
            V::release(pair.add(Self::VALUE));
            K::release(pair);
        }
    }
    unsafe extern "C" fn dispose(tree: Ptr) {
        unsafe { Self::release(tree) }
    }
    unsafe extern "C" fn dispose_key(key: Ptr) {
        unsafe { K::release(key) }
    }
}

impl<K: Index, V: Format, const ORDERED: bool> Format for Map<K, V, ORDERED> {
    const SIZE: usize = 48;
    const ALIGN: usize = 8;
    unsafe fn init(p: Ptr) {
        unsafe { owners::tree(p) }
    }
    unsafe fn release(p: Ptr) {
        unsafe { Self::OPS.free(p) }
    }
    unsafe fn visit(p: Ptr, archive: &mut impl Archive) -> Result<()> {
        unsafe {
            let count = u32::try_from(tree::size(p)).map_err(|_| "game table size overflow")?;
            let n = archive.word(count)?;
            if n > 1 << 20 {
                return Err("game table exceeds row limit");
            }
            if !archive.reading() {
                let mut cursor = NULL;
                let it = (&raw mut cursor).cast();
                tree::begin(it, p);
                for _ in 0..count {
                    let pair = tree::value(it);
                    K::visit(pair, archive)?;
                    V::visit(pair.add(Self::VALUE), archive)?;
                    tree::next(it);
                }
                return Ok(());
            }
            let owner = std::pin::pin!(Storage::<48>::new(Some(Self::dispose)));
            let table = owner.create(|t| Self::init(t));
            let mut prev: Ptr = NULL;
            for i in 0..n {
                let slot = std::pin::pin!(Storage::<64>::new(Some(Self::dispose_key)));
                let key = slot.create(|k| K::init(k));
                K::visit(key, archive)?;
                if ORDERED && !prev.is_null() && !K::ORDER.order(prev, key).is_lt() {
                    return Err("invalid checkpoint key order");
                }
                let target = Self::OPS.access(K::ORDER, table, key);
                // Rebalancing relinks stable nodes. Never keep a reference to
                // the scratch key, which drops at the end of each iteration.
                prev = target.sub(Self::VALUE);
                if tree::size(table) != u64::from(i) + 1 {
                    return Err("duplicate game table key");
                }
                V::visit(target, archive)?;
            }
            Self::OPS.move_assign(p, table);
            Ok(())
        }
    }
}
