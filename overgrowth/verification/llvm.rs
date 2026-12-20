//! Small subset of the stable LLVM C API used by the software arithmetic
//! verification build. Link the copy that produced the input bitcode.
#![allow(non_snake_case)]
use std::ffi::{c_char, c_int, c_uint, c_void};
pub type Ref = *mut c_void;
pub type Text = *const c_char;
pub type Message = *mut c_char;

unsafe extern "C" {
    pub fn LLVMInitializeX86TargetInfo();
    pub fn LLVMInitializeX86Target();
    pub fn LLVMInitializeX86TargetMC();
    pub fn LLVMInitializeX86AsmPrinter();
    pub fn LLVMInitializeX86AsmParser();
    pub fn LLVMContextCreate() -> Ref;
    pub fn LLVMContextDispose(context: Ref);
    pub fn LLVMCreateMemoryBufferWithContentsOfFile(
        path: Text,
        result: *mut Ref,
        error: *mut Message,
    ) -> c_int;
    pub fn LLVMDisposeMemoryBuffer(buffer: Ref);
    pub fn LLVMDisposeMessage(s: Message);
    pub fn LLVMParseBitcodeInContext2(context: Ref, data: Ref, module: *mut Ref) -> c_int;
    pub fn LLVMDisposeModule(module: Ref);
    pub fn LLVMGetTarget(module: Ref) -> Text;
    pub fn LLVMGetTargetFromTriple(triple: Text, target: *mut Ref, error: *mut Message) -> c_int;
    pub fn LLVMCreateTargetMachine(
        target: Ref,
        triple: Text,
        cpu: Text,
        features: Text,
        level: c_uint,
        reloc: c_uint,
        model: c_uint,
    ) -> Ref;
    pub fn LLVMDisposeTargetMachine(machine: Ref);
    pub fn LLVMTargetMachineEmitToFile(
        machine: Ref,
        module: Ref,
        output: Message,
        format: c_uint,
        error: *mut Message,
    ) -> c_int;
    pub fn LLVMVerifyModule(module: Ref, action: c_uint, error: *mut Message) -> c_int;
    pub fn LLVMPrintValueToString(value: Ref) -> Message;
    pub fn LLVMGetFirstFunction(module: Ref) -> Ref;
    pub fn LLVMGetNextFunction(function: Ref) -> Ref;
    pub fn LLVMGetFirstBasicBlock(function: Ref) -> Ref;
    pub fn LLVMGetNextBasicBlock(block: Ref) -> Ref;
    pub fn LLVMGetFirstInstruction(block: Ref) -> Ref;
    pub fn LLVMGetNextInstruction(instruction: Ref) -> Ref;
    pub fn LLVMGetInstructionOpcode(instruction: Ref) -> c_uint;
    pub fn LLVMGetFCmpPredicate(instruction: Ref) -> c_uint;
    pub fn LLVMGetOperand(value: Ref, index: c_uint) -> Ref;
    pub fn LLVMGetCalledValue(instruction: Ref) -> Ref;
    pub fn LLVMIsAFunction(value: Ref) -> Ref;
    pub fn LLVMGetValueName2(value: Ref, length: *mut usize) -> Text;
    pub fn LLVMCreateBuilderInContext(context: Ref) -> Ref;
    pub fn LLVMDisposeBuilder(builder: Ref);
    pub fn LLVMPositionBuilderBefore(builder: Ref, at: Ref);
    pub fn LLVMTypeOf(value: Ref) -> Ref;
    pub fn LLVMGetTypeKind(ty: Ref) -> c_uint;
    pub fn LLVMGetElementType(ty: Ref) -> Ref;
    pub fn LLVMGetVectorSize(ty: Ref) -> c_uint;
    pub fn LLVMGetIntTypeWidth(ty: Ref) -> c_uint;
    pub fn LLVMInt32TypeInContext(context: Ref) -> Ref;
    pub fn LLVMInt64TypeInContext(context: Ref) -> Ref;
    pub fn LLVMInt128TypeInContext(context: Ref) -> Ref;
    pub fn LLVMGetUndef(ty: Ref) -> Ref;
    pub fn LLVMConstInt(ty: Ref, bits: u64, sign: c_int) -> Ref;
    pub fn LLVMFunctionType(result: Ref, args: *mut Ref, count: c_uint, variadic: c_int) -> Ref;
    pub fn LLVMAddFunction(module: Ref, name: Text, signature: Ref) -> Ref;
    pub fn LLVMGetNamedFunction(module: Ref, name: Text) -> Ref;
    pub fn LLVMGlobalGetValueType(value: Ref) -> Ref;
    pub fn LLVMBuildCall2(
        builder: Ref,
        ty: Ref,
        function: Ref,
        values: *mut Ref,
        count: c_uint,
        name: Text,
    ) -> Ref;
    pub fn LLVMBuildExtractElement(builder: Ref, vector: Ref, index: Ref, name: Text) -> Ref;
    pub fn LLVMBuildInsertElement(
        builder: Ref,
        vector: Ref,
        value: Ref,
        index: Ref,
        name: Text,
    ) -> Ref;
    pub fn LLVMBuildFreeze(builder: Ref, value: Ref, name: Text) -> Ref;
    pub fn LLVMBuildAnd(builder: Ref, a: Ref, b: Ref, name: Text) -> Ref;
    pub fn LLVMBuildICmp(builder: Ref, predicate: c_uint, a: Ref, b: Ref, name: Text) -> Ref;
    pub fn LLVMBuildIntCast2(builder: Ref, value: Ref, ty: Ref, signed: c_int, name: Text) -> Ref;
    pub fn LLVMReplaceAllUsesWith(old: Ref, new: Ref);
    pub fn LLVMInstructionEraseFromParent(instruction: Ref);
}
