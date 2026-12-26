//! A view belongs to the person watching, never to a recorded controller.
//! Only the draw path sees it. Snapshots, AI sight and player inputs always
//! use the simulated camera, even while the playhead is paused or seeking.
use super::*;
mod motion;
pub(crate) use motion::blur_view;
use motion::{Prior, Tracks};
use std::{cell::RefCell, collections::BTreeMap, time::Instant};

type V = [f32; 3];
const ORBIT_DISTANCE: f32 = 3.2;
const ORBIT_THRESHOLD_DEGREES: f32 = 2.25;
const ROTATION_IDLE_SECONDS: f32 = 0.3;
const DEAD_ZONE: f32 = 0.19;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Mode {
    #[default]
    Follow,
    Orbit,
    Free,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Target {
    pub id: i32,
    pub camera: Option<i32>,
    pub center: V,
}

impl Target {
    fn base(self) -> Mode {
        if self.camera.is_some() {
            Mode::Follow
        } else {
            Mode::Orbit
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Lens {
    center: V,
    yaw: f32,
    pitch: f32,
    distance: f32,
}

impl Lens {
    fn forward(self) -> V {
        let (s, c) = self.yaw.to_radians().sin_cos();
        let (p, h) = self.pitch.to_radians().sin_cos();
        [-s * h, p, -c * h]
    }
    fn eye(self) -> V {
        let f = self.forward();
        std::array::from_fn(|i| self.center[i] - f[i] * self.distance)
    }

    unsafe fn sample(cam: Ptr) -> Self {
        unsafe {
            let t = camera_get_interp_weight(cam);
            let old = cam.add(CAMERA_OLD_POS).cast::<V>().read();
            let new = cam.add(CAMERA_POS).cast::<V>().read();
            Self {
                center: std::array::from_fn(|i| old[i] * (1. - t) + new[i] * t),
                pitch: camera_get_x_rotation(cam),
                yaw: camera_get_y_rotation(cam),
                distance: camera_get_chase_distance(cam),
            }
        }
    }
}

#[derive(Default)]
struct Input {
    keys: [bool; 10],
    axes: [f32; 6],
    drag: bool,
    speed: bool,
    mouse: [f32; 2],
    cycle: i32,
}

fn stick(x: f32, y: f32) -> [f32; 2] {
    let length = x.hypot(y);
    let gain = if length <= DEAD_ZONE {
        0.
    } else {
        (length.min(1.) - DEAD_ZONE) / ((1. - DEAD_ZONE) * length)
    };
    [x * gain, y * gain]
}

impl Input {
    fn key(&mut self, code: i32, down: bool, pad: bool) -> bool {
        let index = match (pad, code) {
            (false, 26) => 0,              // W
            (false, 22) => 1,              // S
            (false, 4) => 2,               // A
            (false, 7) => 3,               // D
            (false, 44) | (true, 10) => 4, // Space / RB
            (false, 224) | (true, 9) => 5, // Left Ctrl / LB
            (false, 225) => 6,
            (false, 229) => 7,
            (false, 228) => 8,
            (true, 7) => {
                if down {
                    self.speed = !self.speed;
                }
                return true;
            }
            _ => return false,
        };
        self.keys[index] = down;
        true
    }
    fn axis(&mut self, axis: usize, value: i16) {
        if let Some(old) = self.axes.get_mut(axis) {
            let new = (value as f32 / 32767.).max(-1.);
            if axis >= 4 && new >= 0.6 && *old < 0.6 {
                self.cycle = if axis == 4 { -1 } else { 1 };
            }
            *old = new;
        }
        if axis < 2 && self.axes[0].hypot(self.axes[1]) < DEAD_ZONE {
            self.speed = false;
        }
    }
}

#[derive(Default)]
struct Observer {
    id: Option<i32>,
    mode: Mode,
    lens: Lens,
    input: Input,
    drift: [f32; 2],
    rotation_idle: f32,
    offset: V,
    source: i32,
    bot: bool,
    order: usize,
    prior: Option<Prior>,
}

impl Observer {
    fn choose(&mut self, targets: &[Target], viewer: usize) -> Option<Target> {
        let dir = std::mem::take(&mut self.input.cycle);
        if targets.is_empty() {
            return None;
        }
        let current = targets.iter().position(|t| Some(t.id) == self.id);
        let mut i = current.unwrap_or(viewer % targets.len());
        // Player controllers can be attached one draw after the character
        // becomes visible. Acquire their camera as soon as it exists.
        let mut reset = current.is_none() || self.bot != targets[i].camera.is_none();
        if dir != 0 {
            // Orbit is the native view of a bot. One click from a detached
            // camera restores that view, the next selects another actor.
            if self.mode == targets[i].base() {
                i = (i as i32 + dir).rem_euclid(targets.len() as i32) as usize;
            }
            reset = true;
        }
        let target = targets[i];
        if reset {
            if self.mode != Mode::Free || dir != 0 {
                self.mode = target.base();
                self.offset = [0.; 3];
                self.lens.distance = ORBIT_DISTANCE;
                self.lens.pitch = -12.;
            }
            self.drift = [0.; 2];
            self.id = Some(target.id);
        }
        self.order = i;
        self.source = target.camera.unwrap_or(0);
        self.bot = target.camera.is_none();
        Some(target)
    }

    fn update(&mut self, target: Option<Target>, recorded: Lens, dt: f32) {
        let input = &mut self.input;
        let [x, y] = stick(input.axes[2], input.axes[3]);
        let mouse = std::mem::take(&mut input.mouse);
        let delta = [
            -mouse[0] * 0.15 - x * dt * 165.,
            -mouse[1] * 0.15 - y * dt * 130.,
        ];
        if self.mode == Mode::Follow {
            self.lens = recorded;
            // Accumulate a slow turn across frames, but don't add together
            // unrelated nudges over the entire replay.
            if delta == [0.; 2] {
                self.rotation_idle += dt;
                if self.rotation_idle >= ROTATION_IDLE_SECONDS {
                    self.drift = [0.; 2];
                }
            } else {
                self.rotation_idle = 0.;
                self.drift[0] += delta[0];
                self.drift[1] += delta[1];
            }
            if self.drift[0].hypot(self.drift[1]) >= ORBIT_THRESHOLD_DEGREES {
                self.mode = Mode::Orbit;
                if let Some(t) = target {
                    self.offset =
                        std::array::from_fn(|i| (recorded.center[i] - t.center[i]).clamp(-1., 1.));
                }
                self.lens.distance = recorded.distance.clamp(1., 6.);
                self.lens.yaw += self.drift[0];
                self.lens.pitch += self.drift[1];
                self.drift = [0.; 2];
            }
        } else {
            self.lens.yaw += delta[0];
            self.lens.pitch += delta[1];
        }
        self.lens.pitch = self.lens.pitch.clamp(-88.5, 88.5);
        if self.mode == Mode::Orbit
            && let Some(t) = target
        {
            self.lens.center = std::array::from_fn(|i| t.center[i] + self.offset[i]);
        }
        let k = |i: usize| f32::from(u8::from(input.keys[i]));
        let [strafe, rise] = stick(input.axes[0], input.axes[1]);
        let forward = k(0) - k(1) - rise;
        let right = k(3) - k(2) + strafe;
        let up = k(4) - k(5).max(k(8));
        let magnitude = forward.hypot(right).hypot(up);
        if magnitude > 0. {
            if self.mode != Mode::Free {
                self.lens.center = self.lens.eye();
                self.lens.distance = 0.;
                self.mode = Mode::Free;
            }
            let boost = input.speed || input.keys[6] || input.keys[7];
            let step = (if boost { 23.0 } else { 5.5 }) * dt / magnitude.max(1.);
            let f = self.lens.forward();
            let (s, c) = self.lens.yaw.to_radians().sin_cos();
            let r = [c, 0., -s];
            for i in 0..3 {
                self.lens.center[i] += (f[i] * forward + r[i] * right) * step;
            }
            self.lens.center[1] += up * step;
        }
    }
}

#[derive(Default)]
struct Audience {
    views: Vec<Observer>,
    devices: BTreeMap<i32, usize>,
    last: Option<Instant>,
    current: usize,
    cut: bool,
    tracks: Tracks,
    drawing: Option<usize>,
    input_phase: f32,
    output_phase: f32,
    attached_audio: bool,
}
thread_local! {
    static VIEWS:RefCell<Audience>=RefCell::new(Audience::default());
}

// The display phase belongs solely to the audience. Replaying at 1/4x
// must advance continuously for four frames per tick. The live clock's
// fractional tick otherwise wraps four times per simulated step.
pub(crate) fn read_clock(phase: f32) {
    VIEWS.with_borrow_mut(|a| a.input_phase = phase);
}
pub fn clock(adjust: impl FnOnce(f32) -> (i32, f32)) -> i32 {
    VIEWS.with_borrow_mut(|a| {
        let (steps, phase) = adjust(a.input_phase);
        a.output_phase = phase;
        steps
    })
}
pub(crate) fn display_phase() -> Option<f32> {
    VIEWS.with_borrow(|a| (!a.views.is_empty()).then_some(a.output_phase))
}

pub fn observe(frame: u64, actors: impl Iterator<Item = (i32, [f32; 3])>) {
    VIEWS.with_borrow_mut(|a| {
        if !a.views.is_empty() {
            a.tracks.observe(frame, actors);
        }
    });
}

pub(crate) fn seek() {
    VIEWS.with_borrow_mut(|a| {
        a.cut = true;
        a.tracks = Tracks::default();
        for v in &mut a.views {
            v.prior = None;
        }
    })
}

pub(crate) fn pawn_audio() -> bool {
    VIEWS.with_borrow(|a| {
        a.views
            .get(a.current)
            .is_none_or(|v| v.mode == Mode::Follow && !v.bot)
    })
}

/// Configure viewers before a film can install its own logical input seats.
/// Passing zero releases all held inputs and returns to game cameras.
pub fn configure(count: usize, devices: BTreeMap<i32, usize>) {
    VIEWS.with_borrow_mut(|a| {
        *a = Audience {
            views: (0..count.min(32)).map(|_| Observer::default()).collect(),
            devices,
            ..Default::default()
        }
    });
}
pub fn active() -> bool {
    VIEWS.with_borrow(|a| !a.views.is_empty())
}
pub fn local() -> usize {
    VIEWS.with_borrow(|a| a.current)
}
pub fn label() -> String {
    VIEWS.with_borrow(|a| {
        let Some(v) = a.views.get(a.current) else {
            return String::new();
        };
        match v.mode {
            Mode::Free => "Free camera".into(),
            Mode::Orbit if v.bot => format!("Bot {}  /  Orbit", v.id.unwrap_or(0)),
            Mode::Orbit => format!("Player {}  /  Orbit", v.order + 1),
            Mode::Follow => format!("Player {}  /  Follow", v.order + 1),
        }
    })
}

pub(crate) fn device(instance: i32) -> bool {
    VIEWS.with_borrow_mut(|a| {
        // Command-line playback has no lobby to bind devices.
        let index = if a.devices.is_empty() {
            0
        } else if let Some(i) = a.devices.get(&instance) {
            *i
        } else {
            return false;
        };
        if index >= a.views.len() {
            return false;
        }
        a.current = index;
        true
    })
}
pub(crate) fn focus_lost() {
    VIEWS.with_borrow_mut(|a| {
        for v in &mut a.views {
            v.input = Input::default();
            v.drift = [0.; 2];
        }
    });
}
pub(crate) fn input(key: i32, down: bool, pad: bool) -> bool {
    VIEWS.with_borrow_mut(|a| a.views[a.current].input.key(key, down, pad))
}
pub(crate) fn axis(instance: i32, which: usize, value: i16) {
    let previous = local();
    if !device(instance) {
        return;
    }
    VIEWS.with_borrow_mut(|a| {
        a.views[a.current].input.axis(which, value);
        // Still deliver center events to end a pan or sprint. Idle analog
        // drift must not steal the remote indicator from another viewer.
        if value.unsigned_abs() < (DEAD_ZONE * 32767.) as u16 {
            a.current = previous;
        }
    })
}
pub(crate) fn motion(dx: i32, dy: i32, cursor: bool) {
    VIEWS.with_borrow_mut(|a| {
        let v = &mut a.views[a.current];
        if !cursor || v.input.drag {
            v.input.mouse[0] += dx as f32;
            v.input.mouse[1] += dy as f32;
        }
    })
}
pub(crate) fn button(which: u8, down: bool) {
    VIEWS.with_borrow_mut(|a| {
        let v = &mut a.views[a.current];
        match which {
            1 | 3 if down => v.input.cycle = if which == 1 { 1 } else { -1 },
            2 => v.input.drag = down,
            _ => {}
        }
    })
}

pub(crate) unsafe fn frame(mut targets: Vec<Target>, dialogue: bool) -> u32 {
    targets.sort_by_key(|t| (t.camera.is_none(), t.camera, t.id));
    VIEWS.with_borrow_mut(|a| {
        for target in &mut targets {
            target.center = a.tracks.center(target.id, target.center, a.output_phase);
        }
        let now = Instant::now();
        let elapsed = a
            .last
            .replace(now)
            .map_or(0., |last| now.duration_since(last).as_secs_f32().min(0.1));
        for (i, v) in a.views.iter_mut().enumerate() {
            let previous = (v.id, v.mode);
            let target = v.choose(&targets, i);
            if dialogue && v.mode == Mode::Follow {
                v.source = 0;
            }
            let camera = unsafe { active::get(v.source) };
            if camera.is_null() {
                continue;
            }
            let sample = unsafe { Lens::sample(camera) };
            v.update(target, sample, elapsed);
            if previous != (v.id, v.mode) {
                v.prior = None;
                a.cut = true;
                eprintln!("Replay camera {} {:?} target {:?}", i + 1, v.mode, v.id);
            }
        }
        // Sound has a single hardware listener. Select the local observer
        // currently driving the camera, including when playback is paused.
        if let Some(v) = a.views.get(a.current) {
            let attached = v.mode == Mode::Follow && !v.bot;
            let lens = v.lens;
            let forward = lens.forward();
            let (s, c) = lens.yaw.to_radians().sin_cos();
            let up = [
                s * forward[1],
                lens.pitch.to_radians().cos(),
                c * forward[1],
            ];
            use crate::main::engine::{engine_get_sound, engine_instance};
            use crate::sound::threaded_sound_wrapper::{
                threaded_sound_set_air_whoosh, threaded_sound_update_listener,
            };
            use crate::view::Components;
            unsafe {
                let sound = engine_get_sound(engine_instance());
                if !attached && (a.attached_audio || a.cut) {
                    threaded_sound_set_air_whoosh(sound, 0., 1.);
                }
                threaded_sound_update_listener(
                    sound,
                    Components(lens.eye()),
                    Components([0.; 3]),
                    Components(forward),
                    Components(up),
                );
            }
            a.attached_audio = attached;
        }
        if std::mem::take(&mut a.cut) {
            crate::timeline::cut_camera();
        }
        a.views.len() as u32
    })
}

pub(crate) fn source(i: u32) -> Option<i32> {
    VIEWS.with_borrow(|a| a.views.get(i as usize).map(|v| v.source))
}

/// The camera is plain render data and a non-owning pointer. Restore all
/// derived vectors and matrices too, before another viewport or tick runs.
#[must_use]
pub(crate) struct Override {
    original: Ptr,
    saved: [std::mem::MaybeUninit<u8>; CAMERA_SIZE],
}
impl Drop for Override {
    fn drop(&mut self) {
        VIEWS.with_borrow_mut(|a| a.drawing = None);
        unsafe { clone_view(self.original, self.saved.as_mut_ptr().cast()) };
    }
}
pub(crate) unsafe fn apply(index: u32, cam: Ptr) -> Option<Override> {
    VIEWS.with_borrow_mut(|a| {
        let v = a.views.get(index as usize)?;
        if v.mode == Mode::Follow {
            return None;
        }
        a.drawing = Some(index as usize);
        let mut guard = Override {
            original: cam,
            saved: [std::mem::MaybeUninit::uninit(); CAMERA_SIZE],
        };
        unsafe {
            clone_view(guard.saved.as_mut_ptr().cast(), cam);
            cam.add(CAMERA_POS).cast::<V>().write(v.lens.center);
            cam.add(CAMERA_Y_ROTATION).cast::<f32>().write(v.lens.yaw);
            cam.add(CAMERA_X_ROTATION).cast::<f32>().write(v.lens.pitch);
            cam.add(CAMERA_Z_ROTATION).cast::<f32>().write(0.);
            cam.add(CAMERA_CHASE_DISTANCE)
                .cast::<f32>()
                .write(v.lens.distance);
            cam.add(CAMERA_VELOCITY).cast::<V>().write([0.; 3]);
            camera_fix_discontinuity(cam);
        }
        Some(guard)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    const HUMAN: Target = Target {
        id: 8,
        camera: Some(0),
        center: [1., 2., 3.],
    };
    const BOT: Target = Target {
        id: 15,
        camera: None,
        center: [10., 0., 0.],
    };

    #[test]
    fn orbit_requires_one_deliberate_turn_from_mouse_or_stick() {
        let recorded = Lens {
            yaw: 50.,
            ..Default::default()
        };
        let mut v = Observer::default();
        for _ in 0..2 {
            v.input.mouse = [14., 0.];
            v.update(Some(HUMAN), recorded, 0.01);
            assert_eq!(v.mode, Mode::Follow);
            assert_eq!(v.lens.yaw, recorded.yaw);
            for _ in 0..4 {
                v.update(Some(HUMAN), recorded, 0.1);
            }
        }
        for _ in 0..2 {
            v.input.mouse = [5., 0.];
            v.update(Some(HUMAN), recorded, 0.01);
            assert_eq!(v.mode, Mode::Follow);
        }
        v.input.mouse = [5., 0.];
        v.update(Some(HUMAN), recorded, 0.01);
        assert_eq!(v.mode, Mode::Orbit);
        assert_eq!(v.lens.yaw, 47.75);
        v.input.mouse = [1., 0.];
        v.update(Some(HUMAN), recorded, 0.01);
        assert_eq!(v.lens.yaw, 47.6);

        let mut pad = Observer::default();
        pad.input.axis(2, i16::MAX);
        pad.update(Some(HUMAN), recorded, 0.01);
        assert_eq!(pad.mode, Mode::Follow);
        pad.update(Some(HUMAN), recorded, 0.01);
        assert_eq!(pad.mode, Mode::Orbit);
    }

    #[test]
    fn follow_orbit_detach_return_then_cycle() {
        let mut v = Observer::default();
        let targets = [HUMAN, BOT];
        let recorded = Lens {
            center: HUMAN.center,
            distance: 3.,
            ..Default::default()
        };
        v.choose(&targets, 0);
        v.input.mouse = [2., 0.];
        v.update(Some(HUMAN), recorded, 0.1);
        assert_eq!(v.mode, Mode::Follow);
        v.input.mouse = [20., 0.];
        v.update(Some(HUMAN), recorded, 0.1);
        assert_eq!(v.mode, Mode::Orbit);
        let yaw = v.lens.yaw;
        v.update(
            Some(Target {
                center: [2., 3., 4.],
                ..HUMAN
            }),
            Lens {
                yaw: 75.,
                ..recorded
            },
            0.1,
        );
        assert_eq!(v.lens.yaw, yaw);
        assert_eq!(v.lens.center, [2., 3., 4.]);
        v.input.key(44, true, false);
        v.update(Some(HUMAN), recorded, 0.1);
        assert_eq!(v.mode, Mode::Free);
        assert!(v.lens.center[1] > 2.);
        v.input.key(44, false, false);
        v.input.cycle = 1;
        assert_eq!(v.choose(&targets, 0).unwrap().id, 8);
        assert_eq!(v.mode, Mode::Follow);
        v.input.cycle = 1;
        assert_eq!(v.choose(&targets, 0).unwrap().id, 15);
        assert_eq!(v.mode, Mode::Orbit);
        v.input.cycle = 1;
        assert_eq!(v.choose(&targets, 0).unwrap().id, 8);
        v.input.cycle = -1;
        assert_eq!(v.choose(&targets, 0).unwrap().id, 15);
    }

    #[test]
    fn idle_controller_does_not_claim_the_playback_strip() {
        configure(2, BTreeMap::from([(-1, 0), (17, 1)]));
        axis(17, 0, 3);
        assert_eq!(local(), 0);
        axis(17, 1, 26000);
        assert_eq!(local(), 1);
        assert!(device(-1));
        axis(17, 1, 0);
        assert_eq!(local(), 0);
        assert!(!device(19));
        configure(0, Default::default());
    }

    #[test]
    fn pad_sprint_clears_on_center_and_drift_is_inert() {
        let mut v = Observer::default();
        v.input.axis(0, 2400);
        v.input.axis(3, 3200);
        v.update(Some(HUMAN), Lens::default(), 0.1);
        assert_eq!(v.mode, Mode::Follow);
        v.input.axis(1, -32767);
        v.input.key(7, true, true);
        v.input.key(10, true, true);
        v.update(Some(HUMAN), Lens::default(), 0.1);
        assert_eq!(v.mode, Mode::Free);
        assert!(v.lens.center[1] > 1.);
        assert!(v.lens.center[2] < -1.);
        v.input.axis(1, 0);
        assert!(!v.input.speed);
    }
}
