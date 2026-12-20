// ABI storage, native library calls and class dispatch for GUI/player_menu_context.
// Game logic lives in ../src/gui/player_menu_context.rs.
#include "support.h"
#include "player_menu_context.h"
#include <GUI/IMUI/im_support.h>
#include <Graphics/graphics.h>
#include <Internal/config.h>
#include <UserInput/input.h>
#include <UserInput/window_pointer.h>
#include <algorithm>

namespace PlayerMenuUI {
static_assert(sizeof(const Context*)==8, "Check menu_context storage");


struct Scope::Saved {
    const Context* previous;
    ScreenMetrics metrics;
    ConfigVal owner, profile;
    bool had_owner, had_profile;
};


}

namespace { namespace check_CONTEXT_WIDTH { using lc_type=PlayerMenuUI::Context; static_assert(__builtin_offsetof(lc_type, width)==16, "Check CONTEXT_WIDTH offset"); } }
namespace { namespace check_GRAPHICS_WINDOW_DIMS { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, window_dims)==1748, "Check GRAPHICS_WINDOW_DIMS offset"); } }
namespace { namespace check_CONTEXT_HEIGHT { using lc_type=PlayerMenuUI::Context; static_assert(__builtin_offsetof(lc_type, height)==20, "Check CONTEXT_HEIGHT offset"); } }
namespace { namespace check_CONTEXT_MOUSE_ENABLED { using lc_type=PlayerMenuUI::Context; static_assert(__builtin_offsetof(lc_type, mouse_enabled)==24, "Check CONTEXT_MOUSE_ENABLED offset"); } }
namespace { namespace check_CONTEXT_LOCAL_INDEX { using lc_type=PlayerMenuUI::Context; static_assert(__builtin_offsetof(lc_type, local_index)==4, "Check CONTEXT_LOCAL_INDEX offset"); } }
namespace { namespace check_CONTEXT_X { using lc_type=PlayerMenuUI::Context; static_assert(__builtin_offsetof(lc_type, x)==8, "Check CONTEXT_X offset"); } }
namespace { namespace check_CONTEXT_Y { using lc_type=PlayerMenuUI::Context; static_assert(__builtin_offsetof(lc_type, y)==12, "Check CONTEXT_Y offset"); } }
namespace { namespace check_MOUSE_POS { using lc_type=Mouse; static_assert(__builtin_offsetof(lc_type, pos_)==144, "Check MOUSE_POS offset"); } }
namespace { namespace check_SAVED_PREVIOUS { using lc_type=PlayerMenuUI::Scope::Saved; static_assert(__builtin_offsetof(lc_type, previous)==0, "Check SAVED_PREVIOUS offset"); } }
namespace { namespace check_SAVED_HAD_OWNER { using lc_type=PlayerMenuUI::Scope::Saved; static_assert(__builtin_offsetof(lc_type, had_owner)==136, "Check SAVED_HAD_OWNER offset"); } }
namespace { namespace check_SAVED_HAD_PROFILE { using lc_type=PlayerMenuUI::Scope::Saved; static_assert(__builtin_offsetof(lc_type, had_profile)==137, "Check SAVED_HAD_PROFILE offset"); } }
namespace { namespace check_SAVED_OWNER { using lc_type=PlayerMenuUI::Scope::Saved; static_assert(__builtin_offsetof(lc_type, owner)==56, "Check SAVED_OWNER offset"); } }
namespace { namespace check_CONFIG_MAP { using lc_type=Config; static_assert(__builtin_offsetof(lc_type, map_)==0, "Check CONFIG_MAP offset"); } }
namespace { namespace check_SAVED_PROFILE { using lc_type=PlayerMenuUI::Scope::Saved; static_assert(__builtin_offsetof(lc_type, profile)==96, "Check SAVED_PROFILE offset"); } }
namespace { namespace check_SCOPE_SAVED { using lc_type=PlayerMenuUI::Scope; static_assert(__builtin_offsetof(lc_type, saved_)==0, "Check SCOPE_SAVED offset"); } }
namespace { namespace check_SCOPE_CONTEXT { using lc_type=PlayerMenuUI::Scope; static_assert(__builtin_offsetof(lc_type, context_)==8, "Check SCOPE_CONTEXT offset"); } }
namespace { namespace check_CONFIG_VAL_DATA { using lc_type=ConfigVal; static_assert(__builtin_offsetof(lc_type, data)==0, "Check CONFIG_VAL_DATA offset"); } }
namespace { namespace check_SCREEN_METRICS_MAIN_SIZE { using lc_type=ScreenMetrics; static_assert(__builtin_offsetof(lc_type, mainSize)==0, "Check SCREEN_METRICS_MAIN_SIZE offset"); } }
namespace { namespace check_SCREEN_METRICS_GUI_SPACE { using lc_type=ScreenMetrics; static_assert(__builtin_offsetof(lc_type, GUISpace)==16, "Check SCREEN_METRICS_GUI_SPACE offset"); } }
namespace { namespace check_SAVED_METRICS { using lc_type=PlayerMenuUI::Scope::Saved; static_assert(__builtin_offsetof(lc_type, metrics)==8, "Check SAVED_METRICS offset"); } }

#include "tree_node.h"
static_assert(sizeof(std::unique_ptr<PlayerMenuUI::Scope::Saved>)==1*sizeof(void*),"deleter layout");

static_assert(sizeof(ScreenMetrics)==48, "Plain assignment for ScreenMetrics");

static_assert(sizeof(PlayerMenuUI::Scope::Saved)==144 && sizeof(ConfigVal)==40);
