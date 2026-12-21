//! A standalone level can own its entire world in script. Validate its
//! recording while the card is selected, then switch timelines only after
//! the previous scene, scripts and recording have been disposed.
use std::cell::{Cell, RefCell};

pub type Start = Box<dyn FnOnce()>;
type Prepare = fn(i32, &str) -> Result<Start, String>;

struct Load {
    map: String,
    start: Start,
}

thread_local! {
    static PREPARE: Cell<Option<Prepare>> = const { Cell::new(None) };
    static NEXT: RefCell<Option<Load>> = const { RefCell::new(None) };
}

pub fn register(prepare: Prepare) {
    PREPARE.set(Some(prepare));
}

pub(crate) fn pending() -> bool {
    NEXT.with_borrow(Option::is_some)
}

pub(crate) fn queue(slot: i32, map: &[u8]) -> Result<(), String> {
    if pending() {
        return Err("A saved level is already opening.".into());
    }
    let map = std::str::from_utf8(map).map_err(|_| "Invalid saved level name.")?;
    let prepare = PREPARE.get().ok_or("The replay library is unavailable.")?;
    let start = prepare(slot, map)?;
    NEXT.set(Some(Load {
        map: map.to_owned(),
        start,
    }));
    Ok(())
}

pub(crate) fn cancel() {
    NEXT.take();
}

pub(crate) fn begin(map: &[u8]) {
    if let Some(request) = NEXT.take()
        && request.map.as_bytes() == map
    {
        (request.start)();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checked_load_is_consumed_once_by_the_selected_scene_only() {
        thread_local! {
            static OPENED: Cell<i32> = const { Cell::new(0) };
        }
        register(|slot, _| {
            if slot < 0 {
                return Err("missing".into());
            }
            Ok(Box::new(move || OPENED.set(OPENED.get() + 1)))
        });
        assert!(queue(-1, b"bad").is_err());
        assert!(!pending());
        queue(0, b"first").unwrap();
        assert!(queue(1, b"second").is_err());
        begin(b"second");
        begin(b"first");
        assert_eq!(OPENED.get(), 0);
        queue(1, b"first").unwrap();
        cancel();
        begin(b"first");
        assert_eq!(OPENED.get(), 0);
        queue(0, b"first").unwrap();
        assert_eq!(OPENED.get(), 0);
        begin(b"first");
        begin(b"first");
        assert_eq!(OPENED.get(), 1);
        PREPARE.set(None);
    }
}
