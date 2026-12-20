//! Release partial AngelScript 2.32 calls, altered for Lichenthrope.
//! See LICENSE. The stack can contain two kinds of arguments: inputs
//! accepted by this function and inputs prepared for a call that failed
//! before the callee took ownership. Release the latter first.
use super::{metadata::Type, sdk::*, *};

/// The VM keeps script functions, counted references, and owned value
/// objects in equally sized pointer slots with different destruction rules.
pub(super) unsafe fn release(c: Ptr, object: Ptr, ty: Ptr) {
    unsafe {
        let flags = field::<u32>(ty, FLAGS);
        if flags & FUNCDEF != 0 {
            lich_as_release_function(object);
        } else if flags & REF != 0 {
            let id = lich_as_release(ty);
            if id != 0 {
                lich_as_behavior(c, object, id);
            }
        } else {
            let id = lich_as_destruct(ty);
            if id != 0 {
                lich_as_behavior(c, object, id);
            } else if flags & LIST != 0 {
                lich_as_list(c, ty, object);
            }
            lich_as_free(c, object);
        }
    }
}

unsafe fn release_slot(c: Ptr, slot: Word, ty: Ptr) {
    unsafe {
        let value = slot.cast::<Ptr>().read_unaligned();
        if !value.is_null() {
            release(c, value, ty);
            slot.cast::<Ptr>().write_unaligned(NULL);
        }
    }
}

unsafe fn hidden(f: Ptr) -> usize {
    unsafe {
        2 * (usize::from(!field::<Ptr>(f, OWNER).is_null()) + usize::from(lich_as_stack_result(f)))
    }
}

unsafe fn parameters(c: Ptr, f: Ptr, base: Word) {
    unsafe {
        let mut offset = hidden(f);
        let (types, len) = array(f, PARAMETERS);
        for i in 0..len as usize {
            let ty = Type::read(types.add(i * TYPE_BYTES));
            if !ty.reference && ty.flags & (REF | VALUE | LIST | FUNCDEF) != 0 {
                release_slot(c, base.add(offset), ty.info);
            }
            offset += ty.stack_words() as usize;
        }
    }
}

unsafe fn function_pointer(f: Ptr, script: Ptr, offset: i32) -> Ptr {
    unsafe {
        let (types, len) = array(script, OBJECT_TYPES);
        if let Some(i) = locals::offsets(script).iter().position(|v| *v == offset)
            && i < len as usize
        {
            return field(types.cast::<Ptr>().add(i).read(), FUNC_SIGNATURE);
        }
        let mut pos = -(hidden(f) as i32);
        let (types, len) = array(f, PARAMETERS);
        for i in 0..len as usize {
            let ty = Type::read(types.add(i * TYPE_BYTES));
            if pos == offset && ty.flags & FUNCDEF != 0 {
                return field(ty.info, FUNC_SIGNATURE);
            }
            pos -= ty.stack_words() as i32;
        }
        NULL
    }
}

// The published PC is the return address. Scan only instruction
// boundaries: a literal immediately before a call can look like an opcode.
unsafe fn pending(c: Ptr, f: Ptr, script: Ptr, pc: Word) -> Ptr {
    unsafe {
        let (code, n) = array(script, CODE);
        let mut instr = code.cast::<u32>();
        let end = instr.add(n as usize);
        if pc > end {
            return NULL;
        }
        while instr < pc {
            let word = instr.read();
            let Some(&size) = opcode::WORDS.get(word as u8 as usize) else {
                return NULL;
            };
            let next = instr.wrapping_add(size as usize);
            if next == pc {
                return match Op::decode(word as u8) {
                    Some(Op::CALL | Op::CALLSYS | Op::CALLINTF) => {
                        lich_as_function(c, instr.add(1).read() as i32)
                    }
                    Some(Op::CALLBND) => {
                        let id = instr.add(1).read() & !IMPORTED;
                        let (all, len) = array(field(c, ENGINE), IMPORTS);
                        if id < len {
                            field(all.cast::<Ptr>().add(id as usize).read(), IMPORT_SIGNATURE)
                        } else {
                            NULL
                        }
                    }
                    Some(Op::CallPtr) => function_pointer(f, script, (word as i32) >> 16),
                    _ => NULL,
                };
            }
            instr = next;
        }
        NULL
    }
}

pub(super) unsafe fn frame(c: Ptr) {
    unsafe {
        let f = field::<Ptr>(c, CURRENT);
        if f.is_null() {
            return;
        }
        let r = c.add(REGS).cast::<Registers>();
        let script = field::<Ptr>(f, SCRIPT);
        if !field::<bool>(c, EXHAUSTED) && !(*r).program.is_null() && !script.is_null() {
            if field::<bool>(c, UNBOUND) {
                let callee = pending(c, f, script, (*r).program);
                if !callee.is_null() {
                    parameters(c, callee, (*r).stack);
                }
                c.add(UNBOUND).cast::<bool>().write(false);
            }
            (*r).stack = (*r)
                .stack
                .wrapping_add(field::<u32>(script, LOCALS) as usize);
            let live = locals::live(
                script,
                (*r).program,
                signals::state(c) == context::EXCEPTION,
            );
            let heap = field::<u32>(script, HEAP) as usize;
            let (types, len) = array(script, OBJECT_TYPES);
            for (i, count) in live.into_iter().take(len as usize).enumerate() {
                let pos = locals::offsets(script)[i];
                let ty = types.cast::<Ptr>().add(i).read();
                let addr = (*r).frame.offset(-(pos as isize));
                if i < heap {
                    release_slot(c, addr, ty);
                } else if count > 0 {
                    let destructor = lich_as_destruct(ty);
                    if destructor != 0 {
                        lich_as_behavior(c, addr.cast(), destructor);
                    }
                }
            }
        } else {
            c.add(EXHAUSTED).cast::<bool>().write(false);
        }
        if !field::<bool>(f, BORROWED_PARAMS) {
            parameters(c, f, (*r).frame);
        }
    }
}
