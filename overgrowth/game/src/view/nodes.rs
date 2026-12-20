//! Key and value lifetimes at the boundary of the SDK's ordered and
//! unordered containers. Both use a pair of in-place objects. Only the
//! links, alignment of the node, and optional hash trailer differ.
//!
//! Markers describe size and alignment only. Never cast foreign storage
//! to a reference to a marker. In particular, a short string may contain
//! pointers back into the node that owns it.
use super::{
    element::Ops as Vector,
    hash::mutation::Ops as Hash,
    owners,
    tree::mutation::{Ops as Tree, move_init},
};
use crate::{Ptr, text};
use std::marker::PhantomData;

pub(crate) trait Field: Sized {
    const DROP: bool;
    const CACHE_HASH: bool = false;
    unsafe fn init(p: Ptr);
    unsafe fn copy(p: Ptr, src: Ptr);
    unsafe fn take(p: Ptr, src: Ptr);
    unsafe fn release(p: Ptr);
}

/// Only valid for trivially copyable values with an all-zero default.
/// This includes integer, pointer and coordinate types used by the game.
#[repr(transparent)]
pub(crate) struct Plain<T: Copy>(T);
impl<T: Copy> Field for Plain<T> {
    const DROP: bool = false;
    unsafe fn init(p: Ptr) {
        unsafe { p.write_bytes(0, size_of::<T>()) }
    }
    unsafe fn copy(p: Ptr, src: Ptr) {
        unsafe { p.copy_from_nonoverlapping(src, size_of::<T>()) }
    }
    unsafe fn take(p: Ptr, src: Ptr) {
        unsafe { Self::copy(p, src) }
    }
    unsafe fn release(_: Ptr) {}
}

pub(crate) type Byte = Plain<u8>;
pub(crate) type Int = Plain<u32>;
pub(crate) type Word = Plain<u64>;
pub(crate) type Point = Plain<[u32; 3]>;
pub(crate) type Two = Plain<[u32; 2]>;

#[repr(transparent)]
pub(crate) struct Text([u64; 4]);
impl Field for Text {
    const CACHE_HASH: bool = true;
    const DROP: bool = true;
    unsafe fn init(p: Ptr) {
        unsafe { text::empty(p) }
    }
    unsafe fn copy(p: Ptr, src: Ptr) {
        unsafe { text::copy(p, src) }
    }
    unsafe fn take(p: Ptr, src: Ptr) {
        unsafe { text::move_to(p, src) }
    }
    unsafe fn release(p: Ptr) {
        unsafe { text::destroy(p) }
    }
}

#[repr(transparent)]
pub(crate) struct Array<const STRIDE: usize>([u64; 3]);
impl<const STRIDE: usize> Field for Array<STRIDE> {
    const DROP: bool = true;
    unsafe fn init(p: Ptr) {
        unsafe { owners::vector(p) }
    }
    unsafe fn copy(p: Ptr, src: Ptr) {
        unsafe { Vector::plain(STRIDE).init_copy(p, src) }
    }
    unsafe fn take(p: Ptr, src: Ptr) {
        unsafe { owners::take(p, src) }
    }
    unsafe fn release(p: Ptr) {
        unsafe { Vector::plain(STRIDE).free(p) }
    }
}

#[repr(transparent)]
pub(crate) struct Ordered<K, V = Plain<()>>([u64; 6], PhantomData<(K, V)>);
impl<K: Field, V: Field> Field for Ordered<K, V> {
    const DROP: bool = true;
    unsafe fn init(p: Ptr) {
        unsafe { owners::tree(p) }
    }
    unsafe fn copy(p: Ptr, src: Ptr) {
        unsafe { Pair::<K, V>::COPY.copy_init(p, src) }
    }
    unsafe fn take(p: Ptr, src: Ptr) {
        unsafe { move_init(p, src) }
    }
    unsafe fn release(p: Ptr) {
        unsafe { Pair::<K, V>::COPY.free(p) }
    }
}

#[repr(C)]
pub(crate) struct Pair<K, V = Plain<()>> {
    first: K,
    second: V,
}
impl<K: Field, V: Field> Field for Pair<K, V> {
    const DROP: bool = K::DROP || V::DROP;
    unsafe fn init(p: Ptr) {
        unsafe {
            K::init(p);
            V::init(p.add(Self::OFFSET))
        }
    }
    unsafe fn copy(p: Ptr, src: Ptr) {
        unsafe {
            K::copy(p, src);
            V::copy(p.add(Self::OFFSET), src.add(Self::OFFSET));
        }
    }
    unsafe fn take(p: Ptr, src: Ptr) {
        unsafe {
            K::take(p, src);
            V::take(p.add(Self::OFFSET), src.add(Self::OFFSET));
        }
    }
    unsafe fn release(p: Ptr) {
        unsafe {
            V::release(p.add(Self::OFFSET));
            K::release(p)
        }
    }
}

type Make = unsafe extern "C" fn(Ptr, Ptr, Ptr);
impl<K: Field, V: Field> Pair<K, V> {
    const OFFSET: usize = if size_of::<V>() == 0 {
        0
    } else {
        std::mem::offset_of!(Self, second)
    };
    const ALIGNED: usize = size_of::<Self>().next_multiple_of(8);

    const fn ordered(build: Make) -> Tree {
        assert!(align_of::<Self>() <= 8);
        if Self::DROP {
            Tree::owned(32 + Self::ALIGNED, Self::OFFSET, build, Self::discard)
        } else {
            Tree::trivial(32 + Self::ALIGNED, Self::OFFSET, build)
        }
    }

    // The text hasher caches a code after the value. Standard integer
    // and pointer hashers do not. Bucket links are always one word.
    const fn hash(build: Make) -> Hash {
        assert!(align_of::<Self>() <= 8);
        Hash::owned(
            8 + Self::ALIGNED + if K::CACHE_HASH { 8 } else { 0 },
            Self::OFFSET,
            build,
            Self::discard,
        )
    }

    unsafe extern "C" fn discard(p: Ptr) {
        unsafe { Self::release(p) }
    }
    unsafe extern "C" fn clone_pair(p: Ptr, src: Ptr, _: Ptr) {
        unsafe { Self::copy(p, src) }
    }
    unsafe extern "C" fn move_pair(p: Ptr, src: Ptr, _: Ptr) {
        unsafe { Self::take(p, src) }
    }
    unsafe extern "C" fn access<const TAKE: bool>(p: Ptr, key: Ptr, _: Ptr) {
        unsafe {
            if TAKE {
                K::take(p, key)
            } else {
                K::copy(p, key)
            }
            V::init(p.add(Self::OFFSET));
        }
    }
    unsafe extern "C" fn make<const TAKE: bool>(p: Ptr, key: Ptr, value: Ptr) {
        unsafe {
            K::copy(p, key);
            let dst = p.add(Self::OFFSET);
            if TAKE {
                V::take(dst, value)
            } else {
                V::copy(dst, value)
            }
        }
    }

    pub(crate) const COPY: Tree = Self::ordered(Self::clone_pair);
    pub(crate) const TAKE: Tree = Self::ordered(Self::move_pair);
    pub(crate) const ACCESS: Tree = Self::ordered(Self::access::<false>);
    pub(crate) const TAKE_KEY: Tree = Self::ordered(Self::access::<true>);
    pub(crate) const EMPLACE: Tree = Self::ordered(Self::make::<false>);
    pub(crate) const MOVE_VALUE: Tree = Self::ordered(Self::make::<true>);
    pub(crate) const HASH_ACCESS: Hash = Self::hash(Self::access::<false>);
    pub(crate) const HASH_COPY: Hash = Self::hash(Self::clone_pair);
    pub(crate) const HASH_TAKE: Hash = Self::hash(Self::move_pair);
    pub(crate) const HASH_EMPLACE: Hash = Self::hash(Self::make::<false>);
    pub(crate) const HASH_MOVE_VALUE: Hash = Self::hash(Self::make::<true>);
}

/// A 32-bit scalar with a fixed, nonzero initial bit pattern.
#[repr(transparent)]
pub(crate) struct DefaultBits<const BITS: u32>(u32);
impl<const BITS: u32> Field for DefaultBits<BITS> {
    const DROP: bool = false;
    unsafe fn init(p: Ptr) {
        unsafe { p.cast::<u32>().write(BITS) }
    }
    unsafe fn copy(p: Ptr, src: Ptr) {
        unsafe { Int::copy(p, src) }
    }
    unsafe fn take(p: Ptr, src: Ptr) {
        unsafe { Int::take(p, src) }
    }
    unsafe fn release(_: Ptr) {}
}
pub(crate) type KeyDepth = Plain<[u32; 3]>;
pub(crate) type KeyBits = Plain<[u8; 3]>;
pub(crate) type Unassigned = DefaultBits<{ (-1i32) as u32 }>;
pub(crate) type Injected = Pair<DefaultBits<{ 1f32.to_bits() }>, Unassigned>;
pub(crate) type Joined = Pair<Text, Unassigned>;
pub(crate) type Profile = Pair<Text, Ordered<Text, Text>>;

/// A C-layout record whose fields each implement the SDK's value
/// semantics. Construction proceeds in declaration order. Release is
/// reversed, as it is for stacked members of an engine object.
macro_rules! record {
    ($name:ident,$bytes:literal,{$($field:ident:$ty:ty),+$(,)?})=>{
        #[repr(C)]
        pub(crate) struct $name { $($field:$ty),+ }
        const _:()=assert!(size_of::<$name>()==$bytes);
        impl $crate::view::nodes::Field for $name{
            const DROP:bool=false $(|| <$ty as $crate::view::nodes::Field>::DROP)+;
            unsafe fn init(dst:$crate::Ptr){
                unsafe{ $(<$ty as $crate::view::nodes::Field>::init(dst.add(std::mem::offset_of!(Self,$field)));)+ }
            }
            unsafe fn copy(dst:$crate::Ptr,src:$crate::Ptr){
                unsafe{ $(
                    let offset=std::mem::offset_of!(Self,$field);
                    <$ty as $crate::view::nodes::Field>::copy(dst.add(offset),src.add(offset));
                )+ }
            }
            unsafe fn take(dst:$crate::Ptr,src:$crate::Ptr){
                unsafe{ $(
                    let offset=std::mem::offset_of!(Self,$field);
                    <$ty as $crate::view::nodes::Field>::take(dst.add(offset),src.add(offset));
                )+ }
            }
            unsafe fn release(dst:$crate::Ptr){
                $crate::view::nodes::record!(@release dst,$($field:$ty,)+);
            }
        }
    };
    (@release $dst:ident,)=>{};
    (@release $dst:ident,$field:ident:$ty:ty,$($tail:tt)*)=>{
        $crate::view::nodes::record!(@release $dst,$($tail)*);
        unsafe{ <$ty as $crate::view::nodes::Field>::release($dst.add(std::mem::offset_of!(Self,$field))); }
    };
}
pub(crate) use record;

impl Field for crate::json::jsoncpp::Value {
    const DROP: bool = true;
    unsafe fn init(p: Ptr) {
        unsafe { p.cast::<Self>().write(Self::default()) }
    }
    unsafe fn copy(p: Ptr, src: Ptr) {
        unsafe { p.cast::<Self>().write((*src.cast::<Self>()).clone()) }
    }
    unsafe fn take(p: Ptr, src: Ptr) {
        unsafe {
            p.cast::<Self>()
                .write(std::mem::take(&mut *src.cast::<Self>()))
        }
    }
    unsafe fn release(p: Ptr) {
        unsafe { p.cast::<Self>().drop_in_place() }
    }
}

#[repr(transparent)]
pub(crate) struct Strings([u64; 3]);
impl Field for Strings {
    const DROP: bool = true;
    unsafe fn init(p: Ptr) {
        unsafe { owners::vector(p) }
    }
    unsafe fn copy(p: Ptr, src: Ptr) {
        unsafe { super::records::TEXT.init_copy(p, src) }
    }
    unsafe fn take(p: Ptr, src: Ptr) {
        unsafe { owners::take(p, src) }
    }
    unsafe fn release(p: Ptr) {
        unsafe { super::records::TEXT.free(p) }
    }
}

/// An owning array whose elements have a non-throwing move. Ordered
/// erase and remove_if use assignment, rather than construction.
pub(crate) const fn elements<T: Field>() -> Vector {
    unsafe extern "C" fn init<T: Field>(dst: Ptr) {
        unsafe { T::init(dst) }
    }
    unsafe extern "C" fn release<T: Field>(dst: Ptr) {
        unsafe { T::release(dst) }
    }
    unsafe extern "C" fn copy<T: Field>(dst: Ptr, src: Ptr) {
        unsafe { T::copy(dst, src) }
    }
    unsafe extern "C" fn take<T: Field>(dst: Ptr, src: Ptr) {
        unsafe { T::take(dst, src) }
    }
    unsafe extern "C" fn assign<T: Field>(dst: Ptr, src: Ptr) {
        if dst != src {
            unsafe {
                T::release(dst);
                T::copy(dst, src)
            }
        }
    }
    unsafe extern "C" fn shift<T: Field>(dst: Ptr, src: Ptr) {
        if dst != src {
            unsafe {
                T::release(dst);
                T::take(dst, src)
            }
        }
    }
    Vector::owned(
        size_of::<T>(),
        init::<T>,
        release::<T>,
        copy::<T>,
        take::<T>,
    )
    .assignments(assign::<T>, shift::<T>)
}

// Variable-length arrays that contain other owners.
#[repr(transparent)]
pub(crate) struct Entries<T>([u64; 3], PhantomData<T>);
impl<T: Field> Field for Entries<T> {
    const DROP: bool = true;
    unsafe fn init(p: Ptr) {
        unsafe { owners::vector(p) }
    }
    unsafe fn copy(p: Ptr, src: Ptr) {
        unsafe { elements::<T>().init_copy(p, src) }
    }
    unsafe fn take(p: Ptr, src: Ptr) {
        unsafe { owners::take(p, src) }
    }
    unsafe fn release(p: Ptr) {
        unsafe { elements::<T>().free(p) }
    }
}

#[repr(transparent)]
pub(crate) struct On(u8);
impl Field for On {
    const DROP: bool = false;
    unsafe fn init(p: Ptr) {
        unsafe { p.write(1) }
    }
    unsafe fn copy(p: Ptr, src: Ptr) {
        unsafe { Byte::copy(p, src) }
    }
    unsafe fn take(p: Ptr, src: Ptr) {
        unsafe { Byte::take(p, src) }
    }
    unsafe fn release(_: Ptr) {}
}

// Editor filter ranges point inside InputBuf. They cannot be shallow
// copied or moved when the tree rebalances. Rebalancing relinks nodes.
#[repr(transparent)]
pub(crate) struct Filter([u64; 35]);
impl Field for Filter {
    const DROP: bool = true;
    unsafe fn init(p: Ptr) {
        unsafe { p.write_bytes(0, size_of::<Self>()) }
    }
    unsafe fn copy(_: Ptr, _: Ptr) {
        unreachable!("inline text filter cannot be copied")
    }
    unsafe fn take(_: Ptr, _: Ptr) {
        unreachable!("inline text filter cannot be moved")
    }
    unsafe fn release(p: Ptr) {
        unsafe { crate::gui::imgui::draw::release_filter(p) }
    }
}

// The UI owns an active AngelScript context which must be destroyed
// before freeing the stable address passed to notification callbacks.
#[repr(transparent)]
pub(crate) struct Menu(Ptr);
impl Field for Menu {
    const DROP: bool = true;
    unsafe fn init(p: Ptr) {
        unsafe { super::unique::empty(p) }
    }
    unsafe fn copy(_: Ptr, _: Ptr) {
        unreachable!("player menus have unique ownership")
    }
    unsafe fn take(p: Ptr, src: Ptr) {
        unsafe {
            super::unique::adopt(p, super::unique::release(src));
        }
    }
    unsafe fn release(p: Ptr) {
        unsafe { super::allocations::menu::destroy(p) }
    }
}

// The backing index array points into faces. Bullet retains the addresses
// of both parts of a cache entry. No tree operation copies or moves them.
#[repr(transparent)]
pub(crate) struct MeshData([u64; 5]);
impl Field for MeshData {
    const DROP: bool = true;
    unsafe fn init(p: Ptr) {
        unsafe {
            crate::physics::bulletobject::initialize_shape_disposal_data_shape_disposal_data(p)
        }
    }
    unsafe fn copy(_: Ptr, _: Ptr) {
        unreachable!("cached Bullet mesh cannot be copied")
    }
    unsafe fn take(_: Ptr, _: Ptr) {
        unreachable!("cached Bullet mesh cannot be moved")
    }
    unsafe fn release(p: Ptr) {
        unsafe {
            crate::physics::bulletobject::destroy_shape_disposal_data_shape_disposal_data(p);
        }
    }
}
record!(CachedMesh,56,{shape:Shared,data:MeshData});

/// A reference-counted SDK object. Individual control blocks choose the
/// appropriate disposal routine, including deferred GPU retirement.
#[repr(transparent)]
pub(crate) struct Shared([u64; 2]);
impl Field for Shared {
    const DROP: bool = true;
    unsafe fn init(p: Ptr) {
        unsafe { super::shared::empty(p) }
    }
    unsafe fn copy(p: Ptr, src: Ptr) {
        unsafe { super::shared::copy(p, src) }
    }
    unsafe fn take(p: Ptr, src: Ptr) {
        unsafe { super::shared::take(p, src) }
    }
    unsafe fn release(p: Ptr) {
        unsafe { super::shared::destroy(p) }
    }
}

/// The embedded table has an inline bucket. Never bit-copy it, even for
/// an empty table. The first nonempty bucket also points to the header.
#[repr(transparent)]
pub(crate) struct Views([u64; 7]);
impl Field for Views {
    const DROP: bool = true;
    unsafe fn init(p: Ptr) {
        unsafe { owners::chain(p) }
    }
    unsafe fn copy(p: Ptr, src: Ptr) {
        unsafe {
            Self::init(p);
            Pair::<Word, Word>::HASH_COPY.assign(super::hash::Key::Word, p, src);
        }
    }
    unsafe fn take(p: Ptr, src: Ptr) {
        unsafe {
            Self::init(p);
            super::hash::mutation::swap_with(super::hash::Key::Word, p, src);
        }
    }
    unsafe fn release(p: Ptr) {
        unsafe { Pair::<Word, Word>::HASH_COPY.release(p) }
    }
}

pub(crate) unsafe extern "C" fn allocate<T: Field>() -> Ptr {
    const { assert!(align_of::<T>() <= 16 && size_of::<T>() > 0) }
    unsafe {
        let p = super::element::new_bytes(size_of::<T>());
        T::init(p);
        p
    }
}
pub(crate) unsafe extern "C" fn delete<T: Field>(p: Ptr) {
    if !p.is_null() {
        unsafe {
            T::release(p);
            super::element::delete_bytes(p, size_of::<T>());
        }
    }
}

/// Unique ownership. Only emplacement, default construction, move and
/// erasure are legal. Copying a node would alias an exclusively owned object.
#[repr(transparent)]
pub(crate) struct Unique<T: Field>(Ptr, PhantomData<T>);
impl<T: Field> Field for Unique<T> {
    const DROP: bool = true;
    unsafe fn init(p: Ptr) {
        unsafe { p.cast::<Ptr>().write(std::ptr::null_mut()) }
    }
    unsafe fn copy(_: Ptr, _: Ptr) {
        unreachable!("attempt to copy a unique owner")
    }
    unsafe fn take(p: Ptr, src: Ptr) {
        unsafe {
            p.cast::<Ptr>()
                .write(src.cast::<Ptr>().replace(std::ptr::null_mut()))
        }
    }
    unsafe fn release(p: Ptr) {
        unsafe { delete::<T>(p.cast::<Ptr>().read()) }
    }
}

#[repr(C)]
pub(crate) struct Chains([u64; 4]);
impl crate::view::nodes::Field for Chains {
    const DROP: bool = true;
    unsafe fn init(dst: Ptr) {
        unsafe { super::flat::Kind::Bone.new_cache(dst) }
    }
    unsafe fn copy(dst: Ptr, src: Ptr) {
        unsafe {
            Self::init(dst);
            super::flat::mutation::assign_bones(dst, src);
        }
    }
    unsafe fn take(dst: Ptr, src: Ptr) {
        unsafe {
            std::ptr::copy_nonoverlapping(src.cast::<Self>(), dst.cast::<Self>(), 1);
            Self::init(src);
        }
    }
    unsafe fn release(dst: Ptr) {
        unsafe { super::flat::Kind::Bone.release_cache(dst) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::tree::lookup::{Key, bytes};

    #[test]
    fn a_fresh_injected_key_is_fully_depressed_until_released() {
        let mut data = [0u32; 2];
        unsafe { Injected::init(data.as_mut_ptr().cast()) }
        assert_eq!(data, [1.0f32.to_bits(), u32::MAX]);
    }
    #[test]
    fn progression_uses_both_fields_of_a_set_entry_and_rejects_duplicates() {
        let mut table = [0usize; 6];
        let root = table.as_mut_ptr().cast();
        let mut out = [0usize; 2];
        let result = out.as_mut_ptr().cast::<u8>();
        unsafe {
            owners::tree(root);
            for (mut id, mut count, expected) in [
                (3i32, 19i32, true),
                (3, 20, true),
                (3, 19, false),
                (-1, 19, true),
            ] {
                Pair::<Int, Int>::MOVE_VALUE.insert(
                    Key::IntPair,
                    result,
                    root,
                    (&raw mut id).cast(),
                    (&raw mut count).cast(),
                    true,
                );
                assert_eq!(result.add(8).read() != 0, expected);
                let mut both = [id, count];
                assert!(Key::IntPair.pair(root, both.as_mut_ptr().cast()).is_some());
            }
            assert_eq!(table[5], 3);
            Pair::<Two>::COPY.free(root);
        }
    }

    #[test]
    fn taking_a_key_only_consumes_it_on_insert_and_nested_copies_survive_release() {
        type Settings = Pair<Text, Ordered<Text, Text>>;
        type Item = Pair<Text, Text>;
        let mut maps = [[0usize; 6]; 2];
        let [root, copy] = maps.each_mut().map(|a| a.as_mut_ptr().cast());
        let mut text_buf = [[0usize; 4]; 2];
        let [name, sub] = text_buf.each_mut().map(|a| a.as_mut_ptr().cast());
        unsafe {
            owners::tree(root);
            let a = b"controller profile with a long name";
            text::from_bytes(name, a.as_ptr().cast_mut(), a.len() as u64);
            let inner = Settings::TAKE_KEY.access(Key::Text, root, name);
            assert_eq!(bytes(name), b"");
            text::assign_c(
                name,
                c"controller profile with a long name"
                    .as_ptr()
                    .cast_mut()
                    .cast(),
            );
            assert_eq!(Settings::TAKE_KEY.access(Key::Text, root, name), inner);
            assert_eq!(bytes(name), a);
            text::from_bytes(sub, b"weapon".as_ptr().cast_mut(), 6);
            let dst = Item::ACCESS.access(Key::Text, inner, sub);
            text::assign(dst, name);
            Settings::COPY.copy_init(copy, root);
            Settings::COPY.free(root);
            let outer = Settings::COPY.at(Key::Text, copy, name);
            assert_eq!(bytes(Item::COPY.at(Key::Text, outer, sub)), a);
            Settings::COPY.free(copy);
            text::destroy(sub);
            text::destroy(name);
        }
    }
}
