//! Live AngelScript context and function views. Altered for Lichenthrope.
//! The compiler owns each allocation. Only copy initialized fields and
//! never keep a borrow across a callback to a script or native function.
use super::{Ptr, context, host::*, sdk::*, signals};

macro_rules! getter {
    ($name:ident, $field:ident, $ty:ty) => {
        #[inline]
        pub(super) unsafe fn $name(object: Ptr) -> $ty {
            unsafe { field(object, $field) }
        }
    };
}

pub(super) use super::signals::interrupted as lich_as_interrupted;
getter!(lich_as_has_callback, LINE, bool);
getter!(lich_as_kind, KIND, i32);
getter!(lich_as_id, ID, i32);
getter!(lich_as_target, TARGET, Ptr);
getter!(lich_as_delegate, DELEGATE, Ptr);
getter!(lich_as_owner, OWNER, Ptr);
getter!(lich_as_signature, SIGNATURE, i32);
getter!(lich_as_virtual_id, VIRTUAL_ID, i32);
getter!(lich_as_release, RELEASE, i32);
getter!(lich_as_addref, ADDREF, i32);
getter!(lich_as_destruct, DESTRUCT, i32);

pub(super) unsafe fn lich_as_active(c: Ptr) -> bool {
    unsafe { signals::state(c) == context::ACTIVE }
}
pub(super) unsafe fn lich_as_suspend(c: Ptr) {
    unsafe { signals::set_state(c, context::SUSPENDED) }
}
pub(super) unsafe fn lich_as_finish(c: Ptr) {
    unsafe { signals::set_state(c, context::FINISHED) }
}
pub(super) unsafe fn lich_as_unbound(c: Ptr) {
    unsafe { c.add(UNBOUND).cast::<bool>().write(true) }
}
pub(super) unsafe fn lich_as_slots(c: Ptr) -> Slots {
    unsafe {
        Slots {
            regs: c.add(REGS).cast(),
            current: c.add(CURRENT).cast(),
            initial: c.add(INITIAL).cast(),
            calling: c.add(CALLING).cast(),
            original: c.add(ORIGINAL).cast(),
            index: c.add(STACK_INDEX).cast(),
            args: c.add(ARG_SIZE).cast(),
            result: c.add(RESULT_SIZE).cast(),

            line: c.add(LINE).cast(),
            exhausted: c.add(EXHAUSTED).cast(),
        }
    }
}

/// A bytecode function ID indexes the table directly. Imports instead
/// select a module binding, whose ID remains -1 until linked.
unsafe fn lookup(c: Ptr, table: usize, id: u32) -> Ptr {
    unsafe {
        let (entries, n) = array(field(c, ENGINE), table);
        debug_assert!(id < n);
        entries.cast::<Ptr>().add(id as usize).read()
    }
}
pub(super) unsafe fn lich_as_function(c: Ptr, id: i32) -> Ptr {
    unsafe { lookup(c, FUNCTIONS, id as u32) }
}
pub(super) unsafe fn lich_as_import(c: Ptr, id: i32) -> Ptr {
    unsafe {
        let binding = lookup(c, IMPORTS, id as u32 & !IMPORTED);
        let bound: i32 = field(binding, BOUND);
        if bound == -1 {
            super::NULL
        } else {
            lich_as_interface(c, bound)
        }
    }
}
pub(super) unsafe fn lich_as_this(c: Ptr, obj: Ptr, arg: i32, id: i32) -> Ptr {
    unsafe {
        let target = lich_as_function(c, id);
        let slot = c.add(CALLING).cast::<Ptr>();
        slot.write(target);
        let result = lich_as_invoke_object(c, obj, arg, target);
        slot.write(super::NULL);
        result
    }
}
pub(super) unsafe fn lich_as_jit(c: Ptr) -> Option<Jit> {
    unsafe { field(field(field(c, CURRENT), SCRIPT), JIT) }
}
pub(super) unsafe fn lich_as_code(f: Ptr) -> Bytecode {
    unsafe {
        let script = field(f, SCRIPT);
        let objects = array(script, OBJECT_VARS).0.cast::<i32>();
        let heap = field::<u32>(script, HEAP);
        let mut inline = [0; 3];
        if heap > 0 && heap as usize <= inline.len() {
            inline[..heap as usize]
                .copy_from_slice(std::slice::from_raw_parts(objects, heap as usize));
        }
        Bytecode {
            function: f,
            program: array(script, CODE).0.cast(),
            objects,
            inline,
            heap,
            locals: field(script, LOCALS),
            needed: field(script, NEEDED),
        }
    }
}
pub(super) unsafe fn lich_as_script(ty: Ptr) -> bool {
    unsafe { field::<u32>(ty, FLAGS) & SCRIPT_OBJECT != 0 }
}
pub(super) unsafe fn lich_as_reference(ty: Ptr) -> bool {
    unsafe { field::<u32>(ty, FLAGS) & REF != 0 }
}
pub(super) unsafe fn lich_as_list_type(ty: Ptr) -> bool {
    unsafe { field::<u32>(ty, FLAGS) & LIST != 0 }
}
pub(super) unsafe fn lich_as_counted(ty: Ptr) -> bool {
    unsafe { field::<u32>(ty, FLAGS) & NO_COUNT == 0 }
}
pub(super) unsafe fn lich_as_dispatch(o: Ptr) -> Dispatch {
    unsafe {
        let ty = field(o, CLASS);
        let (interfaces, interface_count) = array(ty, INTERFACES);
        let (vtable, vtable_count) = array(ty, VTABLE);
        let (methods, method_count) = array(ty, METHODS);
        Dispatch {
            interfaces: interfaces.cast(),
            offsets: array(ty, OFFSETS).0.cast(),
            vtable: vtable.cast(),
            methods: methods.cast(),
            interface_count,
            vtable_count,
            method_count,
        }
    }
}
pub(super) unsafe fn lich_as_blocks(c: Ptr) -> Blocks {
    unsafe {
        let engine = field(c, ENGINE);
        let (data, len) = array(c, BLOCKS);
        Blocks {
            data: data.cast(),
            len,
            size: field(c, BLOCK_SIZE),
            initial: field(engine, STACK_START),
            maximum: field(engine, STACK_MAX),
        }
    }
}
pub(super) unsafe fn lich_as_depth(local: Ptr) -> u32 {
    unsafe { array(local, ACTIVE_CONTEXTS).1 }
}
pub(super) unsafe fn lich_as_limit(c: Ptr) -> u32 {
    unsafe { field(field(c, ENGINE), MAX_NESTING) }
}
pub(super) unsafe fn lich_as_autogc(c: Ptr) -> bool {
    unsafe { field(field(c, ENGINE), GARBAGE_COLLECT) }
}
