//! Borrowed views of the AngelScript 2.32 compiler descriptors. The SDK
//! translation unit compiles the expression on each line as a static_assert.
//! Every address is short-lived. A callback can replace a context's arrays.
//! Altered for Lichenthrope, see LICENSE.
use super::Ptr;

macro_rules! sdk {
    ($($name:ident: $ty:ty = $n:literal => $check:literal;)+) => {
        $(pub(super) const $name: $ty = $n;)+
    };
}

// Rust appends its dispatch table directly after the public engine record.
const _: () = assert!(ENGINE_BYTES.is_multiple_of(align_of::<usize>()));

sdk! {
    ENGINE_BYTES: usize = 5656 => "sizeof(asCScriptEngine)";
    OBJECT_BYTES: usize = 32 => "sizeof(asCScriptObject)";
    OBJECT_REFS: usize = 16 => "offsetof(asCScriptObject, refCount)+offsetof(asCAtomic, value)";
    OBJECT_STATE: usize = 20 => "offsetof(asCScriptObject, refCount)+sizeof(asCAtomic)";
    FINALIZED: usize = 21 => "offsetof(asCScriptObject, isDestructCalled)";
    EXTRA: usize = 24 => "offsetof(asCScriptObject, extra)";
    EXTRA_WEAK: usize = 0 => "offsetof(asCScriptObject::SExtra, weakRefFlag)";
    EXTRA_USER: usize = 8 => "offsetof(asCScriptObject::SExtra, userData)";
    WEAK_REFS: usize = 8 => "offsetof(asCLockableSharedBool, refCount)+offsetof(asCAtomic, value)";
    WEAK_VALUE: usize = 12 => "offsetof(asCLockableSharedBool, value)";
    WEAK_LOCK: usize = 16 => "offsetof(asCLockableSharedBool, lock)";
    FIELDS: usize = 120 => "offsetof(asCObjectType, properties)";
    PARENT: usize = 248 => "offsetof(asCObjectType, derivedFrom)";
    FACTORY: usize = 320 => "offsetof(asCObjectType, beh.factory)";
    CTOR: usize = 332 => "offsetof(asCObjectType, beh.construct)";
    COPY: usize = 344 => "offsetof(asCObjectType, beh.copy)";
    TYPE_ENGINE: usize = 64 => "offsetof(asCObjectType, engine)";
    FIELD_OFFSET: usize = 48 => "offsetof(asCObjectProperty, byteOffset)";
    FIELD_NAME: usize = 0 => "offsetof(asCObjectProperty, name)";
    FIELD_TYPE: usize = 24 => "offsetof(asCObjectProperty, type)";
    TEMPLATE: u32 = 64 => "asOBJ_TEMPLATE";
    POD: u32 = 8 => "asOBJ_POD";
    TRACED: u32 = 4 => "asOBJ_GC";
    OBJECT_CLEANUPS: usize = 5504 => "offsetof(asCScriptEngine, cleanScriptObjectFuncs)";
    COLLECTOR: usize = 4432 => "offsetof(asCScriptEngine, gc)";
    ANY: u32 = 59 => "ttQuestion";
    FLOAT: u32 = 79 => "ttFloat";
    DOUBLE: u32 = 92 => "ttDouble";
    BOOL: u32 = 65 => "ttBool";
    VOID: u32 = 80 => "ttVoid";
    I8: u32 = 69 => "ttInt8";
    U8: u32 = 76 => "ttUInt8";
    I16: u32 = 70 => "ttInt16";
    U16: u32 = 77 => "ttUInt16";
    I64: u32 = 71 => "ttInt64";
    U64: u32 = 78 => "ttUInt64";
    UNKNOWN: u32 = 0 => "ttUnrecognizedToken";
    ENUM: u32 = 67108864 => "asOBJ_ENUM";
    REF: u32 = 1 => "asOBJ_REF";
    VALUE: u32 = 2 => "asOBJ_VALUE";
    FUNCDEF: u32 = 16777216 => "asOBJ_FUNCDEF";
    LIST: u32 = 33554432 => "asOBJ_LIST_PATTERN";
    TYPE_BYTES: usize = 24 => "sizeof(asCDataType)";
    TOKEN: usize = 0 => "offsetof(asCDataType, tokenType)";
    INFO: usize = 8 => "offsetof(asCDataType, typeInfo)";
    SIZE: usize = 40 => "offsetof(asCTypeInfo, size)";
    FLAGS: usize = 48 => "offsetof(asCTypeInfo, flags)";
    RESULT: usize = 96 => "offsetof(asCScriptFunction, returnType)";
    PARAMETERS: usize = 120 => "offsetof(asCScriptFunction, parameterTypes)";
    NATIVE: usize = 336 => "offsetof(asCScriptFunction, sysFuncIntf)";
    DATA: usize = 0 => "offsetof(asCArray<int>, array)";
    LENGTH: usize = 8 => "offsetof(asCArray<int>, length)";
    CAPACITY: usize = 12 => "offsetof(asCArray<int>, maxLength)";
    FUNCTION: usize = 0 => "offsetof(asSSystemFunctionInterface, func)";
    CONVENTION: usize = 12 => "offsetof(asSSystemFunctionInterface, callConv)";
    MEMORY: usize = 20 => "offsetof(asSSystemFunctionInterface, hostReturnInMemory)";
    FLOAT_RESULT: usize = 21 => "offsetof(asSSystemFunctionInterface, hostReturnFloat)";
    AUXILIARY: usize = 88 => "offsetof(asSSystemFunctionInterface, auxiliary)";
    GENERIC_ENGINE: usize = 8 => "offsetof(asCGeneric, engine)";
    GENERIC_FUNCTION: usize = 16 => "offsetof(asCGeneric, sysFunction)";
    GENERIC_RECEIVER: usize = 24 => "offsetof(asCGeneric, currentObject)";
    GENERIC_STACK: usize = 32 => "offsetof(asCGeneric, stackPointer)";
    GENERIC_OBJECT: usize = 40 => "offsetof(asCGeneric, objectRegister)";
    GENERIC_VALUE: usize = 48 => "offsetof(asCGeneric, returnVal)";
    FUNCTION_BEHAVIOURS: usize = 624 => "offsetof(asCScriptEngine, functionBehaviours)";
    OBJECT_ARGUMENT: usize = 32 => "offsetof(asSSystemFunctionInterface, takesObjByVal)";
    AUTO_HANDLES: usize = 40 => "offsetof(asSSystemFunctionInterface, paramAutoHandles)";
    APP_CLASS: u32 = 256 => "asOBJ_APP_CLASS";
    APP_ARRAY: u32 = 32768 => "asOBJ_APP_ARRAY";
    APP_FLOAT: u32 = 16384 => "asOBJ_APP_FLOAT";
    APP_PRIMITIVE: u32 = 8192 => "asOBJ_APP_PRIMITIVE";
    CLASS_FLOATS: u32 = 131072 => "asOBJ_APP_CLASS_ALLFLOATS";
    CLASS_INTS: u32 = 65536 => "asOBJ_APP_CLASS_ALLINTS";
    COMPLEX: u32 = 37888 => "COMPLEX_MASK";
    CLEANUP: usize = 96 => "offsetof(asSSystemFunctionInterface, cleanArgs)";
    PARAM_SIZE: usize = 28 => "offsetof(asSSystemFunctionInterface, paramSize)";
    ADJUST: usize = 8 => "offsetof(asSSystemFunctionInterface, baseOffset)";
    MEMBER: usize = 76 => "offsetof(asSSystemFunctionInterface, compositeOffset)";
    RETURN_WORDS: usize = 24 => "offsetof(asSSystemFunctionInterface, hostReturnSize)";
    INDIRECT: usize = 80 => "offsetof(asSSystemFunctionInterface, isCompositeIndirect)";
    RETAIN: usize = 72 => "offsetof(asSSystemFunctionInterface, returnAutoHandle)";
    SCRIPT_OBJECT: u32 = 2097152 => "asOBJ_SCRIPT_OBJECT";
    NO_COUNT: u32 = 262144 => "asOBJ_NOCOUNT";
    IMPORTED: u32 = 1073741824 => "FUNC_IMPORTED";
    KIND: usize = 272 => "offsetof(asCScriptFunction, funcType)";
    TARGET: usize = 296 => "offsetof(asCScriptFunction, objForDelegate)";
    DELEGATE: usize = 304 => "offsetof(asCScriptFunction, funcForDelegate)";
    SCRIPT: usize = 320 => "offsetof(asCScriptFunction, scriptData)";
    OWNER: usize = 256 => "offsetof(asCScriptFunction, objectType)";
    SIGNATURE: usize = 264 => "offsetof(asCScriptFunction, signatureId)";
    ID: usize = 268 => "offsetof(asCScriptFunction, id)";
    VIRTUAL_ID: usize = 332 => "offsetof(asCScriptFunction, vfTableIdx)";
    ADDREF: usize = 348 => "offsetof(asCObjectType, beh.addref)";
    RELEASE: usize = 352 => "offsetof(asCObjectType, beh.release)";
    DESTRUCT: usize = 340 => "offsetof(asCObjectType, beh.destruct)";
    INTERFACES: usize = 184 => "offsetof(asCObjectType, interfaces)";
    OFFSETS: usize = 216 => "offsetof(asCObjectType, interfaceVFTOffsets)";
    VTABLE: usize = 256 => "offsetof(asCObjectType, virtualFunctionTable)";
    METHODS: usize = 152 => "offsetof(asCObjectType, methods)";
    CALL_STACK: usize = 48 => "offsetof(asCContext, m_callStack)";
    STATUS: usize = 24 => "offsetof(asCContext, m_status)";
    REGS: usize = 512 => "offsetof(asCContext, m_regs)";
    CURRENT: usize = 32 => "offsetof(asCContext, m_currentFunction)";
    INITIAL: usize = 176 => "offsetof(asCContext, m_initialFunction)";
    IN_EXCEPTION: usize = 130 => "offsetof(asCContext, m_inExceptionHandler)";
    EXCEPTION_STRING: usize = 136 => "offsetof(asCContext, m_exceptionString)";
    EXCEPTION_CALLBACK: usize = 336 => "offsetof(asCContext, m_exceptionCallback)";
    EXCEPTION_COLUMN: usize = 172 => "offsetof(asCContext, m_exceptionColumn)";
    EXCEPTION_SECTION: usize = 164 => "offsetof(asCContext, m_exceptionSectionIdx)";
    EXCEPTION_FUNCTION: usize = 160 => "offsetof(asCContext, m_exceptionFunction)";
    EXCEPTION_LINE: usize = 168 => "offsetof(asCContext, m_exceptionLine)";
    EXTERNAL_SUSPEND: usize = 30 => "offsetof(asCContext, m_externalSuspendRequest)";
    FUNCTION_ENGINE: usize = 24 => "offsetof(asCScriptFunction, engine)";
    CALLING: usize = 40 => "offsetof(asCContext, m_callingSystemFunction)";
    ORIGINAL: usize = 120 => "offsetof(asCContext, m_originalStackPointer)";
    STACK_INDEX: usize = 116 => "offsetof(asCContext, m_stackIndex)";
    ARG_SIZE: usize = 188 => "offsetof(asCContext, m_argumentsSize)";
    RESULT_SIZE: usize = 184 => "offsetof(asCContext, m_returnValueSize)";
    ABORT: usize = 29 => "offsetof(asCContext, m_doAbort)";
    SUSPEND: usize = 28 => "offsetof(asCContext, m_doSuspend)";
    CALLBACK_FLAG: usize = 32 => "offsetof(asSFuncPtr, flag)";
    CALLBACK_DATA: usize = 0 => "offsetof(asSFuncPtr, ptr)";
    NATIVE_BYTES: usize = 128 => "sizeof(asSSystemFunctionInterface)";
    CALLBACK_SIZE: usize = 40 => "sizeof(asSFuncPtr)";
    CALLBACK_ALIGN: usize = 8 => "alignof(asSFuncPtr)";
    CALLBACK_LINE: usize = 200 => "offsetof(asCContext, m_lineCallbackFunc)";
    CALLBACK_LINE_OBJECT: usize = 328 => "offsetof(asCContext, m_lineCallbackObj)";
    CALLBACK_EXCEPTION: usize = 344 => "offsetof(asCContext, m_exceptionCallbackFunc)";
    CALLBACK_EXCEPTION_OBJECT: usize = 472 => "offsetof(asCContext, m_exceptionCallbackObj)";
    LINE: usize = 192 => "offsetof(asCContext, m_lineCallback)";
    EXHAUSTED: usize = 128 => "offsetof(asCContext, m_isStackMemoryNotAllocated)";
    UNBOUND: usize = 129 => "offsetof(asCContext, m_needToCleanupArgs)";
    SECTIONS: usize = 4336 => "offsetof(asCScriptEngine, scriptSectionNames)";
    ENGINE: usize = 16 => "offsetof(asCContext, m_engine)";
    BLOCKS: usize = 80 => "offsetof(asCContext, m_stackBlocks)";
    BLOCK_SIZE: usize = 112 => "offsetof(asCContext, m_stackBlockSize)";
    CODE: usize = 0 => "offsetof(asCScriptFunction::ScriptFunctionData, byteCode)";
    MODIFIERS: usize = 184 => "offsetof(asCScriptFunction, inOutFlags)";
    VARIABLES: usize = 160 => "offsetof(asCScriptFunction::ScriptFunctionData, variables)";
    VAR_TYPE: usize = 24 => "offsetof(asSScriptVariable, type)";
    VAR_NAME: usize = 0 => "offsetof(asSScriptVariable, name)";
    VAR_OFFSET: usize = 48 => "offsetof(asSScriptVariable, stackOffset)";
    VAR_DECLARED: usize = 52 => "offsetof(asSScriptVariable, declaredAtProgramPos)";
    SCOPES: usize = 112 => "offsetof(asCScriptFunction::ScriptFunctionData, objVariableInfo)";
    EVENT_SIZE: usize = 12 => "sizeof(asSObjectVariableInfo)";
    DESTROY: u32 = 0 => "asOBJ_UNINIT";
    CONSTRUCT: u32 = 1 => "asOBJ_INIT";
    OPEN_SCOPE: u32 = 2 => "asBLOCK_BEGIN";
    CLOSE_SCOPE: u32 = 3 => "asBLOCK_END";
    FUNCTION_DATA_BYTES: usize = 264 => "sizeof(asCScriptFunction::ScriptFunctionData)";
    OBJECT_TYPES: usize = 40 => "offsetof(asCScriptFunction::ScriptFunctionData, objVariableTypes)";
    IMPORT_SIGNATURE: usize = 0 => "offsetof(sBindInfo, importedFunctionSignature)";
    FUNC_SIGNATURE: usize = 120 => "offsetof(asCFuncdefType, funcdef)";
    BORROWED_PARAMS: usize = 328 => "offsetof(asCScriptFunction, dontCleanUpOnException)";
    OBJECT_VARS: usize = 72 => "offsetof(asCScriptFunction::ScriptFunctionData, objVariablePos)";
    HEAP: usize = 104 => "offsetof(asCScriptFunction::ScriptFunctionData, objVariablesOnHeap)";
    LOCALS: usize = 32 => "offsetof(asCScriptFunction::ScriptFunctionData, variableSpace)";
    NEEDED: usize = 144 => "offsetof(asCScriptFunction::ScriptFunctionData, stackNeeded)";
    JIT: usize = 152 => "offsetof(asCScriptFunction::ScriptFunctionData, jitFunction)";
    CLASS: usize = 8 => "offsetof(asCScriptObject, objType)";
    FUNCTIONS: usize = 1928 => "offsetof(asCScriptEngine, scriptFunctions)";
    IMPORTS: usize = 2024 => "offsetof(asCScriptEngine, importedFunctions)";
    BOUND: usize = 32 => "offsetof(sBindInfo, boundFunctionId)";
    STACK_START: usize = 120 => "offsetof(asCScriptEngine, initialContextStackSize)";
    STACK_MAX: usize = 5596 => "offsetof(asCScriptEngine, ep.maximumContextStackSize)";
    GC_ENGINE: usize = 0 => "offsetof(asCGarbageCollector, engine)";
    GC_STATE: usize = 232 => "offsetof(asCGarbageCollector, gcMapCursor)";
    GC_REFS: usize = 360 => "offsetof(asCObjectType, beh.gcGetRefCount)";
    GC_MARK: usize = 364 => "offsetof(asCObjectType, beh.gcSetFlag)";
    GC_MARKED: usize = 368 => "offsetof(asCObjectType, beh.gcGetFlag)";
    GC_ENUM: usize = 372 => "offsetof(asCObjectType, beh.gcEnumReferences)";
    GC_BREAK: usize = 376 => "offsetof(asCObjectType, beh.gcReleaseAllReferences)";
    GC_FULL: u32 = 1 => "asGC_FULL_CYCLE";
    GC_STEP: u32 = 2 => "asGC_ONE_STEP";
    GC_DESTROY: u32 = 4 => "asGC_DESTROY_GARBAGE";
    GC_DETECT: u32 = 8 => "asGC_DETECT_GARBAGE";
    GARBAGE_COLLECT: usize = 5625 => "offsetof(asCScriptEngine, ep.autoGarbageCollect)";
    MAX_NESTING: usize = 5648 => "offsetof(asCScriptEngine, ep.maxNestedCalls)";
    REF_COUNT: usize = 8 => "offsetof(asCContext, m_refCount)+offsetof(asCAtomic, value)";
    HOLD_ENGINE: usize = 12 => "offsetof(asCContext, m_holdEngineRef)";
    CLEANUPS: usize = 5408 => "offsetof(asCScriptEngine, cleanContextFuncs)";
    CLEANUP_BYTES: usize = 16 => "sizeof(asCScriptEngine::SContextClean)";
    CLEANUP_KEY: usize = 0 => "offsetof(asCScriptEngine::SContextClean, type)";
    CLEANUP_FN: usize = 8 => "offsetof(asCScriptEngine::SContextClean, cleanFunc)";
    USER_DATA: usize = 480 => "offsetof(asCContext, m_userData)";
    ACTIVE_CONTEXTS: usize = 0 => "offsetof(asCThreadLocalData, activeContexts)";
}

// The compiler appends private execution state after the fixed record.
// The VM may only inspect the SDK-visible prefix.
const _: () = assert!(JIT + size_of::<Ptr>() <= FUNCTION_DATA_BYTES);

/// Read an initialized field of a live SDK descriptor. The caller must
/// choose the offset and Rust type for the same member.
#[inline]
pub(super) unsafe fn field<T: Copy>(base: Ptr, offset: usize) -> T {
    unsafe { base.add(offset).cast::<T>().read() }
}

/// asCArray's inline allocation may be in use even for a single parameter.
/// Its data pointer already points at the correct storage.
#[inline]
pub(super) unsafe fn array(base: Ptr, offset: usize) -> (Ptr, u32) {
    unsafe { (field(base, offset + DATA), field(base, offset + LENGTH)) }
}
