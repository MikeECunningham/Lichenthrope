//! Attempt identity belongs to a recorded level. Both host and guest
//! can run NewSession while tearing it down. The identity must still be
//! available to the loader after the last game tick has retired.
use crate::Ptr;
use std::sync::RwLock;

static RETRY: RwLock<Option<(String, i32)>> = RwLock::new(None);

pub fn prepare(info: Option<(String, i32)>) {
    *RETRY.write().unwrap() = info;
}

pub(crate) unsafe fn write_id(dst: Ptr) -> bool {
    let guard = RETRY.read().unwrap();
    let Some((id, _)) = guard.as_ref() else {
        return false;
    };
    unsafe { crate::text::from_bytes(dst, id.as_ptr().cast_mut(), id.len() as u64) };
    true
}

pub(crate) fn wave_seed(previous: i32) -> Option<i32> {
    different_seed(
        RETRY.read().unwrap().as_ref().map(|(_, seed)| *seed),
        previous,
    )
}

fn different_seed(candidate: Option<i32>, previous: i32) -> Option<i32> {
    candidate.map(|seed| if seed == previous { seed ^ 1 } else { seed })
}

#[test]
fn retry_keeps_ordinary_lobby_rng_separate() {
    assert_eq!(different_seed(Some(11), 10), Some(11));
    assert_eq!(different_seed(Some(11), 11), Some(10));
    assert_eq!(different_seed(None, 8), None);
}
