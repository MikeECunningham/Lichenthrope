//! One reward sample per living object identity. A numeric ID (and even
//! the storage backing it) can be reused between two 350 ms XP sweeps.
use super::*;
use crate::view::tree::lookup::Key;

#[repr(C)]
struct Sample {
    actor: Ptr,
    equipment: f64,
    sample_until: f64,
    engaged: bool,
    defeated: bool,
}

const _: () = {
    use std::mem::offset_of;
    assert!(size_of::<Sample>() == 32);
    assert!(offset_of!(Sample, actor) == SPAWN_ACTOR);
    assert!(offset_of!(Sample, equipment) == SPAWN_EQUIPMENT);
    assert!(offset_of!(Sample, sample_until) == SPAWN_SAMPLE_UNTIL);
    assert!(offset_of!(Sample, engaged) == SPAWN_ENGAGED);
    assert!(offset_of!(Sample, defeated) == SPAWN_DEFEATED);
};

impl Sample {
    fn new(actor: Ptr, now: f64, equipment: f64) -> Self {
        Self {
            actor,
            equipment,
            sample_until: now + 1800.0,
            engaged: false,
            defeated: false,
        }
    }

    fn sampling(&self, now: f64) -> bool {
        !self.engaged && now <= self.sample_until
    }
}

pub(super) unsafe fn observe(actor: Ptr) -> Ptr {
    unsafe {
        let mut id = ffi::object_get_id(actor);
        let entry = ffi::map_at_3(ffi::global_spawns(), (&raw mut id).cast());
        let row = entry.cast::<Sample>();
        let now = ffi::online_clock_ms();
        if (*row).actor != actor {
            let gear = ffi::friendly_progression_anonymous_namespace_spawn_equipment(actor);
            row.write(Sample::new(actor, now, gear));
        } else if (*row).sampling(now) {
            // Attachment messages and the director can add equipment after
            // spawn. Disarming the opponent never lowers the award.
            let gear = ffi::friendly_progression_anonymous_namespace_spawn_equipment(actor);
            if (*row).equipment < gear {
                (*row).equipment = gear;
            }
        }
        entry
    }
}

/// Called before the ID becomes available for reassignment. Another scene
/// can have the same ID, so confirm ownership while the object is still live.
pub(crate) unsafe fn retire(mut id: i32, actor: Ptr) {
    unsafe {
        let table = ffi::global_spawns();
        let key = (&raw mut id).cast();
        if let Some(pair) = Key::Signed.pair(table, key)
            && (*pair.add(PAIR_SECOND).cast::<Sample>()).actor == actor
        {
            ffi::map_erase_7(table, key);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sampling_ends_at_engagement_or_1800_ms_after_spawn() {
        let mut sample = Sample::new(std::ptr::dangling_mut(), 1200., 13.);
        assert!(sample.sampling(3000.));
        assert!(!sample.sampling(3000.01));
        sample.engaged = true;
        assert!(!sample.sampling(1201.));
    }
}
