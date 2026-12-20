// Altered Rust port of Bullet 2.89 btQuickprof.
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
//! Profiling only. Time never seeds simulation state. Keep the Linux clock's
//! separate seconds and microseconds arithmetic (including truncation).

use std::{ffi::c_char, sync::RwLock};

#[derive(Copy, Clone, Default)]
#[repr(C)]
struct Stamp {
    seconds: i64,
    micros: i64,
}

unsafe extern "C" {
    #[link_name = "_Z23btGetCurrentThreadIndexv"]
    fn thread_number() -> u32;
}

fn now() -> Stamp {
    let t = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    Stamp {
        seconds: t.as_secs() as i64,
        micros: t.subsec_micros().into(),
    }
}

#[repr(transparent)]
struct Clock(*mut Stamp);
impl Clock {
    fn elapsed(&self) -> Stamp {
        let start = unsafe { *self.0 };
        let t = now();
        Stamp {
            seconds: t.seconds - start.seconds,
            micros: t.micros - start.micros,
        }
    }
}

#[unsafe(export_name = "_ZN7btClock5resetEv")]
unsafe extern "C" fn reset(clock: &mut Clock) {
    unsafe { clock.0.write(now()) }
}

#[unsafe(export_name = "_ZN7btClockC1Ev")]
unsafe extern "C" fn create(out: *mut Clock) {
    unsafe {
        out.write(Clock(Box::into_raw(Box::default())));
        reset(&mut *out);
    }
}
#[unsafe(export_name = "_ZN7btClockC2Ev")]
unsafe extern "C" fn create_base(out: *mut Clock) {
    unsafe { create(out) }
}

#[unsafe(export_name = "_ZN7btClockC1ERKS_")]
unsafe extern "C" fn copy(out: *mut Clock, other: &Clock) {
    unsafe { out.write(Clock(Box::into_raw(Box::new(*other.0)))) }
}
#[unsafe(export_name = "_ZN7btClockC2ERKS_")]
unsafe extern "C" fn copy_base(out: *mut Clock, other: &Clock) {
    unsafe { copy(out, other) }
}

#[unsafe(export_name = "_ZN7btClockaSERKS_")]
unsafe extern "C" fn assign(out: *mut Clock, other: *const Clock) -> *mut Clock {
    unsafe { *(*out).0 = *(*other).0 }
    out
}

#[unsafe(export_name = "_ZN7btClockD1Ev")]
unsafe extern "C" fn destroy(c: &mut Clock) {
    unsafe { drop(Box::from_raw(c.0)) }
}
#[unsafe(export_name = "_ZN7btClockD2Ev")]
unsafe extern "C" fn destroy_base(c: &mut Clock) {
    unsafe { destroy(c) }
}

#[unsafe(export_name = "_ZN7btClock19getTimeMicrosecondsEv")]
extern "C" fn microseconds(clock: &Clock) -> u64 {
    let t = clock.elapsed();
    (t.seconds * 1_000_000 + t.micros) as u64
}
#[unsafe(export_name = "_ZN7btClock19getTimeMillisecondsEv")]
extern "C" fn milliseconds(clock: &Clock) -> u64 {
    let t = clock.elapsed();
    (t.seconds * 1_000 + t.micros / 1_000) as u64
}
#[unsafe(export_name = "_ZN7btClock18getTimeNanosecondsEv")]
extern "C" fn nanoseconds(clock: &Clock) -> u64 {
    let t = clock.elapsed();
    (t.seconds as f64 * 1e9 + (t.micros * 1_000) as f64) as u64
}
#[unsafe(export_name = "_ZN7btClock14getTimeSecondsEv")]
extern "C" fn seconds(clock: &Clock) -> f32 {
    microseconds(clock) as f32 * 0.000001
}

#[unsafe(export_name = "_Z33btQuickprofGetCurrentThreadIndex2v")]
extern "C" fn index() -> u32 {
    unsafe { thread_number() }
}

type Enter = unsafe extern "C" fn(*const c_char);
type Leave = unsafe extern "C" fn();

#[unsafe(export_name = "_Z25btEnterProfileZoneDefaultPKc")]
extern "C" fn default_enter(_name: *const c_char) {}
#[unsafe(export_name = "_Z25btLeaveProfileZoneDefaultv")]
extern "C" fn default_leave() {}

static ENTER: RwLock<Option<Enter>> = RwLock::new(Some(default_enter));
static LEAVE: RwLock<Option<Leave>> = RwLock::new(Some(default_leave));

#[unsafe(export_name = "_Z32btGetCurrentEnterProfileZoneFuncv")]
extern "C" fn get_enter() -> Option<Enter> {
    *ENTER.read().unwrap()
}
#[unsafe(export_name = "_Z32btGetCurrentLeaveProfileZoneFuncv")]
extern "C" fn get_leave() -> Option<Leave> {
    *LEAVE.read().unwrap()
}
#[unsafe(export_name = "_Z31btSetCustomEnterProfileZoneFuncPFvPKcE")]
extern "C" fn set_enter(f: Option<Enter>) {
    *ENTER.write().unwrap() = f
}
#[unsafe(export_name = "_Z31btSetCustomLeaveProfileZoneFuncPFvvE")]
extern "C" fn set_leave(f: Option<Leave>) {
    *LEAVE.write().unwrap() = f
}

#[unsafe(export_name = "_Z18btEnterProfileZonePKc")]
unsafe extern "C" fn enter(name: *const c_char) {
    if let Some(f) = get_enter() {
        unsafe { f(name) }
    }
}
#[unsafe(export_name = "_Z18btLeaveProfileZonev")]
unsafe extern "C" fn leave() {
    if let Some(f) = get_leave() {
        unsafe { f() }
    }
}

#[unsafe(export_name = "_ZN14CProfileSampleC1EPKc")]
unsafe extern "C" fn begin(_sample: *mut u8, name: *const c_char) {
    unsafe { enter(name) }
}
#[unsafe(export_name = "_ZN14CProfileSampleC2EPKc")]
unsafe extern "C" fn begin_base(_sample: *mut u8, name: *const c_char) {
    unsafe { enter(name) }
}
#[unsafe(export_name = "_ZN14CProfileSampleD1Ev")]
unsafe extern "C" fn end(_sample: *mut u8) {
    unsafe { leave() }
}
#[unsafe(export_name = "_ZN14CProfileSampleD2Ev")]
unsafe extern "C" fn end_base(_sample: *mut u8) {
    unsafe { leave() }
}
