// ABI storage, native library calls and class dispatch for Scripting/angelscript/add_on/scriptdictionary/scriptdictionary.
// Game logic lives in ../src/scripting/angelscript/add_on/scriptdictionary/scriptdictionary.rs.
#include "support.h"
#include <assert.h>
#include <string.h>
#include "scriptdictionary.h"
#include "../scriptarray/scriptarray.h"

BEGIN_AS_NAMESPACE

using namespace std;

//------------------------------------------------------------------------
// Object types are cached as user data to avoid costly runtime lookups

// We just define a number here that we assume nobody else is using for
// object type user data. The add-ons have reserved the numbers 1000
// through 1999 for this purpose, so we should be fine.
const asPWORD DICTIONARY_CACHE = 1003;

// This cache holds the object type of the dictionary type and array type
// so it isn't necessary to look this up each time the dictionary or array
// is created.
struct SDictionaryCache {
    asITypeInfo *dictType;
    asITypeInfo *arrayType;

    // This is called from RegisterScriptDictionary
    static void Setup(asIScriptEngine *engine);

    // This is called from the engine when shutting down
    static void Cleanup(asIScriptEngine *engine);
};

// ABI only: typed AngelScript calls and storage managed by the runtime.
static_assert(sizeof(CScriptDictionary)==80 && sizeof(CScriptDictValue)==16 &&
              sizeof(CScriptDictionary::CIterator)==16 && sizeof(dictKey_t)==32,
              "Check dictionary.rs for this host ABI");
static_assert(asTYPEID_INT64==5 && asTYPEID_DOUBLE==11 &&
              asTYPEID_MASK_OBJECT==0x1c000000 && asTYPEID_OBJHANDLE==0x40000000 &&
              asTYPEID_HANDLETOCONST==0x20000000,"Check AngelScript type constants");
extern "C" {
void lich_dictionary_new(CScriptDictionary*);
void lich_dictionary_drop(CScriptDictionary*);
void lich_dictionary_list(CScriptDictionary*,const asBYTE*);
void lich_dict_key_destroy(dictKey_t* p);
void lich_dict_error();
void lich_dict_enum(asIScriptEngine* e,void* obj);
void* lich_dict_create(asIScriptEngine* e,int id);
void lich_dict_release(asIScriptEngine* e,void* p,int id);
void lich_dict_retain(asIScriptEngine* e,void* p,int id);
void* lich_dict_copy(asIScriptEngine* e,void* p,int id);
void lich_dict_assign(asIScriptEngine* e,void* dst,void* src,int id);
void lich_dict_cast(asIScriptEngine* e,void* p,int id,int dest,void** out);
int lich_dict_width(asIScriptEngine* e,int id);
CScriptArray* lich_dict_keys(asIScriptEngine* e,unsigned count);
dictKey_t* lich_dict_key(CScriptArray* keys,unsigned i);
}
//--------------------------------------------------------------------------
// CScriptDictionary implementation



//--------------------------------------------------------------------------
// Generic wrappers

void ScriptDictionaryFactory_Generic(asIScriptGeneric *gen);

void ScriptDictionaryListFactory_Generic(asIScriptGeneric *gen);

void ScriptDictionaryAddRef_Generic(asIScriptGeneric *gen);

void ScriptDictionaryRelease_Generic(asIScriptGeneric *gen);

void ScriptDictionaryAssign_Generic(asIScriptGeneric *gen);

void ScriptDictionarySet_Generic(asIScriptGeneric *gen);

void ScriptDictionarySetInt_Generic(asIScriptGeneric *gen);

void ScriptDictionarySetFlt_Generic(asIScriptGeneric *gen);

void ScriptDictionaryGet_Generic(asIScriptGeneric *gen);

void ScriptDictionaryGetInt_Generic(asIScriptGeneric *gen);

void ScriptDictionaryGetFlt_Generic(asIScriptGeneric *gen);

void ScriptDictionaryExists_Generic(asIScriptGeneric *gen);

void ScriptDictionaryIsEmpty_Generic(asIScriptGeneric *gen);

void ScriptDictionaryGetSize_Generic(asIScriptGeneric *gen);

void ScriptDictionaryDelete_Generic(asIScriptGeneric *gen);

void ScriptDictionaryDeleteAll_Generic(asIScriptGeneric *gen);

//-------------------------------------------------------------------------
// CScriptDictValue

//-------------------------------------------------------------------
// generic wrapper for CScriptDictValue

//--------------------------------------------------------------------------
// Register the type

//------------------------------------------------------------------
// Iterator implementation

END_AS_NAMESPACE

namespace { namespace check_S_DICTIONARY_CACHE_DICT_TYPE { using lc_type=SDictionaryCache; static_assert(__builtin_offsetof(lc_type, dictType)==0, "Check S_DICTIONARY_CACHE_DICT_TYPE offset"); } }
namespace { namespace check_S_DICTIONARY_CACHE_ARRAY_TYPE { using lc_type=SDictionaryCache; static_assert(__builtin_offsetof(lc_type, arrayType)==8, "Check S_DICTIONARY_CACHE_ARRAY_TYPE offset"); } }
namespace { namespace check_C_SCRIPT_DICTIONARY_REF_COUNT { using lc_type=CScriptDictionary; static_assert(__builtin_offsetof(lc_type, refCount)==16, "Check C_SCRIPT_DICTIONARY_REF_COUNT offset"); } }
namespace { namespace check_C_SCRIPT_DICTIONARY_GC_FLAG { using lc_type=CScriptDictionary; static_assert(__builtin_offsetof(lc_type, gcFlag)==20, "Check C_SCRIPT_DICTIONARY_GC_FLAG offset"); } }
namespace { namespace check_C_SCRIPT_DICTIONARY_ENGINE { using lc_type=CScriptDictionary; static_assert(__builtin_offsetof(lc_type, engine)==8, "Check C_SCRIPT_DICTIONARY_ENGINE offset"); } }
namespace { namespace check_C_SCRIPT_DICT_VALUE_M_TYPE_ID { using lc_type=CScriptDictValue; static_assert(__builtin_offsetof(lc_type, m_typeId)==8, "Check C_SCRIPT_DICT_VALUE_M_TYPE_ID offset"); } }
static_assert(std::has_virtual_destructor<CScriptDictionary>::value, "Check CScriptDictionary destruction");

static_assert(sizeof(SDictionaryCache) == 16 && std::is_trivially_destructible<SDictionaryCache>::value, "Rust allocation layout");

// Check that the class still has the nontrivial members described to the VM.
namespace {
namespace traits_check {
using T=CScriptDictValue;
static_assert(std::is_class<T>::value);
static_assert(std::is_default_constructible<T>::value && !std::is_trivially_default_constructible<T>::value);
static_assert(std::is_destructible<T>::value && !std::is_trivially_destructible<T>::value);
static_assert(std::is_copy_constructible<T>::value && !std::is_trivially_copy_constructible<T>::value);
static_assert((std::is_copy_assignable<T>::value && !std::is_trivially_copy_assignable<T>::value)==false);
static_assert(asOBJ_APP_CLASS_CDK==0x1700);
}
}
