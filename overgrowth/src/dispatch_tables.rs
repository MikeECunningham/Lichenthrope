// Altered Rust port of Bullet 2.89 btCollisionDispatcher, btCollisionDispatcherMt
// and btDefaultCollisionConfiguration, copyright Erwin Coumans and contributors.
// See ../BULLET-LICENSE.txt.
//! Collision factory registration and allocation. Custom virtual factories
//! and per-world overrides must survive after the initial table build.
//! Keep allocation and recycling under the native allocator's spin lock.
use super::Ptr;
use std::ptr::null_mut;

const TYPES: usize = 36;
const GIMPACT: i32 = 25;
const CONTACT: i32 = 1;

fn index(a: i32, b: i32) -> Option<usize> {
    let (a, b) = (a as usize, b as usize);
    (a < TYPES && b < TYPES).then(|| a * TYPES + b)
}

#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn lich_bt_tables(
    contacts: *mut Ptr,
    closest: *mut Ptr,
    config: Ptr,
    read: extern "C" fn(Ptr, i32, i32, bool) -> Ptr,
) {
    // Overridden configurations can observe the order of both calls.
    for i in 0..TYPES * TYPES {
        let (a, b) = ((i / TYPES) as i32, (i % TYPES) as i32);
        unsafe {
            contacts.add(i).write(read(config, a, b, false));
            closest.add(i).write(read(config, a, b, true));
        }
    }
}
#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn lich_bt_register_factory(
    data: *mut Ptr,
    a: i32,
    b: i32,
    factory: Ptr,
) {
    if let Some(i) = index(a, b) {
        unsafe { data.add(i).write(factory) }
    }
}
#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn lich_bt_lookup(
    contacts: *const Ptr,
    closest: *const Ptr,
    a: i32,
    b: i32,
    query: i32,
) -> Ptr {
    let Some(i) = index(a, b) else {
        return null_mut();
    };
    let table = if query == CONTACT { contacts } else { closest };
    unsafe { table.add(i).read() }
}
#[unsafe(no_mangle)]
pub(in super::super) extern "C" fn lich_bt_gimpact_override(
    dispatcher: Ptr,
    factory: Ptr,
    register: extern "C" fn(Ptr, i32, i32, Ptr),
) {
    // The same pair of GImpact shapes is written twice by design.
    for i in 0..TYPES as i32 {
        register(dispatcher, GIMPACT, i, factory);
    }
    for i in 0..TYPES as i32 {
        register(dispatcher, i, GIMPACT, factory);
    }
}
#[unsafe(no_mangle)]
pub(super) extern "C" fn lich_bt_algorithm_stride(
    convex: i32,
    concave: i32,
    compound: i32,
    both: i32,
    custom: i32,
) -> i32 {
    let largest = convex.max(concave).max(compound).max(both).max(custom);
    // Bullet adds a complete 16 bytes even for exact multiples.
    largest.saturating_add(16) & !15
}

#[repr(C)]
pub(super) struct Pool {
    pub(super) allocator: Ptr,
    pub(super) start: *mut u8,
    pub(super) size: i32,
    pub(super) count: i32,
    pub(super) take: extern "C" fn(Ptr, i32) -> Ptr,
    pub(super) recycle: extern "C" fn(Ptr, Ptr),
    pub(super) heap: extern "C" fn(i32) -> Ptr,
    pub(super) free: extern "C" fn(Ptr),
}
impl Pool {
    fn contains(&self, slot: Ptr) -> bool {
        if slot.is_null() || self.start.is_null() || self.size <= 0 || self.count <= 0 {
            return false;
        }
        // Compare addresses only to pick the deallocator. Use unsigned
        // differences to avoid overflow and pointer arithmetic across heaps.
        let span = self.count as usize * self.size as usize;
        slot.addr().wrapping_sub(self.start.addr()) < span
    }
}
#[unsafe(no_mangle)]
pub(super) extern "C" fn lich_bt_pool_acquire(pool: &Pool, size: i32, allow_heap: bool) -> Ptr {
    // Custom algorithms larger than the configured pool block must not
    // overwrite the next free-list entry in nonasserting builds.
    if size < 0 {
        return null_mut();
    }
    let block = if size <= pool.size {
        (pool.take)(pool.allocator, size)
    } else {
        null_mut()
    };
    if block.is_null() && allow_heap {
        (pool.heap)(size)
    } else {
        block
    }
}
#[unsafe(no_mangle)]
pub(super) extern "C" fn lich_bt_pool_return(pool: &Pool, slot: Ptr) {
    if pool.contains(slot) {
        (pool.recycle)(pool.allocator, slot)
    } else {
        (pool.free)(slot)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn custom_contacts_do_not_override_distance_queries() {
        let mut contacts = [null_mut(); TYPES * TYPES];
        let mut closest = contacts;
        extern "C" fn read(_: Ptr, a: i32, b: i32, distance: bool) -> Ptr {
            std::ptr::without_provenance_mut(1 + index(a, b).unwrap() * 2 + usize::from(distance))
        }
        let (c, d) = (contacts.as_mut_ptr(), closest.as_mut_ptr());
        unsafe {
            lich_bt_tables(c, d, null_mut(), read);
            let override_ = std::ptr::without_provenance_mut(42);
            lich_bt_register_factory(c, 2, 9, override_);
            assert_eq!(lich_bt_lookup(c, d, 2, 9, 1), override_);
            assert_eq!(lich_bt_lookup(c, d, 9, 2, 1), read(null_mut(), 9, 2, false));
            assert_eq!(lich_bt_lookup(c, d, 2, 9, 2), read(null_mut(), 2, 9, true));
            assert!(lich_bt_lookup(c, d, -1, 2, 1).is_null());
            assert!(lich_bt_lookup(c, d, 4, TYPES as i32, 1).is_null());
        }
    }
    #[test]
    fn stride_includes_padding_for_aligned_sizes() {
        assert_eq!(lich_bt_algorithm_stride(32, 96, 64, 48, 0), 112);
        assert_eq!(lich_bt_algorithm_stride(32, 96, 64, 48, 111), 112);
        assert_eq!(lich_bt_algorithm_stride(32, 96, 64, 48, 112), 128);
    }
}
