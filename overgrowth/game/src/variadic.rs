// SPDX-License-Identifier: Apache-2.0
//! AMD64 variadic entry points for the original SDK. Each starts with
//! one to four fixed general-purpose arguments, including the receiver.
//! Rust receives the fixed arguments followed by a va_list. On SysV place the
//! stack spill pointer immediately after our caller's return address. The
//! 176 byte register save area and 24 byte descriptor align the Rust call.
#[cfg(not(windows))]
macro_rules! entry {
    ($label:literal,$deliver:path) => {$crate::variadic::entry!($label,$deliver,2);};
    ($label:literal,$deliver:path,1) => {$crate::variadic::entry!($label,$deliver,"rsi","8");};
    ($label:literal,$deliver:path,2) => {$crate::variadic::entry!($label,$deliver,"rdx","16");};
    ($label:literal,$deliver:path,3) => {$crate::variadic::entry!($label,$deliver,"rcx","24");};
    ($label:literal,$deliver:path,4) => {$crate::variadic::entry!($label,$deliver,"r8","32");};
    ($label:literal,$deliver:path,$out:literal,$skip:literal) => {
        core::arch::global_asm!(
            concat!(r#"
    .pushsection .text."#, $label, r#","ax",@progbits
    .globl "#, $label, r#"
    .type "#, $label, r#",@function
"#, $label, r#":
    .cfi_startproc
    sub rsp, 200
    .cfi_adjust_cfa_offset 200
    mov [rsp+8], rsi
    mov [rsp+16], rdx
    mov [rsp+24], rcx
    mov [rsp+32], r8
    mov [rsp+40], r9
    test al, al
    je 2f
    movaps [rsp+48], xmm0
    movaps [rsp+64], xmm1
    movaps [rsp+80], xmm2
    movaps [rsp+96], xmm3
    movaps [rsp+112], xmm4
    movaps [rsp+128], xmm5
    movaps [rsp+144], xmm6
    movaps [rsp+160], xmm7
2:
    lea rax, [rsp+176]
    mov dword ptr [rax], "#, $skip, r#"
    mov dword ptr [rax+4], 48
    lea r10, [rsp+208]
    mov [rax+8], r10
    mov [rax+16], rsp
    mov "#, $out, r#", rax
    call {deliver}
    add rsp, 200
    .cfi_adjust_cfa_offset -200
    ret
    .cfi_endproc
    .size "#, $label, r#", .-"#, $label, r#"
    .popsection
"#),
            deliver = sym $deliver,
        );
    }
}

// The Windows x64 caller duplicates variadic floats into integer registers.
// Home the registers next to the stack extras to make a contiguous va_list.
// Reserve a *new* home area and fifth argument so the callee cannot overwrite
// its own input. The unwind record describes that 40-byte frame.
#[cfg(windows)]
macro_rules! entry {
    ($label:literal,$deliver:path) => {$crate::variadic::entry!($label,$deliver,2);};
    ($label:literal,$deliver:path,1) => {$crate::variadic::entry!($label,$deliver,"rdx","56");};
    ($label:literal,$deliver:path,2) => {$crate::variadic::entry!($label,$deliver,"r8","64");};
    ($label:literal,$deliver:path,3) => {$crate::variadic::entry!($label,$deliver,"r9","72");};
    ($label:literal,$deliver:path,4) => {$crate::variadic::entry!($label,$deliver,"[rsp+32]","80");};
    ($label:literal,$deliver:path,$out:literal,$at:literal) => {
        core::arch::global_asm!(
            concat!(r#"
    .text
    .globl "#, $label, r#"
    .seh_proc "#, $label, r#"
"#, $label, r#":
    sub rsp, 40
    .seh_stackalloc 40
    .seh_endprologue
    mov [rsp+56], rdx
    mov [rsp+64], r8
    mov [rsp+72], r9
    lea rax, [rsp+"#, $at, r#"]
    mov "#, $out, r#", rax
    call {deliver}
    add rsp, 40
    ret
    .seh_endproc
"#),
            deliver = sym $deliver,
        );
    }
}
pub(crate) use entry;

#[cfg(test)]
mod tests {
    use crate::storage::{Ptr, c_text};
    unsafe extern "C" {
        fn vsnprintf(out: Ptr, capacity: u64, format: Ptr, args: Ptr) -> i32;
    }

    const SPEC: &core::ffi::CStr =
        c"%d %d %d %.1f %d %d %d %d %.0f %.0f %.0f %.0f %.0f %.0f %.0f %.0f %s";
    const EXPECTED: &[u8] = b"1 2 3 4.5 5 6 7 8 9 10 11 12 13 14 15 16 ok";
    unsafe fn render(out: Ptr, args: Ptr) -> i32 {
        unsafe { vsnprintf(out, 96, c_text(SPEC), args) }
    }
    unsafe extern "C" fn one(out: Ptr, args: Ptr) -> i32 {
        unsafe { render(out, args) }
    }
    unsafe extern "C" fn two(out: Ptr, count: i32, args: Ptr) -> i32 {
        if count != 96 {
            return -1;
        }
        unsafe { render(out, args) }
    }
    unsafe extern "C" fn three(out: Ptr, count: i32, tag: u32, args: Ptr) -> i32 {
        if tag != 7 {
            return -1;
        }
        unsafe { two(out, count, args) }
    }
    unsafe extern "C" fn four(out: Ptr, count: i32, tag: u32, last: u32, args: Ptr) -> i32 {
        if last != 24 {
            return -1;
        }
        unsafe { three(out, count, tag, args) }
    }
    entry!("lich_check_one", one, 1);
    entry!("lich_check_two", two, 2);
    entry!("lich_check_three", three, 3);
    entry!("lich_check_four", four, 4);
    unsafe extern "C" {
        fn lich_check_one(out: Ptr, ...) -> i32;
        fn lich_check_two(out: Ptr, count: i32, ...) -> i32;
        fn lich_check_three(out: Ptr, count: i32, tag: u32, ...) -> i32;
        fn lich_check_four(out: Ptr, count: i32, tag: u32, last: u32, ...) -> i32;
    }

    #[test]
    fn with_all_prefix_lengths_the_ninth_double_and_later_integers_come_from_the_stack() {
        macro_rules! check {
            ($fun:ident $(,$arg:expr)*)=>{
                let mut result=[0xffu8;96];
                let written=unsafe{
                    $fun(result.as_mut_ptr(),$($arg,)*1i32,2i32,3i32,4.5f64,5i32,6i32,7i32,8i32,
                           9f64,10f64,11f64,12f64,13f64,14f64,15f64,16f64,c"ok".as_ptr())
                };
                assert_eq!(written,EXPECTED.len() as i32);
                assert_eq!(&result[..EXPECTED.len()],EXPECTED);
                assert_eq!(result[EXPECTED.len()],0);
                assert_eq!(result[EXPECTED.len()+1],255);
            }
        }
        check!(lich_check_one);
        check!(lich_check_two, 96);
        check!(lich_check_three, 96, 7);
        check!(lich_check_four, 96, 7, 24);
    }
}
