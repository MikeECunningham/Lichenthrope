//! Native calls registered on a script function. The first 128 bytes remain
//! the AngelScript 2.32 calling-convention descriptor (see callable.rs).
//! Temporary message and debugger callbacks have no registered extension.
//! Plans contain only value classifications. The engine owns a separate
//! dispatch index for its live functions, including their code addresses.
//! Neither callers nor nested callbacks borrow the index while running.
use super::{Ptr, as_memory, callable, sdk};
use std::{mem::MaybeUninit, ptr, sync::OnceLock};

// Only the game's interned string factory promises immutable input storage
// and side-effect-free value copies. Other embedding applications may give
// their script string type observable constructors and destructors.
static INTERNED: OnceLock<usize> = OnceLock::new();

pub fn interned_literals<T: Sync>(factory: &'static T) {
    INTERNED.get_or_init(|| ptr::from_ref(factory).addr());
}

pub(crate) fn can_borrow_literals(factory: Ptr) -> bool {
    INTERNED.get() == Some(&factory.addr())
}

/// How the VM's four-byte stack slots become SysV arguments.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Parameter {
    Word,
    Byte,
    SignedByte,
    Half,
    SignedHalf,
    Bool,
    Wide,
    Float,
    Double,
    Dynamic,
    Value { bytes: u8, floating: bool },
    Invalid,
}

/// Small calls that fit entirely in the register banks on both supported
/// ABIs. Receiver placement is independent of the VM stack,
/// which always supplies it before any explicit arguments.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Registers {
    #[default]
    Full,
    // The generic ABI adapter still does the call. A short signature
    // with no argument cleanup can travel in the dispatch entry itself.
    Inline {
        parameters: [Parameter; 3],
        count: u8,
        convention: u8,
        words: u8,
        memory: bool,
        floating: bool,
        stack: bool,
        handle: bool,
    },
    Empty,
    Word,
    Wide,
    TwoWide,
    TwoWords,
    Receiver,
    ReceiverWide,
    WideReceiver,
    ReceiverWord,
    WordReceiver,
    Float,
    TwoFloats,
    ThreeFloats,
}

#[derive(Debug, Default)]
pub struct Plan {
    pub registers: Registers,
    pub parameters: Box<[Parameter]>,
    pub narrow_width: u32,
    pub stack_result: bool,
    pub object_result: bool,
    pub handle: bool,
    pub float_result: bool,
}

/// Common register calls fit in one small record. Every actor has a separate
/// script engine, so looking up a function, then its native interface, then
/// its plan otherwise fetches three scattered allocations for every vector
/// copy. Keep only immutable registration data here, never VM stack addresses.
#[derive(Clone, Copy)]
pub struct Direct {
    pub function: Ptr,
    pub native: Ptr,
    pub target: usize,
    pub result: Ptr,
    pub parameters: u8,
    pub registers: Registers,
    pub width: u8,
    pub low_word: bool,
    pub object: bool,
    pub floating: bool,
}

/// A compiled function owns its immutable code and object offsets until its
/// last context exits. Most calls need to clear at most three local handles.
/// Keep those offsets with the code pointer to avoid a second allocation read.
#[derive(Clone, Copy)]
pub struct Bytecode {
    pub function: Ptr,
    pub program: *mut u32,
    pub objects: *const i32,
    pub inline: [i32; 3],
    pub heap: u32,
    pub locals: u32,
    pub needed: i32,
}

#[derive(Clone, Copy)]
enum Entry {
    Native(Direct),
    Script(Bytecode),
}

// The SDK-visible prefix is unchanged. This array has the same ownership
// and synchronization rules as the engine's table of registered functions.
// AddScriptFunction / RemoveScriptFunction invalidate the slot at the same
// time the ID mapping changes. Code preparation may also invalidate a native
// target without replacing the function. A hit needs only this table.
// The ready flag and the first word of the plan are read on every
// dispatch. Without alignment they typically straddle two cache lines.
#[derive(Default)]
#[repr(align(64))]
struct Slot(OnceLock<Entry>);
const _: () = assert!(size_of::<Slot>() == 64);
type Calls = Vec<Slot>;
const _: () = assert!(sdk::ENGINE_BYTES.is_multiple_of(align_of::<Calls>()));
pub(crate) const ENGINE_ALLOCATION: u64 = (sdk::ENGINE_BYTES + size_of::<Calls>()) as u64;

#[inline]
fn calls(engine: Ptr) -> *mut Calls {
    engine.wrapping_add(sdk::ENGINE_BYTES).cast()
}

pub(crate) unsafe fn init_engine(engine: Ptr) {
    // SAFETY: the factory allocates the SDK prefix and one aligned Calls.
    unsafe { calls(engine).write(Calls::new()) }
}
pub(crate) unsafe fn drop_engine(engine: Ptr) {
    // SAFETY: the engine has finished releasing its last registration.
    unsafe { calls(engine).drop_in_place() }
}

pub(crate) unsafe fn register_id(engine: Ptr, index: i32) {
    let Ok(id) = usize::try_from(index) else {
        return;
    };
    // Imported-function IDs refer to a different, per-module binding table.
    if id & sdk::IMPORTED as usize != 0 {
        return;
    }
    // SAFETY: only the compiler owning the function table changes its size.
    let slots = unsafe { &mut *calls(engine) };
    if id >= slots.len() {
        slots.resize_with(id + 1, Slot::default);
    } else {
        slots[id].0.take();
    }
}

/// # Safety
/// Called while exclusively preparing or removing a registration. The
/// compiler can reuse both the address and numeric ID of a retired function.
pub unsafe fn reset(engine: Ptr, id: i32) {
    if let Some(slot) = unsafe { &mut *calls(engine) }.get_mut(id as usize) {
        slot.0.take();
    }
}

/// # Safety
/// The function and engine must be live, with the same protections as the
/// VM's function lookup. The initializer only inspects the native signature.
/// No borrow of the table survives the call into user code.
#[inline]
pub unsafe fn direct(engine: Ptr, id: i32, build: impl Fn() -> Direct) -> Direct {
    match unsafe { &*calls(engine) }.get(id as usize) {
        Some(slot) => match slot.0.get_or_init(|| Entry::Native(build())) {
            Entry::Native(call) => *call,
            _ => build(),
        },
        None => build(),
    }
}

/// # Safety
/// Only for direct CALL instructions with a live, registered function.
/// Imported functions, delegates and virtual dispatch have no fixed target.
#[inline]
pub unsafe fn bytecode(engine: Ptr, id: i32, read: impl Fn() -> Bytecode) -> Bytecode {
    if let Some(slot) = unsafe { &*calls(engine) }.get(id as usize)
        && let Entry::Script(code) = slot.0.get_or_init(|| Entry::Script(read()))
    {
        return *code;
    }
    read()
}

#[repr(C)]
pub struct Registered {
    descriptor: [MaybeUninit<u64>; 16],
    plan: OnceLock<Plan>,
    copy_words: i16,
}

/// Opt a single plain value constructor into the VM's built-in COPY.
/// POD alone is insufficient. A host may implement a nontrivial copy
/// constructor, including one that throws an exception.
///
/// # Safety
/// Immediately after a successful registration, with exclusive access to
/// the engine. The constructor must only copy the given number of bytes
/// from its one const input to its receiver. No handles, padding or hooks.
pub unsafe fn plain_copy(engine: Ptr, id: i32, bytes: usize) {
    use sdk::{array, field};
    unsafe {
        let (table, n) = array(engine, sdk::FUNCTIONS);
        if id < 0 || id as u32 >= n || bytes == 0 || !bytes.is_multiple_of(4) {
            return;
        }
        let func = table.cast::<Ptr>().add(id as usize).read();
        let ty: Ptr = field(func, sdk::OWNER);
        let (param, count) = array(func, sdk::PARAMETERS);
        if !ty.is_null()
            && count == 1
            && field::<Ptr>(param, sdk::INFO) == ty
            && field::<u32>(ty, sdk::FLAGS) & sdk::POD != 0
            && field::<u32>(ty, sdk::SIZE) as usize == bytes
            && let Ok(words) = i16::try_from(bytes / 4)
        {
            let native: *mut Registered = field(func, sdk::NATIVE);
            (*native).copy_words = words;
        }
    }
}

pub(crate) unsafe fn copy_words(function: Ptr) -> i16 {
    let native: *const Registered = unsafe { sdk::field(function, sdk::NATIVE) };
    if native.is_null() {
        0
    } else {
        unsafe { (*native).copy_words }
    }
}

const _: () = assert!(std::mem::offset_of!(Registered, plan) == 128);

impl Registered {
    /// Build once after type substitution. A cloned template gets its own
    /// empty cell even if the original function has already run.
    #[inline]
    pub fn plan(&self, classify: impl FnOnce() -> Plan) -> &Plan {
        self.plan.get_or_init(classify)
    }
}

/// Copy using the engine's current allocator. The source can be an ordinary
/// stack callback descriptor, including its two owned arrays.
/// # Safety
/// Source must be initialized. The result must be released with release().
pub(crate) unsafe fn register(src: Ptr) -> Ptr {
    unsafe {
        let raw = as_memory::allocate(size_of::<Registered>() as u64);
        if !raw.is_null() {
            callable::copy(raw, src);
            (&raw mut (*raw.cast::<Registered>()).plan).write(OnceLock::new());
            (&raw mut (*raw.cast::<Registered>()).copy_words).write(0);
        }
        raw
    }
}

/// # Safety
/// The compiler has exclusive access to this registered function. No running
/// script may borrow a plan while the compiler changes its signature.
pub unsafe fn invalidate(p: *mut Registered) {
    unsafe { (*p).plan.take() };
}

/// # Safety
/// Called once for a registration returned by register(), after all execution.
pub(crate) unsafe fn release(raw: Ptr) {
    if !raw.is_null() {
        unsafe {
            ptr::drop_in_place(&raw mut (*raw.cast::<Registered>()).plan);
            callable::dispose(raw);
            as_memory::release(raw);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dispatch_entries_expire_on_rebind_and_id_reuse() {
        let mut storage = vec![0_u64; ENGINE_ALLOCATION as usize / 8];
        let engine = storage.as_mut_ptr().cast();
        let script = |size| Bytecode {
            function: engine,
            program: ptr::null_mut(),
            objects: ptr::null(),
            inline: [0; 3],
            heap: 0,
            locals: size,
            needed: 0,
        };
        let native = |target| Direct {
            function: engine,
            native: ptr::null_mut(),
            target,
            result: ptr::null_mut(),
            parameters: 0,
            registers: Registers::Empty,
            width: 0,
            low_word: false,
            object: false,
            floating: false,
        };
        // Fake SDK prefix. These operations use only our aligned extension.
        unsafe {
            init_engine(engine);
            register_id(engine, 7);
            assert_eq!(direct(engine, 7, || native(1)).target, 1);
            register_id(engine, 1799);
            assert_eq!(direct(engine, 7, || unreachable!()).target, 1);
            reset(engine, 7);
            assert_eq!(direct(engine, 7, || native(2)).target, 2);
            register_id(engine, 7);
            assert_eq!(bytecode(engine, 7, || script(12)).locals, 12);
            assert_eq!(bytecode(engine, 7, || unreachable!()).locals, 12);
            reset(engine, 7);
            assert_eq!(bytecode(engine, 7, || script(27)).locals, 27);
            drop_engine(engine);
        }
    }

    #[test]
    fn copied_template_can_be_specialized_without_stale_borrowed_types() {
        let mut source = [0_u64; 16];
        unsafe {
            let a = register(source.as_mut_ptr().cast());
            let classify = |ty| Plan {
                parameters: Box::new([ty]),
                ..Plan::default()
            };
            let first = &*a.cast::<Registered>();
            assert_eq!(
                &*first.plan(|| classify(Parameter::Wide)).parameters,
                &[Parameter::Wide]
            );
            assert_eq!(
                &*first.plan(|| panic!("decoded twice")).parameters,
                &[Parameter::Wide]
            );
            let b = register(a);
            release(a);
            assert_eq!(
                &*(*b.cast::<Registered>())
                    .plan(|| classify(Parameter::Bool))
                    .parameters,
                &[Parameter::Bool]
            );
            invalidate(b.cast());
            assert_eq!(
                &*(*b.cast::<Registered>())
                    .plan(|| classify(Parameter::Float))
                    .parameters,
                &[Parameter::Float]
            );
            release(b);
        }
    }
}
