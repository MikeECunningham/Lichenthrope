// Altered Rust port of Bullet 2.89 btBoxBoxCollisionAlgorithm.cpp,
// btSphereTriangleCollisionAlgorithm.cpp and btTetrahedronShape.cpp.
// Copyright (c) 2003-2009 Erwin Coumans. SPDX-License-Identifier: Zlib.
// Original notice and redistribution terms in ../BULLET-LICENSE.txt.

//! Lifetime and dispatch for two discrete collision pairs. The dispatcher
//! owns the storage and the existing detector bindings run the contact math.
//! Shared manifolds are refreshed and released by their enclosing algorithm.

use std::ffi::c_void;

type Handle = *mut c_void;
type Body = *const c_void;
type Filter = extern "C" fn(Handle, Body, Body) -> bool;
type Allocate = extern "C" fn(Handle, Body, Body) -> Handle;

#[unsafe(no_mangle)]
pub extern "C" fn lich_pair_acquire(
    shared: Handle,
    dispatcher: Handle,
    a: Body,
    b: Body,
    filter: Option<Filter>,
    allocate: Allocate,
    owned: &mut bool,
) -> Handle {
    // Only a newly allocated box pair calls needsCollision. Both algorithms
    // pass bodies in their original order, even for a swapped triangle.
    *owned = shared.is_null() && filter.is_none_or(|needs| needs(dispatcher, a, b));
    if *owned {
        allocate(dispatcher, a, b)
    } else {
        shared
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_pair_release(
    dispatcher: Handle,
    manifold: Handle,
    owned: bool,
    release: extern "C" fn(Handle, Handle),
) {
    if owned && !manifold.is_null() {
        release(dispatcher, manifold);
    }
}

#[repr(C)]
pub struct DiscretePair {
    pub(super) manifold: Handle,
    pub(super) result: Handle,
    pub(super) bodies: [Body; 2],
    pub(super) debug: Handle,
    pub(super) breaking: f32,
    pub(super) distance: f32,
    pub(super) swapped: bool,
    pub(super) owned: bool,
}

type Detect = extern "C" fn(Body, Body, Handle, Handle, f32, f32, bool);

#[unsafe(no_mangle)]
pub extern "C" fn lich_pair_process(
    pair: &DiscretePair,
    bind: extern "C" fn(Handle, Handle),
    detect: Detect,
    refresh: extern "C" fn(Handle),
) {
    if pair.manifold.is_null() {
        return;
    }
    bind(pair.result, pair.manifold);
    let first = usize::from(pair.swapped);
    // Box pairs pass zeroes for the unused distance parameters. A sphere
    // detector accepts a point within both tolerances combined.
    detect(
        pair.bodies[first],
        pair.bodies[1 - first],
        pair.result,
        pair.debug,
        1.0e18,
        pair.breaking + pair.distance,
        pair.swapped,
    );
    if pair.owned {
        refresh(pair.result);
    }
}

// Keep all four vertex lanes on Bullet's side. Its fourth lane is padding
// on some configurations and an application value on others.
const EDGES: [[i32; 2]; 6] = [[0, 1], [1, 2], [2, 0], [0, 3], [1, 3], [2, 3]];

#[unsafe(no_mangle)]
pub extern "C" fn lich_tetra_edges(vertices: i32) -> i32 {
    match vertices {
        2 => 1,
        3 => 3,
        4 => 6,
        _ => 0,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_tetra_planes(vertices: i32) -> i32 {
    match vertices {
        3 => 2,
        4 => 4,
        _ => 0,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_tetra_edge(vertices: i32, index: i32, edge: &mut [i32; 2]) -> bool {
    // Bullet's segment implementation ignores the requested index.
    let index = if vertices == 2 { 0 } else { index };
    if !(0..lich_tetra_edges(vertices)).contains(&index) {
        return false;
    }
    *edge = EDGES[index as usize];
    true
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_tetra_vertex(vertices: i32, index: i32) -> bool {
    (0..vertices.min(4)).contains(&index)
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_tetra_append(vertices: &mut i32) -> i32 {
    let index = *vertices;
    if !(0..4).contains(&index) {
        return -1;
    }
    *vertices += 1;
    index
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::RefCell, ptr};

    #[derive(Debug, PartialEq)]
    enum Event {
        Filter,
        Allocate,
        Bind,
        Detect(usize, usize, bool, f32, f32),
        Refresh,
        Release,
    }
    thread_local! {
        static TRACE: RefCell<Vec<Event>> = const { RefCell::new(Vec::new()) };
    }
    fn log(event: Event) {
        TRACE.with_borrow_mut(|events| events.push(event));
    }
    fn take() -> Vec<Event> {
        TRACE.with_borrow_mut(std::mem::take)
    }
    extern "C" fn filter(_: Handle, a: Body, b: Body) -> bool {
        log(Event::Filter);
        a != b
    }
    extern "C" fn allocate(dispatcher: Handle, _: Body, _: Body) -> Handle {
        log(Event::Allocate);
        dispatcher
    }
    extern "C" fn release(_: Handle, _: Handle) {
        log(Event::Release);
    }
    extern "C" fn bind(_: Handle, _: Handle) {
        log(Event::Bind);
    }
    extern "C" fn detect(
        a: Body,
        b: Body,
        _: Handle,
        _: Handle,
        max: f32,
        threshold: f32,
        swap: bool,
    ) {
        log(Event::Detect(a.addr(), b.addr(), swap, max, threshold));
    }
    extern "C" fn refresh(_: Handle) {
        log(Event::Refresh);
    }

    #[test]
    fn borrowed_and_filtered_pairs_never_release_dispatcher_storage() {
        let dispatcher = ptr::without_provenance_mut(1);
        let shared = ptr::without_provenance_mut(2);
        let mut owned = true;
        let mut pair = DiscretePair {
            manifold: ptr::null_mut(),
            result: ptr::null_mut(),
            bodies: [ptr::null(), ptr::null()],
            debug: ptr::null_mut(),
            breaking: 0.,
            distance: 0.,
            swapped: false,
            owned: false,
        };
        pair.manifold = lich_pair_acquire(
            shared,
            dispatcher,
            ptr::null(),
            ptr::null(),
            Some(filter),
            allocate,
            &mut owned,
        );
        assert_eq!(pair.manifold, shared);
        assert!(!owned);
        lich_pair_process(&pair, bind, detect, refresh);
        lich_pair_release(dispatcher, pair.manifold, owned, release);
        assert_eq!(take(), [Event::Bind, Event::Detect(0, 0, false, 1e18, 0.)]);

        pair.manifold = lich_pair_acquire(
            ptr::null_mut(),
            dispatcher,
            ptr::null(),
            ptr::null(),
            Some(filter),
            allocate,
            &mut owned,
        );
        assert!(pair.manifold.is_null() && !owned);
        lich_pair_process(&pair, bind, detect, refresh);
        lich_pair_release(dispatcher, pair.manifold, owned, release);
        assert_eq!(take(), [Event::Filter]);
    }

    #[test]
    fn sphere_is_detected_first_and_only_owned_contacts_refresh() {
        let dispatcher = ptr::without_provenance_mut(4);
        let a = ptr::without_provenance(11);
        let b = ptr::without_provenance(12);
        let mut owned = false;
        let manifold = lich_pair_acquire(
            ptr::null_mut(),
            dispatcher,
            a,
            b,
            None,
            allocate,
            &mut owned,
        );
        assert!(owned);
        let pair = DiscretePair {
            manifold,
            result: ptr::null_mut(),
            bodies: [a, b],
            debug: ptr::null_mut(),
            breaking: 0.125,
            distance: 0.0625,
            swapped: true,
            owned,
        };
        lich_pair_process(&pair, bind, detect, refresh);
        lich_pair_release(dispatcher, manifold, owned, release);
        assert_eq!(
            take(),
            [
                Event::Allocate,
                Event::Bind,
                Event::Detect(12, 11, true, 1e18, 0.1875),
                Event::Refresh,
                Event::Release
            ]
        );
    }

    #[test]
    fn simplex_growth_stops_after_four_and_preserves_winding() {
        let mut count = 0;
        for (edges, planes) in [(0, 0), (0, 0), (1, 0), (3, 2), (6, 4)] {
            assert_eq!(lich_tetra_edges(count), edges);
            assert_eq!(lich_tetra_planes(count), planes);
            for (i, expected) in [[0, 1], [1, 2], [2, 0], [0, 3], [1, 3], [2, 3]]
                .into_iter()
                .enumerate()
            {
                let mut actual = [-1; 2];
                if i < edges as usize || count == 2 {
                    assert!(lich_tetra_edge(count, i as i32, &mut actual));
                    assert_eq!(actual, if count == 2 { [0, 1] } else { expected });
                } else {
                    assert!(!lich_tetra_edge(count, i as i32, &mut actual));
                    assert_eq!(actual, [-1; 2]);
                }
            }
            let n = count;
            assert_eq!(lich_tetra_append(&mut count), if n < 4 { n } else { -1 });
        }
        assert_eq!(count, 4);
        assert!(lich_tetra_vertex(count, 3));
        assert!(!lich_tetra_vertex(count, 4));
        assert!(!lich_tetra_vertex(count, -1));
    }
}
