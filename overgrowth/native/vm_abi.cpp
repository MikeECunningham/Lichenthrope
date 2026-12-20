// Lichenthrope, altered AngelScript 2.32 host. See ../src/script_vm/LICENSE.
// Build-only ABI checks for the interpreter and its public plugin API.
// This file defines no executable code and is not linked into the game.
#include "as_config.h"
#include "as_context.h"
#include "as_scriptengine.h"
#include "as_texts.h"
#include "as_callfunc.h"
#include "as_generic.h"
#include "as_bytecode.h"
#include "as_scriptobject.h"
#include "as_property.h"
#include "as_host.inc"
#include <cstddef>

static_assert(sizeof(asPWORD)==8 && AS_PTR_SIZE==2 && AS_SIZEOF_BOOL==1 && VALUE_OF_BOOLEAN_TRUE==1,"64-bit script ABI");
static_assert(sizeof(asSVMRegisters)==64 && offsetof(asSVMRegisters,programPointer)==0 &&
    offsetof(asSVMRegisters,stackFramePointer)==8 && offsetof(asSVMRegisters,stackPointer)==16 &&
    offsetof(asSVMRegisters,valueRegister)==24 && offsetof(asSVMRegisters,objectRegister)==32 &&
    offsetof(asSVMRegisters,objectType)==40 && offsetof(asSVMRegisters,doProcessSuspend)==48 &&
    offsetof(asSVMRegisters,ctx)==56, "check VM register layout");
static_assert(asFUNC_SCRIPT==1 && asFUNC_SYSTEM==0 && asFUNC_DELEGATE==6, "Check script function kinds");

static_assert(asCONTEXT_ACTIVE==-2 && asNO_FUNCTION==-6 && asOUT_OF_MEMORY==-27, "prepare errors");
static_assert(asEXECUTION_PREPARED==4 && asEXECUTION_ERROR==7 && asERROR==-1 &&
    asCONTEXT_NOT_PREPARED==-4 && asINVALID_ARG==-5 && asINVALID_TYPE==-12, "context result codes");

using Context = asCContext;
using Func = asCScriptFunction;
using Type = asCObjectType;

// Rust keeps the same context layout (including the nine-word frames
// queried by the SDK debugger and exception unwinder). Additional field
// offsets are asserted against script_vm/sdk.rs in as_host.inc.
static_assert(asEXECUTION_FINISHED==0 && asEXECUTION_SUSPENDED==1 &&
    asEXECUTION_ABORTED==2 && asEXECUTION_EXCEPTION==3 && asEXECUTION_PREPARED==4 &&
    asEXECUTION_UNINITIALIZED==5 && asEXECUTION_ACTIVE==6 && sizeof(asEContextState)==4 &&
    asFUNC_INTERFACE==2 && asFUNC_VIRTUAL==3 && asFUNC_IMPORTED==5 &&
    asERROR==-1 && asCONTEXT_NOT_PREPARED==-4, "execution ABI");
#ifdef WIP_16BYTE_ALIGN
#error "Custom stack alignment needs an explicit VM implementation"
#endif
extern "C" {
static_assert(asMSGTYPE_ERROR==0 && asMSGTYPE_INFORMATION==2 && asINVALID_CONFIGURATION==-17,
              "script diagnostic codes");
static_assert(sizeof(asCContext)==576, "context member storage");
}

static_assert(ICC_CDECL==2 && ICC_STDCALL==4 && ICC_THISCALL==6 &&
              ICC_VIRTUAL_THISCALL==8 && ICC_CDECL_OBJLAST==10 &&
              ICC_CDECL_OBJFIRST==12 && ICC_THISCALL_OBJLAST==16 &&
              ICC_VIRTUAL_THISCALL_OBJLAST==18 && ICC_THISCALL_OBJFIRST==20 &&
              ICC_VIRTUAL_THISCALL_OBJFIRST==22, "script calling convention");
static_assert(COMPLEX_MASK == (asOBJ_APP_CLASS_DESTRUCTOR|asOBJ_APP_CLASS_COPY_CONSTRUCTOR|asOBJ_APP_ARRAY)
  && COMPLEX_MASK==0x9400 && asOBJ_APP_PRIMITIVE==0x2000 && asOBJ_APP_FLOAT==0x4000
  && asOBJ_APP_CLASS_ALLINTS==0x10000 && asOBJ_APP_CLASS_ALLFLOATS==0x20000,
  "script argument layout flags");
struct LichSignature {
    asPWORD function;
    const asCDataType* types;
    unsigned count, convention;
    bool memory, floating;
};
static_assert(sizeof(LichSignature)==32 && offsetof(LichSignature, memory)==24,
              "native signature");
using Cleanup = asSSystemFunctionInterface::SClean;
static_assert(sizeof(Cleanup)==16 && offsetof(Cleanup, op)==8 && offsetof(Cleanup, off)==10,
              "cleanup entry");
static_assert(ICC_GENERIC_FUNC==0 && ICC_GENERIC_METHOD==14, "generic callbacks");
static_assert(sizeof(asCGeneric)==56, "generic size");
using Object = asCScriptObject;
using Extra = asCScriptObject::SExtra;
using Weak = asCLockableSharedBool;
static_assert(sizeof(asCScriptEngine::SScriptObjClean)==sizeof(asCScriptEngine::SContextClean)
    && offsetof(asCScriptEngine::SScriptObjClean, type)==0
    && offsetof(asCScriptEngine::SScriptObjClean, cleanFunc)==8, "script object cleanup");
#if defined(AS_NO_MEMBER_INIT) || defined(AS_MAX_PORTABILITY) || defined(WIP_16BYTE_ALIGN)
#error Incompatible AngelScript allocator or calling conventions
#endif
static_assert(sizeof(Weak) == 56 && sizeof(Extra) == 40, "script object sidecars");
static_assert(asCALL_CDECL_OBJLAST == 4 && asBEHAVE_GET_WEAKREF_FLAG == 7 &&
              asOBJ_SCRIPT_OBJECT == 2097152, "script object registration");
