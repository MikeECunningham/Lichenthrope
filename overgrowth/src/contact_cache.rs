// Altered Rust port of Bullet 2.89 btPersistentManifold and btManifoldResult.
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
use super::super::{
    bullet_abi::{self as bt_abi, Object, Pointers, Raw, field, unique},
    dynamics::bodies::State,
};
use super::*;
use lichenthrope_storage::Callback;
use std::ffi::c_char;
type Name = *const c_char;
type Signal = extern "C" fn(&Raw);
type Process = extern "C" fn(*mut Point, Raw, Raw) -> bool;
#[unsafe(export_name = "gContactBreakingThreshold")]
pub(in super::super) static BREAKING: crate::physics::tuning::Float =
    crate::physics::tuning::Float::new(0.02);
#[unsafe(export_name = "gContactCalcArea3Points")]
static THREE: crate::physics::tuning::AtomicBool = crate::physics::tuning::AtomicBool::new(true);
// SAFETY: one nullable C function pointer per SDK symbol. As with numeric
// controls, reference drivers may only change them between steps. The game
// installs the material callback once before the first world runs.
#[unsafe(export_name = "gContactDestroyedCallback")]
static DESTROY: Callback<extern "C" fn(Raw) -> bool> = unsafe { Callback::new(None) };
#[unsafe(export_name = "gContactEndedCallback")]
static END: Callback<Signal> = unsafe { Callback::new(None) };
#[unsafe(export_name = "gContactProcessedCallback")]
static PROCESS: Callback<Process> = unsafe { Callback::new(None) };
#[unsafe(export_name = "gContactStartedCallback")]
static START: Callback<Signal> = unsafe { Callback::new(None) };

#[repr(C)]
pub(in super::super) struct Manifold {
    pub kind: i32,
    pub points: [MaybeUninit<Point>; 4],
    pub bodies: [Raw; 2],
    pub count: i32,
    pub breaking: f32,
    pub processing: f32,
    pub companion: [i32; 2],
    pub index: i32,
}
const _: () =
    assert!(size_of::<Manifold>() == 880 && std::mem::offset_of!(Manifold, bodies) == 840);
impl Manifold {
    pub(in super::super) unsafe fn reset(
        p: *mut Self,
        bodies: [Raw; 2],
        breaking: f32,
        processing: f32,
    ) {
        unsafe {
            p.write_bytes(0, 1);
            (*p).kind = 1025;
            (*p).bodies = bodies;
            (*p).breaking = breaking;
            (*p).processing = processing
        }
    }
    pub(in super::super) unsafe fn clear(p: *mut Self) {
        unsafe {
            let owner = p.cast();
            for i in 0..(*p).count {
                clear(owner, get(owner, i))
            }
            if (*p).count > 0 {
                ended(owner)
            }
            (*p).count = 0
        }
    }
}
extern "C" fn ended(p: Raw) {
    if let Some(call) = END.load() {
        call(&p)
    }
}
extern "C" fn started(p: Raw) {
    if let Some(call) = START.load() {
        call(&p)
    }
}
extern "C" fn processed(p: Raw, pt: *mut Point) {
    unsafe {
        if let Some(call) = PROCESS.load() {
            let [a, b] = (*p.cast::<Manifold>()).bodies;
            call(pt, a, b);
        }
    }
}
unsafe fn cache(owner: Raw) -> Cache {
    let p = owner.cast::<Manifold>();
    unsafe {
        Cache {
            owner,
            entries: (&raw mut (*p).points).cast(),
            count: &raw mut (*p).count,
            threshold: &raw const (*p).breaking,
            clear,
            ended,
            processed,
        }
    }
}
#[unsafe(export_name = "_ZN20btPersistentManifoldC1Ev")]
unsafe extern "C" fn init(p: *mut Manifold) {
    unsafe { Manifold::reset(p, [ptr::null_mut(); 2], 0., 0.) }
}
#[unsafe(export_name = "_ZN20btPersistentManifoldC2Ev")]
unsafe extern "C" fn base(p: *mut Manifold) {
    unsafe { init(p) }
}
#[unsafe(export_name = "_ZN20btPersistentManifold14clearUserCacheER15btManifoldPoint")]
extern "C" fn clear(_p: Raw, pt: *mut Point) {
    unsafe { lich_manifold_destroy(&raw mut (*pt).user, DESTROY.load()) }
}
#[unsafe(export_name = "_ZN20btPersistentManifold16addManifoldPointERK15btManifoldPointb")]
pub(in super::super) unsafe extern "C" fn add(p: Raw, pt: *const Point, _predictive: bool) -> i32 {
    unsafe { lich_manifold_insert(&cache(p), pt, THREE.load(crate::physics::tuning::ORDER)) }
}
#[unsafe(export_name = "_ZN20btPersistentManifold16sortCachedPointsERK15btManifoldPoint")]
unsafe extern "C" fn sort(p: *const Manifold, pt: *const Point) -> i32 {
    unsafe {
        lich_manifold_sort(
            (&raw const (*p).points).cast(),
            pt,
            THREE.load(crate::physics::tuning::ORDER),
        )
    }
}
#[unsafe(export_name = "_ZN20btPersistentManifold20refreshContactPointsERK11btTransformS2_")]
pub(in super::super) unsafe extern "C" fn refresh(
    p: Raw,
    a: *const Transform,
    b: *const Transform,
) {
    unsafe { lich_manifold_refresh(&cache(p), a, b) }
}
#[unsafe(export_name = "_ZNK20btPersistentManifold13getCacheEntryERK15btManifoldPoint")]
extern "C" fn find(p: Raw, pt: *const Point) -> i32 {
    let m = p.cast::<Manifold>();
    unsafe {
        lich_manifold_match(
            (&raw const (*m).points).cast(),
            (*m).count,
            pt,
            (*m).breaking,
        )
    }
}
#[unsafe(export_name = "_ZNK20btPersistentManifold27getContactBreakingThresholdEv")]
extern "C" fn threshold(m: &Manifold) -> f32 {
    m.breaking
}
extern "C" fn get(p: Raw, i: i32) -> *mut Point {
    unsafe { field::<Point>(p, 8).add(i as usize) }
}
extern "C" fn insert(p: Raw, v: *const Point) -> i32 {
    unsafe { add(p, v, false) }
}

// Bullet's file schema is column-oriented. Preserve the padding lane of
// vectors on native precision transfers, including unset feature indices.
#[repr(C)]
struct Data<T> {
    vectors: [[MaybeUninit<[T; 4]>; 4]; 7],
    early: [[T; 4]; 7],
    features: [[MaybeUninit<i32>; 4]; 5],
    late: [[T; 4]; 9],
    lifetime: [i32; 4],
    count: i32,
    companion: [i32; 2],
    index: i32,
    kind: i32,
    breaking: T,
    processing: T,
    pad: i32,
    bodies: [Raw; 2],
}
const _: () = assert!(size_of::<Data<f32>>() == 848 && size_of::<Data<f64>>() == 1568);
#[unsafe(export_name = "_ZNK20btPersistentManifold28calculateSerializeBufferSizeEv")]
extern "C" fn buffer_size(_: Object) -> i32 {
    size_of::<Data<f32>>() as i32
}
#[unsafe(export_name = "_ZNK20btPersistentManifold9serializeEPKS_PvP12btSerializer")]
unsafe extern "C" fn serialize(this: &Manifold, m: &Manifold, out: *mut Data<f32>, s: Raw) -> Name {
    unsafe {
        out.write_bytes(0, 1);
        let d = &mut *out;
        d.bodies = m.bodies.map(|p| unique(s, p));
        d.breaking = m.breaking;
        d.processing = m.processing;
        d.count = m.count;
        d.companion = m.companion;
        d.index = m.index;
        d.kind = m.kind;
        for i in 0..this.count as usize {
            let p = m.points[i].assume_init_ref();
            let vectors = [
                MaybeUninit::new(p.a),
                MaybeUninit::new(p.b),
                p.world_a,
                p.world_b,
                MaybeUninit::new(p.normal),
                p.tangents[0],
                p.tangents[1],
            ];
            for (dst, v) in d.vectors.iter_mut().zip(vectors) {
                dst[i] = std::mem::transmute::<MaybeUninit<V>, MaybeUninit<[f32; 4]>>(v)
            }
            for (dst, v) in d.early.iter_mut().zip([
                p.distance,
                p.impulse,
                p.previous_rhs,
                p.friction,
                p.rolling,
                p.spinning,
                p.restitution,
            ]) {
                dst[i] = v
            }
            for (dst, v) in d.features.iter_mut().zip(p.features) {
                dst[i] = v
            }
            d.features[4][i].write(p.flags);
            for (dst, v) in d.late.iter_mut().zip([
                p.lateral[0],
                p.lateral[1],
                p.motion[0],
                p.motion[1],
                p.stiffness,
                p.stiffness,
                p.damping,
                p.damping,
                p.friction_cfm,
            ]) {
                dst[i] = v
            }
            d.lifetime[i] = p.lifetime
        }
    }
    c"btPersistentManifoldFloatData".as_ptr()
}
unsafe fn restore<T: Copy + Into<f64>>(
    m: &mut Manifold,
    d: &Data<T>,
    decode: impl Fn(MaybeUninit<[T; 4]>) -> MaybeUninit<V>,
) {
    let scalar = |x: T| x.into() as f32;
    m.breaking = scalar(d.breaking);
    m.processing = scalar(d.processing);
    m.count = d.count.clamp(0, 4);
    m.companion = d.companion;
    m.kind = d.kind;
    for i in 0..m.count as usize {
        unsafe {
            // Binding to the world (body pointers, pool index and user
            // callbacks) belongs to the destination, not the stored frame.
            let p = m.points[i].as_mut_ptr();
            let [a, b, world_a, world_b, n, u, v] = d.vectors.map(|col| decode(col[i]));
            let [
                distance,
                impulse,
                previous_rhs,
                friction,
                rolling,
                spinning,
                restitution,
            ] = d.early.map(|col| scalar(col[i]));
            let [l0, l1, m0, m1, stiffness, _, damping, _, friction_cfm] =
                d.late.map(|col| scalar(col[i]));
            p.write(Point {
                a: a.assume_init(),
                b: b.assume_init(),
                world_b,
                world_a,
                normal: n.assume_init(),
                distance,
                friction,
                rolling,
                spinning,
                restitution,
                features: std::array::from_fn(|j| d.features[j][i]),
                user: (*p).user,
                flags: d.features[4][i].assume_init(),
                impulse,
                previous_rhs,
                lateral: [l0, l1],
                motion: [m0, m1],
                stiffness,
                damping,
                friction_cfm,
                lifetime: d.lifetime[i],
                tangents: [u, v],
            })
        }
    }
}
#[unsafe(export_name = "_ZN20btPersistentManifold11deSerializeEPK29btPersistentManifoldFloatData")]
unsafe extern "C" fn floats(m: &mut Manifold, d: &Data<f32>) {
    unsafe {
        restore(m, d, |a| {
            std::mem::transmute::<MaybeUninit<[f32; 4]>, MaybeUninit<V>>(a)
        })
    }
}
#[unsafe(export_name = "_ZN20btPersistentManifold11deSerializeEPK30btPersistentManifoldDoubleData")]
unsafe extern "C" fn doubles(m: &mut Manifold, d: &Data<f64>) {
    unsafe {
        restore(m, d, |a| {
            let [x, y, z, w] = a.assume_init().map(|x| x as f32);
            MaybeUninit::new(V(x, y, z, MaybeUninit::new(w)))
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(in super::super) struct Wrapper {
    pub parent: *const Wrapper,
    pub shape: Object,
    pub body: *const State,
    pub world: *const Transform,
    pub pre_transform: *const Transform,
    pub part: i32,
    pub index: i32,
}
#[repr(C)]
pub(in super::super) struct Output {
    pub table: *const (),
    pub manifold: *mut Manifold,
    pub bodies: [*const Wrapper; 2],
    pub features: [MaybeUninit<i32>; 4],
    pub threshold: f32,
}
const _: () = assert!(size_of::<Output>() == 56 && size_of::<Wrapper>() == 48);
impl Output {
    pub(in super::super) fn new(a: *const Wrapper, b: *const Wrapper) -> Self {
        Self {
            table: VIRTUALS,
            manifold: ptr::null_mut(),
            bodies: [a, b],
            features: [MaybeUninit::new(-1); 4],
            threshold: 0.,
        }
    }
    pub(in super::super) unsafe fn refresh(&self) {
        unsafe {
            let m = self.manifold;
            if (*m).count == 0 {
                return;
            }
            let [a, b] = self.bodies.map(|x| (*x).body);
            let [a, b] = if (*m).bodies[0].cast_const() == a.cast() {
                [a, b]
            } else {
                [b, a]
            };
            refresh(
                m.cast(),
                (&raw const (*a).world).cast(),
                (&raw const (*b).world).cast(),
            )
        }
    }
}
type Combiner = extern "C" fn(&State, &State) -> f32;
#[unsafe(export_name = "gCalculateCombinedContactDampingCallback")]
static DAMPING: Callback<Combiner> = unsafe { Callback::new(Some(damping)) };
#[unsafe(export_name = "gCalculateCombinedContactStiffnessCallback")]
static STIFFNESS_MATERIAL: Callback<Combiner> = unsafe { Callback::new(Some(stiffness)) };
#[unsafe(export_name = "gCalculateCombinedFrictionCallback")]
static FRICTION: Callback<Combiner> = unsafe { Callback::new(Some(friction)) };
#[unsafe(export_name = "gCalculateCombinedRestitutionCallback")]
static RESTITUTION: Callback<Combiner> = unsafe { Callback::new(Some(restitution)) };
#[unsafe(export_name = "gCalculateCombinedRollingFrictionCallback")]
static ROLLING: Callback<Combiner> = unsafe { Callback::new(Some(rolling)) };
#[unsafe(export_name = "gCalculateCombinedSpinningFrictionCallback")]
static SPINNING: Callback<Combiner> = unsafe { Callback::new(Some(spinning)) };
#[inline]
pub(in super::super) fn combined_restitution(a: &State, b: &State) -> f32 {
    RESTITUTION.load().unwrap_or(restitution)(a, b)
}

pub(in super::super) type Added =
    unsafe extern "C" fn(*mut u8, *mut u8, i32, i32, *mut u8, i32, i32) -> bool;
#[unsafe(export_name = "gContactAddedCallback")]
pub(in super::super) static ADDED: Callback<Added> = unsafe { Callback::new(None) };
#[unsafe(export_name = "_ZN16btManifoldResult25calculateCombinedFrictionEPK17btCollisionObjectS2_")]
extern "C" fn friction(a: &State, b: &State) -> f32 {
    lich_contact_friction(a.friction, b.friction)
}
#[unsafe(export_name = "_ZN16btManifoldResult28calculateCombinedRestitutionEPK17btCollisionObjectS2_")]
extern "C" fn restitution(a: &State, b: &State) -> f32 {
    lich_contact_restitution(a.restitution, b.restitution)
}
#[unsafe(export_name = "_ZN16btManifoldResult31calculateCombinedContactDampingEPK17btCollisionObjectS2_")]
extern "C" fn damping(a: &State, b: &State) -> f32 {
    lich_contact_damping(a.contact_damping, b.contact_damping)
}
#[unsafe(export_name = "_ZN16btManifoldResult32calculateCombinedRollingFrictionEPK17btCollisionObjectS2_")]
extern "C" fn rolling(a: &State, b: &State) -> f32 {
    lich_contact_resistance(a.rolling, b.rolling, a.friction, b.friction)
}
#[unsafe(export_name = "_ZN16btManifoldResult33calculateCombinedContactStiffnessEPK17btCollisionObjectS2_")]
extern "C" fn stiffness(a: &State, b: &State) -> f32 {
    lich_contact_stiffness(a.stiffness, b.stiffness)
}
#[unsafe(export_name = "_ZN16btManifoldResult33calculateCombinedSpinningFrictionEPK17btCollisionObjectS2_")]
extern "C" fn spinning(a: &State, b: &State) -> f32 {
    lich_contact_resistance(a.spinning, b.spinning, a.friction, b.friction)
}
#[unsafe(export_name = "_ZN16btManifoldResultC1EPK24btCollisionObjectWrapperS2_")]
unsafe extern "C" fn result(p: *mut Output, a: *const Wrapper, b: *const Wrapper) {
    unsafe { p.write(Output::new(a, b)) }
}
#[unsafe(export_name = "_ZN16btManifoldResultC2EPK24btCollisionObjectWrapperS2_")]
unsafe extern "C" fn result_base(p: *mut Output, a: *const Wrapper, b: *const Wrapper) {
    unsafe { result(p, a, b) }
}
extern "C" fn flags(c: &Contact) -> i32 {
    unsafe {
        let [a, b] = c.bodies.map(|p| (*p.cast::<Wrapper>()).body);
        (*a).flags | (*b).flags
    }
}
extern "C" fn combine(c: &Contact, i: usize) -> f32 {
    unsafe {
        let [a, b] = c.bodies.map(|p| (*p.cast::<Wrapper>()).body);
        let f = match i {
            0 => FRICTION.load().unwrap_or(friction),
            1 => RESTITUTION.load().unwrap_or(restitution),
            2 => ROLLING.load().unwrap_or(rolling),
            3 => SPINNING.load().unwrap_or(spinning),
            4 => DAMPING.load().unwrap_or(damping),
            _ => STIFFNESS_MATERIAL.load().unwrap_or(stiffness),
        };
        f(&*a, &*b)
    }
}
extern "C" fn added(c: &Contact, i: i32, p: *const Point) {
    unsafe {
        if let Some(call) = ADDED.load() {
            let [a, b, x, y] = (*p).features.map(|v| v.assume_init());
            call(
                get(c.manifold, i).cast(),
                c.bodies[c.swapped as usize].cast_mut().cast(),
                a,
                x,
                c.bodies[(!c.swapped) as usize].cast_mut().cast(),
                b,
                y,
            );
        }
    }
}
static API: ResultApi = ResultApi {
    find,
    get,
    insert,
    flags,
    combine,
    added,
    started,
};
#[unsafe(export_name = "_ZN16btManifoldResult15addContactPointERK9btVector3S2_f")]
unsafe extern "C" fn add_point(p: *const Output, n: *const V, q: *const V, d: f32) {
    unsafe {
        let m = (*p).manifold;
        if d > (*m).breaking {
            return;
        }
        let bodies = (*p).bodies;
        let [a, b] = bodies.map(|x| (*x).body);
        let c = Contact {
            manifold: m.cast(),
            bodies: bodies.map(|x| x.cast()),
            features: std::array::from_fn(|i| &raw const (*p).features[i]),
            swapped: (*m).bodies[0].cast_const() != a.cast(),
            first: (*m).count == 0,
        };
        let mut fresh: Point = std::mem::zeroed();
        lich_contact_point(
            &c,
            &API,
            &mut fresh,
            (&raw const (*a).world).cast(),
            (&raw const (*b).world).cast(),
            n,
            q,
            d,
        );
    }
}
extern "C" fn destroy(_: Raw) {}
unsafe extern "C" fn dispose(p: Raw) {
    unsafe { bt_abi::delete(p.cast(), size_of::<Output>()) }
}
pub(in super::super) extern "C" fn id_a(r: &mut Output, part: i32, index: i32) {
    r.features[0].write(part);
    r.features[2].write(index);
}
pub(in super::super) extern "C" fn id_b(r: &mut Output, part: i32, index: i32) {
    r.features[1].write(part);
    r.features[3].write(index);
}
mod base_result {
    use super::*;
    bt_meta!("N36btDiscreteCollisionDetectorInterface6ResultE");
}
bt_class!("16btManifoldResult","N36btDiscreteCollisionDetectorInterface6ResultE";5,[];0=>destroy,1=>dispose,2=>id_a,3=>id_b,4=>add_point);

pub(in super::super) unsafe fn save_single(m: *mut Manifold, s: Raw) {
    unsafe {
        let (chunk, data) = bt_abi::allocate(s, size_of::<Data<f32>>(), 1);
        let name = serialize(&*m, &*m, data.cast(), s);
        bt_abi::finish(s, chunk, name, b"CONT", m.cast())
    }
}
pub(in super::super) fn query_point(
    local: [[f32; 3]; 2],
    world: [[f32; 3]; 2],
    normal: [f32; 3],
    distance: f32,
    ids: [i32; 4],
) -> Point {
    let vec = |[x, y, z]: [f32; 3]| V::new(x, y, z);
    Point {
        a: vec(local[0]),
        b: vec(local[1]),
        world_a: MaybeUninit::new(vec(world[0])),
        world_b: MaybeUninit::new(vec(world[1])),
        normal: vec(normal),
        distance,
        friction: 0.,
        rolling: 0.,
        spinning: 0.,
        restitution: 0.,
        features: ids.map(MaybeUninit::new),
        user: ptr::null_mut(),
        flags: 0,
        impulse: 0.,
        previous_rhs: 0.,
        lateral: [0.; 2],
        motion: [0.; 2],
        stiffness: 0.,
        damping: 0.,
        friction_cfm: 0.,
        lifetime: 0,
        tangents: [MaybeUninit::new(V::new(0., 0., 0.)); 2],
    }
}

pub(in super::super) unsafe fn predictive(
    m: *mut Manifold,
    local: [f32; 3],
    a: [f32; 3],
    b: [f32; 3],
    n: [f32; 3],
    d: f32,
) {
    unsafe {
        let pt = query_point([[0.; 3], local], [a, b], n, d, [-1; 4]);
        let i = add(m.cast(), &pt, true);
        let [a, b] = (*m).bodies;
        let f = FRICTION.load().unwrap_or(friction)(&*a.cast(), &*b.cast());
        (*m).points[i as usize].assume_init_mut().friction = f
    }
}
