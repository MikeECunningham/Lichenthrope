// LiteralFactory and its virtual methods live in factory.rs.
#include "scriptstdstring.h"
static_assert(sizeof(std::string)==32 && alignof(std::string)==8, "string ABI");
static_assert((asOBJ_VALUE|asOBJ_APP_CLASS_CDAK)==0x1f02, "string flags");
static_assert(asCALL_THISCALL==3 && asCALL_CDECL_OBJFIRST==5, "string conventions");
static_assert(asBEHAVE_CONSTRUCT==0 && asBEHAVE_DESTRUCT==2, "string behaviours");
static_assert(sizeof(asIStringFactory)==sizeof(void*), "string factory base");
