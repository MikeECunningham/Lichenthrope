//! Read the level's difficulty sample and write results into the game
//! object's existing slots. Scaling and Survival use the same Rust director.
//! Enum arguments cross the script boundary as unsigned words.
use crate::{
    Ptr,
    director::{self, Budget, Factors, Plan, Sample},
};

pub(crate) unsafe extern "C" fn factors(out: Ptr, plan: i32, pressure: f32, rate: i32) {
    unsafe {
        out.cast::<Factors>()
            .write(director::factors(plan, pressure, rate));
    }
}

pub(crate) unsafe extern "C" fn equipment(out: Ptr, plan: i32, seed: u32, reserved: i32) {
    unsafe {
        out.cast::<Plan>()
            .write(director::equipment(plan, seed, reserved));
    }
}

pub(crate) unsafe extern "C" fn lich_encounter_budget(
    out: Ptr,
    s: Ptr,
    originals: i32,
    boss: bool,
    strength: i32,
    hotspot: u32,
    goal: i32,
    spawned: i32,
) {
    unsafe {
        out.cast::<Budget>().write(director::lich_encounter_budget(
            &*s.cast::<Sample>(),
            originals,
            boss,
            strength,
            hotspot,
            goal,
            spawned,
        ));
    }
}

pub(crate) unsafe extern "C" fn rank(plan: i32, option: u32) -> i32 {
    director::rank(plan, option as i32)
}

pub(crate) unsafe extern "C" fn options(s: Ptr) -> i32 {
    unsafe { director::options(&*s.cast::<Sample>()) }
}

pub(crate) unsafe extern "C" fn credits(s: Ptr) -> i32 {
    unsafe { director::credits(&*s.cast::<Sample>()) }
}

pub(crate) unsafe extern "C" fn lich_encounter_share(b: Ptr, slot: i32) -> i32 {
    unsafe { director::lich_encounter_share(&*b.cast::<Budget>(), slot) }
}
