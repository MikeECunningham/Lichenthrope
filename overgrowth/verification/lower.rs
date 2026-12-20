//! Lower the numeric instructions of a compiler-produced simulation object
//! to the independently tested integer runtime in ops.rs. This is an offline
//! verification tool, outside the game's trusted network and mod paths.
mod llvm;
use llvm::*;
use std::collections::BTreeMap;
use std::ffi::{CStr, CString};
use std::ptr::null_mut;

const EMPTY: Text = c"".as_ptr();
const HALF: u32 = 1;
const FLOAT: u32 = 2;
const DOUBLE: u32 = 3;
const INTEGER: u32 = 8;
const VECTOR: u32 = 13;

struct Pass {
    module: Ref,
    builder: Ref,
    word: Ref,
    long: Ref,
    wide: Ref,
    stats: BTreeMap<String, usize>,
    skipped: BTreeMap<String, usize>,
}

#[derive(Copy, Clone, Debug)]
struct Action {
    name: &'static str,
    arity: u32,
}
impl Action {
    fn one(name: &'static str) -> Self {
        Self { name, arity: 1 }
    }
    fn two(name: &'static str) -> Self {
        Self { name, arity: 2 }
    }
}

// SAFETY: called only with LLVM types of the current module.
unsafe fn inner(ty: Ref) -> Ref {
    unsafe {
        if LLVMGetTypeKind(ty) == VECTOR {
            LLVMGetElementType(ty)
        } else {
            ty
        }
    }
}

impl Pass {
    unsafe fn choose(&mut self, inst: Ref) -> Option<Action> {
        use Action as A;
        // See LLVMOpcode. A sign change is already a bitwise XOR.
        unsafe {
            Some(match LLVMGetInstructionOpcode(inst) {
                9 => A::two("add"),
                11 => A::two("sub"),
                13 => A::two("mul"),
                16 => A::two("div"),
                19 => A::two("rem"),
                33 => A::one("to_u"),
                34 => A::one("to_i"),
                35 => A::one("from_u"),
                36 => A::one("from_i"),
                // The pixel codec packs Vulkan formats as binary16. LLVM can
                // fold the half crate's bit operations into fpext/fptrunc,
                // even on a target without F16C. Leave those conversions
                // intact and count them. The verifier's narrow64 and widen32
                // helpers have different input or return types.
                37 | 38
                    if LLVMGetTypeKind(inner(LLVMTypeOf(inst))) == HALF
                        || LLVMGetTypeKind(inner(LLVMTypeOf(LLVMGetOperand(inst, 0)))) == HALF =>
                {
                    let site = if LLVMGetInstructionOpcode(inst) == 37 {
                        "fptrunc.to.f16"
                    } else {
                        "fpext.from.f16"
                    };
                    *self.skipped.entry(site.into()).or_default() += 1;
                    return None;
                }
                37 => A::one("narrow"),
                38 => A::one("widen"),
                43 => A::two("cmp"),
                45 => {
                    let function = LLVMGetCalledValue(inst);
                    if LLVMIsAFunction(function).is_null() {
                        return None;
                    }
                    let mut len = 0;
                    let p = LLVMGetValueName2(function, &mut len);
                    if len < 6 {
                        return None;
                    }
                    let bytes = std::slice::from_raw_parts(p.cast::<u8>(), len);
                    let Ok(name) = std::str::from_utf8(bytes) else {
                        return None;
                    };
                    if name.starts_with("llvm.sqrt.") {
                        A::one("sqrt")
                    } else if name.starts_with("llvm.is.fpclass.") {
                        A::one("class")
                    } else if name.starts_with("llvm.ceil.") {
                        A::one("ceil")
                    } else if name.starts_with("llvm.floor.") {
                        A::one("floor")
                    } else if name.starts_with("llvm.trunc.") {
                        A::one("trunc")
                    } else if name.starts_with("llvm.round.") {
                        A::one("round")
                    } else if name.starts_with("llvm.roundeven.")
                        || name.starts_with("llvm.rint.")
                        || name.starts_with("llvm.nearbyint.")
                    {
                        A::one("round_even")
                    } else if name.starts_with("llvm.minnum.")
                        || name.starts_with("llvm.minimumnum.")
                    {
                        A::two("minnum")
                    } else if name.starts_with("llvm.minimum.") {
                        A::two("minimum")
                    } else if name.starts_with("llvm.maxnum.")
                        || name.starts_with("llvm.maximumnum.")
                    {
                        A::two("maxnum")
                    } else if name.starts_with("llvm.maximum.") {
                        A::two("maximum")
                    } else if name.starts_with("llvm.fptosi.sat.") {
                        A::one("to_i")
                    } else if name.starts_with("llvm.fptoui.sat.") {
                        A::one("to_u")
                    } else {
                        if name.starts_with("llvm.")
                            && name
                                .rsplit('.')
                                .next()
                                .is_some_and(|s| s.ends_with("f32") || s.ends_with("f64"))
                        {
                            *self.skipped.entry(name.into()).or_default() += 1;
                        }
                        return None;
                    }
                }
                _ => return None,
            })
        }
    }

    unsafe fn scalar(&mut self, inst: Ref, op: Action, out: Ref, mut args: [Ref; 2]) -> Ref {
        unsafe {
            let mut n = op.arity;
            let in_ty = LLVMTypeOf(args[0]);
            let mut ret = out;
            let number = if op.name.starts_with("from_") {
                out
            } else {
                in_ty
            };
            let width = match LLVMGetTypeKind(number) {
                FLOAT => 32,
                DOUBLE => 64,
                kind => panic!("non-binary operand kind {kind} for {op:?}"),
            };
            let mut name = op.name;
            match op.name {
                "cmp" | "class" => ret = self.word,
                "from_i" | "from_u" => {
                    assert!(
                        LLVMGetTypeKind(in_ty) == INTEGER && LLVMGetIntTypeWidth(in_ty) <= 128,
                        "{:?}",
                        CStr::from_ptr(LLVMPrintValueToString(inst))
                    );
                    let ty = if LLVMGetIntTypeWidth(in_ty) > 64 {
                        name = if op.name == "from_i" {
                            "wide_i"
                        } else {
                            "wide_u"
                        };
                        self.wide
                    } else {
                        self.long
                    };
                    args[0] = LLVMBuildIntCast2(
                        self.builder,
                        args[0],
                        ty,
                        i32::from(op.name == "from_i"),
                        EMPTY,
                    );
                }
                "to_i" | "to_u" => {
                    assert!(LLVMGetTypeKind(out) == INTEGER && LLVMGetIntTypeWidth(out) <= 128);
                    args[1] = LLVMConstInt(self.word, LLVMGetIntTypeWidth(out) as u64, 0);
                    ret = if LLVMGetIntTypeWidth(out) > 64 {
                        name = if op.name == "to_i" {
                            "to_wide_i"
                        } else {
                            "to_wide_u"
                        };
                        self.wide
                    } else {
                        self.long
                    };
                    n = 2;
                }
                _ => (),
            }
            let key = format!("{name}{width}");
            let sym = CString::new(format!("lich_ieee_{key}")).unwrap();
            *self.stats.entry(key).or_default() += 1;
            let mut params = [null_mut(); 2];
            for i in 0..n as usize {
                params[i] = LLVMTypeOf(args[i]);
            }
            let sig = LLVMFunctionType(ret, params.as_mut_ptr(), n, 0);
            let mut function = LLVMGetNamedFunction(self.module, sym.as_ptr());
            if function.is_null() {
                function = LLVMAddFunction(self.module, sym.as_ptr(), sig);
            }
            assert_eq!(
                LLVMGlobalGetValueType(function),
                sig,
                "ABI mismatch for {sym:?}"
            );
            let result = LLVMBuildCall2(self.builder, sig, function, args.as_mut_ptr(), n, EMPTY);
            match op.name {
                "cmp" | "class" => {
                    // Both predicates take a scalar mask, even on vectors.
                    let pred = if op.name == "cmp" {
                        LLVMConstInt(self.word, LLVMGetFCmpPredicate(inst) as u64, 0)
                    } else {
                        LLVMGetOperand(inst, 1)
                    };
                    let masked = LLVMBuildAnd(self.builder, result, pred, EMPTY);
                    LLVMBuildICmp(
                        self.builder,
                        33,
                        masked,
                        LLVMConstInt(self.word, 0, 0),
                        EMPTY,
                    )
                }
                "to_i" | "to_u" => LLVMBuildIntCast2(self.builder, result, out, 0, EMPTY),
                _ => result,
            }
        }
    }

    unsafe fn rewrite(&mut self, inst: Ref, op: Action) {
        unsafe {
            LLVMPositionBuilderBefore(self.builder, inst);
            let out = LLVMTypeOf(inst);
            let ty = inner(out);
            let mut args = [null_mut(); 2];
            for i in 0..op.arity {
                // LLVM may supply poison in unused vector lanes. Stabilize
                // those inputs before calling an ordinary Rust function.
                args[i as usize] = LLVMBuildFreeze(self.builder, LLVMGetOperand(inst, i), EMPTY);
            }
            let new = if ty == out {
                self.scalar(inst, op, out, args)
            } else {
                let mut result = LLVMGetUndef(out);
                for lane in 0..LLVMGetVectorSize(out) {
                    let index = LLVMConstInt(self.word, lane.into(), 0);
                    let mut scalar = args;
                    for a in &mut scalar[..op.arity as usize] {
                        *a = LLVMBuildExtractElement(self.builder, *a, index, EMPTY);
                    }
                    let value = self.scalar(inst, op, ty, scalar);
                    result = LLVMBuildInsertElement(self.builder, result, value, index, EMPTY);
                }
                result
            };
            assert_eq!(LLVMTypeOf(new), out);
            LLVMReplaceAllUsesWith(inst, new);
            LLVMInstructionEraseFromParent(inst);
        }
    }

    unsafe fn run(&mut self) {
        // Save the next instruction before removal. Appended function
        // declarations contain no blocks, so they cannot affect traversal.
        unsafe {
            let mut f = LLVMGetFirstFunction(self.module);
            while !f.is_null() {
                let mut b = LLVMGetFirstBasicBlock(f);
                while !b.is_null() {
                    let mut inst = LLVMGetFirstInstruction(b);
                    while !inst.is_null() {
                        let next = LLVMGetNextInstruction(inst);
                        if let Some(op) = self.choose(inst) {
                            self.rewrite(inst, op);
                        }
                        inst = next;
                    }
                    b = LLVMGetNextBasicBlock(b);
                }
                f = LLVMGetNextFunction(f);
            }
        }
    }
}

unsafe fn checked(result: i32, message: Message) {
    if result != 0 {
        assert!(!message.is_null(), "LLVM failed without a message");
        panic!("{}", unsafe { CStr::from_ptr(message) }.to_string_lossy());
    }
    if !message.is_null() {
        unsafe { LLVMDisposeMessage(message) }
    }
}

fn main() {
    let argv: Vec<_> = std::env::args_os()
        .map(|s| CString::new(s.as_encoded_bytes()).unwrap())
        .collect();
    assert_eq!(argv.len(), 3, "usage: lower rust-object.bc output.o");
    // SAFETY: all handles belong to this context. No LLVM handle or
    // borrowed source string outlives the module. Errors stop this process.
    unsafe {
        LLVMInitializeX86TargetInfo();
        LLVMInitializeX86Target();
        LLVMInitializeX86TargetMC();
        LLVMInitializeX86AsmPrinter();
        LLVMInitializeX86AsmParser();
        let context = LLVMContextCreate();
        let mut buffer = null_mut();
        let mut error = null_mut();
        checked(
            LLVMCreateMemoryBufferWithContentsOfFile(argv[1].as_ptr(), &mut buffer, &mut error),
            error,
        );
        let mut module = null_mut();
        assert_eq!(LLVMParseBitcodeInContext2(context, buffer, &mut module), 0);
        LLVMDisposeMemoryBuffer(buffer);
        let builder = LLVMCreateBuilderInContext(context);
        let mut pass = Pass {
            module,
            builder,
            word: LLVMInt32TypeInContext(context),
            long: LLVMInt64TypeInContext(context),
            wide: LLVMInt128TypeInContext(context),
            stats: BTreeMap::new(),
            skipped: BTreeMap::new(),
        };
        pass.run();
        LLVMDisposeBuilder(builder);
        error = null_mut();
        checked(LLVMVerifyModule(module, 2, &mut error), error);
        let triple = LLVMGetTarget(module);
        let mut target = null_mut();
        error = null_mut();
        checked(
            LLVMGetTargetFromTriple(triple, &mut target, &mut error),
            error,
        );
        // Aggressive optimization, PIC, default code model. Function
        // attributes preserve the same target features rustc selected.
        let machine = LLVMCreateTargetMachine(target, triple, c"x86-64".as_ptr(), EMPTY, 3, 2, 0);
        assert!(!machine.is_null());
        error = null_mut();
        checked(
            LLVMTargetMachineEmitToFile(
                machine,
                module,
                argv[2].as_ptr().cast_mut(),
                1,
                &mut error,
            ),
            error,
        );
        LLVMDisposeTargetMachine(machine);
        LLVMDisposeModule(module);
        LLVMContextDispose(context);
        println!("{:?}", pass.stats);
        println!("{:?}", pass.skipped);
    }
}
