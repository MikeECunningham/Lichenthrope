//! Leaf compiler for the AngelScript evaluator on x86-64.
//!
//! Use one ABI on Windows and Linux. RCX = frame, RDX = VM registers,
//! R8 = stack, R9 = this instance's bytecode. RAX, R10, R11 and XMM0..2
//! are scratch. No external calls, native stack use, embedded VM addresses,
//! computed jumps or alterations to non-volatile registers. A side exit
//! returns the *unexecuted* instruction. Its operands are still intact.
use super::spans::Instruction;
use crate::{Ptr, opcode::Op};
use Op::*;
use dynasmrt::{DynamicLabel, DynasmApi, DynasmLabelApi, VecAssembler, dynasm, x64::X64Relocation};

type Word = *mut u32;
type Entry = unsafe extern "win64" fn(Word, Ptr, Word, Word) -> Word;
type Assembler = VecAssembler<X64Relocation>;

pub(super) unsafe fn execute(entry: *const u8, fp: Word, regs: Ptr, sp: Word, code: Word) -> Word {
    // SAFETY: entry is a compiler-emitted instruction boundary in a live
    // read/execute mapping. No thread changes this function's bytecode.
    let run = unsafe { std::mem::transmute::<*const u8, Entry>(entry) };
    unsafe { run(fp, regs, sp, code) }
}

// Stack and value are at offsets 16 and 24 in the ABI-checked Registers.
// A narrow result only writes the low 32 bits. A test writes all 64.
fn leave(out: &mut Assembler, word: u32) {
    let pc = word as i32 * 4;
    dynasm!(out
        ; .arch x64
        ; mov [rdx + 16], r8
        ; lea rax, [r9 + pc]
        ; ret
    );
}

// Names in 'locations' are only created by decoding an actual instruction.
// Branch displacements are bytecode operands, never machine code offsets.
struct Labels {
    locations: Vec<Option<DynamicLabel>>,
    exits: Vec<(u32, DynamicLabel)>,
}

impl Labels {
    fn exit(&mut self, out: &mut Assembler, word: u32) -> DynamicLabel {
        let label = out.new_dynamic_label();
        self.exits.push((word, label));
        label
    }
}

pub(super) fn compile(shape: &[Instruction], entries: &mut [u32]) -> Option<Vec<u8>> {
    let mut out = Assembler::new(0);
    let mut labels = Labels {
        locations: vec![None; entries.len()],
        exits: Vec::new(),
    };
    // Only branch targets need assembler labels. Most functions also
    // have long stretches of lifetime management or host calls that no
    // native span can reach.
    for target in shape.iter().filter_map(|i| i.jump) {
        labels.locations[target as usize].get_or_insert_with(|| out.new_dynamic_label());
    }
    let mut active = false;
    let mut candidates = Vec::new();
    let mut count = 0;
    for (index, i) in shape.iter().enumerate() {
        let word = i.word as usize;
        if let Some(label) = labels.locations[word] {
            dynasm!(out ; =>label);
        } else if !active && i.op != SUSPEND {
            continue;
        }
        if i.op == SUSPEND {
            active = true;
            candidates.push((index, word, out.offset().0 as u32));
            // Valid indirect branch target with CET. A NOP on older CPUs.
            out.extend(&[0xf3, 0x0f, 0x1e, 0xfa]); // ENDBR64
        }
        if active && emit(&mut out, &mut labels, i) {
            continue;
        }
        // Any native jump to an untranslated statement returns to the VM.
        // Never skip a binding, dynamic dispatch or lifetime operation.
        leave(&mut out, i.word);
        active = false;
        for (first, entry, offset) in candidates.drain(..) {
            // On very short runs dispatching the VM is cheaper.
            if index - first >= 5 {
                entries[entry] = offset;
                count += 1;
            }
        }
    }
    if count == 0 || active {
        return None;
    }
    for (word, label) in labels.exits {
        dynasm!(out ; =>label);
        leave(&mut out, word);
    }
    out.finalize().ok()
}

fn emit(out: &mut Assembler, labels: &mut Labels, i: &Instruction) -> bool {
    let op = i.op;
    let [dst, left, right] = i.args.map(|n| -4 * i32::from(n));
    let field = i32::from(i.args[1]);
    let constant = (i.word as i32 + 1) * 4;
    let literal = constant + 4;
    macro_rules! code {
        ($($ins:tt)*) => {{ dynasm!(out ; .arch x64 ; $($ins)*) }};
    }
    macro_rules! bail {
        ($branch:ident) => {{
            let slow = labels.exit(out, i.word);
            code!($branch =>slow);
        }};
    }
    match op {
        SUSPEND => {
            // x86-64 aligned byte load has acquire ordering. Do not cross a
            // pending suspend, abort, or debugger callback, even in a loop.
            code!(cmp BYTE [rdx+48], 0);
            bail!(jne);
        }
        JMP | JZ | JNZ | JS | JNS | JP | JNP | JLowZ | JLowNZ => {
            let Some(target) = i.jump else { return false };
            let Some(Some(label)) = labels.locations.get(target as usize) else {
                return false;
            };
            let label = *label;
            if matches!(op, JLowZ | JLowNZ) {
                code!(cmp BYTE [rdx+24], 0);
            } else if op != JMP {
                code!(cmp DWORD [rdx+24], 0);
            }
            match op {
                JMP => code!(jmp =>label),
                JZ | JLowZ => code!(je =>label),
                JNZ | JLowNZ => code!(jne =>label),
                JS => code!(jl =>label),
                JNS => code!(jge =>label),
                JP => code!(jg =>label),
                JNP => code!(jle =>label),
                _ => unreachable!(),
            }
        }
        TZ | TNZ | TS | TNS | TP | TNP => {
            code!(xor eax, eax ; cmp DWORD [rdx+24], 0);
            match op {
                TZ => code!(sete al),
                TNZ => code!(setne al),
                TS => code!(setl al),
                TNS => code!(setge al),
                TP => code!(setg al),
                TNP => code!(setle al),
                _ => unreachable!(),
            }
            code!(mov[rdx + 24], rax);
        }
        CMPu | CMPi | CMPIi | CMPIu | CMPi64 | CMPu64 | CmpPtr | CMPf | CMPd | CMPIf => {
            match op {
                CMPu | CMPi => code!(mov eax, [rcx+dst] ; cmp eax, [rcx+left]),
                CMPIi | CMPIu => code!(mov eax, [rcx+dst] ; cmp eax, [r9+constant]),
                CMPi64 | CMPu64 | CmpPtr => code!(mov rax, [rcx+dst] ; cmp rax, [rcx+left]),
                CMPf => code!(movss xmm0, [rcx+dst] ; ucomiss xmm0, [rcx+left]),
                CMPIf => code!(movss xmm0, [rcx+dst] ; ucomiss xmm0, [r9+constant]),
                CMPd => code!(movsd xmm0, [rcx+dst] ; ucomisd xmm0, [rcx+left]),
                _ => unreachable!(),
            }
            if matches!(op, CMPf | CMPIf | CMPd) {
                bail!(jp);
            }
            if matches!(op, CMPi | CMPIi | CMPi64) {
                code!(setg al ; setl r10b);
            } else {
                code!(seta al ; setb r10b);
            }
            code!(movzx eax, al ; movzx r10d, r10b ; sub eax, r10d ; mov [rdx+24], eax);
        }
        IncVi => code!(inc DWORD [rcx+dst]),
        DecVi => code!(dec DWORD [rcx+dst]),
        NEGi => code!(neg DWORD [rcx+dst]),
        NEGi64 => code!(neg QWORD [rcx+dst]),
        BNOT => code!(not DWORD [rcx+dst]),
        BNOT64 => code!(not QWORD [rcx+dst]),
        NEGf => code!(btc DWORD [rcx+dst], 31),
        NEGd => code!(btc QWORD [rcx+dst], 63),
        NOT => code!(xor eax, eax ; cmp BYTE [rcx+dst], 0 ; sete al ; mov [rcx+dst], eax),
        ADDi | SUBi | MULi | ADDIi | SUBIi | MULIi | BAND | BOR | BXOR => {
            code!(mov eax, [rcx+left]);
            match op {
                ADDi => code!(add eax, [rcx+right]),
                SUBi => code!(sub eax, [rcx+right]),
                MULi => code!(imul eax, [rcx+right]),
                ADDIi => code!(add eax, [r9+literal]),
                SUBIi => code!(sub eax, [r9+literal]),
                MULIi => code!(imul eax, [r9+literal]),
                BAND => code!(and eax, [rcx+right]),
                BOR => code!(or eax, [rcx+right]),
                BXOR => code!(xor eax, [rcx+right]),
                _ => unreachable!(),
            }
            code!(mov[rcx + dst], eax);
        }
        ADDi64 | SUBi64 | MULi64 | BAND64 | BOR64 | BXOR64 => {
            code!(mov rax, [rcx+left]);
            match op {
                ADDi64 => code!(add rax, [rcx+right]),
                SUBi64 => code!(sub rax, [rcx+right]),
                MULi64 => code!(imul rax, [rcx+right]),
                BAND64 => code!(and rax, [rcx+right]),
                BOR64 => code!(or rax, [rcx+right]),
                BXOR64 => code!(xor rax, [rcx+right]),
                _ => unreachable!(),
            }
            code!(mov[rcx + dst], rax);
        }
        BSLL | BSRL | BSRA | BSLL64 | BSRL64 | BSRA64 => {
            // x86 masks CL to 5 or 6 bits, matching wrapping_sh{l,r}.
            let wide = matches!(op, BSLL64 | BSRL64 | BSRA64);
            if wide {
                code!(mov rax, [rcx+left]);
            } else {
                code!(mov eax, [rcx+left]);
            }
            code!(mov r11, rcx ; mov ecx, [rcx+right]);
            match op {
                BSLL => code!(shl eax, cl),
                BSRL => code!(shr eax, cl),
                BSRA => code!(sar eax, cl),
                BSLL64 => code!(shl rax, cl),
                BSRL64 => code!(shr rax, cl),
                BSRA64 => code!(sar rax, cl),
                _ => unreachable!(),
            }
            code!(mov rcx, r11);
            if wide {
                code!(mov[rcx + dst], rax);
            } else {
                code!(mov[rcx + dst], eax);
            }
        }
        DIVi | MODi | DIVu | MODu | DIVi64 | MODi64 | DIVu64 | MODu64 => {
            // Check every trapping case before borrowing RDX. Defer a
            // signed divisor of -1 to the VM (MIN / -1 also traps for %).
            let wide = matches!(op, DIVi64 | MODi64 | DIVu64 | MODu64);
            let signed = matches!(op, DIVi | MODi | DIVi64 | MODi64);
            let remainder = matches!(op, MODi | MODu | MODi64 | MODu64);
            if wide {
                code!(mov r10, [rcx+right] ; test r10, r10);
            } else {
                code!(mov r10d, [rcx+right] ; test r10d, r10d);
            }
            bail!(je);
            if signed {
                if wide {
                    code!(cmp r10, -1);
                } else {
                    code!(cmp r10d, -1);
                }
                bail!(je);
            }
            code!(mov r11, rdx);
            if wide {
                code!(mov rax, [rcx+left]);
            } else {
                code!(mov eax, [rcx+left]);
            }
            match (wide, signed) {
                (true, true) => code!(cqo ; idiv r10),
                (false, true) => code!(cdq ; idiv r10d),
                (true, false) => code!(xor edx, edx ; div r10),
                (false, false) => code!(xor edx, edx ; div r10d),
            }
            if remainder {
                code!(mov rax, rdx);
            }
            code!(mov rdx, r11);
            if wide {
                code!(mov[rcx + dst], rax);
            } else {
                code!(mov[rcx + dst], eax);
            }
        }
        // SSE2 keeps operations separate and preserves signed zero. Let the
        // scalar policy choose NaN payloads and raise divide-by-zero before
        // writing the result, including when a source aliases the destination.
        ADDf | SUBf | MULf | DIVf | ADDIf | SUBIf | MULIf => {
            code!(movss xmm0, [rcx+left]);
            if matches!(op, ADDIf | SUBIf | MULIf) {
                code!(movss xmm1, [r9+literal]);
            } else {
                code!(movss xmm1, [rcx+right]);
            }
            match op {
                ADDf | ADDIf => code!(addss xmm0, xmm1),
                SUBf | SUBIf => code!(subss xmm0, xmm1),
                MULf | MULIf => code!(mulss xmm0, xmm1),
                DIVf => {
                    code!(xorps xmm2, xmm2 ; ucomiss xmm1, xmm2);
                    bail!(je);
                    code!(divss xmm0, xmm1);
                }
                _ => unreachable!(),
            }
            code!(ucomiss xmm0, xmm0);
            bail!(jp);
            code!(movss[rcx + dst], xmm0);
        }
        ADDd | SUBd | MULd | DIVd => {
            code!(movsd xmm0, [rcx+left] ; movsd xmm1, [rcx+right]);
            match op {
                ADDd => code!(addsd xmm0, xmm1),
                SUBd => code!(subsd xmm0, xmm1),
                MULd => code!(mulsd xmm0, xmm1),
                DIVd => {
                    code!(xorpd xmm2, xmm2 ; ucomisd xmm1, xmm2);
                    bail!(je);
                    code!(divsd xmm0, xmm1);
                }
                _ => unreachable!(),
            }
            code!(ucomisd xmm0, xmm0);
            bail!(jp);
            code!(movsd[rcx + dst], xmm0);
        }
        ClrHi => code!(movzx eax, BYTE [rdx+24] ; mov [rdx+24], eax),
        sbTOi => code!(movsx eax, BYTE [rcx+dst] ; mov [rcx+dst], eax),
        swTOi => code!(movsx eax, WORD [rcx+dst] ; mov [rcx+dst], eax),
        ubTOi | iTOb => code!(movzx eax, BYTE [rcx+dst] ; mov [rcx+dst], eax),
        uwTOi | iTOw => code!(movzx eax, WORD [rcx+dst] ; mov [rcx+dst], eax),
        iTOi64 => code!(movsxd rax, DWORD [rcx+left] ; mov [rcx+dst], rax),
        uTOi64 => code!(mov eax, [rcx+left] ; mov [rcx+dst], rax),
        iTOf => code!(cvtsi2ss xmm0, DWORD [rcx+dst] ; movss [rcx+dst], xmm0),
        uTOf => code!(mov eax, [rcx+dst] ; cvtsi2ss xmm0, rax ; movss [rcx+dst], xmm0),
        iTOd => code!(cvtsi2sd xmm0, DWORD [rcx+left] ; movsd [rcx+dst], xmm0),
        uTOd => code!(mov eax, [rcx+left] ; cvtsi2sd xmm0, rax ; movsd [rcx+dst], xmm0),
        fTOi | fTOu => code!(cvttss2si eax, [rcx+dst] ; mov [rcx+dst], eax),
        dTOi | dTOu => code!(cvttsd2si eax, [rcx+left] ; mov [rcx+dst], eax),
        i64TOf => code!(cvtsi2ss xmm0, QWORD [rcx+left] ; movss [rcx+dst], xmm0),
        i64TOd => code!(cvtsi2sd xmm0, QWORD [rcx+dst] ; movsd [rcx+dst], xmm0),
        fTOi64 | fTOu64 => code!(cvttss2si rax, [rcx+left] ; mov [rcx+dst], rax),
        dTOi64 | dTOu64 => code!(cvttsd2si rax, [rcx+dst] ; mov [rcx+dst], rax),
        fTOd => {
            code!(movss xmm0, [rcx+left] ; ucomiss xmm0, xmm0);
            bail!(jp);
            code!(cvtss2sd xmm0, xmm0 ; movsd [rcx+dst], xmm0);
        }
        dTOf => {
            code!(movsd xmm0, [rcx+left] ; ucomisd xmm0, xmm0);
            bail!(jp);
            code!(cvtsd2ss xmm0, xmm0 ; movss [rcx+dst], xmm0);
        }
        ClrVPtr => code!(mov QWORD [rcx+dst], 0),
        SetV1 | SetV2 | SetV4 => code!(mov eax, [r9+constant] ; mov [rcx+dst], eax),
        SetV8 => code!(mov rax, [r9+constant] ; mov [rcx+dst], rax),
        CpyVtoV4 | i64TOi => code!(mov eax, [rcx+left] ; mov [rcx+dst], eax),
        CpyVtoV8 => code!(mov rax, [rcx+left] ; mov [rcx+dst], rax),
        CpyVtoR4 => code!(mov eax, [rcx+dst] ; mov [rdx+24], eax),
        CpyVtoR8 => code!(mov rax, [rcx+dst] ; mov [rdx+24], rax),
        CpyRtoV4 => code!(mov eax, [rdx+24] ; mov [rcx+dst], eax),
        CpyRtoV8 => code!(mov rax, [rdx+24] ; mov [rcx+dst], rax),
        CpyVtoG4 => code!(mov rax, [r9+constant] ; mov r10d, [rcx+dst] ; mov [rax], r10d),
        CpyGtoV4 => code!(mov rax, [r9+constant] ; mov r10d, [rax] ; mov [rcx+dst], r10d),
        SetG4 => {
            let value = constant + 8;
            code!(mov rax, [r9+constant] ; mov r10d, [r9+value] ; mov [rax], r10d);
        }
        LDV => code!(lea rax, [rcx+dst] ; mov [rdx+24], rax),
        LDG => code!(mov rax, [r9+constant] ; mov [rdx+24], rax),
        LdGRdR4 => {
            code!(mov rax, [r9+constant] ; mov [rdx+24], rax ; mov r10d, [rax] ; mov [rcx+dst], r10d)
        }
        LoadThisR | LoadRObjR | LoadVObjR => {
            let disp = if op == LoadThisR {
                i32::from(i.args[0])
            } else {
                field
            };
            match op {
                LoadThisR => code!(mov rax, [rcx]),
                LoadRObjR => code!(mov rax, [rcx+dst]),
                LoadVObjR => code!(lea rax, [rcx+dst]),
                _ => unreachable!(),
            }
            if op != LoadVObjR {
                code!(test rax, rax);
                bail!(je);
            }
            code!(add rax, disp ; mov [rdx+24], rax);
        }
        RDR1 | RDR2 | RDR4 | RDR8 | WRTV1 | WRTV2 | WRTV4 | WRTV8 => {
            code!(mov rax, [rdx+24] ; test rax, rax);
            bail!(je);
            match op {
                RDR1 => code!(movzx r10d, BYTE [rax] ; mov [rcx+dst], r10d),
                RDR2 => code!(movzx r10d, WORD [rax] ; mov [rcx+dst], r10d),
                RDR4 => code!(mov r10d, [rax] ; mov [rcx+dst], r10d),
                RDR8 => code!(mov r10, [rax] ; mov [rcx+dst], r10),
                WRTV1 => code!(mov r10b, [rcx+dst] ; mov [rax], r10b),
                WRTV2 => code!(mov r10w, [rcx+dst] ; mov [rax], r10w),
                WRTV4 => code!(mov r10d, [rcx+dst] ; mov [rax], r10d),
                WRTV8 => code!(mov r10, [rcx+dst] ; mov [rax], r10),
                _ => unreachable!(),
            }
        }
        PSF | PshVPtr | PshV8 | PshC8 | PshNull | PshGPtr | PshRPtr | PGA | OBJTYPE | FuncPtr
        | VAR => {
            match op {
                PSF => code!(lea rax, [rcx+dst]),
                PshVPtr | PshV8 => code!(mov rax, [rcx+dst]),
                PshC8 | OBJTYPE | PGA | FuncPtr => code!(mov rax, [r9+constant]),
                PshNull => code!(xor eax, eax),
                PshGPtr => code!(mov rax, [r9+constant] ; mov rax, [rax]),
                PshRPtr => code!(mov rax, [rdx+24]),
                VAR => {
                    let offset = i32::from(i.args[0]);
                    code!(mov rax, offset);
                }
                _ => unreachable!(),
            }
            code!(sub r8, 8 ; mov [r8], rax);
        }
        PshV4 | PshC4 | TYPEID | PshG4 => {
            match op {
                PshV4 => code!(mov eax, [rcx+dst]),
                PshC4 | TYPEID => code!(mov eax, [r9+constant]),
                PshG4 => code!(mov rax, [r9+constant] ; mov eax, [rax]),
                _ => unreachable!(),
            }
            code!(sub r8, 4 ; mov [r8], eax);
        }
        COPY if (1..=4).contains(&i.args[0]) => {
            // The stack has [destination, source]. Return to the checked VM
            // on null, before touching either slot. Read the entire value
            // first for overlapping operands. A vec3 has no fourth word.
            code!(mov rax, [r8] ; test rax, rax);
            bail!(je);
            code!(mov r10, [r8+8] ; test r10, r10);
            bail!(je);
            match i.args[0] {
                1 => code!(mov r11d, [r10] ; mov [rax], r11d),
                2 => code!(mov r11, [r10] ; mov [rax], r11),
                3 => code!(mov r11, [r10] ; mov r10d, [r10+8]
                    ; mov [rax], r11 ; mov [rax+8], r10d),
                4 => code!(movdqu xmm0, [r10] ; movdqu [rax], xmm0),
                _ => unreachable!(),
            }
            code!(add r8, 8 ; mov [r8], rax);
        }
        PopPtr => code!(add r8, 8),
        PopRPtr => code!(mov rax, [r8] ; add r8, 8 ; mov [rdx+24], rax),
        SwapPtr => code!(mov rax, [r8] ; mov r10, [r8+8] ; mov [r8], r10 ; mov [r8+8], rax),
        ADDSi | RDSPtr | CHKREF | ChkRefS => {
            code!(mov rax, [r8] ; test rax, rax);
            bail!(je);
            if op == ADDSi {
                let delta = i32::from(i.args[0]);
                code!(add rax, delta ; mov [r8], rax);
            } else if op == RDSPtr {
                code!(mov rax, [rax] ; mov [r8], rax);
            } else if op == ChkRefS {
                code!(cmp QWORD [rax], 0);
                bail!(je);
            }
        }
        ChkNullS => {
            let offset = i32::from(i.args[0] as u16) * 4;
            code!(cmp QWORD [r8+offset], 0);
            bail!(je);
        }
        ChkNullV => {
            code!(cmp QWORD [rcx+dst], 0);
            bail!(je);
        }
        _ => return false,
    }
    true
}
