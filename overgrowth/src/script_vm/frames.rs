//! Altered from the AngelScript 2.32 call stack implementation. See LICENSE.
//! Frames stay in the SDK's array because its debugger, GC, and exception
//! cleanup walk those same frames. Array growth can invalidate every pointer
//! to the array, including one saved across a nested call.
use super::context::{ACTIVE, INTERFACE, SUSPENDED, UNINITIALIZED, VIRTUAL};
use super::*;

/// Four unused words of a normal call record are reserved for context
/// re-entry. Initialize them as well so the backing array can be copied.
pub(super) const WORDS: u32 = 9;
pub(super) type Frame = [usize; WORDS as usize];

use super::sdk::{self, array, field};

/// Reserve before publishing a longer stack. The debugger and exception
/// paths see either the entire previous frame or a fully initialized new one.
pub(super) unsafe fn push(ctx: Ptr, frame: Frame) -> bool {
    unsafe {
        let stack = ctx.add(sdk::CALL_STACK);
        let n = field::<u32>(stack, sdk::LENGTH);
        let Some(next) = n.checked_add(WORDS) else {
            lich_as_exhausted(ctx);
            return false;
        };
        if next > field::<u32>(stack, sdk::CAPACITY) {
            // Growth uses groups of ten frames as in AngelScript 2.32.
            lich_as_grow_frames(
                ctx.add(sdk::CALL_STACK),
                n.checked_add(10 * WORDS).unwrap_or(next),
            );
            if next > field::<u32>(stack, sdk::CAPACITY) {
                // AllocateNoConstruct may fail to reserve ten frames, but
                // SetLengthNoConstruct can still fit this particular call.
                lich_as_grow_frames(ctx.add(sdk::CALL_STACK), next);
                if next > field::<u32>(stack, sdk::CAPACITY) {
                    lich_as_exhausted(ctx);
                    return false;
                }
            }
        }
        let data: *mut usize = field(stack, sdk::DATA);
        data.add(n as usize).cast::<Frame>().write(frame);
        stack.add(sdk::LENGTH).cast::<u32>().write(next);
        true
    }
}

pub(super) unsafe fn pop(ctx: Ptr) -> Frame {
    unsafe {
        let (data, n) = array(ctx, sdk::CALL_STACK);
        let next = n.checked_sub(WORDS).expect("VM frame underflow");
        let frame = data
            .cast::<usize>()
            .add(next as usize)
            .cast::<Frame>()
            .read();
        ctx.add(sdk::CALL_STACK + sdk::LENGTH)
            .cast::<u32>()
            .write(next);
        frame
    }
}

/// A zero frame pointer marks the boundary between nested invocations.
pub(super) unsafe fn end_frame(ctx: Ptr) -> bool {
    unsafe {
        let (data, n) = array(ctx, sdk::CALL_STACK);
        n == 0 || data.cast::<usize>().add((n - WORDS) as usize).read() == 0
    }
}
// Stack blocks are stable allocations. A resize may only move the array
// of pointers. Check it before allocating so an OOM cannot leak a block.
unsafe fn allocate_block(ctx: Ptr, words: u32) -> Word {
    unsafe {
        let table = ctx.add(sdk::BLOCKS);
        let n = field::<u32>(table, sdk::LENGTH);
        if n == field::<u32>(table, sdk::CAPACITY) {
            lich_as_grow_words(table, n.saturating_mul(2).max(1));
            if n >= field::<u32>(table, sdk::CAPACITY) {
                return ptr::null_mut();
            }
        }
        let block = lich_as_array(words as usize * size_of::<u32>()).cast::<u32>();
        if !block.is_null() {
            ptr::write_bytes(block, 0, words as usize);
            if n == 0 {
                ctx.add(sdk::BLOCK_SIZE).cast::<u32>().write(words);
            }
            field::<*mut Word>(table, sdk::DATA)
                .add(n as usize)
                .write(block);
            table.add(sdk::LENGTH).cast::<u32>().write(n + 1);
        }
        block
    }
}

unsafe fn save(ctx: Ptr, s: &Slots) -> bool {
    unsafe {
        let r = s.regs;
        push(
            ctx,
            [
                (*r).frame as usize,
                *s.current as usize,
                (*r).program as usize,
                (*r).stack as usize,
                *s.index as usize,
                0,
                0,
                0,
                0,
            ],
        )
    }
}

unsafe fn restore(ctx: Ptr, s: &Slots) {
    unsafe {
        let frame = pop(ctx);
        (*s.regs).frame = frame[0] as Word;
        *s.current = frame[1] as Ptr;
        (*s.regs).program = frame[2] as Word;
        (*s.regs).stack = frame[3] as Word;
        *s.index = frame[4] as u32;
    }
}

#[unsafe(export_name = "_ZN10asCContext12PopCallStateEv")]
pub(super) unsafe extern "C-unwind" fn lich_as_pop_frame(ctx: Ptr) {
    unsafe { restore(ctx, &lich_as_slots(ctx)) }
}

// A callback from a registered function can reuse this same context. The
// extra frame is distinguished by the null FP. A RET reaching this marker
// must stop the inner invocation and let the host explicitly pop the state.
#[unsafe(export_name = "_ZN10asCContext9PushStateEv")]
pub(super) unsafe extern "C-unwind" fn lich_as_push_state(ctx: Ptr) -> i32 {
    unsafe {
        let s = lich_as_slots(ctx);
        if signals::state(ctx) != ACTIVE || !save(ctx, &s) {
            return -1;
        }
        let r = s.regs;
        let bits = (*r).value;
        if !push(
            ctx,
            [
                0,
                *s.calling as usize,
                *s.initial as usize,
                *s.original as usize,
                *s.args as usize,
                bits as u32 as usize,
                (bits >> 32) as usize,
                (*r).object as usize,
                (*r).object_type as usize,
            ],
        ) {
            restore(ctx, &s);
            return -1;
        }
        (*r).stack = (*r).stack.wrapping_sub(2);
        *s.initial = NULL;
        *s.calling = NULL;
        (*r).object = NULL;
        (*r).object_type = NULL;
        signals::set_state(ctx, UNINITIALIZED);
        0
    }
}

#[unsafe(export_name = "_ZN10asCContext8PopStateEv")]
pub(super) unsafe extern "C-unwind" fn lich_as_pop_state(ctx: Ptr) -> i32 {
    unsafe {
        if !inspect::nested(ctx, ptr::null_mut()) {
            return -1;
        }
        super::prepare::unprepare(ctx);
        let s = lich_as_slots(ctx);
        let f = pop(ctx);
        *s.calling = f[1] as Ptr;
        *s.initial = f[2] as Ptr;
        *s.original = f[3] as Word;
        *s.args = f[4] as i32;
        (*s.regs).value = (f[5] as u64) | ((f[6] as u64) << 32);
        (*s.regs).object = f[7] as Ptr;
        (*s.regs).object_type = f[8] as Ptr;
        *s.result = if lich_as_stack_result(*s.initial) {
            lich_as_result_size(*s.initial)
        } else {
            0
        };
        restore(ctx, &s);
        signals::set_state(ctx, ACTIVE);
        0
    }
}

unsafe fn args(f: Ptr) -> usize {
    unsafe {
        lich_as_args(f) as usize
            + 2 * usize::from(!lich_as_owner(f).is_null())
            + 2 * usize::from(lich_as_stack_result(f))
    }
}

unsafe fn overflow(ctx: Ptr, s: &Slots) -> bool {
    unsafe {
        *s.exhausted = true;
        (*s.regs).frame = (*s.regs).stack;
        lich_as_overflow(ctx);
        false
    }
}

/// Grow by doubling, leaving four words after the requested space. Use
/// integer distances before moving the stack pointer, to avoid constructing
/// an out-of-allocation pointer when probing the end of a block.
pub(super) unsafe fn reserve(ctx: Ptr, s: &Slots, needed: u32) -> bool {
    unsafe {
        let r = s.regs;
        let mut blocks = lich_as_blocks(ctx);
        if blocks.len == 0 {
            let first = allocate_block(ctx, blocks.initial);
            if first.is_null() {
                return false;
            }
            *s.index = 0;
            (*r).stack = first.add(blocks.initial as usize);
            blocks = lich_as_blocks(ctx);
        }
        let required = (needed as usize + 4) * 4;
        let mut index = *s.index;
        let mut bottom = blocks.data.add(index as usize).read();
        while (*r).stack.addr().saturating_sub(bottom.addr()) < required {
            // As in the SDK, the configured maximum is checked against
            // the total allocated so far before adding a larger block.
            let Some(size) = u64::from(blocks.size).checked_shl(index + 1) else {
                return overflow(ctx, s);
            };
            if size > u64::from(u32::MAX)
                || size == 0
                || (blocks.maximum != 0
                    && size - u64::from(blocks.size) > u64::from(blocks.maximum))
            {
                return overflow(ctx, s);
            }
            index += 1;
            let words = size as usize;
            let count = args(*s.current);
            if count > words {
                return overflow(ctx, s);
            }
            if blocks.len == index {
                bottom = allocate_block(ctx, size as u32);
                if bottom.is_null() {
                    return overflow(ctx, s);
                }
                // The SDK vector might have moved.
                blocks = lich_as_blocks(ctx);
            } else {
                bottom = blocks.data.add(index as usize).read();
            }
            *s.index = index;
            (*r).stack = bottom.add(words - count);
        }
        true
    }
}

#[unsafe(export_name = "_ZN10asCContext17ReserveStackSpaceEj")]
unsafe extern "C-unwind" fn lich_as_reserve(ctx: Ptr, words: u32) -> bool {
    unsafe { reserve(ctx, &lich_as_slots(ctx), words) }
}

pub(super) unsafe fn prepare(ctx: Ptr, s: &Slots, f: Ptr) {
    unsafe { enter(ctx, s, lich_as_code(f)) }
}

pub(super) unsafe fn direct(ctx: Ptr, id: i32) {
    unsafe {
        let s = lich_as_slots(ctx);
        let code = lichenthrope_language::binding::bytecode(field(ctx, sdk::ENGINE), id, || {
            lich_as_code(lich_as_function(ctx, id))
        });
        debug_assert_eq!(code.function, lich_as_function(ctx, id));
        if save(ctx, &s) {
            enter(ctx, &s, code)
        }
    }
}

unsafe fn enter(ctx: Ptr, s: &Slots, code: Bytecode) {
    unsafe {
        let f = code.function;
        let r = s.regs;
        *s.current = f;
        (*r).program = code.program;
        let old = (*r).stack;
        if !reserve(ctx, s, code.needed as u32) {
            return;
        }
        let fp = (*r).stack;
        if old != fp {
            ptr::copy_nonoverlapping(old, fp, args(f));
        }
        (*r).frame = fp;
        // Only object handles allocated on the heap start null. Value
        // objects and primitive local variables are initialized by bytecode.
        let offsets = if code.heap as usize <= code.inline.len() {
            &code.inline[..code.heap as usize]
        } else {
            std::slice::from_raw_parts(code.objects, code.heap as usize)
        };
        for &pos in offsets.iter().rev() {
            fp.offset(-(pos as isize))
                .cast::<Ptr>()
                .write_unaligned(NULL);
        }
        (*r).stack = fp.sub(code.locals as usize);
        if signals::requested(r) {
            if *s.line {
                lich_as_line(ctx)
            }
            if signals::interrupted(ctx) {
                signals::set_state(ctx, SUSPENDED)
            }
        }
    }
}

pub(super) unsafe fn lich_as_call(ctx: Ptr, f: Ptr) {
    unsafe {
        let s = lich_as_slots(ctx);
        if save(ctx, &s) {
            prepare(ctx, &s, f)
        }
    }
}

impl Dispatch {
    unsafe fn lookup(&self, slot: i32, offset: u32) -> Ptr {
        let Some(n) = (slot as u32).checked_add(offset) else {
            return NULL;
        };
        if n >= self.vtable_count {
            return NULL;
        }
        unsafe { self.vtable.add(n as usize).read() }
    }
    /// A public entry by interface resolves by signature. A CALLINTF
    /// instruction already carries the signature's slot in its interface.
    pub(super) unsafe fn entry(&self, ctx: Ptr, f: Ptr) -> Ptr {
        unsafe {
            let signature = lich_as_signature(f);
            if lich_as_kind(f) == VIRTUAL {
                let found = self.lookup(lich_as_virtual_id(f), 0);
                if !found.is_null() && lich_as_signature(found) == signature {
                    return found;
                }
            } else {
                for n in 0..self.method_count as usize {
                    let id = self.methods.add(n).read();
                    let method = lich_as_function(ctx, id);
                    if lich_as_signature(method) == signature {
                        if lich_as_kind(method) != VIRTUAL {
                            return method;
                        }
                        let found = self.lookup(lich_as_virtual_id(method), 0);
                        if !found.is_null() && lich_as_signature(found) == signature {
                            return found;
                        }
                        break;
                    }
                }
            }
            NULL
        }
    }
    unsafe fn method(&self, f: Ptr) -> Ptr {
        unsafe {
            let slot = lich_as_virtual_id(f);
            if lich_as_kind(f) != INTERFACE {
                return self.lookup(slot, 0);
            }
            let interface = lich_as_owner(f);
            for i in 0..self.interface_count as usize {
                if self.interfaces.add(i).read() == interface {
                    return self.lookup(slot, self.offsets.add(i).read());
                }
            }
            NULL
        }
    }
}

pub(super) unsafe fn lich_as_method(ctx: Ptr, f: Ptr) {
    unsafe {
        let s = lich_as_slots(ctx);
        let obj = (*s.regs).stack.cast::<Ptr>().read_unaligned();
        if !obj.is_null() {
            let method = lich_as_dispatch(obj).method(f);
            if !method.is_null() {
                if save(ctx, &s) {
                    prepare(ctx, &s, method)
                }
                return;
            }
        }
        lich_as_unbound(ctx);
        lich_as_exception(ctx, Fault::Null);
    }
}
