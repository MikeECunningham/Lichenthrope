//! Shared, independent game options. The scene owner writes settings between
//! jobs. Workers can sample one option without borrowing UI or engine memory.
#![forbid(unsafe_code)]

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};

/// A flag is the entire value. It never publishes other data, so a relaxed
/// load is sufficient. Use a resource or a lock for compound state instead.
pub(crate) struct Switch(AtomicBool);

impl Switch {
    pub const fn new(value: bool) -> Self {
        Self(AtomicBool::new(value))
    }

    #[inline]
    pub fn get(&self) -> bool {
        self.0.load(Relaxed)
    }

    #[inline]
    pub fn set(&self, value: bool) {
        self.0.store(value, Relaxed);
    }

    #[inline]
    pub fn replace(&self, value: bool) -> bool {
        self.0.swap(value, Relaxed)
    }

    /// Give a widget a local value. In particular, a window left open
    /// must not overwrite a change made by a nested callback.
    pub fn edit<R>(&self, edit: impl FnOnce(&mut bool) -> R) -> R {
        let old = self.get();
        let mut value = old;
        let result = edit(&mut value);
        if old != value {
            self.set(value);
        }
        result
    }
}

// The VM registers a few float lvalues for the entire engine lifetime.
// Use the atomics' own storage for these, so script assignment and Rust
// observe one value. A VM write is exclusive (on the script thread,
// outside worker scopes). Numeric reads do not borrow the entire timer.
pub(crate) struct Scalar(AtomicU32);
impl Scalar {
    pub(crate) const fn new(value: f32) -> Self {
        Self(AtomicU32::new(value.to_bits()))
    }
    #[inline]
    pub(crate) fn get(&self) -> f32 {
        f32::from_bits(self.0.load(Relaxed))
    }
    #[inline]
    pub(crate) fn set(&self, value: f32) {
        self.0.store(value.to_bits(), Relaxed);
    }
    pub(crate) fn property(&'static self) -> crate::Ptr {
        self.0.as_ptr().cast()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_can_close_via_another_control() {
        let open = Switch::new(true);
        open.edit(|local| {
            assert!(*local);
            open.set(false);
        });
        assert!(!open.get());
        open.edit(|local| *local = true);
        assert!(open.get());
    }
}
