//! Ordered search on libstdc++ red-black tree nodes. The header is never
//! compared. Text keys borrow their current storage only for a comparison.
use super::{HEADER, LEFT, PARENT, PAYLOAD, Ptr, RIGHT, link};
use std::cmp::Ordering::{self, Equal, Less};
use std::ffi::CStr;

#[derive(Copy, Clone)]
pub(crate) enum Key {
    Signed,
    Unsigned,
    Byte,
    Word,
    Text,
    TextLiteral,
    Position,
    IntPair,
    NumberText,
    TextNumber,
    TextPair,
    Channel,
    Asset,
    Warning,
    Float,
    Words,
    ByteInt,
    WordUnsigned,
    TextWord,
}

// Linux x86-64, default std::string ABI. The implementation also works
// for short strings since the data word points at the internal buffer.
pub(crate) unsafe fn bytes<'a>(p: Ptr) -> &'a [u8] {
    unsafe {
        let n = p.add(8).cast::<usize>().read();
        if n == 0 {
            &[]
        } else {
            std::slice::from_raw_parts(p.cast::<Ptr>().read(), n)
        }
    }
}
unsafe fn c_string<'a>(p: Ptr) -> &'a [u8] {
    unsafe { CStr::from_ptr(p.cast::<Ptr>().read().cast()).to_bytes() }
}
unsafe fn compare<T: Ord + Copy>(a: Ptr, b: Ptr) -> Ordering {
    unsafe { a.cast::<T>().read().cmp(&b.cast::<T>().read()) }
}
impl Key {
    // The first operand is always a node key. A heterogeneous search can
    // provide a C string for the second, even when nodes own std::string.
    pub(crate) unsafe fn order(self, a: Ptr, b: Ptr) -> Ordering {
        unsafe {
            match self {
                // AssetRefBase carries a virtual table before its referent.
                // This is identity lookup only, never a stable state ID.
                Self::Asset => compare::<u64>(a.add(8), b.add(8)),
                Self::Warning => bytes(a.add(40))
                    .cmp(bytes(b.add(40)))
                    .then_with(|| compare::<u32>(a.add(32), b.add(32)))
                    .then_with(|| bytes(a).cmp(bytes(b)))
                    .then_with(|| bytes(a.add(72)).cmp(bytes(b.add(72)))),
                Self::Float => a
                    .cast::<f32>()
                    .read()
                    .partial_cmp(&b.cast::<f32>().read())
                    .unwrap_or(Equal),
                Self::Words => compare::<[u64; 2]>(a, b),
                Self::ByteInt => {
                    compare::<u8>(a, b).then_with(|| compare::<i32>(a.add(4), b.add(4)))
                }
                Self::WordUnsigned => {
                    compare::<u64>(a, b).then_with(|| compare::<u32>(a.add(8), b.add(8)))
                }
                Self::TextWord => bytes(a)
                    .cmp(bytes(b))
                    .then_with(|| compare::<u64>(a.add(32), b.add(32))),
                Self::Signed => compare::<i32>(a, b),
                Self::Unsigned => compare::<u32>(a, b),
                Self::Byte => compare::<u8>(a, b),
                Self::Word => compare::<u64>(a, b),
                Self::Text => bytes(a).cmp(bytes(b)),
                Self::TextLiteral => bytes(a).cmp(c_string(b)),
                Self::IntPair => compare::<[i32; 2]>(a, b),
                Self::NumberText => {
                    compare::<u32>(a, b).then_with(|| bytes(a.add(8)).cmp(bytes(b.add(8))))
                }
                Self::TextNumber => bytes(a)
                    .cmp(bytes(b))
                    .then_with(|| compare::<i32>(a.add(32), b.add(32))),
                Self::TextPair => bytes(a)
                    .cmp(bytes(b))
                    .then_with(|| bytes(a.add(32)).cmp(bytes(b.add(32)))),
                // std::tuple<int,int,string> stores its base classes in
                // reverse order. Its comparison is in declaration order.
                Self::Channel => compare::<i32>(a.add(36), b.add(36))
                    .then_with(|| compare::<i32>(a.add(32), b.add(32)))
                    .then_with(|| bytes(a).cmp(bytes(b))),
                // Vec3 compares lexicographically by x/y/z, preserving
                // ordinary float equivalence (+/-0) and unordered operands.
                Self::Position => a
                    .cast::<[f32; 3]>()
                    .read()
                    .partial_cmp(&b.cast::<[f32; 3]>().read())
                    .unwrap_or(Equal),
            }
        }
    }

    pub(crate) unsafe fn literal_pair(tree: Ptr, key: &CStr) -> Option<Ptr> {
        unsafe { Self::text_pair(tree, key.to_bytes()) }
    }

    /// Look up counted bytes, including embedded zeros, with no temporary
    /// engine string. A multimap returns the first matching node.
    pub(crate) unsafe fn text_pair(tree: Ptr, key: &[u8]) -> Option<Ptr> {
        unsafe { Self::find_bytes::<false>(tree, key) }
    }

    /// A unique-key map can stop on equality instead of finding the lower bound.
    pub(crate) unsafe fn unique_text_pair(tree: Ptr, key: &[u8]) -> Option<Ptr> {
        unsafe { Self::find_bytes::<true>(tree, key) }
    }

    #[inline]
    unsafe fn find_bytes<const UNIQUE: bool>(tree: Ptr, key: &[u8]) -> Option<Ptr> {
        // SAFETY: caller supplies a live tree of string keys. Borrow only
        // the current node's key. Never inspect the sentinel as a payload.
        unsafe {
            let mut node = link(tree.add(HEADER), PARENT);
            let mut found = None;
            while !node.is_null() {
                let pair = node.add(PAYLOAD);
                match bytes(pair).cmp(key) {
                    Less => node = link(node, RIGHT),
                    Equal if UNIQUE => return Some(pair),
                    Equal => {
                        found = Some(pair);
                        node = link(node, LEFT);
                    }
                    Ordering::Greater => node = link(node, LEFT),
                }
            }
            found
        }
    }

    /// Read-only lookup. Return the start of the stored pair, excluding
    /// the tree node header. An absent key must not create a default row.
    pub(crate) unsafe fn pair(self, tree: Ptr, key: Ptr) -> Option<Ptr> {
        unsafe {
            let entry = self.search(tree, key);
            if entry == tree.add(HEADER) {
                None
            } else {
                Some(entry.add(PAYLOAD))
            }
        }
    }

    pub(super) unsafe fn search(self, tree: Ptr, key: Ptr) -> Ptr {
        unsafe { self.locate(tree, key).0 }
    }
    /// Returns the exact node (or end), last parent and vacant side.
    pub(super) unsafe fn locate(self, tree: Ptr, key: Ptr) -> (Ptr, Ptr, usize) {
        unsafe {
            let end = tree.add(HEADER);
            let mut node = link(end, PARENT);
            let mut parent = end;
            let mut side = LEFT;
            let mut found = end;
            while !node.is_null() {
                let order = self.order(node.add(PAYLOAD), key);
                // Match lower_bound even on unordered float operands.
                if order != Less {
                    found = if order == Equal { node } else { end };
                }
                side = if order == Less { RIGHT } else { LEFT };
                parent = node;
                node = link(node, side);
            }
            (found, parent, side)
        }
    }
    /// Borrow all values of a key in insertion order. The callback may
    /// update other containers but must not mutate this tree or its keys.
    pub(crate) unsafe fn visit_equal(self, tree: Ptr, key: Ptr, mut visit: impl FnMut(Ptr)) {
        unsafe {
            let end = tree.add(HEADER);
            let mut node = self.search(tree, key);
            while node != end {
                let item = node.add(PAYLOAD);
                if self.order(item, key) != Equal {
                    break;
                }
                visit(item);
                node = super::successor(node);
            }
        }
    }

    pub(crate) unsafe fn upper(self, dst: Ptr, tree: Ptr, key: Ptr) {
        unsafe {
            let mut above = tree.add(HEADER);
            let mut node = link(above, PARENT);
            while !node.is_null() {
                if self.order(node.add(PAYLOAD), key).is_gt() {
                    above = node;
                    node = link(node, LEFT);
                } else {
                    node = link(node, RIGHT);
                }
            }
            dst.cast::<Ptr>().write(above);
        }
    }
}

macro_rules! methods {
    ($($key:ident => $find:ident $(, $count:ident)?;)*) => {$(
        pub(crate) unsafe extern "C" fn $find(dst:Ptr,tree:Ptr,key:Ptr) {
            unsafe { dst.cast::<Ptr>().write(Key::$key.search(tree,key)); }
        }
        $(
            pub(crate) unsafe extern "C" fn $count(tree:Ptr,key:Ptr)->u64 {
                unsafe { u64::from(Key::$key.search(tree,key)!=tree.add(HEADER)) }
            }
        )?
    )*};
}
methods! {
    Signed=>find_signed,count_signed;
    Unsigned=>find_unsigned,count_unsigned;
    Byte=>find_byte,count_byte;
    Word=>find_word;
    Text=>find_text,count_text;
    TextLiteral=>find_literal;
    Position=>find_position;
    IntPair=>find_int_pair,count_int_pair;
    NumberText=>find_number_text,count_number_text;
    TextNumber=>find_text_number;
    TextPair=>find_text_pair;
    Channel=>find_channel;
}
