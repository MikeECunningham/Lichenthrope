// Class identity and member layouts for SDK subclasses. Debug
// commands, breakpoint resolution and inspection are implemented in Rust.
#include "debugger.h"
#include <cstddef>
#include <utility>

static_assert(sizeof(CDebugger)==104 && alignof(CDebugger)==8);
static_assert(__builtin_offsetof(CDebugger,m_action)==8 && __builtin_offsetof(CDebugger,m_lastCommandAtStackLevel)==12);
static_assert(__builtin_offsetof(CDebugger,m_lastFunction)==16 && __builtin_offsetof(CDebugger,m_breakPoints)==24 && __builtin_offsetof(CDebugger,m_engine)==48);
using Break = CDebugger::BreakPoint;
static_assert(sizeof(Break)==40 && offsetof(Break,name)==0 && offsetof(Break,lineNbr)==32 && offsetof(Break,func)==36 && offsetof(Break,needsAdjusting)==37);
static_assert(asEXECUTION_ACTIVE==6 && asTYPEID_SCRIPTOBJECT==0x8000000 && asOBJ_REF==1);


using Callback = std::pair<const asITypeInfo* const, CDebugger::ToStringCallback>;
static_assert(__builtin_offsetof(CDebugger,m_toStringCallbacks)==56 &&
              sizeof(Callback)==16 && offsetof(Callback,second)==8 &&
              sizeof(std::_Rb_tree_node<Callback>)==48);

#define VIRTUAL(name, method) extern "C" constexpr auto lich_vmethod_debug_##name = &CDebugger::method
VIRTUAL(output, Output);
VIRTUAL(commands, TakeCommands);
VIRTUAL(interpret, InterpretCommand);
VIRTUAL(location, AddFileBreakPoint);
VIRTUAL(function, AddFuncBreakPoint);
VIRTUAL(check, CheckBreakPoint);
VIRTUAL(points, ListBreakPoints);
VIRTUAL(locals, ListLocalVariables);
VIRTUAL(globals, ListGlobalVariables);
VIRTUAL(members, ListMemberProperties);
VIRTUAL(stats, ListStatistics);
VIRTUAL(stack, PrintCallstack);
VIRTUAL(help, PrintHelp);
VIRTUAL(print, PrintValue);
VIRTUAL(format, ToString);
#undef VIRTUAL
