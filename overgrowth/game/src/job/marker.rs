//! The worker marker belongs to the thread running this kernel. Entering
//! a nested kernel restores the caller's marker on return or unwind. A
//! guard cannot cross to another worker.
#![forbid(unsafe_code)]
use std::{cell::Cell, marker::PhantomData};
thread_local! {
    static IN_JOB: Cell<bool> = const { Cell::new(false) };
}

pub fn inside() -> bool {
    IN_JOB.get()
}

#[must_use]
pub struct Guard {
    previous: bool,
    local: PhantomData<*const ()>,
}
impl Drop for Guard {
    fn drop(&mut self) {
        IN_JOB.set(self.previous);
    }
}

pub fn enter() -> Guard {
    Guard {
        previous: IN_JOB.replace(true),
        local: PhantomData,
    }
}

#[test]
fn marker_is_thread_local_and_restored_on_unwind() {
    assert!(!inside());
    let outer = enter();
    assert!(inside());
    std::thread::scope(|scope| {
        scope.spawn(|| {
            assert!(!inside());
            let result = std::panic::catch_unwind(|| {
                let _inner = enter();
                assert!(inside());
                panic!("simulated failed job");
            });
            assert!(result.is_err());
            assert!(!inside());
        });
        let _nested = enter();
        assert!(inside());
    });
    assert!(inside());
    drop(outer);
    assert!(!inside());
}
