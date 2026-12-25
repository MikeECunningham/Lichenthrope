//! x86-64 native call dispatch. Adapted from AngelScript 2.32
//! as_callfunc_x64_gcc.cpp, © 2003–2017 Andreas Jonsson, see LICENSE.
//!
//! Translate the VM's four-byte stack words without reading adjacent
//! arguments. The compiler supplies the types and the engine supplies the
//! registered function table. Neither address is an input from the wire.
//! A dispatched method can recursively enter this VM or throw through it.
use super::{Ptr, Word, host::lich_as_free};

use lichenthrope_language::binding::{Parameter, Plan};

#[cfg(windows)]
mod win64;
#[cfg(windows)]
use win64::Arguments;

struct Signature<'a> {
    function: usize,
    parameters: &'a [Parameter],
    convention: u32,
    memory: bool,
    floating: bool,
}

fn classify(ty: super::metadata::Type) -> Parameter {
    use super::sdk;
    use Parameter::*;
    if ty.token == sdk::ANY {
        Dynamic
    } else if ty.reference || ty.handle {
        Wide
    } else if ty.token == sdk::FLOAT {
        Float
    } else if ty.token == sdk::DOUBLE {
        Double
    } else if ty.info.is_null() || ty.flags & sdk::ENUM != 0 {
        match ty.stack_words() {
            2 => Wide,
            1 if !ty.info.is_null() => Word,
            1 => match ty.token {
                sdk::BOOL => Bool,
                sdk::U8 => Byte,
                sdk::I8 => SignedByte,
                sdk::U16 => Half,
                sdk::I16 => SignedHalf,
                _ => Word,
            },
            _ => Invalid,
        }
    } else if ty.flags & INDIRECT != 0 || super::registration::indirect_value(ty.size) {
        // Complex values remain owned by the VM until cleanup.
        Wide
    } else if ty.size == 0 || ty.flags & (INT_LANES | FLOAT_LANES) == 0 {
        Invalid
    } else {
        Value {
            bytes: ty.size as u8,
            floating: ty.flags & INT_LANES == 0,
        }
    }
}

#[cold]
unsafe fn plan(descriptor: Ptr, generic: bool) -> Plan {
    use super::{metadata::Type, sdk::*};
    // SAFETY: classify only after the compiler has resolved all template
    // substitutions. Generic functions consume the VM stack directly.
    unsafe {
        let ret = Type::result(descriptor);
        let (types, count) = array(descriptor, PARAMETERS);
        let parameters = if generic {
            Box::default()
        } else {
            (0..count)
                .map(|i| classify(Type::read(types.add(TYPE_BYTES * i as usize))))
                .collect()
        };
        Plan {
            registers: Default::default(),
            parameters,
            narrow_width: ret.narrow_width(),
            stack_result: ret.stack_result(),
            object_result: ret.object_result(),
            handle: ret.handle,
            float_result: !ret.reference && ret.token == FLOAT,
        }
    }
}

#[cfg(not(windows))]
#[derive(Default)]
#[repr(C)]
struct Registers {
    integer: [u64; 6],
    floating: [u64; 8],
}
#[repr(C)]
struct ResultPair {
    low: u64,
    high: u64,
}
#[cfg(not(windows))]
const _: () = {
    assert!(size_of::<Registers>() == 112 && std::mem::offset_of!(Registers, floating) == 48);
    assert!(size_of::<ResultPair>() == 16);
};

#[cfg(not(windows))]
unsafe extern "C-unwind" {
    fn lich_call_sysv(
        frame: &Registers,
        function: usize,
        words: *const u64,
        count: usize,
        floating: bool,
    ) -> ResultPair;
}

// Save a frame pointer for exception unwinding even when the spill area is
// dynamic. At the call instruction rsp is a multiple of 16. The first spill
// slot is at [rsp] and any alignment padding is above the final slot. The
// thunk reads no VM state after dispatch. It only selects the return bank.
#[cfg(not(windows))]
core::arch::global_asm!(
    r#"
    .text
    .p2align 4
    .globl lich_call_sysv
    .hidden lich_call_sysv
    .type lich_call_sysv,@function
lich_call_sysv:
    .cfi_startproc
    push rbp
    .cfi_def_cfa_offset 16
    .cfi_offset rbp, -16
    mov rbp, rsp
    .cfi_def_cfa_register rbp
    sub rsp, 16
    mov [rbp-8], r8b
    mov r10, rdi
    mov r11, rsi
    test rcx, rcx
    jz 2f
    lea rax, [rcx*8+15]
    and rax, -16
    sub rsp, rax
    mov rdi, rsp
    mov rsi, rdx
    rep movsq
2:
    movq xmm0, [r10+48]
    movq xmm1, [r10+56]
    movq xmm2, [r10+64]
    movq xmm3, [r10+72]
    movq xmm4, [r10+80]
    movq xmm5, [r10+88]
    movq xmm6, [r10+96]
    movq xmm7, [r10+104]
    mov rdi, [r10]
    mov rsi, [r10+8]
    mov rdx, [r10+16]
    mov rcx, [r10+24]
    mov r8,  [r10+32]
    mov r9,  [r10+40]
    mov eax, 8
    call r11
    cmp byte ptr [rbp-8], 0
    je 3f
    movq rax, xmm0
    movq rdx, xmm1
3:
    leave
    .cfi_def_cfa rsp, 8
    .cfi_restore rbp
    ret
    .cfi_endproc
    .size lich_call_sysv,.-lich_call_sysv
"#
);

#[cfg(not(windows))]
#[derive(Default)]
struct Arguments {
    regs: Registers,
    integers: usize,
    floats: usize,
    // No allocation for the common case. A large signature never writes
    // past a fixed local buffer or splits one aggregate between two banks.
    spill: Vec<u64>,
}

#[cfg(not(windows))]
impl Arguments {
    fn push(&mut self, floating: bool, words: &[u64]) {
        let (bank, used): (&mut [u64], &mut usize) = if floating {
            (&mut self.regs.floating, &mut self.floats)
        } else {
            (&mut self.regs.integer, &mut self.integers)
        };
        if words.len() <= bank.len() - *used {
            bank[*used..*used + words.len()].copy_from_slice(words);
            *used += words.len();
        } else {
            self.spill.extend_from_slice(words);
        }
    }
    fn pointer(&mut self, p: Ptr) {
        self.push(false, &[p as u64]);
    }
    unsafe fn invoke(&self, address: usize, floating: bool) -> ResultPair {
        unsafe {
            lich_call_sysv(
                &self.regs,
                address,
                self.spill.as_ptr(),
                self.spill.len(),
                floating,
            )
        }
    }
}

const INDIRECT: u32 = 0x9400;
const INT_LANES: u32 = 0x12000;
const FLOAT_LANES: u32 = 0x24000;

struct Stack(Word);
impl Stack {
    // Script pointers and doubles can start on an odd four-byte word.
    unsafe fn read<T: Copy>(&mut self) -> T {
        const { assert!(size_of::<T>() == 4 || size_of::<T>() == 8) }
        unsafe {
            let value = self.0.cast::<T>().read_unaligned();
            self.0 = self.0.add(size_of::<T>() / 4);
            value
        }
    }

    // SysV callers sign/zero extend subword scalars to 32 bits even
    // though AngelScript only initializes the low part of the slot.
    /// Narrow arguments can leave the rest of the VM word uninitialized.
    /// Read only the defined bytes and normalize bool before the call.
    #[inline]
    unsafe fn append(&mut self, ctx: Ptr, p: Parameter, args: &mut Arguments) -> bool {
        use Parameter::*;
        unsafe {
            let word = match p {
                Wide => self.read::<u64>(),
                Word => u64::from(self.read::<u32>()),
                Float => {
                    args.push(true, &[u64::from(self.read::<u32>())]);
                    return true;
                }
                Double => {
                    args.push(true, &[self.read::<u64>()]);
                    return true;
                }
                Dynamic => {
                    args.pointer(self.read::<Ptr>());
                    u64::from(self.read::<u32>())
                }
                Value {
                    bytes: bytes @ 1..=16,
                    floating,
                } => {
                    let object = self.read::<Ptr>();
                    if object.is_null() {
                        return false;
                    }
                    let mut lanes = [0u64; 2];
                    std::ptr::copy_nonoverlapping(
                        object,
                        lanes.as_mut_ptr().cast(),
                        bytes as usize,
                    );
                    args.push(floating, &lanes[..(bytes as usize).div_ceil(8)]);
                    lich_as_free(ctx, object);
                    return true;
                }
                Invalid | Value { .. } => return false,
                small => {
                    let source = self.0;
                    self.0 = source.add(1);
                    let word = match small {
                        Bool => u32::from(source.cast::<u8>().read() != 0),
                        Byte => u32::from(source.cast::<u8>().read()),
                        SignedByte => i32::from(source.cast::<i8>().read()) as u32,
                        Half => u32::from(source.cast::<u16>().read_unaligned()),
                        SignedHalf => i32::from(source.cast::<i16>().read_unaligned()) as u32,
                        _ => unreachable!(),
                    };
                    u64::from(word)
                }
            };
            args.push(false, &[word]);
            true
        }
    }
}

const CDECL: u32 = 2;
const STDCALL: u32 = 4;
const METHOD: u32 = 6;
const VIRTUAL: u32 = 8;
const LAST: u32 = 10;
const FIRST: u32 = 12;
const METHOD_LAST: u32 = 16;
const VIRTUAL_LAST: u32 = 18;
const METHOD_FIRST: u32 = 20;
const VIRTUAL_FIRST: u32 = 22;

impl Signature<'_> {
    unsafe fn dispatch(
        &self,
        ctx: Ptr,
        object: Ptr,
        input: Word,
        output: Ptr,
        second: Ptr,
    ) -> Option<ResultPair> {
        unsafe {
            let mut args = Arguments::default();
            // All our methods are extern "C" wrappers, so an indirect result precedes the receiver.
            if self.memory {
                args.pointer(output);
            }
            let address = match self.convention {
                VIRTUAL | VIRTUAL_LAST | VIRTUAL_FIRST => {
                    if object.is_null() {
                        return None;
                    }
                    let table = object.cast::<*const usize>().read();
                    table.add(self.function >> 3).read()
                }
                _ => self.function,
            };
            if address == 0 {
                return None;
            }
            let last = match self.convention {
                CDECL | STDCALL => None,
                LAST => Some(object),
                METHOD | VIRTUAL | FIRST => {
                    args.pointer(object);
                    None
                }
                METHOD_LAST | VIRTUAL_LAST => {
                    args.pointer(object);
                    Some(second)
                }
                METHOD_FIRST | VIRTUAL_FIRST => {
                    args.pointer(object);
                    args.pointer(second);
                    None
                }
                _ => return None,
            };
            let mut stack = Stack(input);
            for &ty in self.parameters {
                if !stack.append(ctx, ty, &mut args) {
                    return None;
                }
            }
            if let Some(object) = last {
                args.pointer(object);
            }
            Some(args.invoke(address, self.floating))
        }
    }
}

// Up to two integer arguments already occupy the native registers. A
// leaf tail jump preserves the caller's aligned stack, return address and
// (on Windows) home area. No signature casts or spill buffers are needed.
// Only dispatch::classify can select this path. Aggregates, generic
// functions, adjusted calls and cleanups retain the normal ABI adapter.
unsafe extern "C-unwind" {
    fn lich_call_integer(first: u64, second: u64, address: usize) -> u64;
}
#[cfg(windows)]
core::arch::global_asm!(
    ".text",
    ".p2align 4",
    ".globl lich_call_integer",
    "lich_call_integer:",
    "jmp r8",
);
#[cfg(not(windows))]
core::arch::global_asm!(
    ".text",
    ".p2align 4",
    ".globl lich_call_integer",
    ".hidden lich_call_integer",
    ".type lich_call_integer,@function",
    "lich_call_integer:",
    "xor eax, eax",
    "jmp rdx",
    ".size lich_call_integer,.-lich_call_integer",
);

// These leaf tail calls move no stack data, need no unwind frame and
// preserve the platform's argument positions and return register. SysV
// allocates FP lanes independently. Win64 reserves a slot per argument.
#[unsafe(naked)]
unsafe extern "C-unwind" fn float_from_words(_a: u64, _b: u64, _address: usize) -> f32 {
    #[cfg(windows)]
    core::arch::naked_asm!("jmp r8");
    #[cfg(not(windows))]
    core::arch::naked_asm!("jmp rdx");
}

#[unsafe(naked)]
unsafe extern "C-unwind" fn float_from_floats(_a: f32, _b: f32, _c: f32, _address: usize) -> f32 {
    #[cfg(windows)]
    core::arch::naked_asm!("jmp r9");
    #[cfg(not(windows))]
    core::arch::naked_asm!("jmp rdi");
}

pub(super) mod dispatch;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integer_dispatch_preserves_argument_order_and_full_register_width() {
        extern "C" fn combine(first: u64, second: u64) -> u64 {
            first.rotate_left(19) ^ second
        }
        let a = 0x8899_aabb_ccdd_eeff;
        let b = 0x1020_3040_5060_7080;
        let address = combine as *const () as usize;
        assert_eq!(unsafe { lich_call_integer(a, b, address) }, combine(a, b));
    }

    #[test]
    fn float_tail_calls_preserve_lanes_and_nan_bits() {
        extern "C" fn from_bits(a: u64, b: u64) -> f32 {
            f32::from_bits((a ^ b) as u32)
        }
        extern "C" fn mix(a: f32, b: f32, c: f32) -> f32 {
            (a - b) * c
        }
        unsafe {
            let f = float_from_words(0x7fc01235, 1, from_bits as *const () as usize);
            assert_eq!(f.to_bits(), 0x7fc01234);
            let g = float_from_floats(3., 5., 8., mix as *const () as usize);
            assert_eq!(g, -16.);
        }
    }

    #[test]
    fn narrow_parameters_ignore_unused_stack_bytes_in_registers_and_spills() {
        use super::super::sdk::*;
        let mut words = [
            0xaaaa_bb00,
            0x2233_ff01,
            0x55aa_00ff,
            0x5533_ff80,
            0x5566_abcd,
            0x3322_8001,
            0x1111_0001,
            0x1234_5678,
        ];
        let mut stack = Stack(words.as_mut_ptr());
        let mut args = Arguments::default();
        for token in [BOOL, BOOL, U8, I8, U16, I16, BOOL, 0] {
            let p = classify(super::super::metadata::Type {
                token,
                flags: 0,
                size: 4,
                reference: false,
                handle: false,
                info: std::ptr::null_mut(),
            });
            assert!(unsafe { stack.append(std::ptr::null_mut(), p, &mut args) });
        }
        #[cfg(windows)]
        {
            assert_eq!(args.slots, [0, 1, 255, 0xffff_ff80]);
            assert_eq!(args.spill, [0xabcd, 0xffff_8001, 1, 0x1234_5678]);
        }
        #[cfg(not(windows))]
        assert_eq!(
            args.regs.integer,
            [0, 1, 255, 0xffff_ff80, 0xabcd, 0xffff_8001]
        );
        #[cfg(not(windows))]
        assert_eq!(args.spill, [1, 0x1234_5678]);
        assert_eq!(stack.0, words.as_mut_ptr().wrapping_add(words.len()));
    }

    #[cfg(not(windows))]
    mod unix_tests {
        use super::*;
        #[repr(C)]
        struct Pair(u64, u64);
        extern "C" fn aggregate(a: u64, b: u64, c: u64, d: u64, e: u64, p: Pair, f: u64) -> Pair {
            Pair(a + b * 3 + c * 5 + d * 7 + e * 11 + p.0 * 13 + p.1 * 17, f)
        }
        #[test]
        fn spill_the_whole_pair_then_fill_the_final_scalar_register() {
            let mut frame = Arguments::default();
            frame.push(false, &[1, 2, 3, 4, 5]);
            frame.push(false, &[6, 7]);
            frame.push(false, &[8]);
            assert_eq!(frame.spill, [6, 7]);
            let result = unsafe { frame.invoke(aggregate as *const () as usize, false) };
            assert_eq!(
                (result.low, result.high),
                (1 + 6 + 15 + 28 + 55 + 78 + 119, 8)
            );
        }

        #[repr(C)]
        struct Floats(f64, f64);
        extern "C" fn floats(
            a: f64,
            b: f64,
            c: f64,
            d: f64,
            e: f64,
            f: f64,
            g: f64,
            h: f64,
            i: f64,
        ) -> Floats {
            Floats(a + b + c + d + e + f + g + h, i)
        }
        #[test]
        fn odd_spill_stack_and_two_floating_point_results() {
            let mut frame = Arguments::default();
            for n in 1..=9 {
                frame.push(true, &[f64::from(n).to_bits()]);
            }
            assert_eq!(frame.spill.len(), 1);
            let result = unsafe { frame.invoke(floats as *const () as usize, true) };
            assert_eq!(
                (f64::from_bits(result.low), f64::from_bits(result.high)),
                (36., 9.)
            );
        }

        #[test]
        fn stack_words_may_be_unaligned_and_register_banks_are_independent() {
            let mut words = [1u32, 3, 5, 7];
            let mut stack = Stack(words.as_mut_ptr());
            unsafe {
                assert_eq!(stack.read::<u32>(), 1);
                assert_eq!(stack.read::<u64>(), (5u64 << 32) + 3);
                assert_eq!(stack.read::<u32>(), 7);
            }
            let mut frame = Arguments::default();
            for n in 0..128 {
                frame.push(false, &[n]);
            }
            frame.push(true, &[93, 61]);
            assert_eq!(frame.regs.integer, [0, 1, 2, 3, 4, 5]);
            assert_eq!(frame.regs.floating[..3], [93, 61, 0]);
            assert!(frame.spill.iter().copied().eq(6..128));
        }
    }
    #[test]
    fn unwind_recovers_dynamic_frame() {
        extern "C-unwind" fn unwind() {
            panic!("test unwind across native script call")
        }
        let mut frame = Arguments::default();
        for i in 0..17 {
            frame.push(false, &[i]);
        }
        let result = std::panic::catch_unwind(|| unsafe {
            frame.invoke(unwind as *const () as usize, false)
        });
        assert!(result.is_err());
    }
}
