//! Script registrations and lifetime callbacks implemented by the Rust host.
//! Keep the storage ABI explicit for opaque owners. A returned engine
//! string uses a caller-supplied destination in the first argument, and
//! returns that same pointer. These symbols are only taken by address.
use crate::Ptr;

unsafe extern "C" {
    // engine_math.rs consumes the deterministic stream for the active actor.
    #[link_name = "_Z17RangedRandomFloatff"]
    pub(crate) fn ranged_random_float(min: f32, max: f32) -> f32;

    #[link_name = "_Z25GetRotationBetweenVectorsRK4vec3S1_R10quaternion"]
    pub(crate) fn rotation_between(a: *const [f32; 3], b: *const [f32; 3], out: *mut [f32; 4]);
    // ai.rs
    // awareness.rs
    pub(crate) fn lich_attack_memory(
        friendly: bool,
        awake: bool,
        origin: &[f32; 3],
        last: &[f32; 3],
        id: i32,
        best: &mut i32,
        score: &mut f32,
    );
    pub(crate) fn lich_escort_engage(
        fighting: bool,
        target: i32,
        time: f32,
        grace: f32,
        until: &mut f32,
        aggressor: &mut i32,
    ) -> bool;
    pub(crate) fn lich_escort_poll(
        player: i32,
        time: f32,
        interval: f32,
        previous: &mut i32,
        aggressor: &mut i32,
        until: &mut f32,
        next: &mut f32,
    ) -> bool;
    pub(crate) fn lich_focus(
        controlled: bool,
        origin: &[f32; 3],
        facing: &[f32; 3],
        target: &[f32; 3],
        id: i32,
        best: &mut i32,
        score: &mut f32,
    );
    pub(crate) fn lich_guard_sight(
        patrol: bool,
        hidden: i32,
        duck: f32,
        speed_sq: f32,
        distance_sq: f32,
        range: f32,
        seen: &mut f32,
    ) -> bool;
    pub(crate) fn lich_guard_threshold(seen: &mut f32, count: i32, fade: f32) -> i32;
    pub(crate) fn lich_interest(observer: &[f32; 3], target: &[f32; 3]) -> f32;
    pub(crate) fn lich_recent_damage(damage: f32, actor_time: f32) -> bool;
    // chronicle/environment.rs
    pub(crate) fn lich_ledge_assist(seat: i32, local: bool) -> bool;
    // chronicle/library.rs
    pub(crate) fn lich_film_browse(set: bool, value: bool) -> bool;
    pub(crate) fn lich_film_count(refresh: bool) -> i32;
    pub(crate) fn lich_film_label(out: Ptr, index: i32, field: i32) -> Ptr;
    pub(crate) fn lich_film_open(out: Ptr, index: i32, play: bool) -> Ptr;
    // combat.rs
    // defense.rs
    pub(crate) fn lich_active_block(
        allowed: bool,
        wants: bool,
        now: f32,
        dt: f32,
        window: f32,
        active: &mut bool,
        start: &mut f32,
        remaining: &mut f32,
        recharge: &mut f32,
    );
    pub(crate) fn lich_active_dodge(
        moving: bool,
        ground: bool,
        flip: bool,
        free: bool,
        wants: bool,
        last: f32,
        now: f32,
    ) -> bool;
    pub(crate) fn lich_can_block(
        awake: bool,
        knife: i32,
        state: i32,
        thrown: bool,
        stun: f32,
        grounded: bool,
        flipping: bool,
    ) -> bool;
    pub(crate) fn lich_flinch(
        now: f32,
        last: f32,
        plant: f32,
        speed: f32,
        stiffness: &mut f32,
        target: &mut f32,
        damping: &mut f32,
    );
    pub(crate) fn lich_impact_orientation(impact: &[f32; 3], dir: &[f32; 3], out: &mut [f32; 3]);
    pub(crate) fn lich_tilt(ground: bool, frames: i32, current: &mut [f32; 3], target: &[f32; 3]);
    // flight.rs
    // host_directory.rs
    // ledge.rs
    pub(crate) fn lich_grip_clock(time: &mut f32, speed: f32, step: f32, end: f32) -> bool;
    pub(crate) fn lich_grip_weight(time: f32, start: f32, end: f32, duration: f32) -> f32;
    pub(crate) fn lich_ledge_finish(
        y: f32,
        vy: f32,
        target: f32,
        controlled: bool,
        frames: i32,
    ) -> i32;
    pub(crate) fn lich_ledge_inertia(dir: &[f32; 3], display: &[f32; 3], frames: i32) -> f32;
    // lobby_variants.rs
    // player.rs
    pub(crate) fn lich_player_attack(ground: bool, crouch: bool, front: bool) -> i32;
    pub(crate) fn lich_player_draw(
        left: bool,
        right: bool,
        prefer_left: bool,
        slot_l: i32,
        slot_r: i32,
    ) -> i32;
    pub(crate) fn lich_player_drop(
        pickup: bool,
        low: bool,
        no_target: bool,
        pitch: f32,
        grab: bool,
        choke: bool,
    ) -> i32;
    pub(crate) fn lich_player_hold(
        grab: bool,
        dt: f32,
        ledge: bool,
        crouch: bool,
        timer: &mut f32,
        armed: &mut bool,
        pressed: &mut bool,
    );
    pub(crate) fn lich_player_item(
        current: i32,
        down: bool,
        long: bool,
        primary: i32,
        left: i32,
        right: i32,
    ) -> i32;
    pub(crate) fn lich_player_item_action(
        controlled: bool,
        wolf: bool,
        current: i32,
        action: i32,
    ) -> bool;
    pub(crate) fn lich_player_ledge(auto: bool, release: bool, grab: bool) -> bool;
    pub(crate) fn lich_player_pickup(primary: i32, secondary: i32, duck: f32) -> bool;
    pub(crate) fn lich_player_velocity(
        facing: &[f32; 3],
        y: f32,
        x: f32,
        walk: bool,
        speed: f32,
        approach: bool,
        pickup: &[f32; 3],
        out: &mut [f32; 3],
    );
    // regroup.rs
    pub(crate) fn lich_regroup_free(plan: Ptr);
}

// Values shared by callbacks between the game and its Bevy host. These
// use the native by-value ABI. A Span borrows exactly len bytes for a
// single call, including any embedded NUL.
#[repr(C)]
pub(crate) struct Span {
    pub ptr: Ptr,
    pub len: usize,
}
#[repr(C)]
pub(crate) struct Reply {
    context: Ptr,
    write: *const (),
}
