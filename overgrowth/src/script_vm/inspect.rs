//! Call-site queries for script exceptions and debuggers, altered from
//! AngelScript 2.32 (see LICENSE). Level zero lives in the registers.
//! Higher levels include the boundary markers installed by PushState.
use super::{
    frames::{Frame, WORDS},
    sdk::*,
    *,
};

unsafe extern "C-unwind" {
    #[link_name = "_ZN17asCScriptFunction13GetLineNumberEiPi"]
    fn source_location(function: Ptr, offset: i32, section: *mut i32) -> u32;
    #[link_name = "_ZN9asCString9AddressOfEv"]
    pub(super) fn c_str(value: Ptr) -> Ptr;
}

#[unsafe(export_name = "_ZNK10asCContext16GetCallstackSizeEv")]
pub(super) unsafe extern "C-unwind" fn depth(ctx: Ptr) -> u32 {
    unsafe {
        if field::<Ptr>(ctx, CURRENT).is_null() {
            0
        } else {
            1 + array(ctx, CALL_STACK).1 / WORDS
        }
    }
}

#[unsafe(export_name = "_ZNK10asCContext8IsNestedEPj")]
pub(super) unsafe extern "C-unwind" fn nested(ctx: Ptr, out: *mut u32) -> bool {
    unsafe {
        let mut count = 0;
        if !field::<Ptr>(ctx, CURRENT).is_null() {
            let (data, words) = array(ctx, CALL_STACK);
            for i in (0..words / WORDS).rev() {
                if data.cast::<Frame>().add(i as usize).cast::<usize>().read() == 0 {
                    if out.is_null() {
                        return true;
                    }
                    count += 1;
                }
            }
        }
        if !out.is_null() {
            out.write(count);
        }
        count != 0
    }
}

pub(super) unsafe fn stack_entry(ctx: Ptr, level: u32) -> Option<(Ptr, Word, Word)> {
    unsafe {
        let size = depth(ctx);
        if level >= size {
            return None;
        }
        if level == 0 {
            Some((
                field(ctx, CURRENT),
                (*ctx.add(REGS).cast::<Registers>()).program,
                (*ctx.add(REGS).cast::<Registers>()).frame,
            ))
        } else {
            let (data, _) = array(ctx, CALL_STACK);
            let entry = data.cast::<Frame>().add((size - level - 1) as usize);
            Some(((*entry)[1] as Ptr, (*entry)[2] as Word, (*entry)[0] as Word))
        }
    }
}

#[unsafe(export_name = "_ZN10asCContext11GetFunctionEj")]
pub(super) unsafe extern "C-unwind" fn function(ctx: Ptr, level: u32) -> Ptr {
    unsafe { stack_entry(ctx, level).map_or(NULL, |(f, _, _)| f) }
}

pub(super) unsafe fn section_name(ctx: Ptr, section: i32) -> Ptr {
    unsafe {
        let (sections, n) = array(field(ctx, ENGINE), SECTIONS);
        if (section as u32) < n {
            c_str(sections.cast::<Ptr>().add(section as usize).read())
        } else {
            NULL
        }
    }
}

/// The SDK packs the column into the high twelve bits of a source line.
pub(super) unsafe fn location(f: Ptr, pc: Word, caller: bool) -> Option<(i32, i32, i32)> {
    unsafe {
        let script = field::<Ptr>(f, SCRIPT);
        if script.is_null() {
            return None;
        }
        // Saved PCs point *after* the call. Query the last word of
        // the call instead, even for a multi-word instruction.
        let mut section = -1;
        let offset = pc.addr().saturating_sub(array(script, CODE).0.addr()) / 4;
        let line = source_location(f, offset as i32 - i32::from(caller), &mut section);
        Some(((line & 0xfffff) as i32, (line >> 20) as i32, section))
    }
}

#[unsafe(export_name = "_ZN10asCContext13GetLineNumberEjPiPPKc")]
pub(super) unsafe extern "C-unwind" fn line_number(
    ctx: Ptr,
    level: u32,
    column: *mut i32,
    name: *mut Ptr,
) -> i32 {
    unsafe {
        let Some((f, pc, _)) = stack_entry(ctx, level) else {
            return -5;
        };
        let (line, col, section) = if f.is_null() {
            (0, 0, -1)
        } else if let Some(location) = location(f, pc, level != 0) {
            location
        } else {
            return 0;
        };
        if !column.is_null() {
            column.write(col);
        }
        if !name.is_null() {
            name.write(section_name(ctx, section));
        }
        line
    }
}
