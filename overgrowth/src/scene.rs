//! Host services for a synchronous scene tick. The game owns the object
//! list and the order of script calls. Workers only borrow independent rigs.
mod scavenge;

pub(crate) struct Coordinator;

// SAFETY: All closures are invoked in their original scope. Actor scripts
// stay on the main thread. Bevy joins all rigs before returning.
unsafe impl lichenthrope_game::SceneDriver for Coordinator {
    fn actors(update: impl FnOnce(), present: impl Fn(i32, *mut u8) -> bool) {
        let claims = scavenge::Batch::begin(crate::chronicle::floor_claim_key());
        update();
        // SAFETY: The game checks live actor identity before each delivery.
        unsafe { claims.finish(present) }
    }

    fn actor<T>(id: i32, after_pose: bool, run: impl FnOnce() -> T) -> T {
        crate::random::actor(id, after_pose, run)
    }

    fn batch<T: Sync>(rows: &[T], grain: i32, run: impl Fn(&T) + Sync) {
        crate::jobs::for_each(rows, grain, run);
    }
}
