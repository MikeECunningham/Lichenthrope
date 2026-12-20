// The Rust array owns dispatch and must keep the VM-visible prefix.
#include <cstddef>
#include "scriptarray.h"
static_assert(sizeof(CScriptArray)==40 && alignof(CScriptArray)==8, "array layout");
static_assert(offsetof(CScriptArray,refCount)==8 && offsetof(CScriptArray,gcFlag)==12);
static_assert(offsetof(CScriptArray,objType)==16 && offsetof(CScriptArray,buffer)==24);
static_assert(offsetof(CScriptArray,elementSize)==32 && offsetof(CScriptArray,subTypeId)==36);
static_assert(asTYPEID_INT32==4 && asTYPEID_DOUBLE==11 && asTYPEID_MASK_OBJECT==0x1c000000);
static_assert(asTYPEID_OBJHANDLE==0x40000000 && asTYPEID_HANDLETOCONST==0x20000000);
static_assert(asOBJ_GC==4 && asOBJ_REF==1 && asOBJ_VALUE==2 && asOBJ_POD==8);
static_assert(asOBJ_NOINHERIT==(1<<23) && asOBJ_SCRIPT_OBJECT==(1<<21));
static_assert(asEP_DISALLOW_VALUE_ASSIGN_FOR_REF_TYPE==20 && asMSGTYPE_ERROR==0);
