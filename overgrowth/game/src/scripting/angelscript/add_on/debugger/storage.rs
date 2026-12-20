//! Stable callback registration and ordered breakpoint edits. Each name
//! may live inside its own record, so a raw memmove would leave it dangling.
use super::*;
use crate::view::{
    tree::{lookup::Key, mutation::Ops as Tree},
    vector::Ops,
};

const SIZE: usize = size_of::<Break>();
const BREAKS: Ops = Ops::owned(SIZE, init, text::destroy, copy, take);
const CALLBACKS: Tree = Tree::owned(48, 8, register, forget);

unsafe extern "C" fn init(p: Ptr) {
    unsafe {
        text::empty(p);
        p.add(32).write_bytes(0, 6);
        (*p.cast::<Break>()).adjust = true;
    }
}
unsafe extern "C" fn copy(to: Ptr, from: Ptr) {
    unsafe {
        text::copy(to, from);
        to.add(32).copy_from_nonoverlapping(from.add(32), 6);
    }
}
unsafe extern "C" fn take(to: Ptr, from: Ptr) {
    unsafe {
        text::move_to(to, from);
        to.add(32).copy_from_nonoverlapping(from.add(32), 6);
    }
}
unsafe fn breaks(this: This) -> Ptr {
    unsafe { (&raw mut (*this).start).cast() }
}
pub(super) unsafe fn push(this: This, name: Ptr, line: i32, function: bool) {
    unsafe {
        BREAKS.construct(breaks(this), |p| {
            text::copy(p, name);
            let point = p.cast::<Break>();
            (*point).line = line;
            (*point).function = function;
            (*point).adjust = true;
        });
    }
}

pub(super) unsafe fn erase(this: This, index: usize) {
    unsafe {
        let size = count(this);
        if index >= size {
            return;
        }
        for at in index..size - 1 {
            let dst = (*this).start.add(at).cast::<u8>();
            text::destroy(dst);
            take(dst, dst.add(SIZE));
        }
        BREAKS.pop(breaks(this));
    }
}

pub(super) unsafe fn clear(this: This) {
    unsafe { BREAKS.clear(breaks(this)) }
}

unsafe extern "C" fn register(row: Ptr, key: Ptr, callback: Ptr) {
    unsafe {
        row.cast::<Ptr>().write(key.cast::<Ptr>().read());
        row.add(8).cast::<Ptr>().write(callback);
    }
}
unsafe extern "C" fn forget(_: Ptr) {}
unsafe fn callbacks(this: This) -> Ptr {
    unsafe { (&raw mut (*this).callbacks).cast() }
}

pub(super) unsafe fn insert(this: This, mut ty: Ptr, cb: Ptr) {
    // std::map::emplace keeps the first handler registered for a type.
    unsafe {
        CALLBACKS.insert(Key::Word, NULL, callbacks(this), addr(&mut ty), cb, false);
    }
}
pub(super) unsafe fn lookup(this: This, mut ty: Ptr) -> Ptr {
    unsafe {
        Key::Word
            .pair(callbacks(this), addr(&mut ty))
            .map_or(NULL, |pair| pair.add(8).cast::<Ptr>().read())
    }
}

pub(super) unsafe fn release(this: This) {
    unsafe {
        CALLBACKS.free(callbacks(this));
        BREAKS.free(breaks(this));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn breakpoint_order_and_callback_ownership() {
        let mut memory = [0u64; 13];
        let this = memory.as_mut_ptr().cast::<Debugger>();
        unsafe {
            crate::view::owners::tree(callbacks(this));
            for (n, name) in [
                b"script" as &[u8],
                b"middle",
                b"very long namespace for a deferred callback",
                b"short",
            ]
            .into_iter()
            .enumerate()
            {
                from_bytes(name, |p| push(this, p, n as i32, n % 2 == 0));
            }
            erase(this, 1);
            erase(this, 12);
            assert_eq!(count(this), 3);
            let row = (*this).start.add(1);
            assert_eq!(
                text::bytes(row.cast()),
                b"very long namespace for a deferred callback"
            );
            assert_eq!((*row).line, 2);
            assert!((*row).adjust && (*row).function);
            erase(this, 1);
            assert_eq!(text::bytes((*this).start.add(1).cast()), b"short");
            clear(this);
            assert_eq!(count(this), 0);
            BREAKS.free(breaks(this));

            let mut words = [0u8; 3];
            let ty = words.as_mut_ptr();
            assert!(lookup(this, ty).is_null());
            insert(this, ty, ty.add(1));
            insert(this, ty, ty.add(2));
            assert_eq!(lookup(this, ty), ty.add(1));
            assert!(lookup(this, ty.add(1)).is_null());
            CALLBACKS.free(callbacks(this));
        }
    }
}
