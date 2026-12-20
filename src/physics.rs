//! Kinematic character motion in metres/4096 per 120 Hz step.
use crate::{model::*, traits};
use std::collections::BTreeMap;
pub const R: i32 = M / 3;
pub const EYE: V = V::new(0, 3 * M / 2, 0);
const STEP: i32 = M / 3;
const HEIGHT: i32 = 7 * M / 4;
#[derive(Default)]
pub struct Move {
    pub pos: V,
    pub vel: V,
    pub grounded: bool,
    pub face: V,
    pub fall: i32,
    pub jump_fuel: u16,
    pub jump_cut: u16,
    pub jump_held: bool,
    pub motion_remainder: V,
    pub launched: bool,
    pub parkour: Parkour,
}

fn edge(a: i32, b: i32, n: i32) -> i32 {
    a.saturating_add(b.saturating_sub(a).clamp(-n, n))
}
fn overlaps(c: i32, l: i32, h: i32) -> bool {
    c.saturating_add(R) > l && c.saturating_sub(R) < h
}
fn blocked(b: &Block, p: V) -> bool {
    p.y.saturating_add(HEIGHT) > b.min.y
        && p.y.saturating_add(STEP) < b.max.y
        && overlaps(p.x, b.min.x, b.max.x)
        && overlaps(p.z, b.min.z, b.max.z)
}
/// A fresh button edge and a physical wall are both required to kick off.
/// Use a short contact tolerance so fixed-point rounding at a wall is immaterial.
fn wall_normal(arena: &Arena, pos: V) -> Option<V> {
    let mut nearest = None;
    for b in arena.blocks.region(pos, pos, R + M / 16) {
        if pos.y.saturating_add(HEIGHT) <= b.min.y
            || pos.y.saturating_add(STEP) >= b.max.y
            || b.min.x > b.max.x
            || b.min.z > b.max.z
        {
            continue;
        }
        let q = V::new(
            pos.x.clamp(b.min.x, b.max.x),
            pos.y,
            pos.z.clamp(b.min.z, b.max.z),
        );
        let d = pos - q;
        let gap = d.len();
        if gap > 0 && gap <= R + M / 16 {
            let k = (gap, d.x, d.z);
            nearest = Some(nearest.map_or(k, |old| std::cmp::min(k, old)));
        }
    }
    nearest.map(|(_, x, z)| V::new(x, 0, z).unit())
}
/// Stop at the nearest blocking face rather than losing an entire step.
/// Leaving an arbitrary gap would make wall kicks depend on approach speed.
fn slide(arena: &Arena, p: V, dx: i32, along_x: bool) -> i32 {
    let (from, side) = if along_x { (p.x, p.z) } else { (p.z, p.x) };
    let mut next = from.saturating_add(dx);
    if dx == 0 {
        return next;
    }
    for b in arena
        .blocks
        .region(p, p, R.saturating_add(dx.saturating_abs()))
    {
        if p.y.saturating_add(HEIGHT) <= b.min.y || p.y.saturating_add(STEP) >= b.max.y {
            continue;
        }
        let (min, max, low, high) = if along_x {
            (b.min.x, b.max.x, b.min.z, b.max.z)
        } else {
            (b.min.z, b.max.z, b.min.x, b.max.x)
        };
        if !overlaps(side, low, high) {
            continue;
        }
        let near = min.saturating_sub(R);
        let far = max.saturating_add(R);
        if dx > 0 && from <= near {
            next = next.min(near)
        }
        if dx < 0 && from >= far {
            next = next.max(far)
        }
    }
    next
}
/// Small substeps keep the path near the requested diagonal at high speed.
fn walk(arena: &Arena, from: V, mut v: V) -> (V, V, bool, i32) {
    let mut p = from;
    let flat = v.flat();
    let count = (flat.len() / (R / 2) + 1).min(32);
    for i in 0..count {
        let step = flat.scale(i + 1, count) - flat.scale(i, count);
        if v.x != 0 {
            let x = slide(arena, p, step.x, true);
            if x != p.x.saturating_add(step.x) {
                v.x = 0;
            }
            p.x = x;
        }
        if v.z != 0 {
            let z = slide(arena, p, step.z, false);
            if z != p.z.saturating_add(step.z) {
                v.z = 0;
            }
            p.z = z;
        }
    }
    // Inner foot support avoids hanging off the side of a crag.
    let mut step = None;
    let mut ceiling = None;
    for b in arena.blocks.region(p, p, 0) {
        if !b.under(p) {
            continue;
        }
        if b.max.y <= p.y.saturating_add(STEP) && p.y.saturating_add(v.y) <= b.max.y && v.y <= 0 {
            step = Some(step.unwrap_or(i32::MIN).max(b.max.y))
        }
        if v.y > 0
            && b.min.y >= p.y.saturating_add(HEIGHT)
            && b.min.y <= p.y.saturating_add(HEIGHT).saturating_add(v.y)
        {
            ceiling = Some(ceiling.unwrap_or(i32::MAX).min(b.min.y - HEIGHT))
        }
    }
    let mut fall = 0;
    if let Some(y) = step {
        p.y = y;
        fall = ((-v.y - 550).max(0) * 3).min(2000);
        v.y = 0
    } else if let Some(y) = ceiling {
        p.y = y;
        v.y = 0
    } else {
        p.y = p.y.saturating_add(v.y)
    }
    if p.y < arena.void_y {
        fall = i32::MAX
    }
    (p, v, step.is_some(), fall)
}
pub fn facing(a: &Actor, i: Input) -> V {
    let f = V::new(i.aim_x as i32, 0, i.aim_z as i32);
    if f != V::ZERO {
        f.scale(M, 1).unit()
    } else {
        a.facing
    }
}
const RATE: i64 = HZ as i64;
const HALF_SECOND: u16 = (HZ / 2) as u16;
const AIR_DEN: i64 = RATE * RATE * 127;
const VERTICAL_DEN: i64 = RATE * RATE * 10 * 100 * 100;

/// Carry signed fractions with each actor. A global tick phase biases short
/// jumps by launch tick and rounding each acceleration discards air control.
fn integrate(remainder: &mut i32, numer: i64, den: i64) -> i32 {
    let total = numer + i64::from(*remainder);
    *remainder = (total % den) as i32;
    (total / den).clamp(i32::MIN as i64, i32::MAX as i64) as i32
}
fn rate(meters: i64, percent_squared: i64) -> i32 {
    ((meters * percent_squared * i64::from(M) + RATE * 5000) / (RATE * 10000)) as i32
}

// Ledge heights are measured from the feet. The script's leg-sphere origin
// sits one radius above that. Normals always point out of the supporting wall.
const HANG: i32 = 105 * M / 100 + R;
const REGRAB: u16 = (HZ * 3 / 10) as u16;
const LIFT: u16 = 32;
const MANTLE: u16 = LIFT + 18;

fn inward(n: V) -> V {
    n.scale(-1, 1)
}
fn tangent(n: V) -> V {
    V::new(-n.z, 0, n.x)
}
fn component(v: V, axis: V) -> i32 {
    (v.dot(axis) / i64::from(M)).clamp(i32::MIN as i64, i32::MAX as i64) as i32
}
/// Clearance for a body moving between two positions. Mantles use two
/// independent sweeps, first up on the outside, then onto the platform.
fn corridor(arena: &Arena, from: V, to: V) -> bool {
    !arena.blocks.region(from, to, R).any(|b| {
        from.x.min(to.x).saturating_sub(R) < b.max.x
            && from.x.max(to.x).saturating_add(R) > b.min.x
            && from.z.min(to.z).saturating_sub(R) < b.max.z
            && from.z.max(to.z).saturating_add(R) > b.min.z
            && from.y.min(to.y) < b.max.y
            && from.y.max(to.y).saturating_add(HEIGHT) > b.min.y
    })
}
fn ledge_path(arena: &Arena, g: Grip) -> Option<(V, V)> {
    let lip = g.edge + g.normal.scale(R, M);
    let landing = g.edge - g.normal.scale(R + M / 16, M);
    // Require a full standing footprint at the destination. A thin rim or an
    // upper storey directly over the ledge must not give a free teleport.
    let right = tangent(g.normal).scale(R, M);
    let front = g.normal.scale(R, M);
    let supported = |p: V| {
        arena
            .blocks
            .region(p, p, 0)
            .any(|b| b.max.y == landing.y && b.under(p))
    };
    if ![
        landing,
        landing + front + right,
        landing + front - right,
        landing - front + right,
        landing - front - right,
    ]
    .into_iter()
    .all(supported)
    {
        return None;
    }
    let mut hang = lip - V::new(0, HANG, 0);
    if let Some(floor) = arena.floor(lip - V::new(0, STEP, 0)) {
        hang.y = hang.y.max(floor);
    }
    if lip.y.saturating_sub(hang.y) <= STEP
        || !corridor(arena, hang, lip)
        || !corridor(arena, lip, landing)
    {
        return None;
    }
    Some((hang, landing))
}

fn find_grip(arena: &Arena, pos: V, vel: V, direction: V, face: V) -> Option<Grip> {
    if vel.y <= -15 * M / HZ as i32 {
        return None;
    }
    let reach = R + if vel.y <= 0 {
        3 * M / 2
    } else if vel.y < 3 * M / (2 * HZ as i32) {
        5 * M / 2
    } else {
        M
    };
    // Do not interrupt an easy jump that's already about to clear the lip.
    if vel.y > 3 * M / (2 * HZ as i32) {
        return None;
    }
    let mut best = None;
    for b in arena.blocks.region(pos, pos, R + M / 6) {
        let height = b.max.y.saturating_sub(pos.y);
        if !(STEP..=reach).contains(&height) {
            continue;
        }
        let edges = [
            (
                V::new(b.min.x, b.max.y, pos.z),
                V::new(-M, 0, 0),
                pos.z >= b.min.z && pos.z <= b.max.z,
            ),
            (
                V::new(b.max.x, b.max.y, pos.z),
                V::new(M, 0, 0),
                pos.z >= b.min.z && pos.z <= b.max.z,
            ),
            (
                V::new(pos.x, b.max.y, b.min.z),
                V::new(0, 0, -M),
                pos.x >= b.min.x && pos.x <= b.max.x,
            ),
            (
                V::new(pos.x, b.max.y, b.max.z),
                V::new(0, 0, M),
                pos.x >= b.min.x && pos.x <= b.max.x,
            ),
        ];
        for (edge, normal, aligned) in edges {
            if !aligned {
                continue;
            }
            let gap = component(pos - edge, normal);
            if !(R..=R + M / 6).contains(&gap) {
                continue;
            }
            let approach = component(direction, inward(normal));
            if approach < 0 || approach < 16 && component(face, inward(normal)) < M / 3 {
                continue;
            }
            let key = (
                gap,
                -approach,
                height.abs_diff(HANG),
                edge.x,
                edge.y,
                edge.z,
                normal.x,
                normal.z,
            );
            if best.as_ref().is_some_and(|(k, _)| *k <= key) {
                continue;
            }
            let grip = Grip {
                edge,
                normal,
                mantle: 0,
            };
            if let Some((hang, _)) = ledge_path(arena, grip)
                && corridor(arena, pos, hang)
            {
                best = Some((key, grip));
            }
        }
    }
    best.map(|(_, g)| g)
}

fn interpolate(a: V, b: V, t: u16, duration: u16) -> V {
    // Cubic smoothstep with exact endpoints, no floating point.
    let n = i32::from(duration);
    let t = i32::from(t.min(duration));
    a + (b - a).scale(t * t * (3 * n - 2 * t), n * n * n)
}
fn drop_grip(a: &Actor, g: Grip, held: bool) -> Move {
    // Once above the lip, dropping should land on it if feet are supported.
    let over = component(a.pos - g.edge, g.normal) < R;
    let (pos, vel, grounded) = if over {
        (
            g.edge + g.normal.scale(R, M),
            g.normal.scale(rate(1, 10000), M),
            false,
        )
    } else {
        (
            a.pos,
            g.normal.scale(rate(1, 10000), M) - V::new(0, rate(1, 10000), 0),
            false,
        )
    };
    Move {
        pos,
        vel,
        grounded,
        face: inward(g.normal),
        jump_held: held,
        parkour: Parkour {
            regrab: REGRAB,
            wall_spent: true,
            ..Default::default()
        },
        ..Default::default()
    }
}
fn on_ledge(arena: &Arena, a: &Actor, mut g: Grip, i: Input, direction: V, speed: i32) -> Move {
    let held = i.action == Action::Jump;
    let Some((hang, landing)) = ledge_path(arena, g) else {
        return drop_grip(a, g, held);
    };
    if a.stunned > 0 || !matches!(i.action, Action::Idle | Action::Jump) {
        return drop_grip(a, g, held);
    }
    let mut pos = a.pos;
    let mut grounded = false;
    let toward = component(direction, inward(g.normal));
    if g.mantle > 0 || pos == hang && toward > 32 && speed > 0 {
        g.mantle = g.mantle.saturating_add(1);
        let lip = V::new(hang.x, g.edge.y, hang.z);
        pos = if g.mantle <= LIFT {
            interpolate(hang, lip, g.mantle, LIFT)
        } else {
            interpolate(lip, landing, g.mantle - LIFT, MANTLE - LIFT)
        };
        grounded = g.mantle >= MANTLE;
    } else if pos != hang {
        // A one-arm scramble moves the body to its grip over several ticks.
        let step = rate(6, 10000);
        pos = V::new(
            edge(pos.x, hang.x, step),
            edge(pos.y, hang.y, step),
            edge(pos.z, hang.z, step),
        );
    } else {
        let side = tangent(g.normal);
        let lateral = component(direction, side);
        if lateral.abs() > 15 {
            let delta = side.scale((speed / 4).min(M / 16) * lateral / 127, M);
            let candidate = Grip {
                edge: g.edge + delta,
                ..g
            };
            if let Some((dest, _)) = ledge_path(arena, candidate)
                && dest.y == hang.y
                && corridor(arena, pos, dest)
            {
                pos = dest;
                g = candidate
            }
        }
    }
    let parkour = if grounded {
        Parkour::default()
    } else {
        Parkour {
            grip: Some(g),
            ..Default::default()
        }
    };
    Move {
        pos,
        vel: if grounded { V::ZERO } else { pos - a.pos },
        face: inward(g.normal),
        grounded,
        jump_held: held,
        parkour,
        ..Default::default()
    }
}

/// Automatic catches and wall travel both react to the just-computed sweep.
/// The next tick can replay either transition from the actor snapshot alone.
fn parkour(s: &State, a: &Actor, m: &mut Move, direction: V, speed: i32) {
    let arena = &s.arena;
    if m.grounded {
        return;
    }
    let mut state = a.parkour;
    state.regrab = state.regrab.saturating_sub(1);
    if m.launched {
        state = Parkour::default();
        if !a.grounded {
            state.regrab = REGRAB;
        }
    }
    let enabled = m.jump_held && a.stunned == 0 && state.regrab == 0 && m.fall == 0;
    if enabled
        && let Some(grip) = find_grip(arena, m.pos, m.vel, direction, m.face)
        && !crate::campaign::story::no_grab(s, m.pos)
    {
        m.parkour = Parkour {
            grip: Some(grip),
            ..Default::default()
        };
        m.face = inward(grip.normal);
        m.vel = V::ZERO;
        m.jump_fuel = 0;
        m.jump_cut = 0;
        m.motion_remainder = V::ZERO;
        return;
    }
    // Keep tangential momentum under ordinary gravity. No unlimited upward
    // impulse on wall contact. Another run needs a new jump or landing.
    if enabled
        && !state.wall_spent
        && let Some(n) = wall_normal(arena, m.pos)
        && (n.x == 0 || n.z == 0)
        && state.wall.is_none_or(|old| old == n)
        && component(direction, n) <= 0
        && component(m.vel, n) <= 0
        && (state.wall.is_some() || m.vel.y >= 0 || a.vel.flat().len() >= rate(2, 10000))
        && state.wall_ticks < HZ as u16
        && (state.wall_ticks < (HZ / 10) as u16 || m.vel.y >= -rate(4, 10000))
    {
        state.wall = Some(n);
        state.wall_ticks += 1;
        let axis = tangent(n);
        let drive = component(direction, axis);
        let current = component(m.vel, axis);
        let travel = if drive.abs() > 24 {
            edge(current, speed * drive / 127, 3)
        } else {
            current
        };
        m.vel = axis.scale(travel, M) + V::new(0, m.vel.y, 0);
        m.face = if travel.abs() > rate(1, 10000) {
            axis.scale(travel.signum(), 1)
        } else {
            inward(n)
        };
    } else if state.wall.take().is_some() {
        state.wall_spent = true;
        state.wall_ticks = 0;
    }
    m.parkour = state;
}

fn speed_factor(s: &State, id: Id, stats: traits::Resolved, action: Action) -> i64 {
    let mut speed_scale = i64::from(s.rules.speed) * i64::from(stats.speed);
    speed_scale = speed_scale
        * (100 + i64::from(s.scripts.haste.get(&id).copied().unwrap_or_default())).clamp(0, 300)
        / 100;
    if matches!(action, Action::Crouch | Action::Guard) {
        speed_scale /= 2
    }
    if s.actors.values().any(|b| b.held_by == Some(id)) {
        speed_scale = speed_scale * i64::from(stats.carry_speed) / 200
    }
    speed_scale
}

fn vertical(
    vy: i32,
    residue: &mut i32,
    held: bool,
    fuel: &mut u16,
    cut: &mut u16,
    jump_scale: i64,
    gravity_scale: i64,
) -> i32 {
    // Gravity is 9.8 m/s². A held jump adds 10 m/s² for up to half a second.
    // Release consumes remaining sustain and starts the short-hop downward burn.
    let mut force = -98 * gravity_scale;
    if held && *fuel > 0 && vy > 0 {
        force += 100 * jump_scale;
        *fuel -= 1;
    } else if !held {
        *fuel = 0;
        if *cut > 0 {
            force -= 100 * jump_scale;
            *cut -= 1;
        }
    }
    vy.saturating_add(integrate(residue, force * i64::from(M), VERTICAL_DEN))
        .max(-2200)
}

// Project the same sustained jump that plan() integrates. The stick sets
// launch velocity. Neutral air steering then carries that momentum to the
// landing, including the shorter arc of a flag carrier.
pub(crate) fn leap_input(s: &State, id: Id, stats: traits::Resolved, via: V) -> Option<V> {
    let delta = via - s.actors[&id].pos;
    let jump = i64::from(s.rules.jump) * i64::from(stats.jump);
    let gravity = i64::from(s.rules.gravity) * i64::from(stats.gravity);
    let speed = rate(8, speed_factor(s, id, stats, Action::Jump));
    if speed == 0 || jump == 0 {
        return None;
    }
    let mut vy = rate(5, jump);
    let (mut y, mut residue, mut fuel, mut cut) = (0i32, 0, HALF_SECOND, 0);
    for ticks in 1..=3 * HZ as i32 {
        vy = vertical(vy, &mut residue, true, &mut fuel, &mut cut, jump, gravity);
        if vy <= 0 && y >= delta.y && y + vy <= delta.y {
            let range = ticks * speed;
            let distance = delta.flat().len();
            // A planned gap landing is at least 1.5 m behind the opposite
            // lip. A slower carrier can use part of that margin safely.
            let margin = if distance > 2 * M { 3 * M / 4 } else { 0 };
            if distance > range + margin {
                return None;
            }
            return Some(delta.flat().scale(127, range.max(distance)));
        }
        y += vy;
    }
    None
}

pub fn plan(s: &State, id: Id, i: Input) -> Move {
    let a = &s.actors[&id];
    if let Some(holder) = a
        .held_by
        .and_then(|h| s.actors.get(&h))
        .filter(|b| b.alive())
    {
        let p = holder.pos + holder.facing.scale(2, 5);
        return Move {
            pos: if s.arena.sight(holder.pos + EYE, p + EYE) {
                p
            } else {
                a.pos
            },
            vel: holder.vel,
            grounded: holder.grounded,
            face: holder.facing,
            ..Default::default()
        };
    }
    let stats = traits::resolve(s, id);
    let mut v = a.vel;
    let face = if a.stunned > 0 {
        a.facing
    } else {
        facing(a, i)
    };
    let speed_scale = speed_factor(s, id, stats, i.action);
    let speed = rate(8, speed_scale);
    let max_speed = rate(12, speed_scale);
    let jump_scale = i64::from(s.rules.jump) * i64::from(stats.jump);
    let dir = V::new(i.x as i32, 0, i.z as i32);
    let direction = dir.scale(127, dir.len().max(127));
    let target = direction.scale(speed, 127);
    let held = i.action == Action::Jump && a.stunned == 0;
    let edge_down = held && !a.jump_held && jump_scale > 0;
    if let Some(grip) = a.parkour.grip
        && !(edge_down && grip.mantle == 0 && component(direction, grip.normal) > 32)
    {
        return on_ledge(&s.arena, a, grip, i, direction, speed);
    }
    let wall = if edge_down && !a.grounded && a.parkour.regrab == 0 {
        a.parkour
            .grip
            .map(|g| g.normal)
            .or_else(|| wall_normal(&s.arena, a.pos))
    } else {
        None
    };
    let launched = edge_down && (a.grounded || wall.is_some());
    let mut jump_fuel = a.jump_fuel;
    let mut jump_cut = a.jump_cut;
    let mut residue = a.motion_remainder;
    if launched {
        residue = V::ZERO;
        jump_cut = HALF_SECOND / 2;
        if let Some(normal) = wall {
            // A wall jump retains horizontal momentum and adds half a launch.
            v = v.flat() + normal.scale(speed / 2, M);
            v.y = rate(5, jump_scale) / 2;
            jump_fuel = HALF_SECOND;
        } else {
            let rabbit = a.race == Race::Rabbit;
            v = target;
            v.y = rate(if rabbit { 5 } else { 3 }, jump_scale);
            jump_fuel = if rabbit { HALF_SECOND } else { HALF_SECOND / 5 };
            if !a.bot
                && let Some((velocity, sustain)) = crate::campaign::story::jump(s)
            {
                v.y = (i64::from(v.y) * i64::from(velocity) / i64::from(M)) as i32;
                jump_fuel = sustain;
            }
        }
    } else if a.grounded {
        residue = V::ZERO;
        if a.stunned > 0 {
            v = v.scale(96, 100)
        } else {
            v.x = edge(v.x, target.x, 20);
            v.z = edge(v.z, target.z, 20);
            if i.action == Action::Dodge {
                v = if dir == V::ZERO {
                    face.scale(-max_speed, M)
                } else {
                    dir.scale(M, 1).unit().scale(max_speed, M)
                };
            }
        }
    } else if a.stunned == 0 {
        // Air steering adds 3 m/s² in the requested direction. Releasing the
        // stick preserves momentum. It does not snap horizontal velocity to zero.
        let steering = |axis| i64::from(axis) * 3 * i64::from(M) * speed_scale / 10000;
        v.x =
            v.x.saturating_add(integrate(&mut residue.x, steering(direction.x), AIR_DEN));
        v.z =
            v.z.saturating_add(integrate(&mut residue.z, steering(direction.z), AIR_DEN));
    }
    v = v + crate::campaign::story::boundary(s, id);
    let horizontal = v.flat().len();
    if horizontal > max_speed && a.stunned == 0 {
        let clamped = v.flat().scale(max_speed, horizontal);
        v.x = clamped.x;
        v.z = clamped.z;
    }
    v.y = vertical(
        v.y,
        &mut residue.y,
        held,
        &mut jump_fuel,
        &mut jump_cut,
        jump_scale,
        i64::from(s.rules.gravity) * i64::from(stats.gravity),
    );
    let (pos, vel, grounded, fall) = walk(&s.arena, a.pos, v);
    if grounded || vel.y <= 0 {
        jump_fuel = 0;
    }
    if grounded || v.y > 0 && vel.y == 0 {
        jump_cut = 0;
        residue.y = 0;
    }
    let mut result = Move {
        pos,
        vel,
        grounded,
        face,
        fall,
        jump_fuel,
        jump_cut,
        jump_held: held,
        motion_remainder: residue,
        launched,
        parkour: Parkour::default(),
    };
    parkour(s, a, &mut result, direction, speed);
    result
}

/// Equal and opposite corrections accumulated before either centre is moved.
pub fn contacts(s: &State) -> BTreeMap<Id, V> {
    let mut out = BTreeMap::new();
    for (&id, a) in &s.actors {
        if !a.alive() || a.held_by.is_some() || a.parkour.grip.is_some() {
            continue;
        }
        for (&j, b) in s
            .actors
            .range((std::ops::Bound::Excluded(id), std::ops::Bound::Unbounded))
        {
            if !b.alive()
                || b.held_by.is_some()
                || b.parkour.grip.is_some()
                || a.pos.y.abs_diff(b.pos.y) > M as u32
            {
                continue;
            }
            let d = (a.pos - b.pos).flat();
            let l = d.len();
            if l >= 2 * R {
                continue;
            }
            let axis = if l > 0 {
                d.unit()
            } else if rng(s.seed, s.tick, id, j) & 1 == 0 {
                V::new(M, 0, 0)
            } else {
                V::new(0, 0, M)
            };
            let push = axis.scale(((2 * R - l) / 2).min(200), M);
            let x = out.entry(id).or_insert(V::ZERO);
            *x = *x + push;
            let y = out.entry(j).or_insert(V::ZERO);
            *y = *y - push;
        }
    }
    out
}
pub fn push(arena: &Arena, pos: V, delta: V) -> V {
    let q = pos + delta;
    if arena
        .blocks
        .region(q, q, R)
        .any(|b| blocked(b, q) && !blocked(b, pos))
    {
        pos
    } else {
        q
    }
}
