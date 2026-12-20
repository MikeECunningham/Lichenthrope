//! Lifetime of an AngelScript context, altered from the 2.32 SDK.
//! See LICENSE. Contexts retain their engine until DetachEngine. Initialize
//! the SDK containers before placing the public register block at its fixed offset.
//! Free each stack block with the allocator that supplied it.
use super::{sdk::*, *};
pub(super) use lichenthrope_storage::release as sdk_delete;
use std::sync::atomic::{
    AtomicU32,
    Ordering::{AcqRel, Relaxed},
};

unsafe extern "C-unwind" {
    #[link_name = "_ZNK15asCScriptEngine6AddRefEv"]
    pub(super) fn retain_engine(engine: Ptr) -> i32;
    #[link_name = "_ZNK15asCScriptEngine7ReleaseEv"]
    pub(super) fn release_engine(engine: Ptr) -> i32;
    fn lich_as_context_members(ctx: Ptr);
    fn lich_as_drop_context_members(ctx: Ptr);
    #[link_name = "asFreeMem"]
    pub(super) fn lich_as_delete_array(data: Ptr);
}

unsafe fn initialize(c: Ptr, engine: Ptr, keep: bool) {
    unsafe {
        c.add(REF_COUNT).cast::<u32>().write(1);
        c.add(HOLD_ENGINE).cast::<bool>().write(keep);
        if keep {
            retain_engine(engine);
        }
        c.add(ENGINE).cast::<Ptr>().write(engine);
        for offset in [
            CURRENT,
            CALLING,
            ORIGINAL,
            INITIAL,
            CALLBACK_LINE_OBJECT,
            CALLBACK_EXCEPTION_OBJECT,
        ] {
            c.add(offset).cast::<Ptr>().write(NULL);
        }
        for offset in [
            BLOCK_SIZE,
            STACK_INDEX,
            ARG_SIZE,
            RESULT_SIZE,
            EXCEPTION_FUNCTION,
            EXCEPTION_COLUMN,
        ] {
            c.add(offset).cast::<u32>().write(0);
        }
        for offset in [
            IN_EXCEPTION,
            EXHAUSTED,
            UNBOUND,
            EXCEPTION_CALLBACK,
            LINE,
            SUSPEND,
            ABORT,
            EXTERNAL_SUSPEND,
        ] {
            c.add(offset).cast::<bool>().write(false);
        }
        c.add(EXCEPTION_SECTION).cast::<i32>().write(-1);
        c.add(EXCEPTION_LINE).cast::<i32>().write(-1);
        (*c.add(REGS).cast::<Registers>()).context = c;
        signals::set_state(c, context::UNINITIALIZED);
    }
}

#[unsafe(export_name = "_ZNK10asCContext6AddRefEv")]
unsafe extern "C-unwind" fn retain(c: Ptr) -> i32 {
    unsafe { AtomicU32::from_ptr(c.add(REF_COUNT).cast()).fetch_add(1, Relaxed) as i32 + 1 }
}

#[unsafe(export_name = "_ZNK10asCContext7ReleaseEv")]
unsafe extern "C-unwind" fn release(c: Ptr) -> i32 {
    unsafe {
        let count = AtomicU32::from_ptr(c.add(REF_COUNT).cast()).fetch_sub(1, AcqRel) - 1;
        if count == 0 {
            drop_members(c);
            lich_as_delete_array(c);
        }
        count as i32
    }
}

type Cleanup = unsafe extern "C-unwind" fn(Ptr);

pub(super) unsafe fn dispose_slots(c: Ptr, data: Ptr, engine: Ptr, hooks: usize) {
    unsafe {
        let mut n = 0;
        loop {
            let (slots, len) = array(data, 0);
            if n >= len {
                break;
            }
            let pair = slots.cast::<usize>().add(n as usize);
            n += 2;
            if pair.add(1).read() == 0 {
                continue;
            }
            let key = pair.read();
            let mut i = 0;
            // A cleanup callback can read, replace, or add a slot. Keep
            // its key by value and reacquire both arrays after each call.
            loop {
                let (all, count) = array(engine, hooks);
                if i >= count {
                    break;
                }
                let hook = all.add(i as usize * CLEANUP_BYTES);
                i += 1;
                if field::<usize>(hook, CLEANUP_KEY) == key {
                    field::<Cleanup>(hook, CLEANUP_FN)(c);
                }
            }
        }
        data.add(LENGTH).cast::<u32>().write(0);
    }
}

#[unsafe(export_name = "_ZN10asCContext12DetachEngineEv")]
unsafe extern "C-unwind" fn detach(c: Ptr) {
    unsafe {
        let engine = field::<Ptr>(c, ENGINE);
        if engine.is_null() {
            return;
        }
        loop {
            signals::abort(c);
            prepare::unprepare(c);
            if !inspect::nested(c, ptr::null_mut()) {
                break;
            }
        }
        let (blocks, len) = array(c, BLOCKS);
        for i in 0..len as usize {
            let p = blocks.cast::<Ptr>().add(i).read();
            if !p.is_null() {
                lich_as_delete_array(p);
            }
        }
        c.add(BLOCKS + LENGTH).cast::<u32>().write(0);
        c.add(BLOCK_SIZE).cast::<u32>().write(0);
        dispose_slots(c, c.add(USER_DATA), engine, CLEANUPS);
        if field::<bool>(c, HOLD_ENGINE) {
            release_engine(engine);
        }
        c.add(ENGINE).cast::<Ptr>().write(NULL);
    }
}

// Only a deleting virtual destructor invoked by a native plugin reaches
// operator delete. VM handles normally release via the registered asFreeMem.

pub(crate) const METHODS: [*const (); 56] = [
    retain as *const (),
    release as *const (),
    active::engine as *const (),
    prepare::prepare as *const (),
    prepare::unprepare as *const (),
    context::lich_as_execute as *const (),
    signals::abort as *const (),
    signals::suspend as *const (),
    signals::state as *const (),
    frames::lich_as_push_state as *const (),
    frames::lich_as_pop_state as *const (),
    inspect::nested as *const (),
    arguments::receiver as *const (),
    arguments::set_byte as *const (),
    arguments::set_word as *const (),
    arguments::set_dword as *const (),
    arguments::set_qword as *const (),
    arguments::set_float as *const (),
    arguments::set_double as *const (),
    arguments::set_address as *const (),
    arguments::set_object as *const (),
    arguments::set_var as *const (),
    arguments::address as *const (),
    result::byte as *const (),
    result::word as *const (),
    result::dword as *const (),
    result::qword as *const (),
    result::float as *const (),
    result::double as *const (),
    result::address as *const (),
    result::object as *const (),
    result::storage as *const (),
    exception::set_exception as *const (),
    exception::line_number as *const (),
    exception::function as *const (),
    exception::message as *const (),
    callbacks::set_exception as *const (),
    callbacks::clear_exception as *const (),
    callbacks::set_line as *const (),
    callbacks::clear_line as *const (),
    inspect::depth as *const (),
    inspect::function as *const (),
    inspect::line_number as *const (),
    locals::count as *const (),
    locals::name as *const (),
    locals::declaration_at as *const (),
    locals::type_at as *const (),
    locals::address as *const (),
    locals::visible as *const (),
    locals::receiver_type as *const (),
    locals::receiver as *const (),
    active::system_function as *const (),
    active::set as *const (),
    active::get as *const (),
    drop_members as *const (),
    delete as *const (),
];
crate::class::derived_class!("10asCContext","16asIScriptContext"; @table 56, METHODS);
#[unsafe(export_name = "_ZN10asCContextC1EP15asCScriptEngineb")]
pub(crate) unsafe extern "C-unwind" fn new(this: Ptr, engine: Ptr, keep: bool) {
    unsafe {
        this.cast::<*const ()>().write(VIRTUALS);
        lich_as_context_members(this);
        this.add(REGS).write_bytes(0, size_of::<Registers>());
        initialize(this, engine, keep);
    }
}
#[unsafe(export_name = "_ZN10asCContextC2EP15asCScriptEngineb")]
unsafe extern "C-unwind" fn new_base(this: Ptr, engine: Ptr, keep: bool) {
    unsafe { new(this, engine, keep) }
}
#[unsafe(export_name = "_ZN10asCContextD1Ev")]
pub(crate) unsafe extern "C-unwind" fn drop_members(this: Ptr) {
    unsafe {
        this.cast::<*const ()>().write(VIRTUALS);
        detach(this);
        lich_as_drop_context_members(this);
    }
}
#[unsafe(export_name = "_ZN10asCContextD2Ev")]
unsafe extern "C-unwind" fn drop_base(this: Ptr) {
    unsafe { drop_members(this) }
}
#[unsafe(export_name = "_ZN10asCContextD0Ev")]
unsafe extern "C-unwind" fn delete(this: Ptr) {
    unsafe {
        drop_members(this);
        sdk_delete(this, 576);
    }
}
