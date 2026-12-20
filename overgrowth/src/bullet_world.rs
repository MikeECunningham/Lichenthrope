// Bullet 2.89, copyright Erwin Coumans and contributors. Altered Rust port
// for Lichenthrope, zlib license in ../BULLET-LICENSE.txt.
//! btDiscreteDynamicsWorld and its parallel counterpart share this stepper.
//! Call existing virtual hooks synchronously. In particular, a pre-tick
//! callback can change the body list, gravity and solver configuration.

use std::{
    ffi::c_void,
    sync::atomic::{AtomicI32, Ordering},
};

#[path = "discrete.rs"]
pub(super) mod api;

type World = *mut c_void;
type Hook = extern "C" fn(World, f32);

#[repr(C)]
pub struct WorldHooks {
    configure: extern "C" fn(World, f32, f32),
    save_kinematics: Hook,
    apply_gravity: Hook,
    substep: Hook,
    synchronize: Hook,
    clear: Hook,
}

#[derive(Debug, PartialEq)]
struct Plan {
    local: f32,
    fixed: f32,
    duration: f32,
    requested: i32,
    executed: i32,
}

fn plan(mut local: f32, dt: f32, limit: i32, fixed: f32, latency: bool) -> Plan {
    if limit == 0 {
        let requested = i32::from(dt.abs() >= f32::EPSILON);
        return Plan {
            local: if latency { 0.0 } else { dt },
            fixed: 0.0,
            duration: dt,
            requested,
            executed: requested,
        };
    }
    local += dt;
    let mut requested = 0;
    if local >= fixed {
        requested = (local / fixed) as i32;
        // Subtract all requested steps BEFORE clamping. Overdone supplies
        // dt=1, limit=1, fixed=the physics tick, even on a normal frame.
        local -= requested as f32 * fixed;
    }
    Plan {
        local,
        fixed,
        duration: fixed,
        requested,
        executed: requested.min(limit),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_bt_step(
    world: World,
    hooks: &WorldHooks,
    local: f32,
    dt: f32,
    limit: i32,
    fixed: f32,
    latency: bool,
) -> i32 {
    let p = plan(local, dt, limit, fixed, latency);
    (hooks.configure)(world, p.local, p.fixed);
    if p.requested != 0 {
        (hooks.save_kinematics)(world, p.duration * p.executed as f32);
        (hooks.apply_gravity)(world, p.duration);
        for _ in 0..p.executed {
            (hooks.substep)(world, p.duration);
            (hooks.synchronize)(world, p.duration);
        }
    } else {
        (hooks.synchronize)(world, p.duration);
    }
    // Forces are reset even on a graphics-only frame.
    (hooks.clear)(world, p.duration);
    p.requested
}

#[repr(C)]
pub struct SubstepHooks {
    before_tick: Hook,
    predict_motion: Hook,
    set_dispatch: Hook,
    predict_contacts: Hook,
    detect: Hook,
    islands: Hook,
    solve: Hook,
    integrate: Hook,
    actions: Hook,
    update_sleep: Hook,
    after_tick: Hook,
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_bt_substep(world: World, hooks: &SubstepHooks, dt: f32) {
    (hooks.before_tick)(world, dt);
    (hooks.predict_motion)(world, dt);
    (hooks.set_dispatch)(world, dt);
    (hooks.predict_contacts)(world, dt);
    (hooks.detect)(world, dt);
    (hooks.islands)(world, dt);
    (hooks.solve)(world, dt);
    (hooks.integrate)(world, dt);
    (hooks.actions)(world, dt);
    (hooks.update_sleep)(world, dt);
    (hooks.after_tick)(world, dt);
}

// btCollisionObject constants. Bodies can change activation during callbacks.
const ACTIVE: i32 = 1;
const SLEEPING: i32 = 2;
const WANTS_SLEEP: i32 = 3;
const ALWAYS_AWAKE: i32 = 4;
const DISABLED: i32 = 5;
const STATIC: i32 = 1;
const KINEMATIC: i32 = 2;

#[repr(C)]
#[derive(Debug, PartialEq, Eq)]
struct Registration {
    gravity: i32,
    list: i32,
    group: i32,
    mask: i32,
}

#[unsafe(no_mangle)]
extern "C" fn lich_bt_register_body(
    flags: i32,
    rigid: i32,
    shaped: bool,
    custom: bool,
    group: i32,
    mask: i32,
) -> Registration {
    // Kinematics get the static collision filter but must remain in the
    // non-static array for the next motion-state and velocity update.
    let dynamic = flags & (STATIC | KINEMATIC) == 0;
    let (group, mask) = if custom {
        (group, mask)
    } else if dynamic {
        (1, -1)
    } else {
        (2, !2)
    };
    let list = if !shaped {
        0
    } else if flags & STATIC == 0 {
        1
    } else {
        2
    };
    Registration {
        gravity: i32::from(dynamic && rigid & 1 == 0),
        list,
        group,
        mask,
    }
}

#[unsafe(no_mangle)]
pub(super) extern "C" fn lich_bt_set_state(state: &mut i32, next: i32, force: bool) {
    if force || !matches!(*state, ALWAYS_AWAKE | DISABLED) {
        *state = next;
    }
}

#[unsafe(no_mangle)]
pub(super) extern "C" fn lich_bt_wake(state: &mut i32, elapsed: &mut f32, flags: i32, force: bool) {
    if force || flags & (STATIC | KINEMATIC) == 0 {
        // Force permits waking static objects but never overrides their
        // explicit state lock. Only forceActivationState may do that.
        lich_bt_set_state(state, ACTIVE, false);
        *elapsed = 0.;
    }
}

#[repr(C)]
struct IslandLink {
    left: i32,
    right: i32,
    flags: i32,
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_bt_island_links(
    world: World,
    tree: *mut super::islands::Element,
    len: usize,
    contacts: i32,
    constraints: i32,
    read: extern "C" fn(World, bool, i32) -> IslandLink,
) {
    // Union by argument order is observable. A constraint is never allowed
    // to bridge two dynamic islands through a shared fixed platform.
    for (joint, n) in [(false, contacts), (true, constraints)] {
        for i in 0..n {
            let link = read(world, joint, i);
            if link.flags & (STATIC | KINEMATIC) == 0
                && (link.left as usize) < len
                && (link.right as usize) < len
            {
                unsafe { super::islands::lich_bt_unite(tree, len, link.left, link.right) };
            }
        }
    }
}

#[unsafe(no_mangle)]
extern "C" fn lich_bt_ccd_approach(from: &Point, to: &Point, normal: &Point, allowed: f32) -> bool {
    let travel = crate::collision::sub(*to, *from);
    crate::collision::dot(*normal, travel) < -allowed
}

#[unsafe(no_mangle)]
extern "C" fn lich_bt_ccd_mask(group: i32, mask: i32, other_group: i32, other_mask: i32) -> bool {
    group & other_mask != 0 && mask & other_group != 0
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_bt_activation(state: i32, wants_sleep: bool, flags: i32) -> i32 {
    if matches!(state, ALWAYS_AWAKE | DISABLED) {
        return state;
    }
    if !wants_sleep {
        ACTIVE
    } else if flags & (STATIC | KINEMATIC) != 0 {
        SLEEPING
    } else if state == ACTIVE {
        WANTS_SLEEP
    } else {
        state
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_bt_interpolation_time(
    latency: bool,
    fixed: f32,
    local: f32,
    hit: f32,
) -> f32 {
    if latency && fixed != 0.0 {
        local - fixed
    } else {
        local * hit
    }
}

#[repr(C)]
pub struct Body {
    ptr: *mut c_void,
    activation: i32,
    flags: i32,
    rigid_flags: i32,
}

// Called on a serial array or one disjoint slice selected by btParallelFor.
// Fetch each body at the point it would have been visited by the C++ loop.
#[repr(i32)]
#[derive(Clone, Copy)]
pub enum Pass {
    SaveKinematic,
    Gravity,
    Clear,
    SynchronizeAll,
    SynchronizeActive,
    SetGravity,
    Predict,
}

impl Pass {
    fn includes(self, b: &Body) -> bool {
        let active = !matches!(b.activation, SLEEPING | DISABLED);
        match self {
            Self::SaveKinematic => b.activation != SLEEPING && b.flags & KINEMATIC != 0,
            Self::Gravity | Self::SynchronizeActive => active,
            Self::Clear | Self::SynchronizeAll => true,
            Self::SetGravity => active && b.rigid_flags & 1 == 0,
            Self::Predict => b.flags & (STATIC | KINEMATIC) == 0,
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_bt_body_pass(
    context: World,
    count: i32,
    pass: i32,
    dt: f32,
    read: extern "C" fn(World, i32) -> Body,
    visit: extern "C" fn(World, *mut c_void, f32),
) {
    let op = match pass {
        0 => Pass::SaveKinematic,
        1 => Pass::Gravity,
        2 => Pass::Clear,
        3 => Pass::SynchronizeAll,
        4 => Pass::SynchronizeActive,
        5 => Pass::SetGravity,
        6 => Pass::Predict,
        _ => return,
    };
    for i in 0..count {
        let b = read(context, i);
        if !b.ptr.is_null() && op.includes(&b) {
            visit(context, b.ptr, dt);
        }
    }
}

fn lich_bt_ccd_candidate(continuous: bool, threshold_sq: f32, delta: &[f32; 3]) -> bool {
    let [x, y, z] = *delta;
    continuous && threshold_sq != 0.0 && threshold_sq < x * x + y * y + z * z
}

type Point = [f32; 3];
#[repr(C)]
#[derive(Default)]
pub struct Motion {
    origin: Point,
    target: Point,
    threshold_squared: f32,
    continuous: i32,
    convex: i32,
}
#[repr(C)]
#[derive(Default)]
pub struct Impact {
    fraction: f32,
    normal: Point,
}
#[repr(C)]
pub struct CcdHooks {
    begin: extern "C" fn(World, i32) -> i32,
    predict: extern "C" fn(World, f32, &mut Motion),
    sweep: extern "C" fn(World, &mut Impact),
    contact: extern "C" fn(World, &Point, &Point, f32),
    clamp: extern "C" fn(World, f32, f32),
    advance: extern "C" fn(World),
}

fn predictive_contact(origin: Point, travel: Point, hit: Impact) -> (Point, f32) {
    let delta = travel.map(|x| x * hit.fraction);
    let distance = crate::collision::dot(delta, hit.normal.map(|x| -x));
    (std::array::from_fn(|i| origin[i] + delta[i]), distance)
}

// The original diagnostic count is shared by both CCD passes. Workers
// never read it to make a physics decision. Increment without a data race.
#[unsafe(export_name = "gNumClampedCcdMotions")]
static CLAMPED_MOTIONS: AtomicI32 = AtomicI32::new(0);

#[unsafe(no_mangle)]
pub extern "C" fn lich_bt_motion(
    ctx: World,
    hooks: &CcdHooks,
    count: i32,
    dt: f32,
    predictive: bool,
) {
    for i in 0..count {
        if (hooks.begin)(ctx, i) == 0 {
            continue;
        }
        let mut m = Motion::default();
        (hooks.predict)(ctx, dt, &mut m);
        let travel = crate::collision::sub(m.target, m.origin);
        if lich_bt_ccd_candidate(m.continuous != 0, m.threshold_squared, &travel) && m.convex != 0 {
            let mut hit = Impact {
                fraction: 1.,
                ..Impact::default()
            };
            CLAMPED_MOTIONS.fetch_add(1, Ordering::Relaxed);
            (hooks.sweep)(ctx, &mut hit);
            if hit.fraction < 1. {
                if predictive {
                    let (point, distance) = predictive_contact(m.origin, travel, hit);
                    (hooks.contact)(ctx, &m.origin, &point, distance);
                } else {
                    // Reintegrate at the hit fraction. Truncating just the
                    // translation leaves angular motion one step ahead.
                    (hooks.clamp)(ctx, dt * hit.fraction, hit.fraction);
                }
            }
        }
        if !predictive {
            (hooks.advance)(ctx);
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_bt_speculative_restitution(
    normal: &Point,
    impulse: f32,
    restitution: f32,
    out: &mut Point,
) -> i32 {
    if restitution > 0. && impulse != 0. {
        *out = normal.map(|x| -x * impulse * restitution);
        1
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn game_frame_discards_excess_substeps() {
        let dt = 1. / 120.;
        let p = plan(0., 1., 1, dt, true);
        assert_eq!((p.requested, p.executed), (119, 1));
        assert_eq!(p.local, 1. - 119. * dt);
        let p = plan(0.0625, 1., 2, 0.125, true);
        assert_eq!((p.requested, p.executed, p.local), (8, 2, 0.0625));
    }

    #[test]
    fn variable_step_uses_epsilon_and_latency() {
        let p = plan(1., f32::EPSILON / 2., 0, 1., true);
        assert_eq!((p.local, p.fixed, p.requested), (0., 0., 0));
        let p = plan(1., f32::EPSILON, 0, 1., false);
        assert_eq!((p.local, p.fixed, p.requested), (f32::EPSILON, 0., 1));
        assert_eq!(
            lich_bt_interpolation_time(true, 0.125, 0.0625, 0.25),
            -0.0625
        );
        assert_eq!(lich_bt_interpolation_time(true, 0., 0.125, 0.25), 0.03125);
    }

    #[test]
    fn no_step_still_synchronizes_and_clears() {
        type Events = Vec<char>;
        fn event(w: World, e: char) {
            // SAFETY: all hooks in this test get the same live, private vector.
            unsafe { (*w.cast::<Events>()).push(e) };
        }
        extern "C" fn configure(w: World, _: f32, _: f32) {
            event(w, 'c');
        }
        extern "C" fn save(w: World, _: f32) {
            event(w, 'k');
        }
        extern "C" fn gravity(w: World, _: f32) {
            event(w, 'g');
        }
        extern "C" fn step(w: World, _: f32) {
            event(w, 's');
        }
        extern "C" fn sync(w: World, _: f32) {
            event(w, 'y');
        }
        extern "C" fn clear(w: World, _: f32) {
            event(w, 'x');
        }
        let hooks = WorldHooks {
            configure,
            save_kinematics: save,
            apply_gravity: gravity,
            substep: step,
            synchronize: sync,
            clear,
        };
        let mut events = Events::new();
        let w = std::ptr::from_mut(&mut events).cast();
        assert_eq!(lich_bt_step(w, &hooks, 0., 0.125, 2, 0.25, true), 0);
        assert_eq!(lich_bt_step(w, &hooks, 0., 1., 2, 0.25, true), 4);
        assert_eq!(events.into_iter().collect::<String>(), "cyxckgsysyx");
    }

    #[test]
    fn deactivation_and_body_passes_preserve_exceptions() {
        assert_eq!(lich_bt_activation(ACTIVE, true, 0), WANTS_SLEEP);
        assert_eq!(lich_bt_activation(ACTIVE, true, KINEMATIC), SLEEPING);
        assert_eq!(lich_bt_activation(ALWAYS_AWAKE, true, STATIC), ALWAYS_AWAKE);
        assert_eq!(lich_bt_activation(DISABLED, false, 0), DISABLED);
        let mut b = Body {
            ptr: std::ptr::null_mut(),
            activation: SLEEPING,
            flags: KINEMATIC,
            rigid_flags: 0,
        };
        assert!(Pass::Clear.includes(&b) && !Pass::SaveKinematic.includes(&b));
        b.activation = ACTIVE;
        b.rigid_flags = 1;
        assert!(Pass::SaveKinematic.includes(&b) && !Pass::Predict.includes(&b));
        assert!(Pass::Gravity.includes(&b) && !Pass::SetGravity.includes(&b));
    }

    #[test]
    fn registration_distinguishes_kinematics_and_custom_filters() {
        let plan = |flags| lich_bt_register_body(flags, 0, true, false, 0, 0);
        assert_eq!(
            plan(0),
            Registration {
                gravity: 1,
                list: 1,
                group: 1,
                mask: -1
            }
        );
        assert_eq!(
            plan(STATIC),
            Registration {
                gravity: 0,
                list: 2,
                group: 2,
                mask: -3
            }
        );
        assert_eq!(
            plan(KINEMATIC),
            Registration {
                gravity: 0,
                list: 1,
                group: 2,
                mask: -3
            }
        );
        assert_eq!(
            lich_bt_register_body(0, 1, true, true, 4, 7),
            Registration {
                gravity: 0,
                list: 1,
                group: 4,
                mask: 7
            }
        );
        assert_eq!(lich_bt_register_body(0, 0, false, false, 0, 0).list, 0);
    }

    #[test]
    fn forced_wake_respects_explicit_locks_and_resets_the_timer() {
        let (mut state, mut elapsed) = (DISABLED, 4.);
        lich_bt_wake(&mut state, &mut elapsed, STATIC, false);
        assert_eq!((state, elapsed), (DISABLED, 4.));
        lich_bt_wake(&mut state, &mut elapsed, STATIC, true);
        assert_eq!((state, elapsed), (DISABLED, 0.));
        lich_bt_set_state(&mut state, SLEEPING, false);
        assert_eq!(state, DISABLED);
        lich_bt_set_state(&mut state, SLEEPING, true);
        lich_bt_wake(&mut state, &mut elapsed, KINEMATIC, false);
        assert_eq!(state, SLEEPING);
        lich_bt_wake(&mut state, &mut elapsed, 0, false);
        assert_eq!(state, ACTIVE);
    }

    #[test]
    fn approaching_sweep_requires_both_filters_and_more_than_the_allowed_depth() {
        assert!(lich_bt_ccd_mask(1, 6, 4, 3));
        assert!(!lich_bt_ccd_mask(1, 2, 4, 3));
        assert!(!lich_bt_ccd_mask(1, 6, 4, 2));
        let from = [0.; 3];
        let hit = [0., -0.25, 0.];
        let up = [0., 1., 0.];
        assert!(lich_bt_ccd_approach(&from, &hit, &up, 0.2));
        assert!(!lich_bt_ccd_approach(&from, &hit, &up, 0.25));
        assert!(!lich_bt_ccd_approach(&hit, &from, &up, 0.0));
    }

    #[test]
    fn ccd_is_opt_in_and_strict() {
        let v = [3., 0., 4.];
        assert!(!lich_bt_ccd_candidate(true, 0., &v));
        assert!(!lich_bt_ccd_candidate(true, 25., &v));
        assert!(!lich_bt_ccd_candidate(false, 24., &v));
        assert!(lich_bt_ccd_candidate(true, 24., &v));
    }

    #[test]
    fn predictive_distance_is_normal_projection_not_path_length() {
        let impact = Impact {
            fraction: 0.25,
            normal: [0., 1., 0.],
        };
        let (point, distance) = predictive_contact([1., 3., -1.], [12., -8., 0.], impact);
        assert_eq!(point, [4., 1., -1.]);
        assert_eq!(distance, 2.);
        let mut out = [0.; 3];
        assert_eq!(
            lich_bt_speculative_restitution(&[0., 1., 0.], 4., 0., &mut out),
            0
        );
        assert_eq!(
            lich_bt_speculative_restitution(&[0., 1., 0.], 4., 0.25, &mut out),
            1
        );
        assert_eq!(out, [0., -1., 0.]);
    }
}

// A sweep reads other bodies' transforms and can append a shared manifold.
// Preserve the exact serial traversal through the final possible sweep. The
// remaining integrations only touch their own bodies, so can run together.
#[unsafe(no_mangle)]
extern "C" fn lich_bt_motion_prefix(
    bodies: World,
    count: i32,
    continuous: bool,
    may_sweep: extern "C" fn(World, i32) -> bool,
) -> i32 {
    if !continuous {
        return 0;
    }
    (0..count)
        .rev()
        .find(|&i| may_sweep(bodies, i))
        .map_or(0, |i| i + 1)
}

// Partition by input range, never by current worker count or scheduling.
// Workers own disjoint output slots and must join before returning.
#[unsafe(no_mangle)]
pub(super) extern "C" fn lich_bt_parallel_sum(
    body: *const c_void,
    begin: i32,
    end: i32,
    grain: i32,
    evaluate: extern "C" fn(*const c_void, i32, i32, i32, i32, *mut f32),
) -> f32 {
    let len = end.saturating_sub(begin);
    if len <= 0 {
        return 0.;
    }
    let width = grain.max(1);
    let count = 1 + (len - 1) / width;
    let mut parts = vec![0_f32; count as usize];
    evaluate(body, begin, end, width, count, parts.as_mut_ptr());
    parts.into_iter().fold(0., |sum, x| sum + x)
}

#[cfg(test)]
mod scheduling_tests {
    use super::*;
    #[test]
    fn order_the_prefix_only_when_sweeps_can_read_other_transforms() {
        extern "C" fn sweep(_: World, i: i32) -> bool {
            i == 2 || i == 9
        }
        let bodies = std::ptr::null_mut();
        assert_eq!(lich_bt_motion_prefix(bodies, 63, false, sweep), 0);
        assert_eq!(lich_bt_motion_prefix(bodies, 63, true, sweep), 10);
        assert_eq!(lich_bt_motion_prefix(bodies, 8, true, sweep), 3);
        assert_eq!(lich_bt_motion_prefix(bodies, 2, true, sweep), 0);
    }
    #[test]
    fn partial_sum_uses_logical_order_despite_reversed_work() {
        extern "C" fn evaluate(_: *const c_void, _: i32, _: i32, _: i32, n: i32, dst: *mut f32) {
            for i in (0..n as usize).rev() {
                unsafe {
                    dst.add(i).write([1e20, -1e20, 1.][i]);
                }
            }
        }
        assert_eq!(
            lich_bt_parallel_sum(std::ptr::null(), 8, 21, 5, evaluate),
            1.
        );
        assert_eq!(
            lich_bt_parallel_sum(std::ptr::null(), 0, 3, 0, evaluate),
            1.
        );
        assert_eq!(
            lich_bt_parallel_sum(std::ptr::null(), 5, 5, 2, evaluate),
            0.
        );
    }
}
