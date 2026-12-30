// Rust support for the pinned Linux Itanium class ABI. The surrounding
// renderer, asset code, existing scripts and the physics test driver all
// construct Bullet objects. Metadata encodes inheritance for dynamic_cast
// and callbacks installed from either side. It contains no code addresses
// from the reference binary. Parent descriptors are Rust paths.
// Only the standalone comparison adapter needs externally named symbols.
pub(super) use lichenthrope_storage::Metadata as Pointers;
pub use lichenthrope_storage::{DERIVED as BASE, ROOT};
pub fn allocate_record(bytes: usize) -> Raw {
    lichenthrope_storage::allocate(bytes).cast()
}
pub unsafe fn delete(p: *mut (), bytes: usize) {
    unsafe { lichenthrope_storage::release(p.cast(), bytes) }
}
macro_rules! bt_meta {
    ($id:literal) => {
        #[cfg_attr(not(feature = "game"), unsafe(export_name = concat!("_ZTS",$id)))]
        static NAME: [u8; $id.len() + 1] = *concat!($id, "\0").as_bytes().first_chunk().unwrap();
        #[cfg_attr(not(feature = "game"), unsafe(export_name = concat!("_ZTI",$id)))]
        pub(in crate::physics) static INFO: Pointers<2> = Pointers([
            (&raw const bt_abi::ROOT)
                .cast::<usize>()
                .wrapping_add(2)
                .cast(),
            NAME.as_ptr().cast(),
        ]);
    };
    ($id:literal,$parent:path) => {
        #[cfg_attr(not(feature = "game"), unsafe(export_name = concat!("_ZTS",$id)))]
        static NAME: [u8; $id.len() + 1] = *concat!($id, "\0").as_bytes().first_chunk().unwrap();
        #[cfg_attr(not(feature = "game"), unsafe(export_name = concat!("_ZTI",$id)))]
        pub(in crate::physics) static INFO: Pointers<3> = Pointers([
            (&raw const bt_abi::BASE)
                .cast::<usize>()
                .wrapping_add(2)
                .cast(),
            NAME.as_ptr().cast(),
            (&raw const $parent).cast(),
        ]);
    };
}
macro_rules! bt_table{
    ($id:literal $(,$parent:path)?; $($slot:expr),+ $(,)?)=>{
        use super::super::bullet_abi::{self as bt_abi,Pointers};
        bt_meta!($id $(,$parent)?);
        #[cfg_attr(not(feature = "game"), unsafe(export_name = concat!("_ZTV",$id)))]
        static VTABLE:Pointers<{2 $(+{let _=stringify!($slot);1})+}>=Pointers([
            std::ptr::null(),(&raw const INFO).cast(),$($slot as *const ()),+
        ]);
        pub(super) const VIRTUALS:*const ()=VTABLE.0.as_ptr().wrapping_add(2).cast();
    }
}

// Tables that inherit many unchanged slots are defined by the differences
// from the parent. Keep the two metadata words out of slot numbering.
pub use lichenthrope_storage::abstract_method as __cxa_pure_virtual;
pub(super) const fn derive<const P: usize, const N: usize>(
    parent: [*const (); P],
    overrides: &[(usize, *const ())],
) -> [*const (); N] {
    let mut entries = [__cxa_pure_virtual as *const (); N];
    let mut i = 0;
    while i < P && i < N {
        entries[i] = parent[i];
        i += 1;
    }
    i = 0;
    while i < overrides.len() {
        let (slot, address) = overrides[i];
        entries[slot] = address;
        i += 1;
    }
    entries
}
macro_rules! bt_class{
    ($id:literal $(,$parent:path)?; $len:expr,$base:expr; $($idx:literal => $slot:expr),* $(,)?)=>{
        bt_meta!($id $(,$parent)?);
        pub(super) const SLOTS:[*const ();$len]=bt_abi::derive($base,&[$(($idx,$slot as *const ())),*]);
        #[cfg_attr(not(feature = "game"), unsafe(export_name = concat!("_ZTV",$id)))]
        static VTABLE:Pointers<{$len+2}>=Pointers({
            let mut words=[std::ptr::null();$len+2];
            words[1]=(&raw const INFO).cast();
            let mut i=0;
            while i<$len{words[i+2]=SLOTS[i];i+=1;}
            words
        });
        #[allow(dead_code)]
        pub(super) const VIRTUALS:*const ()=VTABLE.0.as_ptr().wrapping_add(2).cast();
    }
}

use super::bullet_array::method;
use std::ffi::{c_char, c_void};
pub(super) type Object = *const c_void;
pub(super) type Raw = *mut c_void;
type Name = *const c_char;
// Offset helpers are used only for pinned layouts with reused class tail
// padding or multiple inheritance. Byte offsets are relative to the object.
pub(super) unsafe fn read<T: Copy>(p: Object, offset: usize) -> T {
    unsafe { p.cast::<u8>().add(offset).cast::<T>().read() }
}
pub(super) unsafe fn field<T>(p: Raw, offset: usize) -> *mut T {
    unsafe { p.cast::<u8>().add(offset).cast::<T>() }
}
pub(super) unsafe fn store<T>(p: Raw, offset: usize, x: T) {
    unsafe { field::<T>(p, offset).write(x) }
}
pub(super) unsafe fn unique(s: Raw, p: Object) -> Raw {
    unsafe { method::<extern "C" fn(Raw, Object) -> Raw>(s, 7)(s, p) }
}
pub(super) unsafe fn allocate(s: Raw, size: usize, n: i32) -> (Raw, Raw) {
    unsafe {
        let chunk = method::<extern "C" fn(Raw, usize, i32) -> Raw>(s, 4)(s, size, n);
        (chunk, read(chunk, 8))
    }
}
pub(super) unsafe fn finish(s: Raw, chunk: Raw, name: Name, code: &[u8; 4], p: Object) {
    unsafe {
        method::<extern "C" fn(Raw, Raw, Name, i32, Object)>(s, 5)(
            s,
            chunk,
            name,
            i32::from_le_bytes(*code),
            p,
        )
    }
}
pub(super) unsafe fn save_name(s: Raw, p: Object) -> Raw {
    unsafe {
        let name = method::<extern "C" fn(Raw, Object) -> Name>(s, 10)(s, p);
        let token = unique(s, name.cast());
        if !token.is_null() {
            method::<extern "C" fn(Raw, Name)>(s, 12)(s, name)
        }
        token
    }
}
