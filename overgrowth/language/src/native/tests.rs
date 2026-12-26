// Real CPU checks for the private native/VM boundary. vm.py compares whole
// programs against the SDK. These additionally examine partial VM registers
// and the precise instruction handed back on uncommon exits.
use super::{Op::*, *};
use crate::scalar::{double, single};

const CUE: u32 = SUSPEND as u32;
const RETURN: u32 = RET as u32;
fn operand(op: Op, n: u32) -> u32 {
    op as u32 | (n << 16)
}

// Only the bytecode header and JIT pointer are read during preparation.
#[repr(C)]
struct Function {
    data: *mut u32,
    len: u32,
    capacity: u32,
    rest: [u64; (SDK_BYTES - 16) / 8],
    tier: Tier,
}

impl Function {
    fn new(code: &mut [u32]) -> Self {
        Self {
            data: code.as_mut_ptr(),
            len: code.len() as u32,
            capacity: code.len() as u32,
            rest: [0; _],
            tier: Tier::default(),
        }
    }
    fn load(&mut self) -> Option<Arc<Image>> {
        let data = std::ptr::from_mut(self).cast();
        self.tier
            .code
            .get_or_init(|| unsafe { prepare(data) })
            .clone()
    }
}

#[derive(Default)]
struct Frame {
    registers: [u64; 8],
    slots: [u32; 32],
}
impl Frame {
    // FP at 32 and SP at 16 give separate regions for locals and pushes.
    fn run(&mut self, code: &mut [u32]) -> (usize, usize) {
        let mut function = Function::new(code);
        assert!(function.load().is_some());
        let fp = self.slots.as_mut_ptr().wrapping_add(32);
        let sp = self.slots.as_mut_ptr().wrapping_add(16);
        let pc = code.as_mut_ptr();
        let regs = self.registers.as_mut_ptr().cast();
        let data = std::ptr::from_mut(&mut function).cast();
        let next = unsafe { enter(data, pc, fp, sp, regs) }.expect("a compiled entry");
        (
            (next.addr() - pc.addr()) / 4,
            (sp.addr() - self.registers[2] as usize) / 4,
        )
    }
}

#[test]
fn short_copy_is_exact_on_overlapping_unaligned_vectors() {
    for words in 1..=4 {
        let mut frame = Frame::default();
        frame.slots[24..30].copy_from_slice(&[10, 20, 30, 40, 50, 60]);
        let mut expected = frame.slots;
        expected.copy_within(24..24 + words, 25);
        let mut code = [
            CUE,
            operand(PSF, 8),
            operand(PSF, 7),
            operand(COPY, words as u32),
            0,
            PopPtr as u32,
            RETURN,
        ];
        assert_eq!(frame.run(&mut code), (6, 0));
        assert_eq!(frame.slots[24..30], expected[24..30]);
        for null in [1, 2] {
            let mut bad = code;
            bad[null] = PshNull as u32;
            assert_eq!(frame.run(&mut bad), (3, 4));
            assert_eq!(frame.slots[24..30], expected[24..30]);
        }
    }
}

#[test]
fn separate_modules_share_instructions_but_not_globals_or_constants() {
    let mut a = 7u32;
    let mut b = 19u32;
    let make = |global: &mut u32, value| {
        let address = std::ptr::from_mut(global) as usize;
        [
            CUE,
            operand(CpyGtoV4, 1),
            address as u32,
            (address >> 32) as u32,
            operand(ADDIi, 1),
            1,
            value,
            operand(CpyVtoG4, 1),
            address as u32,
            (address >> 32) as u32,
            operand(CpyVtoR4, 1),
            RETURN,
        ]
    };
    let mut first = make(&mut a, 35);
    let mut second = make(&mut b, 4);
    let mut one = Function::new(&mut first);
    let mut two = Function::new(&mut second);
    let mapping = one.load().unwrap();
    assert!(Arc::ptr_eq(&mapping, &two.load().unwrap()));
    let weak = Arc::downgrade(&mapping);
    drop(mapping);
    assert_eq!(Frame::default().run(&mut first), (11, 0));
    drop(one);
    assert_eq!((a, b), (42, 19));
    assert_eq!(Frame::default().run(&mut second), (11, 0));
    assert_eq!((a, b), (42, 23));
    drop(two);
    assert!(weak.upgrade().is_none(), "unload must free the executable");
    let mut replacement = make(&mut a, 1);
    replacement[4] = operand(SUBIi, 1);
    assert_eq!(Frame::default().run(&mut replacement), (11, 0));
    assert_eq!((a, b), (41, 23));
}

#[test]
fn backward_branch_preserves_abi_and_interrupts_at_a_line() {
    let mut code = [
        CUE,
        operand(IncVi, 1),
        operand(CMPIi, 1),
        11,
        JS as u32,
        (-6i32) as u32,
        operand(PshV4, 1),
        CALLSYS as u32,
        2,
        RETURN,
    ];
    let mut frame = Frame::default();
    frame.registers[3] = 0xabcd_9876_0000_0044;
    frame.registers[6] = 1; // pending asynchronous interrupt
    assert_eq!(frame.run(&mut code), (0, 0));
    assert_eq!(frame.slots[31], 0);
    frame.registers[6] = 0;
    assert_eq!(frame.run(&mut code), (7, 1)); // leave CALLSYS to the VM
    assert_eq!(frame.slots[31], 11);
    assert_eq!(frame.slots[15], 11);
    assert_eq!(frame.registers[3], 0xabcd_9876_0000_0000);
}

#[test]
fn scalar_results_and_aliased_faults_are_bit_exact() {
    for op in [ADDf, SUBf, MULf, DIVf, ADDd, SUBd, MULd, DIVd] {
        let wide = matches!(op, ADDd | SUBd | MULd | DIVd);
        let mut code = [
            CUE,
            operand(op, 2),
            2 | 4 << 16,
            operand(IncVi, 5),
            operand(IncVi, 6),
            operand(IncVi, 7),
            RETURN,
        ];
        let _image = Function::new(&mut code).load().unwrap();
        let values = [
            0.0f64,
            -0.0,
            1.0,
            -2.1,
            1e-39,
            f64::from_bits(1),
            f64::MAX,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::from_bits(0x7ff8_0000_0000_4321),
        ];
        for a in values {
            for b in values {
                let mut frame = Frame::default();
                let x = a as f32;
                let y = b as f32;
                let bits = |v: f64| {
                    if wide {
                        v.to_bits()
                    } else {
                        u64::from((v as f32).to_bits())
                    }
                };
                let lhs = bits(a);
                let rhs = bits(b);
                frame.slots[30] = lhs as u32;
                frame.slots[31] = (lhs >> 32) as u32;
                frame.slots[28] = rhs as u32;
                frame.slots[29] = (rhs >> 32) as u32;
                let answer = match op {
                    ADDf => f64::from(single::add(x, y)),
                    SUBf => f64::from(single::sub(x, y)),
                    MULf => f64::from(single::mul(x, y)),
                    DIVf => f64::from(single::div(x, y)),
                    ADDd => double::add(a, b),
                    SUBd => double::sub(a, b),
                    MULd => double::mul(a, b),
                    DIVd => double::div(a, b),
                    _ => unreachable!(),
                };
                let exit = answer.is_nan() || (op == DIVf && y == 0.0) || (op == DIVd && b == 0.0);
                let result = frame.run(&mut code);
                assert_eq!(result, (if exit { 1 } else { 6 }, 0), "{op:?} {a} {b}");
                let actual = u64::from(frame.slots[30]) | u64::from(frame.slots[31]) << 32;
                assert_eq!(
                    actual,
                    if exit { lhs } else { bits(answer) },
                    "{op:?} {a} {b}"
                );
                assert_eq!(frame.slots[27], u32::from(!exit));
            }
        }
    }
}

#[test]
fn non_instruction_targets_and_external_compilers_stay_interpreted() {
    let mut code = [
        CUE,
        operand(IncVi, 1),
        operand(IncVi, 2),
        operand(IncVi, 3),
        JMP as u32,
        0,
        RETURN,
    ];
    for offset in [-7i32, -1, 1, i32::MAX] {
        code[5] = offset as u32;
        assert!(Function::new(&mut code).load().is_none());
    }
    code[4] = JitEntry as u32;
    assert!(Function::new(&mut code).load().is_none());
    let mut short = [
        CUE,
        operand(IncVi, 1),
        operand(IncVi, 2),
        operand(IncVi, 3),
        RETURN,
        operand(SetV8, 1),
    ];
    assert!(Function::new(&mut short).load().is_none());
}

#[test]
fn shifts_and_division_match_wrapping_and_exception_rules() {
    for op in [
        BSLL, BSRL, BSRA, BSLL64, BSRL64, BSRA64, DIVi, MODi, DIVu, MODu, DIVi64, MODi64, DIVu64,
        MODu64,
    ] {
        let wide = matches!(
            op,
            BSLL64 | BSRL64 | BSRA64 | DIVi64 | MODi64 | DIVu64 | MODu64
        );
        let mut code = [
            CUE,
            operand(op, 4),
            2 | 4 << 16,
            operand(IncVi, 5),
            operand(IncVi, 6),
            operand(IncVi, 7),
            RETURN,
        ];
        let _image = Function::new(&mut code).load().unwrap();
        for a in [u64::MAX, 0, 0x0123456789abcdef, 1 << 63, 1 << 31] {
            for b in [u64::MAX, 0, 1, 31, 32, 63, 64, 0x12345678ffffffff] {
                let mut f = Frame::default();
                f.slots[30] = a as u32;
                f.slots[31] = (a >> 32) as u32;
                f.slots[28] = b as u32;
                f.slots[29] = (b >> 32) as u32;
                let (x, y) = (a as u32, b as u32);
                let expected = match op {
                    BSLL => Some(x.wrapping_shl(y) as u64),
                    BSRL => Some(x.wrapping_shr(y) as u64),
                    BSRA => Some((x as i32).wrapping_shr(y) as u64),
                    BSLL64 => Some(a.wrapping_shl(y)),
                    BSRL64 => Some(a.wrapping_shr(y)),
                    BSRA64 => Some((a as i64).wrapping_shr(y) as u64),
                    DIVi | MODi if y == u32::MAX => None,
                    DIVi64 | MODi64 if b == u64::MAX => None,
                    DIVi => (x as i32).checked_div(y as i32).map(|r| r as u64),
                    MODi => (x as i32).checked_rem(y as i32).map(|r| r as u64),
                    DIVu => x.checked_div(y).map(u64::from),
                    MODu => x.checked_rem(y).map(u64::from),
                    DIVi64 => (a as i64).checked_div(b as i64).map(|r| r as u64),
                    MODi64 => (a as i64).checked_rem(b as i64).map(|r| r as u64),
                    DIVu64 => a.checked_div(b),
                    MODu64 => a.checked_rem(b),
                    _ => unreachable!(),
                };
                assert_eq!(
                    f.run(&mut code),
                    (if expected.is_none() { 1 } else { 6 }, 0),
                    "{op:?} {a} {b}"
                );
                let actual = u64::from(f.slots[28]) | u64::from(f.slots[29]) << 32;
                let expected = expected.unwrap_or(b);
                let bits = if wide {
                    expected
                } else {
                    u64::from(expected as u32) | (b & !u64::from(u32::MAX))
                };
                assert_eq!(actual, bits, "{op:?} {a} {b}");
            }
        }
    }
}
