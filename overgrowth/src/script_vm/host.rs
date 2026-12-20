//! Narrow operations on compiler-owned function descriptors and the host
//! context. These can enter arbitrary registered code, including a nested
//! script. Keep register references raw across callbacks.
use super::{Ptr, Registers};
pub(super) type Jit = unsafe extern "C-unwind" fn(*mut Registers, usize);
use super::{Fault, exception, gc, object, sdk::*};

pub(super) use super::object::construct as lich_as_construct;

unsafe extern "C-unwind" {
    #[link_name = "asAllocMem"]
    pub fn lich_as_array(n: usize) -> Ptr;
    #[link_name = "_ZNK15asCScriptEngine17GetScriptFunctionEi"]
    fn function(engine: Ptr, id: i32) -> Ptr;
    #[link_name = "_ZNK15asCScriptEngine22CallObjectMethodRetPtrEPviP17asCScriptFunction"]
    fn invoke(engine: Ptr, object: Ptr, arg: i32, function: Ptr) -> Ptr;
    #[link_name = "_ZN15asCScriptEngine11DestroyListEPhPK13asCObjectType"]
    fn destroy_list(engine: Ptr, data: Ptr, ty: Ptr);
    #[link_name = "_ZNK15asCScriptEngine23GetObjectTypeFromTypeIdEi"]
    fn type_by_id(engine: Ptr, id: i32) -> Ptr;

    // The code generator and standalone VM probe share these Rust language
    // crate entry points. They use compiler-checked virtual member pointers.
    fn lich_as_accepts(ty: Ptr, base: Ptr) -> bool;
    pub fn lich_as_retain(obj: Ptr);
    pub fn lich_as_retain_function(f: Ptr);
    pub fn lich_as_release_function(f: Ptr);
    pub fn lich_as_drop_receiver(p: Ptr);
    fn lich_as_copy_in_engine(engine: Ptr, data: Ptr, ty: Ptr) -> Ptr;
    fn lich_as_gc_step(engine: Ptr, flags: u32, steps: u32);
}

#[inline]
pub(super) unsafe fn lich_as_prepare_error(c: Ptr, function: Ptr, code: i32) -> i32 {
    unsafe { lich_as_prepare_failure(engine(c), function, code) }
}

pub(super) unsafe fn lich_as_not_ready(c: Ptr) {
    unsafe { lich_as_unprepared(engine(c)) }
}

unsafe fn engine(c: Ptr) -> Ptr {
    unsafe { field(c, ENGINE) }
}

pub(super) unsafe fn lich_as_interface(c: Ptr, id: i32) -> Ptr {
    unsafe { function(engine(c), id) }
}

pub(super) unsafe fn lich_as_invoke_object(c: Ptr, obj: Ptr, arg: i32, f: Ptr) -> Ptr {
    unsafe { invoke(engine(c), obj, arg, f) }
}

pub(super) unsafe fn lich_as_new(c: Ptr, ty: Ptr) -> Ptr {
    unsafe { object::alloc(engine(c), ty) }
}

pub(super) unsafe fn lich_as_free(c: Ptr, p: Ptr) {
    unsafe { object::free(engine(c), p) }
}

pub(super) unsafe fn lich_as_list(c: Ptr, ty: Ptr, data: Ptr) {
    unsafe { destroy_list(engine(c), data, ty) }
}

pub(super) unsafe fn lich_as_behavior(c: Ptr, obj: Ptr, code: i32) {
    unsafe { object::method(engine(c), obj, code) }
}

pub(super) unsafe fn lich_as_is_a(c: Ptr, obj: Ptr, id: u32) -> bool {
    unsafe {
        let target = type_by_id(engine(c), id as i32);
        lich_as_accepts(field(obj, CLASS), target)
    }
}

pub(super) unsafe fn lich_as_copy_value(c: Ptr, p: Ptr, ty: Ptr) -> Ptr {
    unsafe { lich_as_copy_in_engine(engine(c), p, ty) }
}

pub(super) unsafe fn lich_as_objects(c: Ptr) -> u32 {
    unsafe { gc::object_count(engine(c).add(COLLECTOR)) }
}

pub(super) unsafe fn lich_as_collect(c: Ptr, steps: u32) {
    unsafe { lich_as_gc_step(engine(c), GC_STEP | GC_DESTROY | GC_DETECT, steps) }
}

/// The exception handler records the executing frame and may immediately
/// re-enter the VM. Keep the original byte strings alive across that call.
pub(super) unsafe fn lich_as_exception(c: Ptr, fault: Fault) {
    let message = match fault {
        Fault::Null => c"Null pointer access",
        Fault::DivideByZero => c"Divide by zero",
        Fault::DivideOverflow => c"Overflow in integer division",
        Fault::PowerOverflow => c"Overflow in exponent operation",
        Fault::Unbound => c"Unbound function called",
        Fault::Invalid => c"Unrecognized byte code",
        Fault::Allocation => c"Script allocation failed",
        Fault::Stop => return,
    };
    unsafe { exception::raise(c, message.as_ptr().cast_mut().cast()) }
}

pub(super) unsafe fn lich_as_exhausted(c: Ptr) {
    unsafe { lich_as_exception(c, Fault::Allocation) }
}

pub(super) unsafe fn lich_as_overflow(c: Ptr) {
    unsafe { exception::raise(c, c"Stack overflow".as_ptr().cast_mut().cast()) }
}

pub(super) unsafe fn lich_as_too_deep(c: Ptr) {
    unsafe { exception::raise(c, c"Too many nested calls".as_ptr().cast_mut().cast()) }
}

use super::Word;
/// No Rust references span callbacks. A callback can change any of these
/// fields or replace storage owned by the engine.
#[repr(C)]
pub(super) struct Slots {
    pub regs: *mut Registers,
    pub current: *mut Ptr,
    pub initial: *mut Ptr,
    pub calling: *mut Ptr,
    pub original: *mut Word,
    pub index: *mut u32,
    pub args: *mut i32,
    pub result: *mut i32,

    pub line: *mut bool,
    pub exhausted: *mut bool,
}
#[repr(C)]
pub(super) struct Bytecode {
    pub program: Word,
    pub objects: *const i32,
    pub heap: u32,
    pub locals: u32,
    pub needed: i32,
}
#[repr(C)]
pub(super) struct Blocks {
    pub data: *mut Word,
    pub len: u32,
    pub size: u32,
    pub initial: u32,
    pub maximum: u32,
}
#[repr(C)]
pub(super) struct Dispatch {
    pub interfaces: *const Ptr,
    pub offsets: *const u32,
    pub vtable: *const Ptr,
    pub methods: *const i32,
    pub interface_count: u32,
    pub vtable_count: u32,
    pub method_count: u32,
}

unsafe extern "C-unwind" {
    pub fn lich_as_grow_frames(table: Ptr, capacity: u32);
    pub fn lich_as_grow_words(table: Ptr, capacity: u32);
    fn lich_as_prepare_failure(engine: Ptr, f: Ptr, code: i32) -> i32;
    fn lich_as_unprepared(engine: Ptr);
}

// A native callee returning a byte defines AL only. The SDK captures EAX
// in the VM register, which can leave caller or address bits above that
// byte. Keep the declared result and clear the rest before any script can
// test, copy or return it. Bytecode performs signed promotion separately.
// Object handles, references and full-width scalars must pass unchanged.
pub(super) struct Call {
    pub popped: i32,
    pub width: u32,
    pub slot: *mut u64,
}

impl Call {
    #[inline]
    unsafe fn finish(self) -> i32 {
        unsafe {
            match self.width {
                1 => self.slot.write(u64::from(self.slot.cast::<u8>().read())),
                2 => self.slot.write(u64::from(self.slot.cast::<u16>().read())),
                _ => {}
            }
        }
        self.popped
    }
}

#[inline]
pub(super) unsafe fn lich_as_system(c: Ptr, id: i32) -> i32 {
    unsafe { super::sysv::dispatch::run(c, id).finish() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_subword_results_cannot_expose_residual_address_bits() {
        for (width, value, expected) in [
            (1, 0x55556d483400_u64, 0),
            (1, 0x55556d483401, 1),
            (1, u64::MAX, 0xff),
            (2, 0xabcdef01_abcdfedc, 0xfedc),
            (0, 0x55556d483400, 0x55556d483400),
        ] {
            let mut slot = value;
            let call = Call {
                popped: 3,
                width,
                slot: &raw mut slot,
            };
            assert_eq!(unsafe { call.finish() }, 3);
            assert_eq!(slot, expected);
        }
    }
}
