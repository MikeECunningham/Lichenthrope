//! Animation events and score notices both hold a signed word followed
//! by an owned byte string. Construct strings at their final deque location.
//! A partially loaded queue never replaces pending gameplay notifications.
use super::{Archive, Format, Name, Result, Word, record};
use crate::{
    Ptr, Storage, text,
    view::{self, element::Ops},
};

record!(Event(40, 8) {0 => Word, 8 => Name});
pub(crate) struct EventQueue;

unsafe extern "C" fn init(event: Ptr) {
    unsafe {
        event.cast::<i32>().write(0);
        text::empty(event.add(8));
    }
}

unsafe extern "C" fn free(event: Ptr) {
    unsafe { text::destroy(event.add(8)) }
}

unsafe extern "C" fn copy(dst: Ptr, event: Ptr) {
    unsafe {
        dst.cast::<i32>().write(event.cast::<i32>().read());
        text::copy(dst.add(8), event.add(8));
    }
}

const EVENTS: Ops = Ops::copying(Event::SIZE, init, free, copy);

impl Format for EventQueue {
    const SIZE: usize = 80;
    const ALIGN: usize = 8;
    unsafe fn init(p: Ptr) {
        unsafe { EVENTS.deque_init(p) }
    }
    unsafe fn release(p: Ptr) {
        unsafe { EVENTS.deque_release(p) }
    }
    unsafe fn visit(p: Ptr, archive: &mut impl Archive) -> Result<()> {
        unsafe extern "C" fn dispose(p: Ptr) {
            unsafe { EventQueue::release(p) }
        }
        unsafe {
            let ops = &EVENTS;
            let count = u32::try_from(ops.deque_size(p)).map_err(|_| "event count overflow")?;
            let n = archive.word(count)?;
            if n > 1 << 20 {
                return Err("too many events");
            }
            if !archive.reading() {
                for i in 0..count {
                    Event::visit(ops.deque_at(p, u64::from(i)), archive)?;
                }
                return Ok(());
            }
            let owner = std::pin::pin!(Storage::<80>::new(Some(dispose)));
            let feed = owner.create(|d| Self::init(d));
            for _ in 0..n {
                ops.deque_emplace(feed, false, |entry| Event::init(entry));
                Event::visit(ops.deque_back(feed), archive)?;
            }
            view::deque::swap(feed, p);
        }
        Ok(())
    }
}

// Keep a single ordering for the fields that occur in both streams.
