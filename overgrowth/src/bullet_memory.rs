// Altered Rust port of Bullet 2.89 btAlignedAllocator and btUnionFind.
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
//! Linux Itanium ABI. Objects cross the language boundary in both directions,
//! including memory allocated by a game-supplied hook. Never free one with
//! the Rust allocator. The C++ inline array methods share the layout below.

#[cfg(not(feature = "game"))]
use super::islands::lich_bt_sort_islands;
#[cfg(any(test, not(feature = "game")))]
use super::islands::{Element, lich_bt_union_reset};
use std::{ffi::c_void, ptr, sync::RwLock};

type Alloc = unsafe extern "C" fn(usize) -> *mut c_void;
type Aligned = unsafe extern "C" fn(usize, i32) -> *mut c_void;
type Free = unsafe extern "C" fn(*mut c_void);
unsafe extern "C" {
    fn malloc(bytes: usize) -> *mut c_void;
    fn free(address: *mut c_void);
}

#[derive(Clone, Copy)]
struct Hooks {
    alloc: Alloc,
    free: Free,
    aligned: Option<Aligned>,
    release: Option<Free>,
}

static HOOKS: RwLock<Hooks> = RwLock::new(Hooks {
    alloc: malloc,
    free,
    aligned: None,
    release: None,
});

#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_Z23btAlignedAllocSetCustomPFPvmEPFvS_E")]
extern "C" fn hooks(alloc: Option<Alloc>, release: Option<Free>) {
    let mut h = HOOKS.write().unwrap();
    h.alloc = alloc.unwrap_or(malloc);
    h.free = release.unwrap_or(free);
}

#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_Z30btAlignedAllocSetCustomAlignedPFPvmiEPFvS_E")]
extern "C" fn aligned_hooks(alloc: Option<Aligned>, release: Option<Free>) {
    let mut h = HOOKS.write().unwrap();
    h.aligned = alloc;
    h.release = release;
}

#[cfg_attr(not(feature = "game"), unsafe(export_name = "_Z22btAlignedAllocInternalmi"))]
pub(super) unsafe extern "C" fn allocate(size: usize, alignment: i32) -> *mut u8 {
    // Release the lock before invoking possibly reentrant custom callbacks.
    let h = *HOOKS.read().unwrap();
    if let Some(f) = h.aligned {
        return unsafe { f(size, alignment).cast() };
    }
    let align = alignment as usize;
    if !align.is_power_of_two() {
        return ptr::null_mut();
    }
    let word = size_of::<*mut u8>();
    let Some(total) = size.checked_add(word + align - 1) else {
        return ptr::null_mut();
    };
    if total > isize::MAX as usize {
        return ptr::null_mut();
    }
    unsafe {
        let raw = (h.alloc)(total).cast::<u8>();
        if raw.is_null() {
            return raw;
        }
        let after = raw.add(word);
        let result = after.add(after.align_offset(align));
        result.sub(word).cast::<*mut u8>().write_unaligned(raw);
        result
    }
}

#[cfg_attr(not(feature = "game"), unsafe(export_name = "_Z21btAlignedFreeInternalPv"))]
pub(super) unsafe extern "C" fn release(address: *mut u8) {
    if address.is_null() {
        return;
    }
    let h = *HOOKS.read().unwrap();
    unsafe {
        if let Some(f) = h.release {
            f(address.cast())
        } else {
            (h.free)(address.cast::<*mut u8>().sub(1).read_unaligned().cast())
        }
    }
}

// btUnionFind contains just one btAlignedObjectArray<btElement>.
#[cfg(any(test, not(feature = "game")))]
#[repr(C)]
struct Union {
    allocator: u8,
    len: i32,
    cap: i32,
    data: *mut Element,
    owns: bool,
}

#[cfg(any(test, not(feature = "game")))]
const _: () = assert!(size_of::<Union>() == 32 && size_of::<Element>() == 8);

#[cfg(any(test, not(feature = "game")))]
#[cfg_attr(not(feature = "game"), unsafe(export_name = "_ZN11btUnionFindC1Ev"))]
unsafe extern "C" fn construct(out: *mut Union) {
    unsafe {
        out.write(Union {
            allocator: 0,
            len: 0,
            cap: 0,
            data: ptr::null_mut(),
            owns: true,
        })
    }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN11btUnionFindC2Ev")]
unsafe extern "C" fn construct_base(out: *mut Union) {
    unsafe { construct(out) }
}


#[cfg(any(test, not(feature = "game")))]
unsafe extern "C" fn clear(tree: *mut Union) {
    unsafe {
        if (*tree).owns {
            release((*tree).data.cast())
        }
        construct(tree)
    }
}

#[cfg(any(test, not(feature = "game")))]
#[cfg_attr(not(feature = "game"), unsafe(export_name = "_ZN11btUnionFindD1Ev"))]
unsafe extern "C" fn destroy(u: *mut Union) {
    unsafe { clear(u) }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN11btUnionFindD2Ev")]
unsafe extern "C" fn destroy_base(u: *mut Union) {
    unsafe { clear(u) }
}

#[cfg(any(test, not(feature = "game")))]
#[cfg_attr(not(feature = "game"), unsafe(export_name = "_ZN11btUnionFind8allocateEi"))]
unsafe extern "C" fn resize(tree: &mut Union, n: i32) {
    assert!(n >= 0);
    unsafe {
        if n > tree.cap {
            let next = allocate(n as usize * size_of::<Element>(), 16).cast::<Element>();
            if next.is_null() {
                std::process::abort()
            }
            if tree.len > 0 {
                ptr::copy_nonoverlapping(tree.data, next, tree.len as usize)
            }
            if tree.owns {
                release(tree.data.cast())
            }
            tree.data = next;
            tree.cap = n;
            tree.owns = true;
        }
        if n > tree.len {
            tree.data
                .add(tree.len as usize)
                .write_bytes(0, (n - tree.len) as usize)
        }
        tree.len = n;
    }
}

#[cfg(any(test, not(feature = "game")))]
#[cfg_attr(not(feature = "game"), unsafe(export_name = "_ZN11btUnionFind5resetEi"))]
unsafe extern "C" fn reset(tree: &mut Union, n: i32) {
    unsafe {
        resize(tree, n);
        lich_bt_union_reset(tree.data, n as usize)
    }
}

#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN11btUnionFind11sortIslandsEv")]
unsafe extern "C" fn sort(tree: &mut Union) {
    unsafe { lich_bt_sort_islands(tree.data, tree.len as usize) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn alignment_and_guard_word() {
        unsafe {
            for align in [1, 2, 4, 8, 16, 32, 64, 128, 1024] {
                for bytes in [0, 1, 7, 32, 255, 4096] {
                    let p = allocate(bytes, align);
                    assert!(!p.is_null());
                    assert_eq!(p.align_offset(align as usize), 0);
                    p.write_bytes(0xab, bytes);
                    release(p);
                }
            }
            assert!(allocate(usize::MAX, 16).is_null());
            release(ptr::null_mut());
        }
    }

    #[test]
    fn shrink_retains_and_growth_copies() {
        unsafe {
            let mut u = std::mem::MaybeUninit::uninit();
            construct(u.as_mut_ptr());
            let mut tree = u.assume_init();
            reset(&mut tree, 4);
            let saved = tree.data;
            let element = tree.data.add(1).read();
            resize(&mut tree, 2);
            assert_eq!(tree.data, saved);
            resize(&mut tree, 8);
            assert_eq!(tree.data.add(1).read(), element);
            assert_eq!(tree.data.add(2).cast::<i32>().read(), 0);
            clear(&mut tree);
            assert!(tree.data.is_null());
            destroy(&mut tree);
        }
    }
}
