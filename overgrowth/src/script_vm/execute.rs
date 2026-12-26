//! Instruction dispatch. Altered from AngelScript 2.32. See LICENSE.
//! Operands are read before writing the result. Output slots can alias inputs.
use super::*;
use Op::*;
use lichenthrope_language::scalar::{self, double, single};

#[inline(always)]
fn compare<T: PartialOrd>(left: T, right: T) -> i32 {
    if left == right {
        0
    } else if left < right {
        -1
    } else {
        1
    }
}

#[inline(always)]
fn test(op: Op, n: i32) -> bool {
    match op {
        JZ | TZ | JLowZ => n == 0,
        JNZ | TNZ | JLowNZ => n != 0,
        JS | TS => n < 0,
        JNS | TNS => n >= 0,
        JP | TP => n > 0,
        JNP | TNP => n <= 0,
        JMP => true,
        _ => unreachable!(),
    }
}

impl Machine {
    #[inline(always)]
    fn branch(&mut self, taken: bool) {
        if taken {
            self.pc = self.pc.wrapping_offset(self.constant::<i32>() as isize);
        }
        self.pc = self.pc.wrapping_add(2);
    }

    /// # Safety
    /// See the module contract. Control returns on completion, suspension or
    /// failure. Only the locally installed compiler constructs instructions.
    pub(super) unsafe fn run(&mut self) -> Step {
        macro_rules! set {
            ($val:expr,$advance:expr) => {{
                self.set($val);
                $advance
            }};
        }
        macro_rules! modify {
            ($ty:ty, $method:ident) => {{
                let p = Self::checked(self.value())?.cast::<$ty>();
                p.write_unaligned(p.read_unaligned().$method(1));
                1
            }};
        }
        macro_rules! arithmetic {
            ($ty:ty, $method:ident) => {
                set!(self.get::<$ty>(1).$method(self.get::<$ty>(2)), 2)
            };
        }
        macro_rules! div {
            ($ty:ty,$method:ident) => {{
                let y = self.get::<$ty>(2);
                if y == 0 {
                    return Err(Fault::DivideByZero);
                }
                set!(
                    self.get::<$ty>(1).$method(y).ok_or(Fault::DivideOverflow)?,
                    2
                )
            }};
        }
        macro_rules! bitwise {
            ($ty:ty,$op:tt) => { set!(self.get::<$ty>(1) $op self.get::<$ty>(2),2) };
        }
        macro_rules! real_div {
            ($format:ident, $op:ident) => {{
                let rhs = self.get(2);
                if $format::zero(rhs) {
                    return Err(Fault::DivideByZero);
                }
                set!($format::$op(self.get(1), rhs), 2)
            }};
        }
        macro_rules! power {
            ($fn:ident) => {{
                let mut overflow = false;
                let v = powers::$fn(self.get(1), self.get(2), &mut overflow);
                self.set(v);
                if overflow {
                    return Err(Fault::PowerOverflow);
                }
                2
            }};
        }
        macro_rules! compare_vars {
            ($ty:ty) => {{
                self.result(compare(self.get::<$ty>(0), self.get::<$ty>(1)));
                2
            }};
        }
        macro_rules! compare_const {
            ($ty:ty) => {{
                self.result(compare(self.get::<$ty>(0), self.constant::<$ty>()));
                2
            }};
        }
        // SAFETY: all stack offsets are relative to the current validated
        // script frame. Object methods are called only through SDK handles.
        unsafe {
            loop {
                let op = Op::decode(self.pc.cast::<u8>().read()).ok_or(Fault::Invalid)?;
                let width = match op {
                    PopPtr => {
                        self.sp = self.sp.wrapping_add(2);
                        1
                    }
                    PshGPtr => {
                        self.push(self.constant::<Ptr>().cast::<Ptr>().read_unaligned());
                        3
                    }
                    PshC4 | TYPEID => {
                        self.push(self.constant::<u32>());
                        2
                    }
                    PshV4 => {
                        self.push(self.get::<u32>(0));
                        1
                    }
                    PSF => {
                        self.push(self.local(0));
                        // Value constructors frequently follow a frame address.
                        // Advance before the call so callbacks and exceptions
                        // still observe the CALLSYS instruction itself.
                        self.pc = self.pc.wrapping_add(1);
                        if self.pc.cast::<u8>().read() == CALLSYS as u8 {
                            self.system(false)?;
                        }
                        continue;
                    }
                    SwapPtr => {
                        let other = self.sp.add(2).cast::<Ptr>();
                        let v = other.read_unaligned();
                        other.write_unaligned(self.top());
                        self.sp.cast::<Ptr>().write_unaligned(v);
                        1
                    }
                    NOT => set!(u32::from(self.get::<u8>(0) == 0), 1),
                    PshG4 => {
                        self.push(self.constant::<Ptr>().cast::<u32>().read_unaligned());
                        3
                    }
                    LdGRdR4 => {
                        let p = self.constant::<Ptr>();
                        self.result(p);
                        set!(p.cast::<u32>().read_unaligned(), 3)
                    }
                    CALL | CALLINTF => {
                        self.direct(op == CALLINTF)?;
                        continue;
                    }
                    RET => {
                        self.returning()?;
                        continue;
                    }
                    JMP | JZ | JNZ | JS | JNS | JP | JNP | JLowZ | JLowNZ => {
                        let taken = match op {
                            JMP => true,
                            JLowZ | JLowNZ => test(op, i32::from(self.value::<u8>())),
                            _ => test(op, self.value::<i32>()),
                        };
                        self.branch(taken);
                        continue;
                    }
                    TZ | TNZ | TS | TNS | TP | TNP => {
                        self.result(u64::from(test(op, self.value())));
                        1
                    }
                    NEGi => set!(self.get::<i32>(0).wrapping_neg(), 1),
                    NEGf => set!(-self.get::<f32>(0), 1),
                    NEGd => set!(-self.get::<f64>(0), 1),
                    INCi16 => modify!(u16, wrapping_add),
                    INCi8 => modify!(u8, wrapping_add),
                    DECi16 => modify!(u16, wrapping_sub),
                    DECi8 => modify!(u8, wrapping_sub),
                    INCi => modify!(u32, wrapping_add),
                    DECi => modify!(u32, wrapping_sub),
                    INCf | DECf => {
                        let p = Self::checked(self.value())?.cast::<f32>();
                        p.write_unaligned(single::add(
                            p.read_unaligned(),
                            if op == INCf { 1. } else { -1. },
                        ));
                        1
                    }
                    INCd | DECd => {
                        let p = Self::checked(self.value())?.cast::<f64>();
                        p.write_unaligned(double::add(
                            p.read_unaligned(),
                            if op == INCd { 1. } else { -1. },
                        ));
                        1
                    }
                    IncVi => set!(self.get::<u32>(0).wrapping_add(1), 1),
                    DecVi => set!(self.get::<u32>(0).wrapping_sub(1), 1),
                    BNOT => set!(!self.get::<u32>(0), 1),
                    BAND => bitwise!(u32,&),
                    BOR => bitwise!(u32,|),
                    BXOR => bitwise!(u32,^),
                    BSLL => arithmetic!(u32, wrapping_shl),
                    BSRL => arithmetic!(u32, wrapping_shr),
                    BSRA => set!(self.get::<i32>(1).wrapping_shr(self.get(2)), 2),
                    COPY => {
                        let dst = Self::checked(self.pop())?;
                        let src = Self::checked(self.top())?;
                        // Most copies are a three-word vector. Use the
                        // exact size even at the end of the stack and keep
                        // memmove semantics for overlapping operands.
                        match self.count() {
                            3 => ptr::copy(src, dst, 12),
                            words => ptr::copy(src, dst, words * 4),
                        }
                        if self.operand::<u8>(2) == PopPtr as u8 {
                            self.sp = self.sp.wrapping_add(2);
                            3
                        } else {
                            self.sp.cast::<Ptr>().write_unaligned(dst);
                            2
                        }
                    }
                    PshC8 | OBJTYPE | PGA | FuncPtr => {
                        self.push(self.constant::<u64>());
                        3
                    }
                    PshVPtr | PshV8 => {
                        self.push(self.get::<u64>(0));
                        1
                    }
                    RDSPtr => {
                        let p = Self::checked(self.top())?;
                        self.sp
                            .cast::<Ptr>()
                            .write_unaligned(p.cast::<Ptr>().read_unaligned());
                        1
                    }
                    CMPd => {
                        self.result(double::compare(self.get(0), self.get(1)));
                        2
                    }
                    CMPu => compare_vars!(u32),
                    CMPf => {
                        self.result(single::compare(self.get(0), self.get(1)));
                        2
                    }
                    CMPi => compare_vars!(i32),
                    CMPIi => compare_const!(i32),
                    CMPIf => {
                        self.result(single::compare(self.get(0), self.constant()));
                        2
                    }
                    CMPIu => compare_const!(u32),
                    JMPP => {
                        self.pc = self.pc.wrapping_offset(self.get::<i32>(0) as isize * 2);
                        1
                    }
                    PopRPtr => {
                        let p = self.pop();
                        self.result(p);
                        1
                    }
                    PshRPtr => {
                        // Follow an indexed access straight through the
                        // field offset or load. Nulls still reach the
                        // failing instruction with the original PC and stack.
                        let base = self.value::<Ptr>();
                        let next = self.operand::<u8>(1);
                        if next == ADDSi as u8
                            && !base.is_null()
                            && self.operand::<u8>(3) == PopRPtr as u8
                        {
                            self.result(base.wrapping_offset(isize::from(self.short(2))));
                            4
                        } else {
                            self.push(base);
                            self.pc = self.pc.wrapping_add(1);
                            if next == RDR4 as u8 {
                                self.set(Self::checked(base)?.cast::<u32>().read_unaligned());
                                self.pc = self.pc.wrapping_add(1);
                            } else if next == RDR1 as u8 {
                                self.set(u32::from(Self::checked(base)?.read()));
                                self.pc = self.pc.wrapping_add(1);
                            }
                            continue;
                        }
                    }
                    STR => 1,
                    CALLSYS | Thiscall1 => {
                        self.system(op == Thiscall1)?;
                        continue;
                    }
                    CALLBND | CallPtr => {
                        self.indirect(op == CALLBND)?;
                        continue;
                    }
                    SUSPEND => {
                        self.line()?;
                        // Native spans often hand back the first host
                        // method of a statement. Its PC is already current.
                        let next = self.operand::<u8>(0);
                        if next == CALLSYS as u8 || next == Thiscall1 as u8 {
                            self.system(next == Thiscall1 as u8)?;
                        }
                        continue;
                    }
                    ALLOC => {
                        self.allocate()?;
                        continue;
                    }
                    FREE => {
                        self.release();
                        3
                    }
                    LOADOBJ => {
                        self.obj(self.get(0));
                        set!(NULL, 1)
                    }
                    STOREOBJ => {
                        self.set((*self.regs).object);
                        (*self.regs).object = NULL;
                        1
                    }
                    GETOBJ | GETOBJREF | GETREF => {
                        let slot = self.sp.add(self.count()).cast::<Ptr>();
                        let offset = slot.cast::<i32>().read_unaligned();
                        let local = self.fp.wrapping_offset(-(offset as isize)).cast::<Ptr>();
                        let v = if op == GETREF {
                            local.cast()
                        } else {
                            local.read_unaligned()
                        };
                        slot.write_unaligned(v);
                        if op == GETOBJ {
                            local.write_unaligned(NULL)
                        }
                        1
                    }
                    REFCPY | RefCpyV => {
                        self.ref_copy(op == RefCpyV)?;
                        3
                    }
                    CHKREF => {
                        Self::checked(self.top())?;
                        1
                    }
                    PshNull => {
                        self.push(NULL);
                        1
                    }
                    ClrVPtr => set!(NULL, 1),
                    SetV1 | SetV2 | SetV4 => set!(self.constant::<u32>(), 2),
                    SetV8 => set!(self.constant::<u64>(), 3),
                    ADDSi => {
                        let v =
                            Self::checked(self.top())?.wrapping_offset(isize::from(self.short(0)));
                        self.sp.cast::<Ptr>().write_unaligned(v);
                        2
                    }
                    CpyVtoV4 => {
                        ptr::copy(self.local(1), self.local(0), 1);
                        2
                    }
                    CpyVtoV8 => {
                        ptr::copy(self.local(1), self.local(0), 2);
                        2
                    }
                    CpyVtoR4 => {
                        let value = self.get::<u32>(0);
                        // A boolean test can consume the low byte directly,
                        // but later instructions still see the complete word.
                        self.result(value);
                        self.pc = self.pc.wrapping_add(1);
                        if let Some(branch @ (JLowZ | JLowNZ)) =
                            Op::decode(self.pc.cast::<u8>().read())
                        {
                            self.branch(test(branch, i32::from(value as u8)));
                        }
                        continue;
                    }
                    CpyVtoR8 => {
                        self.result(self.get::<u64>(0));
                        1
                    }
                    CpyVtoG4 => {
                        self.constant::<Ptr>()
                            .cast::<u32>()
                            .write_unaligned(self.get(0));
                        3
                    }
                    CpyRtoV4 => set!(self.value::<u32>(), 1),
                    CpyRtoV8 => set!(self.value::<u64>(), 1),
                    CpyGtoV4 => set!(self.constant::<Ptr>().cast::<u32>().read_unaligned(), 3),
                    WRTV1 | WRTV2 | WRTV4 | WRTV8 => {
                        let n = 1 << (op as u8 - WRTV1 as u8);
                        ptr::copy(self.local(0).cast::<u8>(), Self::checked(self.value())?, n);
                        1
                    }
                    RDR1 => set!(u32::from(Self::checked(self.value())?.read()), 1),
                    RDR2 => set!(
                        u32::from(Self::checked(self.value())?.cast::<u16>().read_unaligned()),
                        1
                    ),
                    RDR4 => set!(
                        Self::checked(self.value())?.cast::<u32>().read_unaligned(),
                        1
                    ),
                    RDR8 => set!(
                        Self::checked(self.value())?.cast::<u64>().read_unaligned(),
                        1
                    ),
                    LDG => {
                        self.result(self.constant::<Ptr>());
                        3
                    }
                    LDV => {
                        self.result(self.local(0));
                        1
                    }
                    CmpPtr => compare_vars!(usize),
                    VAR => {
                        self.push(isize::from(self.short(0)));
                        1
                    }
                    iTOf => set!(single::from_i64(self.get::<i32>(0).into()), 1),
                    fTOi | fTOu => set!(single::trunc_i32(self.get(0)), 1),
                    uTOf => set!(single::from_u64(self.get::<u32>(0).into()), 1),
                    sbTOi => set!(i32::from(self.get::<i8>(0)), 1),
                    swTOi => set!(i32::from(self.get::<i16>(0)), 1),
                    ubTOi | iTOb => set!(u32::from(self.get::<u8>(0)), 1),
                    uwTOi | iTOw => set!(u32::from(self.get::<u16>(0)), 1),
                    dTOi | dTOu => set!(double::trunc_i32(self.get(1)), 2),
                    dTOf => set!(scalar::narrow(self.get(1)), 2),
                    iTOd => set!(double::from_i64(self.get::<i32>(1).into()), 2),
                    uTOd => set!(double::from_u64(self.get::<u32>(1).into()), 2),
                    fTOd => set!(scalar::widen(self.get(1)), 2),
                    ADDi => arithmetic!(u32, wrapping_add),
                    SUBi => arithmetic!(u32, wrapping_sub),
                    MULi => arithmetic!(u32, wrapping_mul),
                    DIVi => div!(i32, checked_div),
                    MODi => div!(i32, checked_rem),
                    ADDf => set!(single::add(self.get(1), self.get(2)), 2),
                    SUBf => set!(single::sub(self.get(1), self.get(2)), 2),
                    MULf => set!(single::mul(self.get(1), self.get(2)), 2),
                    DIVf => real_div!(single, div),
                    MODf => real_div!(single, rem),
                    ADDd => set!(double::add(self.get(1), self.get(2)), 2),
                    SUBd => set!(double::sub(self.get(1), self.get(2)), 2),
                    MULd => set!(double::mul(self.get(1), self.get(2)), 2),
                    DIVd => real_div!(double, div),
                    MODd => real_div!(double, rem),
                    ADDIi => set!(self.get::<i32>(1).wrapping_add(self.operand(2)), 3),
                    SUBIi => set!(self.get::<i32>(1).wrapping_sub(self.operand(2)), 3),
                    MULIi => set!(self.get::<i32>(1).wrapping_mul(self.operand(2)), 3),
                    ADDIf => set!(single::add(self.get(1), self.operand(2)), 3),
                    SUBIf => set!(single::sub(self.get(1), self.operand(2)), 3),
                    MULIf => set!(single::mul(self.get(1), self.operand(2)), 3),
                    SetG4 => {
                        self.constant::<Ptr>()
                            .cast::<u32>()
                            .write_unaligned(self.operand(3));
                        4
                    }
                    ChkRefS => {
                        Self::checked(Self::checked(self.top())?.cast::<Ptr>().read_unaligned())?;
                        1
                    }
                    ChkNullV => {
                        Self::checked(self.get(0))?;
                        1
                    }
                    Cast => {
                        self.cast_object();
                        2
                    }
                    i64TOi => set!(self.get::<i64>(1) as i32, 2),
                    uTOi64 => set!(u64::from(self.get::<u32>(1)), 2),
                    iTOi64 => set!(i64::from(self.get::<i32>(1)), 2),
                    fTOi64 | fTOu64 => set!(single::trunc_i64(self.get(1)), 2),
                    dTOi64 | dTOu64 => set!(double::trunc_i64(self.get(0)), 1),
                    i64TOf => set!(single::from_i64(self.get(1)), 2),
                    u64TOf => set!(single::from_u64(self.get(1)), 2),
                    i64TOd => set!(double::from_i64(self.get(0)), 1),
                    u64TOd => set!(double::from_u64(self.get(0)), 1),
                    NEGi64 => set!(self.get::<i64>(0).wrapping_neg(), 1),
                    INCi64 => modify!(u64, wrapping_add),
                    DECi64 => modify!(u64, wrapping_sub),
                    BNOT64 => set!(!self.get::<u64>(0), 1),
                    ADDi64 => arithmetic!(u64, wrapping_add),
                    SUBi64 => arithmetic!(u64, wrapping_sub),
                    MULi64 => arithmetic!(u64, wrapping_mul),
                    DIVi64 => div!(i64, checked_div),
                    MODi64 => div!(i64, checked_rem),
                    BAND64 => bitwise!(u64,&),
                    BOR64 => bitwise!(u64,|),
                    BXOR64 => bitwise!(u64,^),
                    BSLL64 => set!(self.get::<u64>(1).wrapping_shl(self.get(2)), 2),
                    BSRL64 => set!(self.get::<u64>(1).wrapping_shr(self.get(2)), 2),
                    BSRA64 => set!(self.get::<i64>(1).wrapping_shr(self.get(2)), 2),
                    CMPi64 => compare_vars!(i64),
                    CMPu64 => compare_vars!(u64),
                    ChkNullS => {
                        Self::checked(self.sp.add(self.count()).cast::<Ptr>().read_unaligned())?;
                        1
                    }
                    ClrHi => {
                        self.result(u32::from(self.value::<u8>()));
                        1
                    }
                    JitEntry => {
                        self.jit()?;
                        continue;
                    }
                    LoadThisR => {
                        let p = Self::checked(self.fp.cast::<Ptr>().read_unaligned())?;
                        self.result(p.wrapping_offset(self.short(0) as isize));
                        2
                    }
                    DIVu => div!(u32, checked_div),
                    MODu => div!(u32, checked_rem),
                    DIVu64 => div!(u64, checked_div),
                    MODu64 => div!(u64, checked_rem),
                    LoadRObjR | LoadVObjR => {
                        let p = if op == LoadRObjR {
                            Self::checked(self.get(0))?
                        } else {
                            self.local(0).cast::<u8>()
                        };
                        self.result(p.wrapping_offset(self.short(1) as isize));
                        3
                    }
                    AllocMem => {
                        let n = self.constant::<u32>();
                        let p = lich_as_array(n as usize);
                        if n != 0 {
                            if p.is_null() {
                                return Err(Fault::Allocation);
                            }
                            ptr::write_bytes(p, 0, n as usize);
                        }
                        self.set(p);
                        2
                    }
                    SetListSize | SetListType => {
                        let p = Self::checked(self.get(0))?.add(self.constant::<u32>() as usize);
                        p.cast::<u32>().write_unaligned(self.operand(2));
                        3
                    }
                    PshListElmnt => {
                        let p = Self::checked(self.get(0))?.add(self.constant::<u32>() as usize);
                        self.push(p);
                        2
                    }
                    POWi => power!(i32_power),
                    POWu => power!(u32_power),
                    POWi64 => power!(i64_power),
                    POWu64 => power!(u64_power),
                    POWf => {
                        let r = lichenthrope_language::power_single(self.get(1), self.get(2));
                        self.set(r);
                        if r == f32::INFINITY {
                            return Err(Fault::PowerOverflow);
                        }
                        2
                    }
                    POWd | POWdi => {
                        let exp = if op == POWdi {
                            double::from_i64(self.get::<i32>(2).into())
                        } else {
                            self.get(2)
                        };
                        let r = lichenthrope_language::power(self.get(1), exp);
                        self.set(r);
                        if r == f64::INFINITY {
                            return Err(Fault::PowerOverflow);
                        }
                        2
                    }
                };
                self.pc = self.pc.wrapping_add(width);
            }
        }
    }
}
