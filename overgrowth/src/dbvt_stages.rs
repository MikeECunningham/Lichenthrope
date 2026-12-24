// Altered Rust port of Bullet 2.89 btDbvtBroadphase.cpp.
// Copyright Nathanael Presson et al., see ../BULLET-LICENSE.txt.
//! The broadphase has two dynamic lists and one fixed list. Each proxy
//! occurs in exactly one list and belongs to exactly one tree between calls.
//! A leaf can be larger than its proxy. On migration to the fixed tree,
//! restore the last unexpanded box rather than copying that leaf's volume.
use super::{Axis, Link, Opaque, Volume};
use std::{
    mem::{MaybeUninit, offset_of},
    ptr,
};

const FIXED: i32 = 2;
pub(super) type Item = *mut Proxy;
#[repr(C)]
pub(crate) struct Proxy {
    pub(super) client: Opaque,
    pub(crate) group: i32,
    pub(crate) mask: i32,
    pub(crate) uid: i32,
    pub(crate) bounds: Volume,
    pub(crate) leaf: Link,
    pub(crate) links: [Item; 2],
    pub(crate) stage: i32,
}

#[repr(C)]
pub(super) struct Stages {
    pub(super) world: Opaque,
    pub(super) roots: *mut Item,
    pub(super) insert: extern "C" fn(Opaque, i32, &Volume, Item) -> Link,
    pub(super) remove: extern "C" fn(Opaque, i32, Link),
    pub(super) query: extern "C" fn(Opaque, i32, &Volume, Item),
}

const _: () = {
    assert!(size_of::<Proxy>() == 88 && offset_of!(Proxy, bounds) == 20);
    assert!(
        offset_of!(Proxy, leaf) == 56
            && offset_of!(Proxy, links) == 64
            && offset_of!(Proxy, stage) == 80
    );
    assert!(size_of::<Stages>() == 40);
};

// SAFETY: proxies and all three roots live in the native broadphase. Its
// caller has exclusive access for list updates. No borrow of a proxy or
// any list link survives a call to a tree allocator or query callback.
unsafe fn prepend(roots: *mut Item, item: Item, stage: i32) {
    unsafe {
        let head = roots.add(stage as usize);
        let previous = *head;
        (*item).links = [ptr::null_mut(), previous];
        if !previous.is_null() {
            (*previous).links[0] = item;
        }
        *head = item;
    }
}

unsafe fn unlink(roots: *mut Item, item: Item) {
    unsafe {
        let [prev, next] = (*item).links;
        if prev.is_null() {
            *roots.add((*item).stage as usize) = next;
        } else {
            (*prev).links[1] = next;
        }
        if !next.is_null() {
            (*next).links[0] = prev;
        }
    }
}

#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn lich_dbvt_attach(
    s: &Stages,
    item: Item,
    stage: i32,
    uid: i32,
    deferred: bool,
) {
    unsafe {
        let bounds = (*item).bounds;
        (*item).stage = stage;
        (*item).uid = uid;
        (*item).leaf = (s.insert)(s.world, 0, &bounds, item);
        prepend(s.roots, item, stage);
        // New proxies test dynamic then fixed, an update checks the
        // two trees in the reverse order.
        if !deferred {
            (s.query)(s.world, 0, &bounds, item);
            (s.query)(s.world, 1, &bounds, item);
        }
    }
}

#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn lich_dbvt_detach(s: &Stages, item: Item) {
    unsafe {
        (s.remove)(s.world, i32::from((*item).stage == FIXED), (*item).leaf);
        unlink(s.roots, item);
    }
}

#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn lich_dbvt_restage(
    roots: *mut Item,
    item: Item,
    stage: i32,
    bounds: &Volume,
) {
    unsafe {
        unlink(roots, item);
        (*item).bounds = *bounds;
        (*item).stage = stage;
        prepend(roots, item, stage);
    }
}

#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn lich_dbvt_migrate(s: &Stages, stage: i32) -> bool {
    unsafe {
        promote(s.roots, stage, |item| {
            (s.remove)(s.world, 0, (*item).leaf);
            let bounds = (*item).bounds;
            (*item).leaf = (s.insert)(s.world, 1, &bounds, item);
        })
    }
}

// The ABI entry permits different allocators. The game's twin trees
// share storage, but must follow the same proxy and insertion order.
pub(super) unsafe fn promote(roots: *mut Item, stage: i32, mut transfer: impl FnMut(Item)) -> bool {
    unsafe {
        let mut item = *roots.add(stage as usize);
        if item.is_null() {
            return false;
        }
        while !item.is_null() {
            let next = (*item).links[1];
            unlink(roots, item);
            prepend(roots, item, FIXED);
            transfer(item);
            (*item).stage = FIXED;
            item = next;
        }
    }
    true
}

#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn lich_dbvt_union(a: Link, b: Link, out: *mut Volume) {
    let bounds = match (a.is_null(), b.is_null()) {
        (false, false) => unsafe { (*a).bounds.merged((*b).bounds) },
        (false, true) => unsafe { (*a).bounds },
        (true, false) => unsafe { (*b).bounds },
        (true, true) => {
            let zero = Axis {
                v: [0.; 3],
                padding: MaybeUninit::new(0.),
            };
            Volume { lo: zero, hi: zero }
        }
    };
    unsafe { out.write(bounds) };
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn restaging_unlinks_middle_and_migration_reverses_list() {
        let axis = Axis {
            v: [0.; 3],
            padding: MaybeUninit::new(0.),
        };
        let bounds = Volume { lo: axis, hi: axis };
        let mut proxies: [Proxy; 4] = std::array::from_fn(|_| Proxy {
            client: ptr::null_mut(),
            group: 1,
            mask: -1,
            uid: -1,
            bounds,
            leaf: ptr::null_mut(),
            links: [ptr::null_mut(); 2],
            stage: -1,
        });
        let mut roots = [ptr::null_mut(); 3];
        let mut log = Vec::<i32>::new();
        extern "C" fn add(log: Opaque, tree: i32, _: &Volume, p: Item) -> Link {
            unsafe { (*log.cast::<Vec<i32>>()).push(tree * 10 + (*p).uid) }
            p.cast()
        }
        extern "C" fn remove(log: Opaque, tree: i32, p: Link) {
            unsafe { (*log.cast::<Vec<i32>>()).push(-tree * 10 - (*p.cast::<Proxy>()).uid) }
        }
        extern "C" fn query(log: Opaque, tree: i32, _: &Volume, _: Item) {
            unsafe { (*log.cast::<Vec<i32>>()).push(100 + tree) }
        }
        let stages = Stages {
            world: (&raw mut log).cast(),
            roots: roots.as_mut_ptr(),
            insert: add,
            remove,
            query,
        };
        let p = proxies.as_mut_ptr();
        unsafe {
            for i in 0..4 {
                lich_dbvt_attach(&stages, p.add(i), 0, i as i32 + 1, i != 0);
            }
            lich_dbvt_restage(stages.roots, p.add(1), 1, &bounds);
            assert!(lich_dbvt_migrate(&stages, 0));
            assert!(!lich_dbvt_migrate(&stages, 0));
            assert_eq!(roots, [ptr::null_mut(), p.add(1), p]);
            assert_eq!((*p).links[1], p.add(2));
            assert_eq!((*p.add(2)).links, [p, p.add(3)]);
            lich_dbvt_detach(&stages, p.add(2));
            assert_eq!((*p).links[1], p.add(3));
            assert_eq!((*p.add(3)).links[0], p);
        }
        assert_eq!(log, [1, 100, 101, 2, 3, 4, -4, 14, -3, 13, -1, 11, -13]);
    }
}
