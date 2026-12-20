// ABI storage, native library calls and class dispatch for Scripting/angelscript/asmodule.
// Game logic lives in ../src/scripting/angelscript/asmodule.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: asmodule.cpp
//      Developer: Wolfire Games LLC
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
//
//   Copyright 2022 Wolfire Games LLC
//
//   Licensed under the Apache License, Version 2.0 (the "License");
//   you may not use this file except in compliance with the License.
//   You may obtain a copy of the License at
//
//       http://www.apache.org/licenses/LICENSE-2.0
//
//   Unless required by applicable law or agreed to in writing, software
//   distributed under the License is distributed on an "AS IS" BASIS,
//   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//   See the License for the specific language governing permissions and
//   limitations under the License.
//
//-----------------------------------------------------------------------------
#include "asmodule.h"

#include <Scripting/scriptfile.h>
#include <Scripting/angelscript/add_on/scriptarray/scriptarray.h>
#include <Scripting/angelscript/add_on/scriptdictionary/scriptdictionary.h>

#include <Math/vec2.h>
#include <Math/vec3.h>
#include <Math/vec4.h>
#include <Math/ivec2.h>
#include <Math/ivec3.h>
#include <Math/ivec4.h>

#include <Internal/config.h>
#include <Internal/profiler.h>
#include <Internal/modloading.h>
#include <Internal/common.h>
#include <Internal/filesystem.h>

#include <GUI/IMUI/imgui.h>
#include <GUI/IMUI/imui.h>
#include <GUI/IMUI/im_container.h>
#include <GUI/IMUI/im_divider.h>
#include <GUI/IMUI/im_element.h>
#include <GUI/IMUI/im_image.h>
#include <GUI/IMUI/im_message.h>
#include <GUI/IMUI/im_selection_list.h>
#include <GUI/IMUI/im_spacer.h>
#include <GUI/IMUI/im_text.h>
#include <GUI/IMUI/im_behaviors.h>
#include <GUI/IMUI/imui_state.h>
#include <GUI/IMUI/im_support.h>
#include <GUI/IMUI/im_tween.h>
#include <GUI/IMUI/im_behaviors.h>
#include <GUI/IMUI/imui_state.h>

#include <AI/navmesh.h>
#include <Compat/fileio.h>
#include <Version/version.h>
#include <Logging/logdata.h>
#include <Utility/strings.h>
#include <Game/attackscript.h>
#include <Graphics/bonetransform.h>
#include <Online/online.h>

#include <sstream>
#include <cstring>
#include <mutex>

// Native value types keep their registered copy and assignment behavior
// across a script-only recompile.
struct SavedNativeValue {
    asITypeInfo* type;
    void* copy;
};

enum ASErrType {
    _ERR = 0,
    _WARN = 1,
    _INFO = 2
};

std::string StringFromErrType(ASErrType type);

struct ASErrReport {
    ASErrType type;
    unsigned line_number;
    unsigned column_number;
    std::string message;
    std::string file_name;

    ASErrReport(const std::string& err_line);
};


typedef std::list<ASErrReport> ErrList;

std::string CorrectASError(const std::string& input_error,
                           const ScriptFile& script_file);

void FillVar(VarStorage& new_var, const char* name, int type_id, void* ptr, std::list<ScriptObjectInstance>& handle_var_list, asIScriptModule* module);

// Overgrowth Online: a global variable's address by its name, cached (misses too).
// Scripts read other characters' variables by name many times a step, and
// AngelScript's own lookup builds a key string and walks a tree of names each time.
// Cleared wherever the globals can move (compiles, ResetGlobals)


namespace { namespace check_AS_ERR_REPORT_MESSAGE { using lc_type=ASErrReport; static_assert(__builtin_offsetof(lc_type, message)==16, "Check AS_ERR_REPORT_MESSAGE offset"); } }
namespace { namespace check_AS_ERR_REPORT_LINE_NUMBER { using lc_type=ASErrReport; static_assert(__builtin_offsetof(lc_type, line_number)==4, "Check AS_ERR_REPORT_LINE_NUMBER offset"); } }
namespace { namespace check_AS_ERR_REPORT_COLUMN_NUMBER { using lc_type=ASErrReport; static_assert(__builtin_offsetof(lc_type, column_number)==8, "Check AS_ERR_REPORT_COLUMN_NUMBER offset"); } }
namespace { namespace check_AS_ERR_REPORT_TYPE { using lc_type=ASErrReport; static_assert(__builtin_offsetof(lc_type, type)==0, "Check AS_ERR_REPORT_TYPE offset"); } }
namespace { namespace check_LINE_FILE_LINE_NUMBER { using lc_type=LineFile; static_assert(__builtin_offsetof(lc_type, line_number)==0, "Check LINE_FILE_LINE_NUMBER offset"); } }
namespace { namespace check_AS_ERR_REPORT_FILE_NAME { using lc_type=ASErrReport; static_assert(__builtin_offsetof(lc_type, file_name)==48, "Check AS_ERR_REPORT_FILE_NAME offset"); } }
namespace { namespace check_LINE_FILE_FILE { using lc_type=LineFile; static_assert(__builtin_offsetof(lc_type, file)==4, "Check LINE_FILE_FILE offset"); } }
namespace { namespace check_AS_MODULE_FUNC_MAP { using lc_type=ASModule; static_assert(__builtin_offsetof(lc_type, func_map_)==120, "Check AS_MODULE_FUNC_MAP offset"); } }
namespace { namespace check_AS_MODULE_FAST_VAR_PTR_MAP { using lc_type=ASModule; static_assert(__builtin_offsetof(lc_type, fast_var_ptr_map)==16, "Check AS_MODULE_FAST_VAR_PTR_MAP offset"); } }
namespace { namespace check_AS_MODULE_VAR_PTR_BY_NAME { using lc_type=ASModule; static_assert(__builtin_offsetof(lc_type, var_ptr_by_name)==64, "Check AS_MODULE_VAR_PTR_BY_NAME offset"); } }
namespace { namespace check_AS_MODULE_MODULE { using lc_type=ASModule; static_assert(__builtin_offsetof(lc_type, module_)==0, "Check AS_MODULE_MODULE offset"); } }
namespace { namespace check_AS_MODULE_ACTIVE_ANGELSCRIPT_ERROR_STRING { using lc_type=ASModule; static_assert(__builtin_offsetof(lc_type, active_angelscript_error_string)==4344, "Check AS_MODULE_ACTIVE_ANGELSCRIPT_ERROR_STRING offset"); } }
namespace { namespace check_AS_MODULE_SCRIPT_PATH { using lc_type=ASModule; static_assert(__builtin_offsetof(lc_type, script_path_)==176, "Check AS_MODULE_SCRIPT_PATH offset"); } }
namespace { namespace check_AS_MODULE_SCRIPT_FILE_PTR { using lc_type=ASModule; static_assert(__builtin_offsetof(lc_type, script_file_ptr_)==8, "Check AS_MODULE_SCRIPT_FILE_PTR offset"); } }
namespace { namespace check_SCRIPT_FILE_LATEST_MODIFICATION { using lc_type=ScriptFile; static_assert(__builtin_offsetof(lc_type, latest_modification)==4232, "Check SCRIPT_FILE_LATEST_MODIFICATION offset"); } }
namespace { namespace check_AS_MODULE_MODIFIED { using lc_type=ASModule; static_assert(__builtin_offsetof(lc_type, modified_)==4336, "Check AS_MODULE_MODIFIED offset"); } }
namespace { namespace check_SCRIPT_FILE_FILE_PATH { using lc_type=ScriptFile; static_assert(__builtin_offsetof(lc_type, file_path)==72, "Check SCRIPT_FILE_FILE_PATH offset"); } }
namespace { namespace check_SCRIPT_FILE_CONTENTS { using lc_type=ScriptFile; static_assert(__builtin_offsetof(lc_type, contents)==40, "Check SCRIPT_FILE_CONTENTS offset"); } }
namespace { namespace check_SCRIPT_FILE_HASH { using lc_type=ScriptFile; static_assert(__builtin_offsetof(lc_type, hash)==4240, "Check SCRIPT_FILE_HASH offset"); } }
namespace { namespace check_SCRIPT_OBJECT_STORAGE { using lc_type=ScriptObject; static_assert(__builtin_offsetof(lc_type, storage)==72, "Check SCRIPT_OBJECT_STORAGE offset"); } }
namespace { namespace check_VAR_STORAGE_TYPE { using lc_type=VarStorage; static_assert(__builtin_offsetof(lc_type, type)==0, "Check VAR_STORAGE_TYPE offset"); } }
namespace { namespace check_VAR_STORAGE_VAR { using lc_type=VarStorage; static_assert(__builtin_offsetof(lc_type, var)==72, "Check VAR_STORAGE_VAR offset"); } }
namespace { namespace check_VAR_STORAGE_SIZE { using lc_type=VarStorage; static_assert(__builtin_offsetof(lc_type, size)==4, "Check VAR_STORAGE_SIZE offset"); } }
namespace { namespace check_APP_OBJECT_TYPE { using lc_type=AppObject; static_assert(__builtin_offsetof(lc_type, type)==0, "Check APP_OBJECT_TYPE offset"); } }
namespace { namespace check_APP_OBJECT_VAR { using lc_type=AppObject; static_assert(__builtin_offsetof(lc_type, var)==16, "Check APP_OBJECT_VAR offset"); } }
namespace { namespace check_SCRIPT_OBJECT_TYPE_NAME { using lc_type=ScriptObject; static_assert(__builtin_offsetof(lc_type, type_name)==8, "Check SCRIPT_OBJECT_TYPE_NAME offset"); } }
namespace { namespace check_VAR_STORAGE_NAME { using lc_type=VarStorage; static_assert(__builtin_offsetof(lc_type, name)==8, "Check VAR_STORAGE_NAME offset"); } }
namespace { namespace check_TEMPLATE_OBJECT_TYPE { using lc_type=TemplateObject; static_assert(__builtin_offsetof(lc_type, type)==0, "Check TEMPLATE_OBJECT_TYPE offset"); } }
namespace { namespace check_TEMPLATE_OBJECT_SUB_TYPE_NAME { using lc_type=TemplateObject; static_assert(__builtin_offsetof(lc_type, sub_type_name)==8, "Check TEMPLATE_OBJECT_SUB_TYPE_NAME offset"); } }
namespace { namespace check_TEMPLATE_OBJECT_VAR { using lc_type=TemplateObject; static_assert(__builtin_offsetof(lc_type, var)==40, "Check TEMPLATE_OBJECT_VAR offset"); } }
namespace { namespace check_VAR_STORAGE_TYPE_NAME { using lc_type=VarStorage; static_assert(__builtin_offsetof(lc_type, type_name)==40, "Check VAR_STORAGE_TYPE_NAME offset"); } }
namespace { namespace check_SCRIPT_OBJECT_INSTANCE_PTR { using lc_type=ScriptObjectInstance; static_assert(__builtin_offsetof(lc_type, ptr)==0, "Check SCRIPT_OBJECT_INSTANCE_PTR offset"); } }
namespace { namespace check_SCRIPT_OBJECT_INSTANCE_RECONSTRUCTED { using lc_type=ScriptObjectInstance; static_assert(__builtin_offsetof(lc_type, reconstructed)==8, "Check SCRIPT_OBJECT_INSTANCE_RECONSTRUCTED offset"); } }
namespace { namespace check_SCRIPT_OBJECT_INSTANCE_FROM_SCRIPT_OBJ_VALUE { using lc_type=ScriptObjectInstance; static_assert(__builtin_offsetof(lc_type, from_script_obj_value)==9, "Check SCRIPT_OBJECT_INSTANCE_FROM_SCRIPT_OBJ_VALUE offset"); } }
namespace { namespace check_SCRIPT_OBJECT_INSTANCE_NEW_PTR { using lc_type=ScriptObjectInstance; static_assert(__builtin_offsetof(lc_type, new_ptr)==16, "Check SCRIPT_OBJECT_INSTANCE_NEW_PTR offset"); } }
namespace { namespace check_SCRIPT_OBJECT_INSTANCE_VAR { using lc_type=ScriptObjectInstance; static_assert(__builtin_offsetof(lc_type, var)==24, "Check SCRIPT_OBJECT_INSTANCE_VAR offset"); } }
namespace { namespace check_APP_OBJECT_HANDLE_VAR { using lc_type=AppObjectHandle; static_assert(__builtin_offsetof(lc_type, var)==8, "Check APP_OBJECT_HANDLE_VAR offset"); } }
namespace { namespace check_APP_OBJECT_HANDLE_TYPE { using lc_type=AppObjectHandle; static_assert(__builtin_offsetof(lc_type, type)==0, "Check APP_OBJECT_HANDLE_TYPE offset"); } }
namespace { namespace check_SAVED_NATIVE_VALUE_TYPE { using lc_type=SavedNativeValue; static_assert(__builtin_offsetof(lc_type, type)==0, "Check SAVED_NATIVE_VALUE_TYPE offset"); } }
namespace { namespace check_SAVED_NATIVE_VALUE_COPY { using lc_type=SavedNativeValue; static_assert(__builtin_offsetof(lc_type, copy)==8, "Check SAVED_NATIVE_VALUE_COPY offset"); } }
namespace { namespace check_SCRIPT_OBJECT_ORIG_PTR { using lc_type=ScriptObject; static_assert(__builtin_offsetof(lc_type, orig_ptr)==0, "Check SCRIPT_OBJECT_ORIG_PTR offset"); } }
namespace { namespace check_SCRIPT_OBJECT_NAME_SPACE { using lc_type=ScriptObject; static_assert(__builtin_offsetof(lc_type, name_space)==40, "Check SCRIPT_OBJECT_NAME_SPACE offset"); } }
namespace { namespace check_AS_MODULE_SAVED_VARS { using lc_type=ASModule; static_assert(__builtin_offsetof(lc_type, saved_vars_)==4288, "Check AS_MODULE_SAVED_VARS offset"); } }
namespace { namespace check_AS_MODULE_SAVED_HANDLE_VARS { using lc_type=ASModule; static_assert(__builtin_offsetof(lc_type, saved_handle_vars_)==4312, "Check AS_MODULE_SAVED_HANDLE_VARS offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const unsigned long, ASModule::VarPtrByName>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND offset"); } }
namespace { namespace check_VAR_PTR_BY_NAME_NAME { using lc_type=ASModule::VarPtrByName; static_assert(__builtin_offsetof(lc_type, name)==0, "Check VAR_PTR_BY_NAME_NAME offset"); } }
namespace { namespace check_VAR_PTR_BY_NAME_PTR { using lc_type=ASModule::VarPtrByName; static_assert(__builtin_offsetof(lc_type, ptr)==32, "Check VAR_PTR_BY_NAME_PTR offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<void *const, void *>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_SCRIPT_OBJECT_INSTANCE_HANDLE_REMAP_VAR_TYPE { using lc_type=ScriptObjectInstanceHandleRemap; static_assert(__builtin_offsetof(lc_type, var_type)==0, "Check SCRIPT_OBJECT_INSTANCE_HANDLE_REMAP_VAR_TYPE offset"); } }
namespace { namespace check_SCRIPT_OBJECT_INSTANCE_HANDLE_REMAP_PARENT_PTR { using lc_type=ScriptObjectInstanceHandleRemap; static_assert(__builtin_offsetof(lc_type, parent_ptr)==8, "Check SCRIPT_OBJECT_INSTANCE_HANDLE_REMAP_PARENT_PTR offset"); } }
namespace { namespace check_SCRIPT_OBJECT_INSTANCE_HANDLE_REMAP_PARENT_INDEX { using lc_type=ScriptObjectInstanceHandleRemap; static_assert(__builtin_offsetof(lc_type, parent_index)==16, "Check SCRIPT_OBJECT_INSTANCE_HANDLE_REMAP_PARENT_INDEX offset"); } }
namespace { namespace check_SCRIPT_OBJECT_INSTANCE_HANDLE_REMAP_ORIG_PTR { using lc_type=ScriptObjectInstanceHandleRemap; static_assert(__builtin_offsetof(lc_type, orig_ptr)==24, "Check SCRIPT_OBJECT_INSTANCE_HANDLE_REMAP_ORIG_PTR offset"); } }
namespace { namespace check_PAIR_SECOND_3 { using lc_type=std::pair<const std::string, asIScriptFunction *>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_3 offset"); } }
static_assert(
    sizeof(ASErrReport)==80 &&
    __builtin_offsetof(ASErrReport,message)==16 &&
    std::is_same<decltype(ASErrReport::message),std::string>::value &&
    __builtin_offsetof(ASErrReport,file_name)==48 &&
    std::is_same<decltype(ASErrReport::file_name),std::string>::value, "Check ASErrReport destruction");
static_assert(
    sizeof(VarStorage)==80 &&
    __builtin_offsetof(VarStorage,name)==8 &&
    std::is_same<decltype(VarStorage::name),std::string>::value &&
    __builtin_offsetof(VarStorage,type_name)==40 &&
    std::is_same<decltype(VarStorage::type_name),std::string>::value, "Check VarStorage destruction");
static_assert(sizeof(AttackScriptGetter)==64 && alignof(AttackScriptGetter)<=alignof(long double), "Check AttackScriptGetter allocation");
static_assert(sizeof(BoneTransform)==28 && alignof(BoneTransform)<=alignof(long double), "Check BoneTransform allocation");
static_assert(sizeof(quaternion)==16 && alignof(quaternion)<=alignof(long double), "Check quaternion allocation");
static_assert(sizeof(mat4)==64 && alignof(mat4)<=alignof(long double), "Check mat4 allocation");
static_assert(sizeof(ModID)==4 && alignof(ModID)<=alignof(long double), "Check ModID allocation");
static_assert(
    sizeof(ScriptObjectInstance)==104 &&
    __builtin_offsetof(ScriptObjectInstance,var)==24 &&
    std::is_same<decltype(ScriptObjectInstance::var),VarStorage>::value, "Check ScriptObjectInstance destruction");
static_assert(
    sizeof(ASModule::VarPtrByName)==40 &&
    __builtin_offsetof(ASModule::VarPtrByName,name)==0 &&
    std::is_same<decltype(ASModule::VarPtrByName::name),std::string>::value, "Check ASModule::VarPtrByName destruction");
static_assert(sizeof(NavPath)==56, "Check nav_path delete");
static_assert(sizeof(mat4)==64, "Check mat4 delete");
static_assert(sizeof(SimpleJSONWrapper)==24 && __builtin_offsetof(SimpleJSONWrapper,root)==0, "Check simple_json_wrapper delete");
static_assert(std::has_virtual_destructor<IMUIImage>::value, "Check imui_image delete");
static_assert(std::has_virtual_destructor<IMUIText>::value, "Check imui_text delete");
static_assert(std::has_virtual_destructor<AssetRef<TextureAsset>>::value, "Check asset_ref_texture_asset delete");

// Storage managed by view/owners.rs.
static_assert(sizeof(std::list<ASErrReport>) == 24, "container ABI");
static_assert(sizeof(std::list<ScriptObjectInstance>) == 24, "container ABI");
static_assert(sizeof(std::list<ScriptObjectInstanceHandleRemap>) == 24, "container ABI");
static_assert(sizeof(std::list<VarStorage>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.

#include "tree_node.h"

#include "hash_node.h"

static_assert(sizeof(ASErrReport)==80, "Rust element width");

static_assert(sizeof(BoneTransform) == 28 && offsetof(BoneTransform, origin) == 16, "Rust bone transform");
static_assert(sizeof(ModID) == 4 && std::is_trivially_copyable<ModID>::value, "Rust value assignment");
static_assert(sizeof(ivec2) == 8, "Rust vector assignment");
static_assert(sizeof(ivec3) == 12, "Rust vector assignment");
static_assert(sizeof(ivec4) == 16, "Rust vector assignment");

static_assert(sizeof(char) == 1 && std::is_trivially_destructible<char>::value, "Rust allocation layout");
static_assert(sizeof(bool) == 1 && std::is_trivially_destructible<bool>::value, "Rust allocation layout");
static_assert(sizeof(unsigned char) == 1 && std::is_trivially_destructible<unsigned char>::value, "Rust allocation layout");
static_assert(sizeof(short) == 2 && std::is_trivially_destructible<short>::value, "Rust allocation layout");
static_assert(sizeof(int) == 4 && std::is_trivially_destructible<int>::value, "Rust allocation layout");
static_assert(sizeof(long) == 8 && std::is_trivially_destructible<long>::value, "Rust allocation layout");
static_assert(sizeof(unsigned short) == 2 && std::is_trivially_destructible<unsigned short>::value, "Rust allocation layout");
static_assert(sizeof(unsigned int) == 4 && std::is_trivially_destructible<unsigned int>::value, "Rust allocation layout");
static_assert(sizeof(unsigned long) == 8 && std::is_trivially_destructible<unsigned long>::value, "Rust allocation layout");
static_assert(sizeof(float) == 4 && std::is_trivially_destructible<float>::value, "Rust allocation layout");
static_assert(sizeof(AppObject) == 24 && std::is_trivially_destructible<AppObject>::value, "Rust allocation layout");
static_assert(sizeof(AppObjectHandle) == 16 && std::is_trivially_destructible<AppObjectHandle>::value, "Rust allocation layout");
static_assert(sizeof(vec3) == 12 && std::is_trivially_destructible<vec3>::value, "Rust allocation layout");
static_assert(sizeof(ivec2) == 8 && std::is_trivially_destructible<ivec2>::value, "Rust allocation layout");
static_assert(sizeof(ivec3) == 12 && std::is_trivially_destructible<ivec3>::value, "Rust allocation layout");
static_assert(sizeof(ivec4) == 16 && std::is_trivially_destructible<ivec4>::value, "Rust allocation layout");
static_assert(sizeof(BoneTransform) == 28 && std::is_trivially_destructible<BoneTransform>::value, "Rust allocation layout");
static_assert(sizeof(quaternion) == 16 && std::is_trivially_destructible<quaternion>::value, "Rust allocation layout");
static_assert(sizeof(vec2) == 8 && std::is_trivially_destructible<vec2>::value, "Rust allocation layout");
static_assert(sizeof(vec4) == 16 && std::is_trivially_destructible<vec4>::value, "Rust allocation layout");
static_assert(sizeof(SavedNativeValue) == 16 && std::is_trivially_destructible<SavedNativeValue>::value, "Rust allocation layout");
static_assert(sizeof(ModID) == 4 && std::is_trivially_destructible<ModID>::value, "Rust allocation layout");
static_assert(sizeof(ModInstance::Item) == 772 && std::is_trivially_destructible<ModInstance::Item>::value, "Rust allocation layout");

static_assert(sizeof(AppObject)==24 && sizeof(AppObjectHandle)==16 && sizeof(TemplateObject)==48 && sizeof(ScriptObject)==96);
static_assert(sizeof(VarStorage)==80 && sizeof(ScriptObjectInstance)==104 && sizeof(ScriptObjectInstanceHandleRemap)==32);
static_assert(sizeof(SavedNativeValue)==16 && sizeof(ModInstance::Item)==772 && std::is_trivially_copyable<ModInstance::Item>::value);

static_assert(__builtin_offsetof(AttackScriptGetter,mirror_)==16 && __builtin_offsetof(AttackScriptGetter,path_)==24 && __builtin_offsetof(AttackScriptGetter,ref_count)==56);
static_assert(sizeof(AssetRef<TextureAsset>)==16);

static_assert(sizeof(ASModule::VarPtrByName)==40 && __builtin_offsetof(ASModule::VarPtrByName, ptr)==32);
static_assert(sizeof(std::pair<const uint64_t,ASModule::VarPtrByName>)==48);
