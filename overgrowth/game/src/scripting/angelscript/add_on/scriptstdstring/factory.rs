//! Literal interning is shared between independent engine instances.
//! Keep a stable SDK object per byte string. The table lock protects
//! ownership only. No engine method runs under the lock.
use super::*;
use std::{cell::UnsafeCell, collections::BTreeMap, mem::MaybeUninit, sync::Mutex};

// asIStringFactory has three public slots followed by its protected
// destructor pair. The VM borrows one permanent, stateless factory.
mod interface {
    unsafe extern "C" fn finish(_: crate::Ptr) {}
    crate::class::root_class!("16asIStringFactory";
        lichenthrope_storage::abstract_method, lichenthrope_storage::abstract_method, lichenthrope_storage::abstract_method, finish, finish);
}
unsafe extern "C" fn finish(_: Ptr) {}
crate::class::derived_class!("14LiteralFactory", "16asIStringFactory";
    get, release, raw_data, finish, finish);

pub(super) fn address() -> Ptr {
    static FACTORY: Words<1> = Words([VIRTUALS]);
    #[cfg(not(lich_addon_fixture))]
    lichenthrope_language::binding::interned_literals(&FACTORY);
    (&raw const FACTORY).cast_mut().cast()
}

struct Literal {
    storage: Box<UnsafeCell<[MaybeUninit<u64>; 4]>>,
    owners: usize,
}
impl Literal {
    fn new(data: &[u8]) -> Self {
        let entry = Self {
            storage: Box::new(UnsafeCell::new([MaybeUninit::uninit(); 4])),
            owners: 0,
        };
        unsafe {
            text::from_bytes(entry.address(), data.as_ptr().cast_mut(), data.len() as u64);
        }
        entry
    }
    fn address(&self) -> Ptr {
        self.storage.get().cast()
    }
}
impl Drop for Literal {
    fn drop(&mut self) {
        unsafe {
            text::destroy(self.address());
        }
    }
}
static LITERALS: Mutex<BTreeMap<Vec<u8>, Literal>> = Mutex::new(BTreeMap::new());

unsafe extern "C" fn get(_: Ptr, data: Ptr, len: u32) -> Ptr {
    let key = if len == 0 {
        &[][..]
    } else {
        unsafe { std::slice::from_raw_parts(data, len as usize) }
    };
    let mut table = LITERALS.lock().unwrap();
    let entry = if let Some(entry) = table.get_mut(key) {
        entry
    } else {
        table
            .entry(key.to_vec())
            .or_insert_with(|| Literal::new(key))
    };
    entry.owners += 1;
    entry.address()
}

unsafe extern "C" fn release(_: Ptr, s: Ptr) -> i32 {
    if s.is_null() {
        return -1;
    }
    let mut table = LITERALS.lock().unwrap();
    let key = unsafe { text::bytes(s) };
    let Some(entry) = table.get_mut(key) else {
        return -1;
    };
    // An ordinary script string with the same bytes is not a lease.
    if entry.address() != s {
        return -1;
    }
    entry.owners -= 1;
    if entry.owners == 0 {
        table.remove(key);
    }
    0
}

unsafe extern "C" fn raw_data(_: Ptr, s: Ptr, data: Ptr, n: *mut u32) -> i32 {
    if s.is_null() {
        return -1;
    }
    unsafe {
        let bytes = text::bytes(s);
        if !n.is_null() {
            n.write(bytes.len() as u32);
        }
        if !data.is_null() {
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), data, bytes.len());
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn literal_leases_survive_other_engines_and_preserve_zero_bytes() {
        unsafe {
            let input = b"first\0last\xff";
            let p = address();
            let table = p.cast::<*const *const ()>().read();
            let intern: unsafe extern "C" fn(Ptr, Ptr, u32) -> Ptr =
                std::mem::transmute(table.read());
            let release: unsafe extern "C" fn(Ptr, Ptr) -> i32 =
                std::mem::transmute(table.add(1).read());
            let bytes: unsafe extern "C" fn(Ptr, Ptr, Ptr, *mut u32) -> i32 =
                std::mem::transmute(table.add(2).read());
            let first = intern(p, input.as_ptr().cast_mut(), input.len() as u32);
            let second = intern(address(), input.as_ptr().cast_mut(), input.len() as u32);
            assert_eq!(first, second);
            let other = Literal::new(input);
            assert_eq!(release(p, other.address()), -1);
            assert_eq!(release(p, first), 0);
            let mut n = 0;
            assert_eq!(bytes(p, second, NULL, &mut n), 0);
            assert_eq!(n as usize, input.len());
            let mut result = [0; 11];
            assert_eq!(
                bytes(p, second, result.as_mut_ptr(), std::ptr::null_mut()),
                0
            );
            assert_eq!(&result, input);
            assert_eq!(release(p, second), 0);
            let empty = intern(p, NULL, 0);
            assert_eq!(bytes(p, empty, NULL, &mut n), 0);
            assert_eq!(n, 0);
            assert_eq!(release(p, empty), 0);
        }
    }
}
