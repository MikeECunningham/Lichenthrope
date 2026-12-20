// Altered Rust port of Bullet 2.89 btVoronoiSimplexSolver.
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
use super::*;
#[repr(C)]
struct Cached {
    closest: MaybeUninit<V>,
    used: u16,
    weights: [f32; 4],
    degenerate: MaybeUninit<bool>,
}
impl Cached {
    fn reset(&mut self) {
        self.used = 0;
        self.weights = [0.; 4];
        self.degenerate.write(false);
    }
    fn store(&mut self, result: Projection) {
        self.used = u16::from(result.used);
        if result.has_point {
            self.closest.write(result.point);
        }
        if result.has_weights {
            self.weights = result.weights;
        }
        if result.degenerate {
            self.degenerate.write(true);
        }
    }
}
#[repr(C)]
pub(crate) struct Solver {
    state: State,
    last: V,
    threshold: f32,
    valid: bool,
    projection: Cached,
    dirty: bool,
}
const _: () = {
    assert!(size_of::<Cached>() == 40 && offset_of!(Cached, weights) == 20);
    assert!(size_of::<Solver>() == 360 && offset_of!(Solver, projection) == 316);
};
#[unsafe(export_name = "_ZN22btVoronoiSimplexSolver12removeVertexEi")]
extern "C" fn remove(s: &mut Solver, index: i32) {
    s.state.remove(index as usize)
}
#[unsafe(export_name = "_ZN22btVoronoiSimplexSolver14backup_closestER9btVector3")]
unsafe extern "C" fn backup(s: *const Solver, out: *mut MaybeUninit<V>) {
    unsafe { out.write((*s).state.cached_delta) }
}
#[unsafe(export_name = "_ZN22btVoronoiSimplexSolver14compute_pointsER9btVector3S1_")]
pub(crate) unsafe extern "C" fn points(
    s: *mut Solver,
    p: *mut MaybeUninit<V>,
    q: *mut MaybeUninit<V>,
) {
    unsafe {
        update(&mut *s);
        p.write((*s).state.cached_a);
        q.write((*s).state.cached_b)
    }
}
#[unsafe(export_name = "_ZN22btVoronoiSimplexSolver14reduceVerticesERK15btUsageBitfield")]
unsafe extern "C" fn reduce(s: *mut Solver, mask: *const u8) {
    unsafe {
        let m = *mask;
        (*s).state.reduce(m)
    }
}
#[unsafe(export_name = "_ZN22btVoronoiSimplexSolver19pointOutsideOfPlaneERK9btVector3S2_S2_S2_S2_")]
extern "C" fn outside(_s: *mut Solver, p: &V, a: &V, b: &V, c: &V, d: &V) -> i32 {
    lich_simplex_outside(p, a, b, c, d)
}
#[unsafe(export_name = "_ZN22btVoronoiSimplexSolver22closestPtPointTriangleERK9btVector3S2_S2_S2_R25btSubSimplexClosestResult")]
unsafe extern "C" fn triangle(
    _s: *mut Solver,
    p: *const V,
    a: *const V,
    b: *const V,
    c: *const V,
    out: *mut Cached,
) -> bool {
    unsafe {
        let result = Projection::triangle(*p, *a, *b, *c);
        (*out).store(result);
    }
    true
}
#[unsafe(export_name = "_ZN22btVoronoiSimplexSolver25closestPtPointTetrahedronERK9btVector3S2_S2_S2_S2_R25btSubSimplexClosestResult")]
unsafe extern "C" fn tetra(
    _s: *mut Solver,
    p: *const V,
    a: *const V,
    b: *const V,
    c: *const V,
    d: *const V,
    out: *mut Cached,
) -> bool {
    let mut result = Projection::EMPTY;
    unsafe {
        let separate = result.tetrahedron(*p, [*a, *b, *c, *d]);
        (*out).store(result);
        separate
    }
}
#[unsafe(export_name = "_ZN22btVoronoiSimplexSolver28updateClosestVectorAndPointsEv")]
extern "C" fn update(s: &mut Solver) -> bool {
    if s.dirty {
        s.dirty = false;
        let mut projection = Projection::EMPTY;
        s.valid = s.state.update(&mut projection);
        s.projection.reset();
        s.projection.store(projection);
    }
    s.valid
}
#[unsafe(export_name = "_ZN22btVoronoiSimplexSolver5resetEv")]
pub(crate) unsafe extern "C" fn reset(s: *mut Solver) {
    // The C++ constructor initializes only the equal-vertex threshold.
    unsafe {
        (*s).valid = false;
        (*s).state.count = 0;
        (*s).dirty = true;
        (*s).last = V::new(1e18, 1e18, 1e18);
        (*s).projection.reset();
    }
}
#[unsafe(export_name = "_ZN22btVoronoiSimplexSolver7closestER9btVector3")]
pub(crate) unsafe extern "C" fn closest(s: *mut Solver, out: *mut MaybeUninit<V>) -> bool {
    unsafe {
        let valid = update(&mut *s);
        backup(s, out);
        valid
    }
}
#[unsafe(export_name = "_ZN22btVoronoiSimplexSolver9addVertexERK9btVector3S2_S2_")]
pub(crate) unsafe extern "C" fn add(s: *mut Solver, w: *const V, p: *const V, q: *const V) {
    unsafe {
        (*s).last = *w;
        (*s).dirty = true;
        lich_simplex_add(&raw mut (*s).state, w, p, q);
    }
}
#[unsafe(export_name = "_ZN22btVoronoiSimplexSolver9inSimplexERK9btVector3")]
pub(crate) extern "C" fn contains(s: &Solver, v: &V) -> bool {
    // Bullet's support point sets all four lanes before the exact comparison.
    lich_simplex_contains(&s.state, v, s.threshold)
        || (s.last.0 == v.0
            && s.last.1 == v.1
            && s.last.2 == v.2
            && unsafe { s.last.3.assume_init() == v.3.assume_init() })
}
#[unsafe(export_name = "_ZN22btVoronoiSimplexSolver9maxVertexEv")]
extern "C" fn max(s: &Solver) -> f32 {
    lich_simplex_max(&s.state)
}
#[unsafe(export_name = "_ZNK22btVoronoiSimplexSolver10getSimplexEP9btVector3S1_S1_")]
unsafe extern "C" fn get(s: *const Solver, p: *mut V, q: *mut V, w: *mut V) -> i32 {
    unsafe { lich_simplex_copy(&raw const (*s).state, p, q, w) }
}
#[unsafe(export_name = "_ZNK22btVoronoiSimplexSolver12emptySimplexEv")]
extern "C" fn empty(s: &Solver) -> bool {
    s.state.count == 0
}
pub(crate) unsafe fn full(s: *const Solver) -> bool {
    unsafe { (*s).state.count == 4 }
}

pub(crate) fn new_solver() -> Solver {
    // No pointers. Zeroes also give every unpopulated cache slot a defined
    // representation until reset starts the first query.
    let mut s: Solver = unsafe { std::mem::zeroed() };
    s.threshold = 0.0001;
    unsafe { reset(&mut s) };
    s
}
