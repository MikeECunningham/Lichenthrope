//! A linked room presents only this computer's human seats. The world still
//! advances every camera for script queries, recognition and rollback.
use std::cell::Cell;
use std::sync::atomic::{AtomicU64, Ordering};

// Publish all seats together for the scripts. The low 32 bits carry the
// existing session mask. A clear high bit means each device uses its own
// setting. The all-ones solo mask includes virtual controllers above 31.
static ASSIST: AtomicU64 = AtomicU64::new(0);

pub fn set_ledge_assist(mask: Option<u32>) {
    ASSIST.store(
        mask.map_or(0, |bits| 1u64 << 32 | u64::from(bits)),
        Ordering::Relaxed,
    );
}

pub fn ledge_mask() -> Option<u32> {
    let value = ASSIST.load(Ordering::Relaxed);
    (value != 0).then_some(value as u32)
}

// Changes are serialized at the arrival barrier on the simulation thread.
pub(crate) fn join_assist(index: u32, enabled: bool) {
    if index < 32
        && let Some(mask) = ledge_mask()
    {
        set_ledge_assist(Some((mask & !(1 << index)) | (u32::from(enabled) << index)));
    }
}

fn assisted(mask: u64, seat: i32, local: bool) -> bool {
    if mask == 0 || !(0..64).contains(&seat) {
        return local;
    }
    let bits = mask as u32;
    bits == u32::MAX || (seat < 32 && bits & (1 << seat) != 0)
}

pub(crate) extern "C" fn ledge_assist(seat: i32, local: bool) -> bool {
    assisted(ASSIST.load(Ordering::Relaxed), seat, local)
}

#[test]
fn ledge_mask_preserves_disabled_local_and_virtual_seats() {
    for seat in -1..=64 {
        for local in [false, true] {
            assert_eq!(assisted(0, seat, local), local);
            for mask in [0, 1, 6, 0x8000_0000, u32::MAX] {
                let expected = if !(0..64).contains(&seat) {
                    local
                } else {
                    mask == u32::MAX || (seat < 32 && mask & (1 << seat) != 0)
                };
                assert_eq!(
                    assisted(1u64 << 32 | u64::from(mask), seat, local),
                    expected
                );
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Views {
    first: u32,
    pub count: u32,
}
thread_local! {
    // The command for this tick, never the state of a particular screen.
    static MENU_MASK:Cell<Option<u32>>=const{Cell::new(None)};
    static ALL:Cell<bool>=const{Cell::new(false)};
    static REQUEST:Cell<bool>=const{Cell::new(false)};
    static RELEASE:Cell<bool>=const{Cell::new(false)};
    static HELD:Cell<bool>=const{Cell::new(false)};
    static RETURN:Cell<bool>=const{Cell::new(false)};
    static LOCAL:Cell<Option<Views>>=const {Cell::new(None)};
    static DISPLAY:Cell<Option<Views>>=const {Cell::new(None)};
}
pub fn allocate(range: Option<(u32, u32)>) {
    MENU_MASK.set(None);
    reset_pause();
    ALL.set(false);
    RETURN.set(false);
    LOCAL.set(range.map(|(first, count)| {
        assert!(count != 0 && first.checked_add(count).is_some_and(|n| n <= 32));
        Views { first, count }
    }));
}

pub fn simulation_menus(mask: Option<u32>) {
    MENU_MASK.set(mask);
}
pub(crate) fn simulated_focus(local: i32) -> Option<bool> {
    MENU_MASK
        .get()
        .map(|mask| (0..32).contains(&local) && mask & (1 << local) != 0)
}
pub fn pause_policy(all: bool) {
    ALL.set(all);
}
pub fn reset_pause() {
    REQUEST.set(false);
    RELEASE.set(false);
    HELD.set(false);
}
pub fn held() -> bool {
    HELD.get()
}
pub(crate) fn set_hold(on: bool) {
    HELD.set(on);
}
pub fn take_pause() -> bool {
    REQUEST.replace(false)
}
pub fn take_resume() -> bool {
    RELEASE.replace(false)
}
pub fn ending() -> bool {
    RETURN.get()
}

// Menu bindings deal in physical controllers. Commands and lobby membership
// refer to seats in the complete simulation, including the other machines.
pub(crate) fn seat(local: u32) -> Option<u32> {
    match LOCAL.get() {
        Some(v) => (local < v.count).then(|| v.first + local),
        None => Some(local),
    }
}
pub(crate) fn can_pause(local: u32) -> bool {
    seat(local).is_some_and(|s| s == 0 || ALL.get())
}
pub(crate) fn pause(local: u32, on: bool) -> bool {
    if !linked() || !can_pause(local) {
        return false;
    }
    // Closing the shortcut before the next sample cancels it. Once the
    // request is in flight we must still reach the barrier to resume.
    if on {
        RELEASE.set(false);
        REQUEST.set(!held());
    } else if !REQUEST.replace(false) {
        RELEASE.set(true);
    }
    true
}

pub(crate) fn local_count() -> Option<u32> {
    LOCAL.get().map(|v| v.count)
}

pub(crate) fn vacant(
    count: u32,
    keyboard: i32,
    mut occupied: impl FnMut(i32) -> bool,
) -> Option<u32> {
    // Seat zero belongs to the device that opened the host/join screen,
    // including while that controller is temporarily unplugged.
    (1..count).find(|&i| i as i32 != keyboard && !occupied(i as i32))
}

pub(crate) fn linked() -> bool {
    LOCAL.get().is_some()
}

/// Menu requests arrive outside simulation. Only the host may publish an
/// end marker, which takes effect at the same command boundary on all peers.
pub(crate) fn request_end() -> Option<bool> {
    LOCAL.get().map(|v| {
        if v.first != 0 {
            return false;
        }
        RETURN.set(true);
        true
    })
}
pub fn take_end() -> bool {
    RETURN.replace(false)
}

/// Only active while composing the scene and HUD. Never change the lobby
/// team's global controller indices, including when a script saves a game.
pub(crate) fn display() -> Option<Views> {
    DISPLAY.get()
}
pub(crate) fn camera(index: i32) -> i32 {
    display().map_or(index, |v| index.saturating_add(v.first as i32))
}
pub(super) fn local_device(index: u32) -> Option<u32> {
    match LOCAL.get() {
        Some(v) => index.checked_sub(v.first).filter(|i| *i < v.count),
        None => Some(index),
    }
}
pub(crate) fn device(index: u32) -> Option<u32> {
    match display() {
        Some(v) => index.checked_sub(v.first).filter(|i| *i < v.count),
        None => Some(index),
    }
}

pub(crate) struct Present(Option<Views>);
impl Drop for Present {
    fn drop(&mut self) {
        DISPLAY.set(self.0);
    }
}

#[must_use]
pub(crate) fn present(cameras: i32, dialogue: bool) -> Present {
    // Dialogue and preview scenes own camera zero. A map may still be
    // constructing its cameras on the first frame after a transition.
    let visible = LOCAL
        .get()
        .filter(|v| !dialogue && (v.first + v.count) as i32 <= cameras);
    Present(DISPLAY.replace(visible))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_local_overlay_must_not_change_the_simulated_controllers() {
        allocate(Some((2, 2)));
        simulation_menus(Some(1 << 2));
        assert_eq!(simulated_focus(0), Some(false));
        assert_eq!(simulated_focus(2), Some(true));
        assert_eq!(simulated_focus(-1), Some(false));
        simulation_menus(None);
        assert_eq!(simulated_focus(2), None);
        allocate(None);
    }
    #[test]
    fn pause_controls_use_global_seats_and_clear_at_a_new_session() {
        allocate(Some((3, 2)));
        assert_eq!(seat(0), Some(3));
        assert!(!pause(0, true));
        pause_policy(true);
        assert!(!pause(2, true));
        assert!(pause(1, true));
        assert!(pause(1, false));
        assert!(!take_pause() && !take_resume());
        assert!(pause(0, true));
        assert!(take_pause());
        assert!(pause(0, false));
        assert!(take_resume());
        set_hold(true);
        assert!(pause(1, false));
        allocate(Some((0, 2)));
        assert!(!take_resume() && !held());
        assert!(pause(0, true) && !pause(1, true));
        allocate(None);
        assert!(!take_pause());
    }
    #[test]
    fn additional_devices_never_take_a_remote_or_reserved_seat() {
        assert_eq!(vacant(1, -1, |_| false), None);
        assert_eq!(vacant(3, 1, |_| false), Some(2));
        assert_eq!(vacant(3, 1, |i| i == 2), None);
        assert_eq!(vacant(3, -1, |i| i == 2), Some(1));
        allocate(Some((1, 2)));
        assert_eq!(request_end(), Some(false));
        assert!(!take_end());
        allocate(Some((0, 1)));
        assert_eq!(request_end(), Some(true));
        assert!(take_end());
        assert!(!take_end());
        allocate(None);
        assert_eq!(request_end(), None);
    }
    #[test]
    fn simulated_indices_survive_a_split_guest_frame() {
        allocate(Some((2, 2)));
        assert_eq!(device(3), Some(3));
        {
            let _screen = present(5, false);
            assert_eq!(display().unwrap().count, 2);
            assert_eq!(
                [device(0), device(1), device(2), device(3), device(4)],
                [None, None, Some(0), Some(1), None]
            );
            assert_eq!((camera(0), camera(1)), (2, 3));
            {
                let _authored = present(5, true);
                assert_eq!(camera(0), 0);
            }
            assert_eq!(camera(0), 2);
        }
        assert_eq!(camera(0), 0);
        assert_eq!(device(2), Some(2));
        let _too_early = present(2, false);
        assert!(display().is_none());
        allocate(None);
    }
}
