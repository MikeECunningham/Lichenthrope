// Compile-time contracts for Rust units with no per-source SDK bindings.
// Compiled against the selected SDK and deliberately excluded from the link.
// Derived from Overdone, copyright 2022 Wolfire Games LLC, Apache-2.0.
#include <AI/navmeshparameters.h>
#include <Asset/assetmanagerthreadhandler.h>
#include <SDL.h>
#include <Editors/editor_tools.h>
#include <Graphics/graphics.h>
#include <Editors/object_sanity_state.h>
#include <Game/outofdateinfo.h>
#include <Game/skyinfo.h>
#include <Graphics/detailmapinfo.h>
#include <JSON/json.h>
#include <JSON/jsonhelper.h>
#include <angelscript.h>
#include <string>
#include "dds_layout.h"
#include "../abi/support.h"
#include "../abi/vector_layout.h"
#include "reference/vector_element.h"
#include <UserInput/keycommands.h>
#include <UserInput/keyTranslator.h>
#include <UserInput/keyboard.h>
#include <UserInput/input.h>
#include <AI/pathfind.h>
#include <Editors/editor_utilities.h>
#include <Game/levelinfo.h>
#include <Graphics/Cursor.h>
#include <Main/engine.h>
#include <Online/online_utility.h>
#include <Internal/config.h>
#include <Internal/filesystem.h>
#include <Internal/levelxml.h>
#include <Game/detailobjectlayer.h>
#include <Version/version.h>
#include <Utility/hash.h>

// AI/navmeshparameters.cpp
static_assert(__builtin_offsetof(NavMeshParameters, generate)==0, "Check NAV_MESH_PARAMETERS_GENERATE offset");
static_assert(__builtin_offsetof(NavMeshParameters, m_cellSize)==4, "Check NAV_MESH_PARAMETERS_M_CELL_SIZE offset");
static_assert(__builtin_offsetof(NavMeshParameters, m_cellHeight)==8, "Check NAV_MESH_PARAMETERS_M_CELL_HEIGHT offset");
static_assert(__builtin_offsetof(NavMeshParameters, m_agentHeight)==12, "Check NAV_MESH_PARAMETERS_M_AGENT_HEIGHT offset");
static_assert(__builtin_offsetof(NavMeshParameters, m_agentRadius)==16, "Check NAV_MESH_PARAMETERS_M_AGENT_RADIUS offset");
static_assert(__builtin_offsetof(NavMeshParameters, m_agentMaxClimb)==20, "Check NAV_MESH_PARAMETERS_M_AGENT_MAX_CLIMB offset");
static_assert(__builtin_offsetof(NavMeshParameters, m_agentMaxSlope)==24, "Check NAV_MESH_PARAMETERS_M_AGENT_MAX_SLOPE offset");

// Asset/assetmanagerthreadhandler.cpp
static_assert(sizeof(AssetManagerThreadHandler) == 96 &&
              alignof(AssetManagerThreadHandler) == 8,
              "Asset worker storage layout changed");

// Compat/Linux/os_dialogs_linux.cpp
static_assert(__builtin_offsetof(SDL_MessageBoxButtonData, flags)==0, "Check SDL_MESSAGE_BOX_BUTTON_DATA_FLAGS offset");
static_assert(__builtin_offsetof(SDL_MessageBoxButtonData, buttonid)==4, "Check SDL_MESSAGE_BOX_BUTTON_DATA_BUTTONID offset");
static_assert(__builtin_offsetof(SDL_MessageBoxButtonData, text)==8, "Check SDL_MESSAGE_BOX_BUTTON_DATA_TEXT offset");
static_assert(__builtin_offsetof(SDL_MessageBoxData, flags)==0, "Check SDL_MESSAGE_BOX_DATA_FLAGS offset");
static_assert(__builtin_offsetof(SDL_MessageBoxData, window)==8, "Check SDL_MESSAGE_BOX_DATA_WINDOW offset");
static_assert(__builtin_offsetof(SDL_MessageBoxData, title)==16, "Check SDL_MESSAGE_BOX_DATA_TITLE offset");
static_assert(__builtin_offsetof(SDL_MessageBoxData, message)==24, "Check SDL_MESSAGE_BOX_DATA_MESSAGE offset");
static_assert(__builtin_offsetof(SDL_MessageBoxData, numbuttons)==32, "Check SDL_MESSAGE_BOX_DATA_NUMBUTTONS offset");
static_assert(__builtin_offsetof(SDL_MessageBoxData, buttons)==40, "Check SDL_MESSAGE_BOX_DATA_BUTTONS offset");
static_assert(__builtin_offsetof(SDL_MessageBoxData, colorScheme)==48, "Check SDL_MESSAGE_BOX_DATA_COLOR_SCHEME offset");

// Editors/editor_tools.cpp
static_assert(__builtin_offsetof(BoxSelector, acting)==0, "Check BOX_SELECTOR_ACTING offset");
static_assert(__builtin_offsetof(BoxSelector, points)==4, "Check BOX_SELECTOR_POINTS offset");
static_assert(__builtin_offsetof(BoxSelector, gl_state_)==20, "Check BOX_SELECTOR_GL_STATE offset");
static_assert(__builtin_offsetof(BoxSelector, fill_vbo_)==40, "Check BOX_SELECTOR_FILL_VBO offset");
static_assert(__builtin_offsetof(BoxSelector, edge_vbo_)==60, "Check BOX_SELECTOR_EDGE_VBO offset");
static_assert(__builtin_offsetof(BoxSelector, fill_index_vbo_)==80, "Check BOX_SELECTOR_FILL_INDEX_VBO offset");
static_assert(__builtin_offsetof(BoxSelector, edge_index_vbo_)==100, "Check BOX_SELECTOR_EDGE_INDEX_VBO offset");
static_assert(__builtin_offsetof(BoxSelector, shader_id_)==120, "Check BOX_SELECTOR_SHADER_ID offset");
static_assert(__builtin_offsetof(GLState, blend)==2, "Check GL_STATE_BLEND offset");
static_assert(__builtin_offsetof(GLState, cull_face)==1, "Check GL_STATE_CULL_FACE offset");
static_assert(__builtin_offsetof(GLState, depth_test)==0, "Check GL_STATE_DEPTH_TEST offset");
static_assert(__builtin_offsetof(GLState, depth_write)==3, "Check GL_STATE_DEPTH_WRITE offset");
static_assert(__builtin_offsetof(Graphics, window_dims)==1748, "Check GRAPHICS_WINDOW_DIMS offset");
static_assert(__builtin_offsetof(mat4, entries)==0, "Check MAT4_ENTRIES offset");
static_assert(sizeof(VertexLayout)==96 && sizeof(VertexLayout::Attrib)==56, "Vertex attribute layout");

// Editors/object_sanity_state.cpp
static_assert(__builtin_offsetof(ObjectSanityState, type)==0, "Check OBJECT_SANITY_STATE_TYPE offset");
static_assert(__builtin_offsetof(ObjectSanityState, id)==4, "Check OBJECT_SANITY_STATE_ID offset");
static_assert(__builtin_offsetof(ObjectSanityState, state_flags)==8, "Check OBJECT_SANITY_STATE_STATE_FLAGS offset");

// Game/outofdateinfo.cpp
static_assert(__builtin_offsetof(OutOfDateInfo, ao)==1, "Check OUT_OF_DATE_INFO_AO offset");
static_assert(__builtin_offsetof(OutOfDateInfo, shadow)==0, "Check OUT_OF_DATE_INFO_SHADOW offset");
static_assert(__builtin_offsetof(OutOfDateInfo, nav_mesh)==2, "Check OUT_OF_DATE_INFO_NAV_MESH offset");

// Game/skyinfo.cpp
static_assert(__builtin_offsetof(SkyInfo, dome_texture_path)==0, "Check SKY_INFO_DOME_TEXTURE_PATH offset");
static_assert(__builtin_offsetof(SkyInfo, sun_angular_rad)==32, "Check SKY_INFO_SUN_ANGULAR_RAD offset");
static_assert(__builtin_offsetof(SkyInfo, sun_color_angle)==36, "Check SKY_INFO_SUN_COLOR_ANGLE offset");
static_assert(__builtin_offsetof(SkyInfo, ray_to_sun)==40, "Check SKY_INFO_RAY_TO_SUN offset");

// Graphics/detailmapinfo.cpp
static_assert(__builtin_offsetof(DetailMapInfo, colorpath)==0, "Check DETAIL_MAP_INFO_COLORPATH offset");
static_assert(__builtin_offsetof(DetailMapInfo, normalpath)==32, "Check DETAIL_MAP_INFO_NORMALPATH offset");
static_assert(__builtin_offsetof(DetailMapInfo, materialpath)==64, "Check DETAIL_MAP_INFO_MATERIALPATH offset");

// Images/nv_image_dds.cpp
static_assert(__builtin_offsetof(nv2::DDS_HEADER, dwCaps2)==108, "Check DDS_HEADER_DW_CAPS2 offset");
static_assert(__builtin_offsetof(nv2::DDS_HEADER, dwDepth)==20, "Check DDS_HEADER_DW_DEPTH offset");
static_assert(__builtin_offsetof(nv2::Image, _depth)==16, "Check IMAGE_DEPTH offset");
static_assert(__builtin_offsetof(nv2::DDS_HEADER, dwWidth)==12, "Check DDS_HEADER_DW_WIDTH offset");
static_assert(__builtin_offsetof(nv2::Image, _width)==8, "Check IMAGE_WIDTH offset");
static_assert(__builtin_offsetof(nv2::DDS_HEADER, dwHeight)==8, "Check DDS_HEADER_DW_HEIGHT offset");
static_assert(__builtin_offsetof(nv2::Image, _height)==12, "Check IMAGE_HEIGHT offset");
static_assert(__builtin_offsetof(nv2::DDS_HEADER, dwFlags)==4, "Check DDS_HEADER_DW_FLAGS offset");
static_assert(__builtin_offsetof(nv2::DDS_HEADER, dwMipMapCount)==24, "Check DDS_HEADER_DW_MIP_MAP_COUNT offset");
static_assert(__builtin_offsetof(nv2::Image, _levelCount)==20, "Check IMAGE_LEVEL_COUNT offset");
static_assert(__builtin_offsetof(nv2::Image, _faces)==24, "Check IMAGE_FACES offset");
static_assert(__builtin_offsetof(nv2::DDS_HEADER, ddspf)==72, "Check DDS_HEADER_DDSPF offset");
static_assert(__builtin_offsetof(nv2::DDS_PIXELFORMAT, dwFlags)==4, "Check DDS_PIXELFORMAT_DW_FLAGS offset");
static_assert(__builtin_offsetof(nv2::DDS_PIXELFORMAT, dwFourCC)==8, "Check DDS_PIXELFORMAT_DW_FOUR_CC offset");
static_assert(__builtin_offsetof(nv2::Image, _format)==28, "Check IMAGE_FORMAT offset");
static_assert(__builtin_offsetof(nv2::Image, _internalFormat)==32, "Check IMAGE_INTERNAL_FORMAT offset");
static_assert(__builtin_offsetof(nv2::Image, _type)==36, "Check IMAGE_TYPE offset");
static_assert(__builtin_offsetof(nv2::DDS_PIXELFORMAT, dwRGBBitCount)==12, "Check DDS_PIXELFORMAT_DW_RGB_BIT_COUNT offset");
static_assert(__builtin_offsetof(nv2::Image, _elementSize)==40, "Check IMAGE_ELEMENT_SIZE offset");
static_assert(__builtin_offsetof(nv2::Image, _data)==48, "Check IMAGE_DATA offset");
static_assert(__builtin_offsetof(nv2::DXTColBlock, row)==4, "Check DXT_COL_BLOCK_ROW offset");
static_assert(__builtin_offsetof(nv2::DXT3AlphaBlock, row)==0, "Check DXT3_ALPHA_BLOCK_ROW offset");
static_assert(__builtin_offsetof(nv2::DXT5AlphaBlock, row)==2, "Check DXT5_ALPHA_BLOCK_ROW offset");

// JSON/jsoncpp.cpp
static_assert(sizeof(Json::Value)==24 && alignof(Json::Value)==8,"JSON value storage");
static_assert(sizeof(Json::ValueConstIterator)==16 && sizeof(Json::ValueIterator)==16,"JSON iterators");
static_assert(Json::nullValue==0 && Json::intValue==1 && Json::uintValue==2 &&
              Json::realValue==3 && Json::stringValue==4 && Json::booleanValue==5 &&
              Json::arrayValue==6 && Json::objectValue==7,"JSON type tags");

// JSON/jsonhelper.cpp
static_assert(__builtin_offsetof(SimpleJSONWrapper, root)==0, "Check SIMPLE_JSON_WRAPPER_ROOT offset");

// Scripting/angelscript/add_on/scripthelper/scripthelper.cpp
static_assert(asTYPEID_INT32==4 && asTYPEID_BOOL==1 && asTYPEID_MASK_OBJECT==0x1c000000 && asTYPEID_OBJHANDLE==0x40000000);
static_assert(asTM_INREF==1 && asTM_OUTREF==2 && asTM_CONST==4 && asFUNC_SCRIPT==1);
static_assert(asGM_ALWAYS_CREATE==2 && asEXECUTION_EXCEPTION==3 && asEXECUTION_FINISHED==0);
static_assert(asEP_LAST_PROPERTY==28 && asEP_COPY_SCRIPT_SECTIONS==3 && asEP_MAX_STACK_SIZE==4 && asEP_INIT_GLOBAL_VARS_AFTER_BUILD==9 && asEP_EXPAND_DEF_ARRAY_TO_TMPL==15 && asEP_AUTO_GARBAGE_COLLECT==16);
static_assert(asBEHAVE_CONSTRUCT==0 && asBEHAVE_DESTRUCT==2 && asBEHAVE_FACTORY==3 && asBEHAVE_TEMPLATE_CALLBACK==8);
static_assert(asOBJ_VALUE==2 && asOBJ_TEMPLATE==64 && asOBJ_MASK_VALID_FLAGS==0x1fffff && asOBJ_SCRIPT_OBJECT==(1<<21) && asOBJ_TEMPLATE_SUBTYPE==(1<<27));
static_assert(asTC_COMMENT==4 && asTC_WHITESPACE==5 && asCALL_GENERIC==6 && asMSGTYPE_ERROR==0 && asMSGTYPE_WARNING==1);

// Scripting/angelscript/add_on/scriptstdstring/scriptstdstring_utils.cpp
static_assert(sizeof(std::string)==32 && alignof(std::string)==8, "script string storage");
static_assert(asCALL_CDECL_OBJLAST==4 && asCALL_CDECL==0 && asCALL_GENERIC==6,
              "script string calling conventions");

// Internal/referencecounter.h and objects constructed in view/handles.rs
#include <Internal/referencecounter.h>
#include <Graphics/vbocontainer.h>
#include <Graphics/decaltextures.h>
#include <Game/scriptablecampaign.h>
#include <Sound/al_audio_buffer.h>
#include <Sound/al_audio_source.h>
#include <Sound/Loader/base_loader.h>
#include <Sound/soundtrack.h>
#include <type_traits>
using CounterLayout = ReferenceCounter<VBOContainer>;
static_assert(sizeof(CounterLayout) == 16 && __builtin_offsetof(CounterLayout, data) == 8,
              "ReferenceCounter field order changed");
static_assert(sizeof(VBOContainer) == 20 && sizeof(DecalTexture) == 112);
static_assert(sizeof(ScriptableCampaign) == 80);
static_assert(sizeof(alAudioBuffer) == 4 && sizeof(alAudioSource) == 72);
static_assert(std::has_virtual_destructor<baseLoader>::value &&
              std::has_virtual_destructor<PlayedSongInterface>::value);

// Complete object allocation sizes for view/allocations.rs
#include <Scripting/angelscript/ascollisions.h>
#include <Scripting/angelscript/ascontext.h>
#include <GUI/local_player_menus.h>
#include <Physics/bulletworld.h>
#include <Physics/bulletobject.h>
#include <Objects/envobject.h>
#include <Game/savefile.h>
static_assert(sizeof(ASCollisions) == 64 && sizeof(ASContext) == 0x3f68);
static_assert(sizeof(BulletWorld) == 440 && sizeof(ShapeDisposalData) == 40);
static_assert(sizeof(LocalPlayerMenus) == 144);
static_assert(sizeof(PlantComponent) == 56 && std::is_trivially_destructible<PlantComponent>::value);
static_assert(sizeof(SaveFile) == 64 && sizeof(SavedLevel) == 256);
static_assert(__builtin_offsetof(SaveFile, levels_) == 0 && __builtin_offsetof(SaveFile, filepath_) == 24);
static_assert(sizeof(std::unique_ptr<void, void (*)(void*)>) == 16);

// Value returns, cursor, level state and input
namespace {
using namespace KeyCommand;
static_assert(kNumLabels == 52, "Key command labels changed");
static_assert(sizeof(SDL_Keysym) == 16, "SDL keyboard layout");
static_assert(sizeof(MurmurHash) == 16, "File hash ABI");
static_assert(sizeof(vec2) == 8 && std::is_trivially_copy_constructible<vec2>::value && std::is_trivially_destructible<vec2>::value, "vec2 ABI");
static_assert(sizeof(vec3) == 12 && std::is_trivially_copy_constructible<vec3>::value && std::is_trivially_destructible<vec3>::value, "vec3 ABI");
static_assert(sizeof(vec4) == 16 && std::is_trivially_copy_constructible<vec4>::value && std::is_trivially_destructible<vec4>::value, "vec4 ABI");

static_assert(__builtin_offsetof(NavPath, waypoints) == 0, "NavPath::waypoints");
static_assert(__builtin_offsetof(NavPath, flags) == 24, "NavPath::flags");

static_assert(__builtin_offsetof(EditorEventTrigger, m_delay_time) == 4, "EditorEventTrigger::m_delay_time");
static_assert(__builtin_offsetof(EditorEventTrigger, m_active) == 9, "EditorEventTrigger::m_active");
static_assert(__builtin_offsetof(EditorEventTrigger, m_force_a_trigger) == 8, "EditorEventTrigger::m_force_a_trigger");
static_assert(__builtin_offsetof(EditorEventTrigger, m_last_triggered_time) == 0, "EditorEventTrigger::m_last_triggered_time");

static_assert(sizeof(EntityDescription) == 48, "Element size for EntityDescription");
static_assert(sizeof(NavMeshParameters) == 28 && std::is_trivially_copyable<NavMeshParameters>::value, "Rust value assignment");
static_assert(__builtin_offsetof(LevelInfo, xml_version_) == 0, "LevelInfo::xml_version_");
static_assert(__builtin_offsetof(LevelInfo, level_name_) == 32, "LevelInfo::level_name_");
static_assert(__builtin_offsetof(LevelInfo, shader_) == 96, "LevelInfo::shader_");
static_assert(__builtin_offsetof(LevelInfo, script_) == 128, "LevelInfo::script_");
static_assert(__builtin_offsetof(LevelInfo, terrain_info_) == 376, "LevelInfo::terrain_info_");
static_assert(__builtin_offsetof(LevelInfo, ambient_sounds_) == 288, "LevelInfo::ambient_sounds_");
static_assert(__builtin_offsetof(LevelInfo, sky_info_) == 600, "LevelInfo::sky_info_");
static_assert(__builtin_offsetof(LevelInfo, desc_list_) == 656, "LevelInfo::desc_list_");
static_assert(__builtin_offsetof(LevelInfo, out_of_date_info_) == 592, "LevelInfo::out_of_date_info_");
static_assert(__builtin_offsetof(OutOfDateInfo, ao) == 1, "OutOfDateInfo::ao");
static_assert(__builtin_offsetof(OutOfDateInfo, nav_mesh) == 2, "OutOfDateInfo::nav_mesh");
static_assert(__builtin_offsetof(OutOfDateInfo, shadow) == 0, "OutOfDateInfo::shadow");
static_assert(__builtin_offsetof(LevelInfo, nav_mesh_parameters_) == 312, "LevelInfo::nav_mesh_parameters_");
static_assert(__builtin_offsetof(LevelInfo, shadows_) == 776, "LevelInfo::shadows_");
static_assert(__builtin_offsetof(LevelInfo, path_) == 64, "LevelInfo::path_");
static_assert(__builtin_offsetof(LevelInfo, script_paths_) == 728, "LevelInfo::script_paths_");
static_assert(__builtin_offsetof(std::pair<std::string, std::string>, first) == 0, "std::pair<std::string, std::string>::first");
static_assert(__builtin_offsetof(std::pair<std::string, std::string>, second) == 32, "std::pair<std::string, std::string>::second");

static_assert(__builtin_offsetof(GameCursor, visible) == 0, "GameCursor::visible");
static_assert(__builtin_offsetof(GameCursor, m_texture_ref) == 188, "GameCursor::m_texture_ref");
static_assert(__builtin_offsetof(Graphics, window_dims) == 1748, "Graphics::window_dims");
static_assert(__builtin_offsetof(GameCursor, m_offset_x) == 208, "GameCursor::m_offset_x");
static_assert(__builtin_offsetof(GameCursor, m_offset_y) == 212, "GameCursor::m_offset_y");
static_assert(__builtin_offsetof(GameCursor, m_size) == 196, "GameCursor::m_size");
static_assert(__builtin_offsetof(GameCursor, m_rotation) == 192, "GameCursor::m_rotation");
static_assert(__builtin_offsetof(GameCursor, default_cursor_asset) == 152, "GameCursor::default_cursor_asset");
static_assert(__builtin_offsetof(GameCursor, m_type) == 184, "GameCursor::m_type");
static_assert(__builtin_offsetof(GameCursor, translate_cursor_asset) == 136, "GameCursor::translate_cursor_asset");
static_assert(__builtin_offsetof(GameCursor, scale_cursor_asset) == 120, "GameCursor::scale_cursor_asset");
static_assert(__builtin_offsetof(GameCursor, rotate_cursor_asset) == 104, "GameCursor::rotate_cursor_asset");
static_assert(__builtin_offsetof(GameCursor, rotate_circle_cursor_asset) == 88, "GameCursor::rotate_circle_cursor_asset");
static_assert(__builtin_offsetof(GameCursor, add_cursor_asset) == 72, "GameCursor::add_cursor_asset");
static_assert(__builtin_offsetof(GameCursor, remove_cursor_asset) == 56, "GameCursor::remove_cursor_asset");
static_assert(__builtin_offsetof(GameCursor, link_cursor_asset) == 24, "GameCursor::link_cursor_asset");
static_assert(__builtin_offsetof(GameCursor, unlink_cursor_asset) == 40, "GameCursor::unlink_cursor_asset");
static_assert(__builtin_offsetof(GameCursor, hand_cursor_asset) == 8, "GameCursor::hand_cursor_asset");
static_assert(__builtin_offsetof(GameCursor, external_cursor_asset) == 168, "GameCursor::external_cursor_asset");

static_assert(lc::plain_vector<std::vector<ModInstance *>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::vector<OnlineUtility::LocalMod>) == 24, "container ABI");
static_assert(sizeof(OnlineUtility::LocalMod)==104);
static_assert(sizeof(OnlineUtility::ModDifference)==160);
static_assert(__builtin_offsetof(OnlineUtility::LocalMod, id) == 0, "OnlineUtility::LocalMod::id");
static_assert(__builtin_offsetof(OnlineUtility::LocalMod, name) == 32, "OnlineUtility::LocalMod::name");
static_assert(__builtin_offsetof(OnlineUtility::LocalMod, network_version) == 72, "OnlineUtility::LocalMod::network_version");
static_assert(__builtin_offsetof(OnlineUtility::LocalMod, active) == 64, "OnlineUtility::LocalMod::active");
static_assert(__builtin_offsetof(ModInstance, id) == 296, "ModInstance::id");
static_assert(__builtin_offsetof(ModInstance, name) == 361, "ModInstance::name");
static_assert(__builtin_offsetof(OnlineUtility::ModDifference, theirs) == 0, "OnlineUtility::ModDifference::theirs");
static_assert(__builtin_offsetof(OnlineUtility::ModDifference, change_version) == 32, "OnlineUtility::ModDifference::change_version");
static_assert(__builtin_offsetof(OnlineUtility::ModDifference, install) == 64, "OnlineUtility::ModDifference::install");
static_assert(__builtin_offsetof(OnlineUtility::ModDifference, enable) == 96, "OnlineUtility::ModDifference::enable");
static_assert(__builtin_offsetof(OnlineUtility::ModDifference, disable) == 128, "OnlineUtility::ModDifference::disable");

static_assert(__builtin_offsetof(MurmurHash, hash) == 0, "MurmurHash::hash");

static_assert(ControllerInput::A==0 && ControllerInput::L_STICK_X==15 &&
              ControllerInput::L_STICK_XN==22 && ControllerInput::NONE==30 &&
              SDL_CONTROLLER_BUTTON_DPAD_RIGHT==14 && SDL_CONTROLLER_AXIS_TRIGGERRIGHT==5,
              "Check keymap.rs against SDL and ControllerInput");

static_assert(kMaxKeyEvents==4 && kDisplayTextBufSize==32 && sizeof(KeyEvent)==12 && sizeof(Command)==88 &&
              kPressed==0 && kDown==1 && kUp==2 && SDL_SCANCODE_LCTRL==224 && SDL_SCANCODE_RCTRL==228 &&
              SDL_SCANCODE_LSHIFT==225 && SDL_SCANCODE_RSHIFT==229 && SDL_SCANCODE_LALT==226 && SDL_SCANCODE_RALT==230,
              "Key command ABI changed");
static_assert(__builtin_offsetof(KeyCommand::Command, display_text) == 0, "KeyCommand::Command::display_text");
static_assert(__builtin_offsetof(KeyCommand::Command, key_events) == 32, "KeyCommand::Command::key_events");
static_assert(__builtin_offsetof(KeyCommand::Command, num_key_events) == 80, "KeyCommand::Command::num_key_events");
static_assert(__builtin_offsetof(KeyCommand::Command, state) == 84, "KeyCommand::Command::state");
static_assert(__builtin_offsetof(SDL_Keysym, scancode) == 0, "SDL_Keysym::scancode");
}  // namespace

static_assert(sizeof(ivec2)==8 && alignof(ivec2)==4 && std::is_trivially_copy_constructible<ivec2>::value, "ivec2 passage");
static_assert(sizeof(ModID)==4 && alignof(ModID)==4 && std::is_trivially_copy_constructible<ModID>::value, "ModID passage");
static_assert(sizeof(Path)==4108 && alignof(Path)==4 && std::is_trivially_copy_constructible<Path>::value, "Path passage");

#include <Graphics/atlasnodetree.h>
#include <Math/overgrowth_geometry.h>
static_assert(sizeof(LineSegment) == 24 && offsetof(LineSegment, end) == 12, "editor ray ABI");
static_assert(sizeof(AtlasNodeTree::AtlasNodeRef) == 16 && offsetof(AtlasNodeTree::AtlasNodeRef, node) == 8,
              "texture atlas ABI");
