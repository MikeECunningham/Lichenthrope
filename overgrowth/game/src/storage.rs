//! Transient storage for C++ library objects used by translated game logic.
//! A value is initialized in its final location. No object is copied or moved
//! by Rust after construction. Its owning scope runs the registered destructor.

pub(crate) type Ptr = *mut u8;
pub(crate) type Dtor = unsafe extern "C" fn(Ptr);
use std::{marker::PhantomPinned, mem::MaybeUninit, pin::Pin};

/// Construction routines either write a destination or return its address
/// after writing it. Only those two forms initialize a storage slot.
pub(crate) trait Initialization {
    fn verify(self, target: Ptr);
}
impl Initialization for () {
    #[inline]
    fn verify(self, _: Ptr) {}
}
impl Initialization for Ptr {
    #[inline]
    fn verify(self, target: Ptr) {
        debug_assert_eq!(self, target, "constructor returned a different address");
    }
}

#[repr(C, align(16))]
pub(crate) struct Storage<const N: usize> {
    bytes: MaybeUninit<[u8; N]>,
    dtor: Option<Dtor>,
    alive: bool,
    // A short string or an intrusive container header may point inside
    // its own payload. Require a stable address before initialization.
    _pinned: PhantomPinned,
}
impl<const N: usize> Storage<N> {
    pub(crate) const fn new(dtor: Option<Dtor>) -> Self {
        Self {
            bytes: MaybeUninit::uninit(),
            dtor,
            alive: false,
            _pinned: PhantomPinned,
        }
    }
    /// Borrow the initialized payload for a const SDK call. The mutable
    /// pointer type matches the erased ABI. Writing through it is forbidden.
    pub(crate) fn address(&self) -> Ptr {
        assert!(self.alive);
        self.bytes.as_ptr().cast::<u8>().cast_mut()
    }

    /// Borrow an initialized record for an in-place operation on its contents.
    pub(crate) fn address_mut(self: Pin<&mut Self>) -> Ptr {
        assert!(self.alive);
        // SAFETY: only return the byte address. The pin is never moved.
        unsafe { self.get_unchecked_mut().bytes.as_mut_ptr().cast() }
    }

    /// # Safety
    /// The initializer must construct exactly one object of the layout and
    /// destructor registered here. The slot must be unused. Its address must
    /// stay stable until destruction. A constructor may not unwind across FFI.
    pub(crate) unsafe fn create<R: Initialization>(
        self: Pin<&mut Self>,
        f: impl FnOnce(Ptr) -> R,
    ) -> Ptr {
        assert!(!self.alive, "native object initialized twice");
        // SAFETY: only initialize the payload through its final address.
        // Neither the slot nor its contents can move before Drop runs.
        let slot = unsafe { self.get_unchecked_mut() };
        let target = slot.bytes.as_mut_ptr().cast::<u8>();
        f(target).verify(target);
        slot.alive = true;
        target
    }
    /// # Safety
    /// All-zero bytes must form a valid instance, including at destruction.
    pub(crate) unsafe fn zeroed(self: Pin<&mut Self>) -> Ptr {
        unsafe { self.create(|p| p.write_bytes(0, N)) }
    }
    /// # Safety
    /// T must match the declared native object ABI, including its destructor.
    pub(crate) unsafe fn put<T: Copy>(self: Pin<&mut Self>, v: T) -> Ptr {
        const { assert!(size_of::<T>() == N && align_of::<T>() <= 16) }
        unsafe { self.create(|p| p.cast::<T>().write(v)) }
    }
}
impl<const N: usize> Drop for Storage<N> {
    fn drop(&mut self) {
        if self.alive
            && let Some(destroy) = self.dtor
        {
            unsafe { destroy(self.bytes.as_mut_ptr().cast()) }
        }
    }
}
pub(crate) unsafe fn zero_bytes(ptr: Ptr, n: usize) {
    if n != 0 {
        unsafe { ptr.write_bytes(0, n) }
    }
}
pub(crate) unsafe fn copy_bytes(src: Ptr, dst: Ptr, n: usize) {
    if n != 0 {
        unsafe { std::ptr::copy(src, dst, n) }
    }
}
// One portable atexit entry per singleton preserves the order relative to
// driver callbacks as well. Keep typed references, not erased pointers to
// objects with guessed sizes. Destructors may in turn initialize a singleton.
trait Finalize: Sync {
    unsafe fn finish(&'static self);
}
static FINALIZERS: std::sync::Mutex<Vec<&'static dyn Finalize>> = std::sync::Mutex::new(Vec::new());

// Also built by the standalone ABI checks with rustc and no Cargo dependencies.
unsafe extern "C" {
    fn atexit(callback: extern "C" fn()) -> std::ffi::c_int;
}

extern "C" fn finish_one() {
    let next = FINALIZERS.lock().unwrap_or_else(|e| e.into_inner()).pop();
    if let Some(value) = next {
        // SAFETY: only initialized, process-lifetime slots are registered.
        // Pop before destroying so this call cannot deadlock or run twice.
        unsafe { value.finish() };
    }
}

// Construct a game singleton in place on its first actual use.
pub(crate) struct OnceValue<const N: usize> {
    once: std::sync::Once,
    state: std::cell::UnsafeCell<Storage<N>>,
}
// SAFETY: Once synchronizes construction and publishes a stable address.
// Access to the object itself is exclusively via unsafe get(). Callers still
// have to obey the thread affinity and locking rules for that class.
unsafe impl<const N: usize> Sync for OnceValue<N> {}

impl<const N: usize> Finalize for OnceValue<N> {
    unsafe fn finish(&'static self) {
        // SAFETY: get() requires users to stop accessing the slot at shutdown.
        unsafe { self.state.get().drop_in_place() }
    }
}

impl<const N: usize> OnceValue<N> {
    pub(crate) const fn new(drop: Option<Dtor>) -> Self {
        Self {
            once: std::sync::Once::new(),
            state: std::cell::UnsafeCell::new(Storage::new(drop)),
        }
    }
    /// # Safety
    /// The initializer must satisfy Storage::create. Synchronize mutations
    /// after first access and never access a singleton after its teardown.
    pub(crate) unsafe fn get(&'static self, init: impl FnOnce(Ptr)) -> Ptr {
        let data = self.state.get();
        self.once.call_once(|| unsafe {
            let root = &mut *data;
            // The singleton lives in static storage until its registered
            // process-exit destructor runs in place.
            Pin::new_unchecked(&mut *root).create(|address| {
                address.write_bytes(0, N);
                init(address)
            });
            if root.dtor.is_some() {
                let mut stack = FINALIZERS.lock().unwrap_or_else(|e| e.into_inner());
                stack.reserve(1);
                assert_eq!(atexit(finish_one), 0);
                stack.push(self);
            }
        });
        unsafe { (&raw mut (*data).bytes).cast::<u8>() }
    }
}

#[inline]
pub(crate) fn c_text(text: &'static std::ffi::CStr) -> Ptr {
    text.as_ptr().cast_mut().cast()
}
#[inline]
pub(crate) fn array_element<const STRIDE: usize>(base: Ptr, index: isize) -> Ptr {
    base.wrapping_offset(index.wrapping_mul(STRIDE as isize))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn singleton_shutdown_preserves_interleaved_exit_order() {
        const CHILD: &str = "LICH_TEST_FINALIZER_ORDER";
        if std::env::var_os(CHILD).is_some() {
            unsafe extern "C" fn record(address: Ptr) {
                eprint!("[drop {}]", unsafe { address.read() });
            }
            extern "C" fn driver() {
                eprint!("[driver]");
            }
            static FIRST: OnceValue<1> = OnceValue::new(Some(record));
            static SECOND: OnceValue<32> = OnceValue::new(Some(record));
            unsafe {
                FIRST.get(|p| p.write(1));
                assert_eq!(atexit(driver), 0);
                SECOND.get(|p| p.write(2));
                FIRST.get(|_| unreachable!());
            }
            return;
        }
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .arg("singleton_shutdown_preserves_interleaved_exit_order")
            .env(CHILD, "1")
            .output()
            .unwrap();
        let log = String::from_utf8_lossy(&output.stderr);
        assert!(
            output.status.success() && log.contains("[drop 2][driver][drop 1]"),
            "{log}"
        );
    }

    #[test]
    fn temporary_runs_only_its_own_destructor_once() {
        static TOTAL: AtomicUsize = AtomicUsize::new(0);
        unsafe extern "C" fn add(ptr: Ptr) {
            TOTAL.fetch_add(unsafe { ptr.cast::<usize>().read() }, Ordering::SeqCst);
        }
        let empty = Storage::<8>::new(Some(add));
        drop(empty);
        {
            let stored = std::pin::pin!(Storage::<8>::new(Some(add)));
            let first = unsafe { stored.put(23usize) };
            assert_eq!(first as usize % 16, 0);
            assert_eq!(TOTAL.load(Ordering::SeqCst), 0);
        }
        assert_eq!(TOTAL.load(Ordering::SeqCst), 23);
    }

    #[test]
    fn inline_pointer_survives_moving_the_pin_handle() {
        static VALID: AtomicUsize = AtomicUsize::new(0);
        unsafe extern "C" fn check(slot: Ptr) {
            let own_bytes = unsafe { slot.cast::<Ptr>().read() };
            if own_bytes == slot {
                VALID.fetch_add(1, Ordering::SeqCst);
            }
        }
        fn initialize(slot: Pin<&mut Storage<32>>) {
            unsafe { slot.create(|p| p.cast::<Ptr>().write(p)) };
        }
        {
            let slot = std::pin::pin!(Storage::<32>::new(Some(check)));
            initialize(slot);
            assert_eq!(VALID.load(Ordering::SeqCst), 0);
        }
        assert_eq!(VALID.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn simultaneous_first_access_initializes_once() {
        static SLOT: OnceValue<8> = OnceValue::new(None);
        static RUNS: AtomicUsize = AtomicUsize::new(0);
        std::thread::scope(|scope| {
            for _ in 0..12 {
                scope.spawn(|| unsafe {
                    let p = SLOT.get(|ptr| {
                        RUNS.fetch_add(1, Ordering::SeqCst);
                        ptr.cast::<usize>().write(1536);
                    });
                    assert_eq!(p.cast::<usize>().read(), 1536);
                });
            }
        });
        assert_eq!(RUNS.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn copies_may_overlap_and_empty_ranges_may_use_null_sentinels() {
        let mut bytes = [1u8, 2, 3, 4];
        let p = bytes.as_mut_ptr();
        unsafe {
            copy_bytes(p, p.add(1), 3);
            copy_bytes(crate::NULL, crate::NULL, 0);
            zero_bytes(crate::NULL, 0);
        }
        assert_eq!(bytes, [1, 1, 2, 3]);
    }
}
