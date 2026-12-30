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
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN22btVoronoiSimplexSolver12removeVertexEi")]
extern "C" fn remove(s: &mut Solver, index: i32) {
    s.state.remove(index as usize)
}

#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN22btVoronoiSimplexSolver14reduceVerticesERK15btUsageBitfield")]
unsafe extern "C" fn reduce(s: *mut Solver, mask: *const u8) {
    unsafe {
        let m = *mask;
        (*s).state.reduce(m)
    }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN22btVoronoiSimplexSolver19pointOutsideOfPlaneERK9btVector3S2_S2_S2_S2_")]
extern "C" fn outside(_s: *mut Solver, p: &V, a: &V, b: &V, c: &V, d: &V) -> i32 {
    lich_simplex_outside(p, a, b, c, d)
}
#[cfg(not(feature = "game"))]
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
#[cfg(not(feature = "game"))]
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

fn update(s: &mut Solver) -> bool {
    if s.dirty {
        s.dirty = false;
        let mut projection = Projection::EMPTY;
        s.valid = s.state.update(&mut projection);
        s.projection.reset();
        s.projection.store(projection);
    }
    s.valid
}

pub(crate) unsafe fn reset(s: *mut Solver) {
    // The C++ constructor initializes only the equal-vertex threshold.
    unsafe {
        (*s).valid = false;
        (*s).state.count = 0;
        (*s).dirty = true;
        (*s).last = V::new(1e18, 1e18, 1e18);
        // Forming &mut Cached before these writes would require the
        // constructor to have initialized its mask and weights as well.
        (*s).projection.used = 0;
        (*s).projection.weights = [0.; 4];
        (*s).projection.degenerate = MaybeUninit::new(false);
    }
}

fn contains(s: &Solver, v: &V) -> bool {
    // Bullet's support point sets all four lanes before the exact comparison.
    lich_simplex_contains(&s.state, v, s.threshold)
        || (s.last.0 == v.0
            && s.last.1 == v.1
            && s.last.2 == v.2
            && unsafe { s.last.3.assume_init() == v.3.assume_init() })
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN22btVoronoiSimplexSolver9maxVertexEv")]
extern "C" fn max(s: &Solver) -> f32 {
    lich_simplex_max(&s.state)
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZNK22btVoronoiSimplexSolver10getSimplexEP9btVector3S1_S1_")]
unsafe extern "C" fn get(s: *const Solver, p: *mut V, q: *mut V, w: *mut V) -> i32 {
    unsafe { lich_simplex_copy(&raw const (*s).state, p, q, w) }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZNK22btVoronoiSimplexSolver12emptySimplexEv")]
extern "C" fn empty(s: &Solver) -> bool {
    s.state.count == 0
}
/// One incremental search. Only this type may read the cached witness from
/// a freshly reset solver. Every insert projects immediately, so the first
/// point initializes both witnesses before a tetrahedron can retain them.
pub(crate) struct Active<'a>(&'a mut Solver);

fn vector([x, y, z]: [f32; 3]) -> V {
    V::new(x, y, z)
}

impl<'a> Active<'a> {
    /// # Safety
    /// The solver must be exclusively borrowed for 'a and have at least
    /// its equal-vertex threshold initialized, as in Bullet's constructor.
    pub(crate) unsafe fn start(s: *mut Solver) -> Self {
        unsafe {
            reset(s);
            Self(&mut *s)
        }
    }

    #[inline]
    pub(crate) fn contains(&self, w: [f32; 3]) -> bool {
        contains(self.0, &vector(w))
    }

    #[inline]
    pub(crate) fn full(&self) -> bool {
        self.0.state.count == 4
    }

    #[inline]
    pub(crate) fn project(&mut self, w: [f32; 3], a: [f32; 3], b: [f32; 3]) -> Option<[f32; 3]> {
        let s = &mut *self.0;
        s.last = vector(w);
        s.state.push(s.last, vector(a), vector(b));
        s.dirty = true;
        self.closest()
    }

    #[inline]
    pub(crate) fn closest(&mut self) -> Option<[f32; 3]> {
        // Every successful update writes the delta, including penetration.
        update(self.0).then(|| unsafe { self.0.state.cached_delta.assume_init().components() })
    }

    #[inline]
    pub(crate) fn witness(&self) -> Option<[f32; 3]> {
        // An early rejection on the very first support point has no witness.
        let s = &self.0.state;
        (s.count != 0).then(|| unsafe { s.cached_b.assume_init().components() })
    }

    pub(crate) fn solver(&mut self) -> *mut Solver {
        self.0
    }
}

pub(crate) fn new_solver() -> Solver {
    // No pointers. Zeroes also give every unpopulated cache slot a defined
    // representation until reset starts the first query.
    let mut s: Solver = unsafe { std::mem::zeroed() };
    s.threshold = 0.0001;
    unsafe { reset(&mut s) };
    s
}
