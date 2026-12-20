//! The recording serial includes work that hasn't been submitted yet. An idle
//! wait during a resize doesn't cover those references, but its fence will.
// SPDX-License-Identifier: Apache-2.0
#![forbid(unsafe_code)]
use std::{cell::RefCell, collections::VecDeque};

use crate::Ptr;
/// Driver handles are recorded inline. Only composite resources with
/// ownership of additional data require a boxed destructor.
pub(crate) enum Release {
    Image(Ptr, Ptr),
    Buffer(Ptr, Ptr),
    View(ash::vk::ImageView),
    BufferView(ash::vk::BufferView),
    Acceleration(ash::vk::AccelerationStructureKHR),
    Sampler(ash::vk::Sampler),
    Pipeline(ash::vk::Pipeline),
    Group(Box<dyn FnOnce()>),
}

struct Action {
    after: u64,
    release: Release,
}

thread_local! {
    static PENDING:RefCell<VecDeque<Action>>=const {RefCell::new(VecDeque::new())};
}

pub(super) fn defer(after: u64, release: impl FnOnce() + 'static) {
    enqueue(after, Release::Group(Box::new(release)))
}

pub(super) fn enqueue(after: u64, release: Release) {
    PENDING.with_borrow_mut(|queue| queue.push_back(Action { after, release }));
}

pub(super) fn collect(completed: u64, mut finish: impl FnMut(Release)) {
    // Release outside the borrow. Destroying a resource can queue dependent work.
    while let Some(action) =
        PENDING.with_borrow_mut(|queue| queue.pop_front_if(|a| a.after <= completed))
    {
        finish(action.release)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn finish(r: Release) {
        let Release::Group(f) = r else {
            panic!("group expected")
        };
        f()
    }
    #[test]
    fn holds_in_flight_resources_and_runs_in_recording_order() {
        use std::rc::Rc;
        let calls = Rc::new(RefCell::new(vec![]));
        let a = calls.clone();
        defer(22, move || {
            a.borrow_mut().push(1);
            defer(23, move || a.borrow_mut().push(3));
        });
        let b = calls.clone();
        defer(22, move || b.borrow_mut().push(2));
        collect(21, finish);
        assert!(calls.borrow().is_empty());
        collect(22, finish);
        assert_eq!(*calls.borrow(), [1, 2]);
        collect(u64::MAX, finish);
        assert_eq!(*calls.borrow(), [1, 2, 3]);
    }
}
