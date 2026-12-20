// Public AngelScript API test. Compare both engines without looking at
// object addresses or the private representation of a property.
#pragma once
namespace object_fixture {
static int live_cookie, other_cookie, cleanups;
static void discard(asIScriptObject* p) {
    assert(p->GetUserData(47)==&live_cookie);
    assert(p->GetUserData(1)==&other_cookie);
    // Force growth of the storage during teardown.
    for (unsigned i=100;i<141;++i) assert(!p->SetUserData(&other_cookie,i));
    ++cleanups;
}

static void compare(asIScriptEngine* e) {
    auto* m=e->GetModule("object-probe",asGM_ALWAYS_CREATE);
    m->AddScriptSection("classes",R"(
      int calls;
      int disposed;
      int made;
      class Part {
          int value;
          Part() { made++; value = 29; }
      }
      class Base {
          uint16 score;
          ~Base() { disposed = 10*disposed+2; }
      }
      class Container : Base {
          bool valid;
          int64 serial;
          Part member;
          Part@ link;
          int[] history;
          Container() {
              score = 303;
              serial = int64(100007) * 10000000;
              @link = Part();
              valid = true;
              history = { 33, 14, 71 };
          }
          ~Container() { disposed = 10*disposed+1; }
      }
      class Custom {
          int value = 11;
          Custom &opAssign(const Custom &in other) {
              ++calls;
              value = other.value + 42;
              return this;
          }
      }
    )");
    assert(m->Build()==asSUCCESS);
    auto* ty=m->GetTypeInfoByName("Container");
    auto* ct=m->GetTypeInfoByName("Custom");
    auto create=[&](asITypeInfo* t) {
        return static_cast<asIScriptObject*>(e->CreateScriptObject(t));
    };
    auto state=[&](const char* key) {
        return *static_cast<int*>(m->GetAddressOfGlobalVar(m->GetGlobalVarIndexByName(key)));
    };
    auto* a=create(ty);
    auto* b=static_cast<asIScriptObject*>(e->CreateUninitializedScriptObject(ty));
    auto* x=create(ct);
    auto* y=create(ct);
    assert(a && b && x && y && a->GetObjectType()==ty && a->GetEngine()==e);
    assert(a->GetPropertyCount()==6 && a->GetTypeId()==ty->GetTypeId());
    unsigned end=a->GetPropertyCount();
    assert(!a->GetAddressOfProperty(end) && !a->GetPropertyName(end));
    assert(a->GetPropertyTypeId(end)==asINVALID_ARG);
    for (unsigned i=0;i<end;++i) {
        assert(a->GetAddressOfProperty(i) && b->GetAddressOfProperty(i));
        std::printf("property %u %s %d\n",i,a->GetPropertyName(i),a->GetPropertyTypeId(i));
    }
    assert(b->CopyFrom(nullptr)==asINVALID_ARG && b->CopyFrom(x)==asINVALID_TYPE);
    assert(b->CopyFrom(a)==0 && b->CopyFrom(b)==0);
    assert(*static_cast<asWORD*>(b->GetAddressOfProperty(0))==303);
    assert(*static_cast<bool*>(b->GetAddressOfProperty(1)));
    assert(*static_cast<asINT64*>(b->GetAddressOfProperty(2))==1000070000000LL);
    auto member=[](asIScriptObject* obj){
        return static_cast<asIScriptObject*>(obj->GetAddressOfProperty(3));
    };
    auto link=[](asIScriptObject* obj){
        return *static_cast<asIScriptObject**>(obj->GetAddressOfProperty(4));
    };
    assert(member(a)!=member(b) && link(a) && link(a)==link(b));
    *static_cast<int*>(member(a)->GetAddressOfProperty(0))=31;
    assert(*static_cast<int*>(member(b)->GetAddressOfProperty(0))==29);
    auto* values=static_cast<CScriptArray*>(b->GetAddressOfProperty(5));
    assert(values->GetSize()==3 && *static_cast<int*>(values->At(2))==71);
    assert(x->CopyFrom(y)==0);
    assert(*static_cast<int*>(x->GetAddressOfProperty(0))==53);
    assert(state("calls")==1 && state("made")==2);
    e->SetScriptObjectUserDataCleanupCallback(discard,47);
    cleanups=0;
    assert(!a->SetUserData(&other_cookie,47));
    assert(a->SetUserData(&live_cookie,47)==&other_cookie);
    assert(!a->SetUserData(&other_cookie,1));
    assert(a->GetUserData(47)==&live_cookie && !a->GetUserData(48));
    auto* flag=a->GetWeakRefFlag();
    assert(flag && flag==a->GetWeakRefFlag());
    assert(flag->AddRef()==2 && !flag->Get());
    a->Release();
    e->GarbageCollect(asGC_FULL_CYCLE);
    flag->Lock();
    assert(flag->Get() && cleanups==1);
    flag->Unlock();
    flag->Release();
    b->Release();
    x->Release();
    y->Release();
    e->GarbageCollect(asGC_FULL_CYCLE);
    assert(state("disposed")==1212);
    std::printf("copy and release %d %d %d %d\n",state("calls"),state("made"),
                state("disposed"),cleanups);
}
}
