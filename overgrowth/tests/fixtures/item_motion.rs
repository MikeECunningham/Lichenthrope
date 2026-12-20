// Test ABI for the native ItemObject oracle. Not linked to Lichenthrope.
use crate::item_motion::{self as motion, Matrix};
use crate::movement::{Quaternion, Vec3};
#[unsafe(no_mangle)]
pub extern "C" fn lich_item_transform(m: &Matrix, offset: &Vec3, to_body: bool, out: &mut Matrix) {
    motion::transform(m, offset, to_body, out)
}
#[unsafe(no_mangle)]
pub extern "C" fn lich_item_snapshot(
    time: f32,
    model: &Matrix,
    previous: bool,
    last_ms: u32,
    last: &Vec3,
    stamp: &mut u32,
    position: &mut Vec3,
    velocity: &mut Vec3,
    rotation: &mut Quaternion,
) -> bool {
    let Some(s) = motion::snapshot(time, model, previous.then_some((last_ms, *last))) else {
        return false;
    };
    *stamp = s.stamp;
    *position = s.position;
    *velocity = s.velocity;
    *rotation = s.rotation;
    true
}
#[unsafe(no_mangle)]
pub extern "C" fn lich_item_tick(
    dt: f32,
    active: bool,
    embedded: bool,
    airborne: bool,
    linear: &Vec3,
    angular: &Vec3,
    impact: &mut f32,
    wind: &mut f32,
    age: &mut f32,
    margin: &mut f32,
    spin: &mut Vec3,
) -> bool {
    let mut timers = motion::Timers {
        impact: *impact,
        wind: *wind,
        age: *age,
    };
    let update = motion::tick(
        dt,
        motion::Motion {
            linear: *linear,
            angular: *angular,
            active,
        },
        embedded,
        airborne,
        &mut timers,
    );
    *impact = timers.impact;
    *wind = timers.wind;
    *age = timers.age;
    let Some(step) = update else {
        return false;
    };
    *margin = step.margin;
    if let Some(v) = step.spin {
        *spin = v;
        true
    } else {
        false
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn lich_item_align(
    rot: &Matrix,
    velocity: &Vec3,
    start: &Vec3,
    end: &Vec3,
    out: &mut Matrix,
) -> bool {
    motion::align(rot, velocity, start, end, out)
}
#[unsafe(no_mangle)]
pub extern "C" fn lich_item_wind(
    lo: &Vec3,
    hi: &Vec3,
    offset: &Vec3,
    rot: &Matrix,
    body: &Matrix,
    linear: &Vec3,
    angular: &Vec3,
    camera: &Vec3,
    mass: f32,
    active: bool,
    pitch: &mut f32,
    volume: &mut f32,
    position: &mut Vec3,
    velocity: &mut Vec3,
) {
    let result = motion::wind(
        &motion::Bounds {
            lo: *lo,
            hi: *hi,
            offset: *offset,
        },
        rot,
        body,
        motion::Motion {
            linear: *linear,
            angular: *angular,
            active,
        },
        *camera,
        mass,
        motion::Mix {
            pitch: *pitch,
            volume: *volume,
        },
    );
    *position = result.position;
    *velocity = result.velocity;
    *pitch = result.mix.pitch;
    *volume = result.mix.volume;
}
#[unsafe(no_mangle)]
pub extern "C" fn lich_item_flash(
    dt: f32,
    held: bool,
    position: &Vec3,
    camera: &Vec3,
    delay: &mut f32,
    progress: &mut f32,
    flashing: &mut bool,
    roll: extern "C" fn() -> i32,
) -> bool {
    let mut f = motion::Flash {
        delay: *delay,
        progress: *progress,
        flashing: *flashing,
    };
    let state = f.advance(dt, held, *position, *camera, || roll());
    *delay = f.delay;
    *progress = f.progress;
    *flashing = f.flashing;
    state
}
#[unsafe(no_mangle)]
pub extern "C" fn lich_item_glint(
    lo: &Vec3,
    hi: &Vec3,
    offset: &Vec3,
    body: &Matrix,
    camera: &Vec3,
    t: f32,
    position: &mut Vec3,
) -> f32 {
    let (p, value) = motion::glint(
        &motion::Bounds {
            lo: *lo,
            hi: *hi,
            offset: *offset,
        },
        body,
        *camera,
        t,
    );
    *position = p;
    value
}
#[unsafe(no_mangle)]
pub extern "C" fn lich_item_space(
    m: &Matrix,
    offset: &Vec3,
    p: &Vec3,
    to_local: bool,
    result: &mut Vec3,
) {
    motion::space(m, offset, p, to_local, result)
}
#[unsafe(no_mangle)]
pub extern "C" fn lich_item_embed(
    sharpness: f32,
    world: &Vec3,
    body: &Vec3,
    velocity: &Vec3,
    normal: &Vec3,
) -> bool {
    motion::embed(sharpness, world, body, velocity, normal)
}
#[unsafe(no_mangle)]
pub extern "C" fn lich_item_anchor(
    pos: &Vec3,
    vertex: &Vec3,
    center: &Vec3,
    normal: &Vec3,
    mass: f32,
    out: &mut Vec3,
) {
    motion::anchor(pos, vertex, center, normal, mass, out)
}
#[unsafe(no_mangle)]
pub extern "C" fn lich_item_hit(
    sharpness: f32,
    metal: bool,
    straight: bool,
    start: &Vec3,
    end: &Vec3,
    hit: &Vec3,
    normal: &Vec3,
    offset: &Vec3,
    current: &Matrix,
    sample: &Matrix,
    direction: &mut Vec3,
    decal: &mut Vec3,
    attached: &mut Matrix,
) -> i32 {
    let c = motion::Contact {
        start: *start,
        end: *end,
        position: *hit,
        normal: *normal,
        offset: *offset,
    };
    let result = motion::hit(sharpness, metal, straight, c, current, sample);
    let class = motion::impact_class(result.as_ref());
    if let Some(h) = result {
        *direction = h.direction;
        *decal = h.decal;
        if let Some(m) = h.attached {
            *attached = m;
        }
    }
    class
}
#[unsafe(no_mangle)]
pub extern "C" fn lich_item_rebound(
    velocity: &Vec3,
    draw: extern "C" fn(f32, f32) -> f32,
    out: &mut Vec3,
    delay: &mut f32,
) {
    motion::rebound(velocity, |lo, hi| draw(lo, hi), out, delay)
}
#[unsafe(no_mangle)]
pub extern "C" fn lich_item_weight(mass: f32) -> i32 {
    motion::weight(mass)
}
#[unsafe(no_mangle)]
pub extern "C" fn lich_item_impact(velocity: &Vec3, delay: f32, impulse: f32) -> i32 {
    motion::impact(velocity, delay, impulse)
}
#[unsafe(no_mangle)]
pub extern "C" fn lich_item_spatial(
    position: &Vec3,
    normal: &Vec3,
    camera: &Vec3,
    play_delay: &mut u32,
    occlusion: &mut Vec3,
) -> f32 {
    motion::spatial(position, normal, camera, play_delay, occlusion)
}
