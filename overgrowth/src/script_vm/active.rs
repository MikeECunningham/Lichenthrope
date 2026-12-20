//! Thread-local script activation and context extension slots. Altered
//! from AngelScript 2.32, see LICENSE. Share the SDK TLS and engine lock
//! with plug-ins, including code that requests the current invocation.
use super::{sdk::*, *};

unsafe extern "C-unwind" {
    #[link_name = "_ZN16asCThreadManager12GetLocalDataEv"]
    fn local_data() -> Ptr;
    fn lich_as_lock(engine: Ptr, write: bool);
    fn lich_as_unlock(engine: Ptr, write: bool);
}

pub(super) struct Guard {
    pub local: Ptr,
    ctx: Ptr,
}
impl Guard {
    pub(super) unsafe fn new(ctx: Ptr) -> Self {
        Self {
            ctx,
            local: unsafe { enter(ctx) },
        }
    }
}
impl Drop for Guard {
    fn drop(&mut self) {
        unsafe { leave(self.local, self.ctx) }
    }
}

#[unsafe(export_name = "asGetActiveContext")]
pub(super) unsafe extern "C-unwind" fn current() -> Ptr {
    unsafe {
        let local = local_data();
        if local.is_null() {
            return NULL;
        }
        let (data, len) = array(local, ACTIVE_CONTEXTS);
        if len == 0 {
            NULL
        } else {
            data.cast::<Ptr>().add(len as usize - 1).read()
        }
    }
}

#[unsafe(export_name = "_Z19asPushActiveContextP16asIScriptContext")]
pub(super) unsafe extern "C-unwind" fn enter(ctx: Ptr) -> Ptr {
    unsafe {
        let local = local_data();
        if local.is_null() {
            return NULL;
        }
        let stack = local.add(ACTIVE_CONTEXTS);
        let len = field::<u32>(stack, LENGTH);
        if len >= field::<u32>(stack, CAPACITY) {
            let Some(next) = len.checked_mul(2) else {
                return NULL;
            };
            lich_as_grow_words(local.add(ACTIVE_CONTEXTS), next.max(1));
            if len >= field::<u32>(stack, CAPACITY) {
                return NULL;
            }
        }
        field::<Ptr>(stack, DATA)
            .cast::<Ptr>()
            .add(len as usize)
            .write(ctx);
        stack.add(LENGTH).cast::<u32>().write(len + 1);
        local
    }
}

#[unsafe(export_name = "_Z18asPopActiveContextP18asCThreadLocalDataP16asIScriptContext")]
pub(super) unsafe extern "C-unwind" fn leave(local: Ptr, ctx: Ptr) {
    unsafe {
        if local.is_null() {
            return;
        }
        let (data, len) = array(local, ACTIVE_CONTEXTS);
        if len > 0 && data.cast::<Ptr>().add(len as usize - 1).read() == ctx {
            local
                .add(ACTIVE_CONTEXTS + LENGTH)
                .cast::<u32>()
                .write(len - 1);
        }
    }
}

#[unsafe(export_name = "_ZNK10asCContext9GetEngineEv")]
pub(super) unsafe extern "C-unwind" fn engine(ctx: Ptr) -> Ptr {
    unsafe { field(ctx, ENGINE) }
}
#[unsafe(export_name = "_ZN10asCContext17GetSystemFunctionEv")]
pub(super) unsafe extern "C-unwind" fn system_function(ctx: Ptr) -> Ptr {
    unsafe { field(ctx, CALLING) }
}

struct Lock {
    engine: Ptr,
    write: bool,
}
impl Lock {
    unsafe fn acquire(ctx: Ptr, write: bool) -> Self {
        unsafe {
            let engine = engine(ctx);
            lich_as_lock(engine, write);
            Self { engine, write }
        }
    }
}
impl Drop for Lock {
    fn drop(&mut self) {
        unsafe {
            lich_as_unlock(self.engine, self.write);
        }
    }
}

pub(super) unsafe fn slot(data: Ptr, key: usize) -> Option<*mut Ptr> {
    unsafe {
        let (slots, len) = array(data, 0);
        for i in (0..len as usize).step_by(2) {
            if slots.cast::<usize>().add(i).read() == key {
                return Some(slots.cast::<Ptr>().add(i + 1));
            }
        }
        None
    }
}

#[unsafe(export_name = "_ZNK10asCContext11GetUserDataEm")]
pub(super) unsafe extern "C-unwind" fn get(ctx: Ptr, key: usize) -> Ptr {
    unsafe {
        let _lock = Lock::acquire(ctx, false);
        // Copy before releasing the lock. Appending another key can
        // reallocate the array of pairs immediately after unlock.
        slot(ctx.add(USER_DATA), key).map_or(NULL, |s| s.read())
    }
}

#[unsafe(export_name = "_ZN10asCContext11SetUserDataEPvm")]
pub(super) unsafe extern "C-unwind" fn set(ctx: Ptr, value: Ptr, key: usize) -> Ptr {
    unsafe {
        let _lock = Lock::acquire(ctx, true);
        set_data(ctx.add(USER_DATA), key, value)
    }
}

pub(super) unsafe fn set_data(slots: Ptr, key: usize, value: Ptr) -> Ptr {
    unsafe {
        if let Some(p) = slot(slots, key) {
            return p.replace(value);
        }
        let n = field::<u32>(slots, LENGTH);
        let Some(needed) = n.checked_add(2) else {
            return NULL;
        };
        if needed > field::<u32>(slots, CAPACITY) {
            lich_as_grow_words(slots, needed.max(n.saturating_mul(2)));
            if needed > field::<u32>(slots, CAPACITY) {
                return NULL;
            }
        }
        let p = field::<Ptr>(slots, DATA).cast::<usize>().add(n as usize);
        p.write(key);
        p.add(1).cast::<Ptr>().write(value);
        slots.add(LENGTH).cast::<u32>().write(needed);
        NULL
    }
}
