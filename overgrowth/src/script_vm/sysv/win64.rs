// SPDX-License-Identifier: Apache-2.0
//! Windows x64 calling convention for registered native script functions.
//! The first four positions each select a GP or an XMM register. Subsequent
//! slots follow the 32-byte home area. Large values already have an owned
//! VM temporary, released by the normal argument cleanup after dispatch.
use super::{Ptr, ResultPair};

#[derive(Default)]
pub(super) struct Arguments {
    pub(super) slots: [u64; 4],
    used: usize,
    pub(super) spill: Vec<u64>,
}

impl Arguments {
    pub(super) fn push(&mut self, _: bool, words: &[u64]) {
        let [word] = words else {
            unreachable!("Win64 values occupy one argument slot")
        };
        if self.used < self.slots.len() {
            self.slots[self.used] = *word;
            self.used += 1;
        } else {
            self.spill.push(*word);
        }
    }
    pub(super) fn pointer(&mut self, p: Ptr) {
        self.push(false, &[p as u64]);
    }
    pub(super) unsafe fn invoke(&self, address: usize, floating: bool) -> ResultPair {
        // SAFETY: the caller selected a registered function and provided all
        // slots. Both slices remain fixed for the duration of this call.
        let low = unsafe {
            lich_call_win64(
                address,
                &self.slots,
                self.spill.as_ptr(),
                self.spill.len(),
                floating,
            )
        };
        ResultPair { low, high: 0 }
    }
}

unsafe extern "C-unwind" {
    fn lich_call_win64(
        address: usize,
        slots: &[u64; 4],
        extra: *const u64,
        count: usize,
        floating: bool,
    ) -> u64;
}

// RBP anchors unwind metadata for the variable-length outgoing frame. Use
// only volatile scratch registers. Probe each stack page of a large call
// before writing the spills. A Win64 scalar result occupies RAX or XMM0.
// Non-scalar results requiring more than a word are written to the caller's
// first argument (including on our extern "C" method adapters).
core::arch::global_asm!(
    r#"
    .text
    .p2align 4
    .globl lich_call_win64
    .seh_proc lich_call_win64
lich_call_win64:
    push rbp
    .seh_pushreg rbp
    mov rbp, rsp
    .seh_setframe rbp, 0
    .seh_endprologue
    mov r11, rcx
    mov r10, rdx
    lea rax, [r9*8+47]
    and rax, -16
2:
    cmp rax, 4096
    jb 3f
    sub rsp, 4096
    test byte ptr [rsp], 0
    sub rax, 4096
    jmp 2b
3:
    sub rsp, rax
    xor ecx, ecx
    test r9, r9
    jz 5f
4:
    mov rax, [r8+rcx*8]
    mov [rsp+32+rcx*8], rax
    inc rcx
    cmp rcx, r9
    jb 4b
5:
    mov rcx, [r10]
    mov rdx, [r10+8]
    mov r8, [r10+16]
    mov r9, [r10+24]
    movq xmm0, rcx
    movq xmm1, rdx
    movq xmm2, r8
    movq xmm3, r9
    call r11
    cmp byte ptr [rbp+48], 0
    je 6f
    movq rax, xmm0
6:
    lea rsp, [rbp]
    pop rbp
    ret
    .seh_endproc
"#
);

#[cfg(test)]
mod tests {
    use super::*;
    #[repr(C)]
    #[derive(Debug, PartialEq)]
    struct V3(f32, f32, f32);
    #[repr(C)]
    struct V2(f32, f32);

    #[test]
    fn mixed_positions_and_stack_results() {
        extern "C" fn sample(a: u32, b: f32, c: V2, d: f64, e: u32, f: f32) -> f64 {
            a as f64 + b as f64 + c.0 as f64 + c.1 as f64 + d + e as f64 + f as f64
        }
        let mut args = Arguments::default();
        for word in [
            1,
            2f32.to_bits() as u64,
            u64::from(3f32.to_bits()) | (u64::from(4f32.to_bits()) << 32),
            5f64.to_bits(),
            6,
            7f32.to_bits() as u64,
        ] {
            args.push(false, &[word]);
        }
        let result = unsafe { args.invoke(sample as *const () as usize, true) };
        assert_eq!(f64::from_bits(result.low), 28.);
    }
    #[test]
    fn vector_result_precedes_receiver_and_large_input_is_indirect() {
        extern "C" fn translate(unit: &V3, by: V3, gain: f32, x: f32) -> V3 {
            V3(
                unit.0 + gain * by.0 + x,
                unit.1 + gain * by.1,
                unit.2 + gain * by.2,
            )
        }
        let mut result = V3(0., 0., 0.);
        let mut unit = V3(1., 2., 3.);
        let mut by = V3(5., 6., 7.);
        let mut args = Arguments::default();
        args.pointer((&raw mut result).cast());
        args.pointer((&raw mut unit).cast());
        args.pointer((&raw mut by).cast());
        args.push(true, &[2f32.to_bits() as u64]);
        args.push(true, &[3f32.to_bits() as u64]);
        unsafe { args.invoke(translate as *const () as usize, false) };
        assert_eq!(result, V3(14., 14., 17.));
    }
}
