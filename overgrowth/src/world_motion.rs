// Altered Bullet 2.89 predictive contacts and motion clamping.
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
use super::super::super::{
    bullet_threads, collision_world::query::ConvexHit, pair_cache::Proxy, shapes,
};
use super::*;
struct Travel {
    world: W,
    bodies: *mut B,
    body: B,
    target: Transform,
    other: Obj,
    normal: Point,
}
extern "C" fn begin(ctx: Raw, i: i32) -> i32 {
    unsafe {
        let c = ctx.cast::<Travel>();
        let b = *(*c).bodies.add(i as usize);
        (*c).body = b;
        (*b).co.hit = 1.;
        (!matches!((*b).co.activation, 2 | 5) && (*b).co.flags & 3 == 0) as i32
    }
}
extern "C" fn predict(ctx: Raw, dt: f32, out: &mut Motion) {
    unsafe {
        let c = ctx.cast::<Travel>();
        let b = (*c).body;
        rigid::predict(b, dt, &raw mut (*c).target);
        let shape = (*b).co.shape;
        let t = (*b).co.motion_limit;
        *out = Motion {
            origin: (*b).co.world.origin.xyz,
            target: (*c).target.origin.xyz,
            threshold_squared: t * t,
            continuous: (*(*c).world).scene.info.continuous as i32,
            convex: (!shape.is_null() && read::<i32>(shape, 8) < 20) as i32,
        }
    }
}
#[repr(C)]
struct Filter {
    table: *const (),
    limit: f32,
    group: i32,
    mask: i32,
    travel: *mut Travel,
}
static FILTER: Pointers<4> = Pointers([
    noop as *const (),
    noop as *const (),
    accept as *const (),
    closest as *const (),
]);
unsafe extern "C" fn accept(f: &Filter, p: *const Proxy) -> bool {
    unsafe {
        let c = &*f.travel;
        let other = (*p).client;
        if other == c.body.cast() || !lich_bt_ccd_mask(f.group, f.mask, (*p).group, (*p).mask) {
            return false;
        }
        let d = (*c.world).scene.dispatcher;
        type Needs = extern "C" fn(Raw, Raw, Raw) -> bool;
        method::<Needs>(d, 6)(d, c.body.cast(), other)
            && method::<Needs>(d, 7)(d, c.body.cast(), other)
    }
}
unsafe extern "C" fn closest(f: &mut Filter, r: &ConvexHit, _world: bool) -> f32 {
    unsafe {
        let c = &mut *f.travel;
        if r.body == c.body.cast() || (*r.body).flags & 4 != 0 {
            return 1.;
        }
        let allowed = (*c.world).scene.info.penetration;
        if !lich_bt_ccd_approach(
            &(*c.body).co.world.origin.xyz,
            &c.target.origin.xyz,
            &r.normal.0,
            allowed,
        ) {
            return 1.;
        }
        f.limit = r.fraction;
        c.normal = r.normal.0;
        c.other = r.body;
        f.limit
    }
}
extern "C" fn sweep(ctx: Raw, hit: &mut Impact) {
    unsafe {
        let c = ctx.cast::<Travel>();
        let b = (*c).body;
        let p = (*b).co.proxy.cast::<Proxy>();
        let mut f = Filter {
            table: FILTER.0.as_ptr().cast(),
            limit: 1.,
            group: (*p).group,
            mask: (*p).mask,
            travel: c,
        };
        let mut sphere = MaybeUninit::<[u64; 16]>::uninit();
        shapes::api::sphere_shape(sphere.as_mut_ptr().cast(), (*b).co.radius);
        let target = Transform {
            basis: (*b).co.world.basis,
            origin: (*c).target.origin,
        };
        collision::query::sweep(
            (*c).world.cast(),
            sphere.as_ptr().cast(),
            &*(&raw const (*b).co.world).cast(),
            &*(&raw const target).cast(),
            (&raw mut f).cast(),
            0.,
        );
        if f.limit < 1. {
            hit.fraction = f.limit;
            hit.normal = (*c).normal
        }
    }
}
extern "C" fn contact(ctx: Raw, a: &Point, b: &Point, distance: f32) {
    unsafe {
        let c = ctx.cast::<Travel>();
        let w = (*c).world;
        let d = (*w).scene.dispatcher;
        let m = method::<extern "C" fn(Raw, B, Obj) -> M>(d, 3)(d, (*c).body, (*c).other);
        bullet_threads::lock(&(*w).lock);
        (*w).predicted.push(m);
        bullet_threads::unlock(&(*w).lock);
        let mut local = [0.; 3];
        lich_bt_predictive_local(&(*(*c).other).world, b, &mut local);
        contacts::predictive(m, local, *a, *b, (*c).normal, distance);
    }
}
extern "C" fn clamp(ctx: Raw, dt: f32, fraction: f32) {
    unsafe {
        let c = ctx.cast::<Travel>();
        let b = (*c).body;
        (*b).co.hit = fraction;
        rigid::predict(b, dt, &raw mut (*c).target);
        (*b).co.hit = 0.
    }
}
extern "C" fn advance(ctx: Raw) {
    unsafe {
        let c = ctx.cast::<Travel>();
        rigid::proceed((*c).body, &raw const (*c).target)
    }
}
static MOTION: CcdHooks = CcdHooks {
    begin,
    predict,
    sweep,
    contact,
    clamp,
    advance,
};
fn run(w: W, bodies: *mut B, n: i32, dt: f32, predictive: bool) {
    let mut t = Travel {
        world: w,
        bodies,
        body: null_mut(),
        target: bodies::INITIAL,
        other: null_mut(),
        normal: [0.; 3],
    };
    lich_bt_motion((&raw mut t).cast(), &MOTION, n, dt, predictive)
}
#[unsafe(export_name = "_ZN23btDiscreteDynamicsWorld32createPredictiveContactsInternalEPP11btRigidBodyif")]
pub(super) extern "C" fn predict_range(w: W, bodies: *mut B, n: i32, dt: f32) {
    run(w, bodies, n, dt, true)
}
#[unsafe(export_name = "_ZN23btDiscreteDynamicsWorld27integrateTransformsInternalEPP11btRigidBodyif")]
pub(super) extern "C" fn integrate_range(w: W, bodies: *mut B, n: i32, dt: f32) {
    run(w, bodies, n, dt, false)
}
extern "C" fn retire(d: Raw, m: Raw) {
    unsafe { method::<extern "C" fn(Raw, Raw)>(d, 4)(d, m) }
}
#[unsafe(export_name = "_ZN23btDiscreteDynamicsWorld25releasePredictiveContactsEv")]
pub(super) unsafe extern "C" fn release_contacts(w: W) {
    unsafe {
        lich_bt_retire_contacts(
            (*w).scene.dispatcher,
            (*w).predicted.data.cast(),
            (*w).predicted.len,
            retire,
        );
        (*w).predicted.len = 0
    }
}
#[unsafe(export_name = "_ZN23btDiscreteDynamicsWorld24createPredictiveContactsEf")]
pub(super) unsafe extern "C" fn predict_contacts(w: W, dt: f32) {
    unsafe {
        release_contacts(w);
        predict_range(w, (*w).dynamic.data, (*w).dynamic.len, dt)
    }
}
extern "C" fn bounce_pair(ctx: Raw, i: i32, out: &mut [ImpulseBody; 2]) -> Raw {
    unsafe {
        let w = ctx.cast::<Discrete>();
        let m = *(*w).predicted.data.add(i as usize);
        *out = (*m).bodies.map(|obj| {
            let b = obj.cast::<Rigid>();
            if (*obj.cast::<State>()).kind & 2 == 0 {
                return ImpulseBody::default();
            }
            ImpulseBody {
                mass: (*b).inv_mass,
                origin: &raw const (*b).co.world.origin.xyz,
                tensor: &raw const (*b).tensor,
                linear_factor: &raw const (*b).factor.xyz,
                angular_factor: &raw const (*b).ang_factor.xyz,
                linear: &raw mut (*b).linear.xyz,
                angular: &raw mut (*b).angular.xyz,
            }
        });
        m.cast()
    }
}
extern "C" fn bounce_point(m: Raw, i: i32, out: &mut Contact) -> bool {
    unsafe {
        let m = m.cast::<Manifold>();
        if i >= (*m).count {
            return false;
        }
        let p = (*m).points[i as usize].as_ptr().cast::<u8>();
        let [a, b] = (*m).bodies;
        *out = Contact {
            normal: p.add(64).cast(),
            positions: [p.add(48).cast(), p.add(32).cast()],
            applied: read(p.cast(), 132),
            restitution: contacts::combined_restitution(&*a.cast(), &*b.cast()),
        };
        true
    }
}
#[unsafe(export_name = "_ZN23btDiscreteDynamicsWorld19integrateTransformsEf")]
pub(super) unsafe extern "C" fn integrate(w: W, dt: f32) {
    unsafe {
        integrate_range(w, (*w).dynamic.data, (*w).dynamic.len, dt);
        if (*w).restitution {
            lich_bt_restitute(w.cast(), (*w).predicted.len, bounce_pair, bounce_point)
        }
    }
}
