//! AngelScript 2.32 variable and receiver inspection, altered for Lichenthrope.
//! See LICENSE. Scope describes whether a *name* is visible. Inline value
//! storage can be visible before its constructor has completed, so access
//! and exception cleanup also need the compiler's object lifetime records.
use super::{
    inspect::{function, stack_entry},
    metadata::Type,
    sdk::*,
    *,
};

unsafe extern "C-unwind" {
    #[link_name = "_ZNK17asCScriptFunction10GetVarDeclEjb"]
    fn declaration(f: Ptr, index: u32, namespace: bool) -> Ptr;
    #[link_name = "_ZNK15asCScriptEngine21GetTypeIdFromDataTypeERK11asCDataType"]
    pub(super) fn type_id(engine: Ptr, ty: Ptr) -> i32;
    #[link_name = "_ZNK11asCTypeInfo9GetTypeIdEv"]
    pub(super) fn object_id(info: Ptr) -> i32;
}

unsafe fn script(f: Ptr) -> Ptr {
    if f.is_null() {
        NULL
    } else {
        unsafe { field(f, SCRIPT) }
    }
}

unsafe fn variable(script: Ptr, index: u32) -> Option<Ptr> {
    unsafe {
        if script.is_null() {
            return None;
        }
        let (all, n) = array(script, VARIABLES);
        if index >= n {
            return None;
        }
        Some(all.cast::<Ptr>().add(index as usize).read())
    }
}

#[unsafe(export_name = "_ZN10asCContext11GetVarCountEj")]
pub(super) unsafe extern "C-unwind" fn count(c: Ptr, level: u32) -> i32 {
    unsafe {
        let f = function(c, level);
        if f.is_null() {
            return -5;
        }
        let script = script(f);
        if script.is_null() {
            0
        } else {
            array(script, VARIABLES).1 as i32
        }
    }
}

#[unsafe(export_name = "_ZN10asCContext10GetVarNameEjj")]
pub(super) unsafe extern "C-unwind" fn name(c: Ptr, index: u32, level: u32) -> Ptr {
    unsafe {
        variable(script(function(c, level)), index)
            .map_or(NULL, |var| inspect::c_str(var.add(VAR_NAME)))
    }
}

#[unsafe(export_name = "_ZN10asCContext17GetVarDeclarationEjjb")]
pub(super) unsafe extern "C-unwind" fn declaration_at(
    c: Ptr,
    index: u32,
    level: u32,
    namespace: bool,
) -> Ptr {
    unsafe {
        let f = function(c, level);
        if f.is_null() {
            NULL
        } else {
            declaration(f, index, namespace)
        }
    }
}

#[unsafe(export_name = "_ZN10asCContext12GetVarTypeIdEjj")]
pub(super) unsafe extern "C-unwind" fn type_at(c: Ptr, index: u32, level: u32) -> i32 {
    unsafe {
        let f = function(c, level);
        if f.is_null() {
            return -5;
        }
        let script = script(f);
        if script.is_null() {
            return -7;
        }
        variable(script, index).map_or(-5, |var| type_id(field(c, ENGINE), var.add(VAR_TYPE)))
    }
}

#[unsafe(export_name = "_ZN10asCContext13GetThisTypeIdEj")]
pub(super) unsafe extern "C-unwind" fn receiver_type(c: Ptr, level: u32) -> i32 {
    unsafe {
        let f = function(c, level);
        if f.is_null() {
            return -5;
        }
        let owner = field::<Ptr>(f, OWNER);
        if owner.is_null() { 0 } else { object_id(owner) }
    }
}

#[unsafe(export_name = "_ZN10asCContext14GetThisPointerEj")]
pub(super) unsafe extern "C-unwind" fn receiver(c: Ptr, level: u32) -> Ptr {
    unsafe {
        let Some((f, _, frame)) = stack_entry(c, level) else {
            return NULL;
        };
        if f.is_null() || frame.is_null() || field::<Ptr>(f, OWNER).is_null() {
            return NULL;
        }
        frame.cast::<Ptr>().read_unaligned()
    }
}

#[repr(C)]
struct Event {
    pos: u32,
    offset: i32,
    operation: u32,
}
const _: () = assert!(size_of::<Event>() == EVENT_SIZE);

// The bytecode, not the context, owns these tables. Do not carry views
// across a destructor, debugger callback, or module reload.
unsafe fn events<'a>(script: Ptr) -> &'a [Event] {
    unsafe {
        let (data, len) = array(script, SCOPES);
        if len == 0 {
            &[]
        } else {
            std::slice::from_raw_parts(data.cast(), len as usize)
        }
    }
}
unsafe fn pc_offset(script: Ptr, pc: Word) -> u32 {
    unsafe { (pc.addr().wrapping_sub(array(script, CODE).0.addr()) / 4) as u32 }
}

#[unsafe(export_name = "_ZN10asCContext12IsVarInScopeEjj")]
pub(super) unsafe extern "C-unwind" fn visible(c: Ptr, index: u32, level: u32) -> bool {
    unsafe {
        if (*c.add(REGS).cast::<Registers>()).program.is_null() {
            return false;
        }
        let Some((f, pc, _)) = stack_entry(c, level) else {
            return false;
        };
        let script = script(f);
        let Some(var) = variable(script, index) else {
            return false;
        };
        let start = field::<u32>(var, VAR_DECLARED);
        let pos = pc_offset(script, pc);
        if start > pos {
            return false;
        }
        let mut depth = 0;
        for e in events(script) {
            if e.pos > pos {
                break;
            }
            if e.pos < start {
                continue;
            }
            match e.operation {
                OPEN_SCOPE => depth += 1,
                CLOSE_SCOPE if depth == 0 => return false,
                CLOSE_SCOPE => depth -= 1,
                _ => (),
            }
        }
        true
    }
}

pub(super) unsafe fn offsets<'a>(script: Ptr) -> &'a [i32] {
    unsafe {
        let (data, len) = array(script, OBJECT_VARS);
        if len == 0 {
            &[]
        } else {
            std::slice::from_raw_parts(data.cast(), len as usize)
        }
    }
}

/// Walk backwards from the next compiler event. Skip closed subscopes
/// as a whole: the compiler can reuse the same storage in another block.
pub(super) unsafe fn live(script: Ptr, pc: Word, before: bool) -> Vec<i32> {
    unsafe {
        let offsets = offsets(script);
        let mut counts = vec![0; offsets.len()];
        if counts.is_empty() {
            return counts;
        }
        let pos = pc_offset(script, pc).wrapping_sub(u32::from(before));
        let events = events(script);
        let Some(end) = events.iter().position(|e| e.pos > pos) else {
            return counts;
        };
        let mut depth = 0;
        for e in events[..end].iter().rev() {
            match e.operation {
                CLOSE_SCOPE => depth += 1,
                OPEN_SCOPE if depth > 0 => depth -= 1,
                DESTROY | CONSTRUCT if depth == 0 => {
                    if let Some(i) = offsets.iter().position(|v| *v == e.offset) {
                        counts[i] += if e.operation == CONSTRUCT { 1 } else { -1 };
                    }
                }
                _ => (),
            }
        }
        counts
    }
}

unsafe fn indirect_parameter(f: Ptr, offset: i32) -> bool {
    unsafe {
        let mut pos = -2
            * (i32::from(!field::<Ptr>(f, OWNER).is_null()) + i32::from(lich_as_stack_result(f)));
        let (params, n) = array(f, PARAMETERS);
        let (flags, len) = array(f, MODIFIERS);
        for i in 0..n.min(len) as usize {
            if pos == offset {
                return flags.cast::<u32>().add(i).read() != 0;
            }
            pos -= Type::read(params.add(i * TYPE_BYTES)).stack_words() as i32;
        }
        false
    }
}

#[unsafe(export_name = "_ZN10asCContext15GetAddressOfVarEjj")]
pub(super) unsafe extern "C-unwind" fn address(c: Ptr, index: u32, level: u32) -> Ptr {
    unsafe {
        if (*c.add(REGS).cast::<Registers>()).program.is_null() {
            return NULL;
        }
        let Some((f, pc, frame)) = stack_entry(c, level) else {
            return NULL;
        };
        if frame.is_null() {
            return NULL;
        }
        let script = script(f);
        let Some(var) = variable(script, index) else {
            return NULL;
        };
        let pos = field::<i32>(var, VAR_OFFSET);
        let ty = Type::read(var.add(VAR_TYPE));
        let mut indirect = ty.flags & (REF | VALUE | LIST) != 0 && !ty.handle;
        if indirect
            && ty.flags & VALUE != 0
            && let Some(i) = offsets(script).iter().position(|v| *v == pos)
        {
            indirect = i < field::<u32>(script, HEAP) as usize;
            if !indirect
                && live(
                    script,
                    pc,
                    level != 0 || signals::state(c) == context::EXCEPTION,
                )[i] <= 0
            {
                return NULL;
            }
        }
        let addr = frame.offset(-(pos as isize)).cast::<u8>();
        if indirect || (pos <= 0 && indirect_parameter(f, pos)) {
            addr.cast::<Ptr>().read_unaligned()
        } else {
            addr
        }
    }
}
