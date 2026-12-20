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
void lich_dict_key_destroy(dictKey_t* p){p->~dictKey_t();}
void lich_dict_error(){
    auto* ctx=asGetActiveContext();
    if(ctx)ctx->SetException("Invalid access to non-existing value");
}
void lich_dict_enum(asIScriptEngine* e,void* obj){e->GCEnumCallback(obj);}
void* lich_dict_create(asIScriptEngine* e,int id){return e->CreateScriptObject(e->GetTypeInfoById(id));}
void lich_dict_release(asIScriptEngine* e,void* p,int id){e->ReleaseScriptObject(p,e->GetTypeInfoById(id));}
void lich_dict_retain(asIScriptEngine* e,void* p,int id){e->AddRefScriptObject(p,e->GetTypeInfoById(id));}
void* lich_dict_copy(asIScriptEngine* e,void* p,int id){return e->CreateScriptObjectCopy(p,e->GetTypeInfoById(id));}
void lich_dict_assign(asIScriptEngine* e,void* dst,void* src,int id){e->AssignScriptObject(dst,src,e->GetTypeInfoById(id));}
void lich_dict_cast(asIScriptEngine* e,void* p,int id,int dest,void** out){
    e->RefCastObject(p,e->GetTypeInfoById(id),e->GetTypeInfoById(dest),out);
}
int lich_dict_width(asIScriptEngine* e,int id){
    auto* t=e->GetTypeInfoById(id);
    return !t?0:(t->GetFlags()&asOBJ_VALUE)?int(t->GetSize()):-int(sizeof(void*));
}
CScriptArray* lich_dict_keys(asIScriptEngine* e,unsigned count){
    auto* types=static_cast<SDictionaryCache*>(e->GetUserData(DICTIONARY_CACHE));
    return CScriptArray::Create(types->arrayType,count);
}
dictKey_t* lich_dict_key(CScriptArray* keys,unsigned i){return static_cast<dictKey_t*>(keys->At(i));}
}
