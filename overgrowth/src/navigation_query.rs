//
// Copyright (c) 2009-2010 Mikko Mononen memon@inside.org
//
// This software is provided 'as-is', without any express or implied
// warranty.  In no event will the authors be held liable for any damages
// arising from the use of this software.
// Permission is granted to anyone to use this software for any purpose,
// including commercial applications, and to alter it and redistribute it
// freely, subject to the following restrictions:
// 1. The origin of this software must not be misrepresented; you must not
//    claim that you wrote the original software. If you use this software
//    in a product, an acknowledgment in the product documentation would be
//    appreciated but is not required.
// 2. Altered source versions must be plainly marked as such, and must not be
//    misrepresented as being the original software.
// 3. This notice may not be removed or altered from any source distribution.
//
//! Altered Rust port of the Detour query operations used by the map
//! inspector. Query state lives in a Rust allocation. A sliced search holds
//! only IDs, points and costs between calls. Geometry is borrowed afresh
//! on each update and stale start/end/parent references stop the operation.
use super::*;
use std::ptr;

#[repr(C)]
pub(crate) struct Filter {
    costs: [f32; 64],
    include: u16,
    exclude: u16,
}
#[derive(Default)]
pub(crate) struct Query {
    mesh: *const mesh::Mesh,
    budget: i32,
    sliced: Option<(Graph, Search)>,
}
#[cfg(lich_client)]
impl Query {
    pub(super) fn detach(&mut self) {
        self.sliced = None;
        self.mesh = ptr::null();
        self.budget = 0;
    }

    pub(super) fn attach(&mut self, mesh: *const mesh::Mesh) {
        self.sliced = None;
        self.mesh = mesh;
        self.budget = 2048;
    }

    pub(super) fn end_search(&mut self) {
        self.sliced = None;
    }
}

#[cfg(lich_client)]
pub(crate) unsafe fn query_capacity(q: crate::Ptr) -> i32 {
    unsafe { q.cast::<Query>().as_ref() }.map_or(0, |q| q.budget)
}

impl Query {
    fn graph(&self, filter: Option<&Filter>) -> Graph {
        let mut g = Graph {
            mesh: self.mesh,
            budget: self.budget,
            include: u16::MAX,
            exclude: 0,
            costs: [1.; 64],
        };
        if let Some(f) = filter {
            g.costs = f.costs;
            g.include = f.include;
            g.exclude = f.exclude;
        }
        g
    }
}
#[cfg(not(lich_client))]
#[unsafe(no_mangle)]
extern "C" fn lich_query_new() -> *mut Query {
    Box::into_raw(Box::new(Query {
        mesh: ptr::null(),
        budget: 0,
        sliced: None,
    }))
}
#[cfg(not(lich_client))]
#[unsafe(no_mangle)]
unsafe extern "C" fn lich_query_delete(q: *mut Query) {
    if !q.is_null() {
        drop(unsafe { Box::from_raw(q) })
    }
}
#[cfg(not(lich_client))]
#[unsafe(no_mangle)]
extern "C" fn lich_query_init(q: &mut Query, mesh: *const mesh::Mesh, budget: i32) -> Status {
    if !(1..=65535).contains(&budget) {
        return FAILURE;
    }
    q.mesh = mesh;
    q.budget = q.budget.max(budget);
    q.sliced = None;
    SUCCESS
}
#[cfg(not(lich_client))]
#[unsafe(no_mangle)]
extern "C" fn lich_query_capacity(q: Option<&Query>) -> i32 {
    q.map_or(0, |q| q.budget)
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) unsafe extern "C" fn lich_query_path(
    q: &Query,
    start_ref: Poly,
    end_ref: Poly,
    start: &V,
    end: &V,
    f: &Filter,
    polys: *mut Poly,
    n: &mut i32,
    limit: i32,
) -> Status {
    *n = 0;
    if polys.is_null() || limit <= 0 {
        return FAILURE;
    }
    let graph = q.graph(Some(f));
    let Some(mut search) = Search::begin(&graph, start_ref, end_ref, *start, *end) else {
        return FAILURE;
    };
    search.advance::<false>(&graph, i32::MAX, &mut 0);
    search.route(
        unsafe { std::slice::from_raw_parts_mut(polys, limit as usize) },
        n,
        false,
    )
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_query_start(
    q: &mut Query,
    start_ref: Poly,
    end_ref: Poly,
    start: &V,
    end: &V,
    f: &Filter,
) -> Status {
    let graph = q.graph(Some(f));
    q.sliced = Search::begin(&graph, start_ref, end_ref, *start, *end).map(|s| (graph, s));
    q.sliced.as_ref().map_or(FAILURE, |(_, s)| s.status)
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_query_advance(
    q: &mut Query,
    limit: i32,
    done: Option<&mut i32>,
) -> Status {
    let Some((graph, search)) = &mut q.sliced else {
        return ABORTED;
    };
    search.advance::<true>(graph, limit, done.unwrap_or(&mut 0))
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) unsafe extern "C" fn lich_query_finish(
    q: &mut Query,
    polys: *mut Poly,
    n: &mut i32,
    limit: i32,
) -> Status {
    *n = 0;
    if polys.is_null() || limit <= 0 {
        return FAILURE;
    }
    let Some((_, search)) = q.sliced.take() else {
        return ABORTED;
    };
    search.route(
        unsafe { std::slice::from_raw_parts_mut(polys, limit as usize) },
        n,
        true,
    )
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) unsafe extern "C" fn lich_query_straight(
    q: &Query,
    start: &V,
    end: &V,
    polys: *const Poly,
    amount: i32,
    points: *mut V,
    flags: *mut u8,
    refs: *mut Poly,
    n: &mut i32,
    limit: i32,
) -> Status {
    *n = 0;
    if !(1..=LIMIT as i32).contains(&amount) || limit <= 0 || points.is_null() || polys.is_null() {
        return FAILURE;
    }
    let mut route = [0; LIMIT];
    unsafe {
        ptr::copy_nonoverlapping(polys, route.as_mut_ptr(), amount as usize);
    }
    let mut path = Path {
        points: [[0.; 3]; LIMIT],
        flags: [0; LIMIT],
        count: 0,
        flag_count: 0,
    };
    let mut entered = [0; LIMIT];
    let result = funnel(
        &q.graph(None),
        start,
        end,
        &route,
        amount,
        Funnel {
            output: &mut path,
            refs: Some(&mut entered),
            capacity: limit.min(LIMIT as i32),
        },
    );
    *n = path.count;
    unsafe {
        ptr::copy_nonoverlapping(path.points.as_ptr(), points, *n as usize);
        if !flags.is_null() {
            ptr::copy_nonoverlapping(path.flags.as_ptr(), flags, *n as usize);
        }
        if !refs.is_null() {
            ptr::copy_nonoverlapping(entered.as_ptr(), refs, *n as usize);
        }
    }
    result
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_query_nearest(
    q: &Query,
    p: &V,
    extent: &V,
    f: &Filter,
    id: &mut Poly,
    nearest: Option<&mut V>,
) -> Status {
    let graph = q.graph(Some(f));
    let result = lich_detour_nearest(&graph, p, extent, id);
    if *id != 0
        && result == SUCCESS
        && let Some(out) = nearest
    {
        return lich_detour_closest(&graph, *id, p, out);
    }
    result
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_query_height(q: &Query, id: Poly, p: &V, height: &mut f32) -> Status {
    lich_detour_height(&q.graph(None), id, p, height)
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) unsafe extern "C" fn lich_query_boundary(
    q: &Query,
    id: Poly,
    p: *const V,
    out: *mut V,
) -> Status {
    let Some(cell) = q.graph(None).cell(id) else {
        return FAILURE;
    };
    unsafe { out.write(cell.boundary(p.read())) }
    SUCCESS
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) unsafe extern "C" fn lich_query_closest(
    q: &Query,
    id: Poly,
    p: *const V,
    out: *mut V,
    over: Option<&mut bool>,
) -> Status {
    let Some(cell) = q.graph(None).cell(id) else {
        return FAILURE;
    };
    let (point, inside) = cell.closest(unsafe { p.read() });
    unsafe { out.write(point) }
    if let Some(hit) = over {
        *hit = inside
    }
    SUCCESS
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_query_endpoints(
    mesh: *const mesh::Mesh,
    previous: Poly,
    id: Poly,
    start: &mut V,
    end: &mut V,
) -> Status {
    if id == 0 {
        return ABORTED;
    }
    let g = Graph {
        mesh,
        budget: 1,
        costs: [1.; 64],
        include: u16::MAX,
        exclude: 0,
    };
    let Some(cell) = g.cell(id) else {
        return FAILURE;
    };
    if cell.kind != 1 {
        return ABORTED;
    }
    let reverse = cell
        .edges()
        .find(|l| l.edge == 0)
        .is_some_and(|l| l.id != previous);
    *start = cell.points[usize::from(reverse)];
    *end = cell.points[usize::from(!reverse)];
    SUCCESS
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) unsafe extern "C" fn lich_query_ray(
    q: &Query,
    from: Poly,
    start: &V,
    end: &V,
    f: &Filter,
    t: &mut f32,
    normal: &mut V,
    polys: *mut Poly,
    n: &mut i32,
    limit: i32,
) -> Status {
    let mut list = [0; LIMIT];
    let mut result = lich_detour_cast(&q.graph(Some(f)), from, start, end, t, normal, &mut list, n);
    if *n > limit.max(0) {
        result |= FULL;
        *n = limit.max(0);
    }
    if !polys.is_null() {
        unsafe { ptr::copy_nonoverlapping(list.as_ptr(), polys, *n as usize) }
    }
    result
}

#[path = "navigation_area.rs"]
pub(crate) mod area;

// dtQueryFilter is an in-place member of the upstream inspector layout.
// Its constructor lives in the game crate alongside other member initializers.
const _: () = assert!(size_of::<Filter>() == 260);
