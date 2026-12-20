//! Shared ownership at the GNU C++ ABI used by the Linux SDK.
//!
//! The stored pointer and the allocation in the control block are independent.
//! In particular an alias can have a null stored pointer but a live allocation,
//! or a non-null pointer without a counted owner. Never deduce either lifetime
//! from the other. Strong owners collectively hold one implicit weak reference.
//! Use the actual block's virtual deleter so custom deleters, in-place allocations
//! and callbacks back into the engine can cross this boundary unchanged.
use crate::{NULL, Ptr};
use std::{
    mem::size_of,
    ptr,
    sync::atomic::{AtomicI32, Ordering},
};

#[repr(C)]
#[derive(Clone, Copy)]
struct Shared {
    stored: Ptr,
    block: *mut Base,
}
#[repr(C)]
struct Base {
    table: *const Methods,
    strong: AtomicI32,
    weak: AtomicI32,
}
#[repr(C)]
struct Methods {
    destructor: unsafe extern "C" fn(*mut Base),
    deleting_destructor: unsafe extern "C" fn(*mut Base),
    dispose: unsafe extern "C" fn(*mut Base),
    destroy: unsafe extern "C" fn(*mut Base),
    deleter: unsafe extern "C" fn(*mut Base, Ptr) -> Ptr,
}
#[repr(C)]
struct PointerBlock {
    base: Base,
    value: Ptr,
}

const NIL: Shared = Shared {
    stored: NULL,
    block: ptr::null_mut(),
};
const _: () = {
    assert!(size_of::<Shared>() == 16 && size_of::<Base>() == 16);
    assert!(size_of::<PointerBlock>() == 24 && std::mem::offset_of!(Base, strong) == 8);
};

unsafe fn retain(p: *mut Base) {
    if !p.is_null() {
        // A live source keeps the count positive until after this increment.
        let n = unsafe { (*p).strong.fetch_add(1, Ordering::Relaxed) };
        if n <= 0 || n == i32::MAX {
            std::process::abort();
        }
    }
}
unsafe fn release(p: *mut Base) {
    unsafe {
        if p.is_null() || (*p).strong.fetch_sub(1, Ordering::AcqRel) != 1 {
            return;
        }
        // Do not hold a reference across dispose. Arbitrary destructors can
        // release weak references to the same control block.
        ((*(*p).table).dispose)(p);
        if (*p).weak.fetch_sub(1, Ordering::AcqRel) == 1 {
            ((*(*p).table).destroy)(p);
        }
    }
}

pub(crate) unsafe extern "C" fn empty(dst: Ptr) {
    unsafe {
        dst.cast::<Shared>().write(NIL);
    }
}
pub(crate) unsafe extern "C" fn copy(dst: Ptr, src: Ptr) {
    unsafe {
        let next = src.cast::<Shared>().read();
        retain(next.block);
        dst.cast::<Shared>().write(next);
    }
}
pub(crate) unsafe extern "C" fn take(dst: Ptr, src: Ptr) {
    unsafe {
        dst.cast::<Shared>()
            .write(src.cast::<Shared>().replace(NIL))
    }
}
pub(crate) unsafe extern "C" fn destroy(p: Ptr) {
    unsafe { release((*p.cast::<Shared>()).block) }
}
pub(crate) unsafe extern "C" fn reset(p: Ptr) {
    unsafe { release(p.cast::<Shared>().replace(NIL).block) }
}
pub(crate) unsafe extern "C" fn assign(dst: Ptr, src: Ptr) -> Ptr {
    unsafe {
        let next = src.cast::<Shared>().read();
        let previous = (*dst.cast::<Shared>()).block;
        (*dst.cast::<Shared>()).stored = next.stored;
        if next.block != previous {
            retain(next.block);
            release(previous);
            (*dst.cast::<Shared>()).block = next.block;
        }
    }
    dst
}

pub(crate) unsafe extern "C" fn transfer(dst: Ptr, src: Ptr) -> Ptr {
    unsafe {
        let new = src.cast::<Shared>().replace(NIL);
        release(dst.cast::<Shared>().replace(new).block);
    }
    dst
}

/// Ordinary shared ownership of a polymorphic allocation whose virtual
/// deleting destructor is slot one. The implicit weak reference keeps the
/// block alive through destruction, including for a counted null shape.
/// The shape itself may need Bullet's aligned allocator. Always dispatch
/// its deleting destructor, never free that pointer as an ordinary block.
pub(crate) unsafe fn adopt_virtual(dst: Ptr, value: Ptr) {
    unsafe extern "C" fn destroy(block: *mut Base) {
        unsafe {
            super::element::delete_bytes(block.cast(), size_of::<PointerBlock>());
        }
    }
    unsafe extern "C" fn dispose(block: *mut Base) {
        unsafe {
            let object = (*block.cast::<PointerBlock>()).value;
            if !object.is_null() {
                let table = object.cast::<*const *const ()>().read();
                let delete: unsafe extern "C" fn(Ptr) = std::mem::transmute(table.add(1).read());
                delete(object);
            }
        }
    }
    static TABLE: Methods = Methods {
        destructor: RustOwner::<()>::finish,
        deleting_destructor: destroy,
        dispose,
        destroy,
        deleter: RustOwner::<()>::no_deleter,
    };
    unsafe { adopt(dst, value, ptr::from_ref(&TABLE).cast()) }
}
/// Construct a counted raw pointer using the supplied control table.
pub(crate) unsafe fn adopt(dst: Ptr, value: Ptr, table: *const ()) {
    unsafe {
        let p = super::element::new_bytes(size_of::<PointerBlock>()).cast::<PointerBlock>();
        p.write(PointerBlock {
            base: Base {
                table: table.cast(),
                strong: AtomicI32::new(1),
                weak: AtomicI32::new(1),
            },
            value,
        });
        dst.cast::<Shared>().write(Shared {
            stored: value,
            block: p.cast(),
        });
    }
}

/// C++ passes a non-trivial by-value argument as an indirect temporary
/// destroyed by the caller, even if the callee takes no ownership.
pub(crate) unsafe fn moved<R>(src: Ptr, callback: impl FnOnce(Ptr) -> R) -> R {
    struct Local(Shared);
    impl Drop for Local {
        fn drop(&mut self) {
            unsafe { release(self.0.block) }
        }
    }
    let mut local = Local(unsafe { src.cast::<Shared>().replace(NIL) });
    callback(ptr::from_mut(&mut local.0).cast())
}

/// A Rust-owned pointee at an opaque shared_ptr boundary. The SDK can copy
/// and release the handle using its usual counters. It never inspects the
/// pointee, requests RTTI or downcasts the implementation of the control block.
/// Use two allocations so weak observers needn't retain the payload.
struct RustOwner<T>(std::marker::PhantomData<T>);
impl<T> RustOwner<T> {
    const METHODS: Methods = Methods {
        destructor: Self::finish,
        deleting_destructor: Self::deallocate,
        dispose: Self::dispose,
        destroy: Self::deallocate,
        deleter: Self::no_deleter,
    };

    unsafe extern "C" fn finish(_: *mut Base) {}
    unsafe extern "C" fn no_deleter(_: *mut Base, _: Ptr) -> Ptr {
        NULL
    }
    unsafe extern "C" fn deallocate(block: *mut Base) {
        unsafe { drop(Box::from_raw(block.cast::<PointerBlock>())) }
    }
    unsafe extern "C" fn dispose(block: *mut Base) {
        // Last strong reference. The implicit weak reference keeps the
        // allocation live until after T's destructor has returned.
        unsafe {
            drop(Box::from_raw(
                (*block.cast::<PointerBlock>()).value.cast::<T>(),
            ))
        }
    }
}

/// Replace an initialized SDK owner of an opaque Rust value. Access to the
/// handle must be exclusive, including during an old owner's destructor.
pub(crate) unsafe fn store<T: Send + Sync + 'static>(owner: Ptr, value: T) {
    let stored = Box::into_raw(Box::new(value)).cast();
    let block = Box::into_raw(Box::new(PointerBlock {
        base: Base {
            table: &RustOwner::<T>::METHODS,
            strong: AtomicI32::new(1),
            weak: AtomicI32::new(1),
        },
        value: stored,
    }))
    .cast();
    unsafe {
        release(
            owner
                .cast::<Shared>()
                .replace(Shared { stored, block })
                .block,
        );
    }
}

#[cfg(test)]
mod rust_owners {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn replacement_and_last_release_drop_each_payload_once() {
        let a = Arc::new(String::from("A"));
        let b = Arc::new(String::from("B"));
        let mut first = NIL;
        let mut second = NIL;
        let p = (&raw mut first).cast();
        let q = (&raw mut second).cast();
        unsafe {
            store(p, a.clone());
            copy(q, p);
            assert_eq!(Arc::strong_count(&a), 2);
            store(p, b.clone());
            assert_eq!(Arc::strong_count(&a), 2);
            assert_eq!(Arc::strong_count(&b), 2);
            reset(q);
            assert_eq!(Arc::strong_count(&a), 1);
            reset(p);
            assert_eq!(Arc::strong_count(&b), 1);
        }
    }
}

/// In-place storage for a shared session record containing self-references
/// (inline strings and tree sentinels). The payload address stays fixed from
/// initialization through the last strong release. Its bytes can contain
/// uninitialized SDK padding, even after all fields have been initialized.
#[repr(C, align(8))]
struct Record<const N: usize> {
    data: [std::mem::MaybeUninit<u8>; N],
    destroy: unsafe fn(Ptr),
}
impl<const N: usize> Drop for Record<N> {
    fn drop(&mut self) {
        unsafe { (self.destroy)(self.data.as_mut_ptr().cast()) }
    }
}

/// Initialize a previously empty storage slot. Only for opaque records whose
/// entire access, destruction and synchronization are implemented in Rust.
/// No thread may observe the handle until the initializer has returned.
pub(crate) unsafe fn record<const N: usize>(
    owner: Ptr,
    initialize: unsafe fn(Ptr),
    destroy: unsafe fn(Ptr),
) {
    unsafe {
        empty(owner);
        store(
            owner,
            Record::<N> {
                data: [std::mem::MaybeUninit::zeroed(); N],
                destroy,
            },
        );
        initialize((*owner.cast::<Shared>()).stored);
    }
}

#[cfg(test)]
mod record_tests {
    use super::*;
    #[test]
    fn last_copy_retires_the_original_address() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static DESTROYED: AtomicUsize = AtomicUsize::new(0);
        unsafe fn create(p: Ptr) {
            unsafe {
                p.cast::<Ptr>().write(p);
            }
        }
        unsafe fn release(p: Ptr) {
            unsafe {
                assert_eq!(p, p.cast::<Ptr>().read());
            }
            DESTROYED.fetch_add(1, Ordering::SeqCst);
        }
        unsafe {
            let mut a = NIL;
            let mut b = NIL;
            let first = (&raw mut a).cast();
            let second = (&raw mut b).cast();
            record::<64>(first, create, release);
            copy(second, first);
            reset(first);
            assert_eq!(DESTROYED.load(Ordering::SeqCst), 0);
            reset(second);
            assert_eq!(DESTROYED.load(Ordering::SeqCst), 1);
        }
    }
}
