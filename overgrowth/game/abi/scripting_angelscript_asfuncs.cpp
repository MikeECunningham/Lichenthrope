// ABI storage, native library calls and class dispatch for Scripting/angelscript/asfuncs.
// Game logic lives in ../src/scripting/angelscript/asfuncs.rs.
#include "support.h"
#include "tree_node.h"
//-----------------------------------------------------------------------------
//           Name: asfuncs.cpp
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
#include <Online/match_score.h>
#include <Online/competitive_spawn.h>
#include "asfuncs.h"

#include <unordered_map>
#include <Objects/hotspot.h>
#include <Objects/decalobject.h>
#include <Objects/dynamiclightobject.h>
#include <Objects/placeholderobject.h>
#include <Objects/movementobject.h>
#include <Objects/itemobject.h>
#include <Objects/group.h>
#include <Objects/prefab.h>
#include <Objects/envobject.h>
#include <Objects/pathpointobject.h>

#include <Scripting/angelscript/asfuncs.h>
#include <Scripting/angelscript/ascontext.h>
// Campaign party scaling. Apache-2.0, like the rest of the engine.

#include <algorithm>
#include <cmath>
#include <cstdint>
#include <limits>

namespace CampaignDifficulty {
// Sampled by the host at a level, checkpoint or Arena match boundary.
struct Sample {
    int humans = 0, bots = 0; // zero humans means the level has not sampled yet
    float pressure = 0, base = -1; // -1 uses the ordinary live base preset
    bool stats = false, ai = false, armor = false, weapons = false;
    int ai_rate = 2;
};

enum Strength { Rat = 0, Rabbit = 1, CatOrDog = 2, BigDog = 3, Wolf = 4 };

constexpr int kRegularExtraCap = 6;
constexpr int kBossExtraCap = 2;
constexpr int kConcurrentExtraCap = 8;
constexpr int kActorCap = 32;
constexpr float kHumanAllyWeight = 1.4f;
constexpr float kBotAllyWeight = 0.35f;

struct Factors {
    float vitality = 1.0f;
    float damage = 1.0f;
    float armor = 1.0f;
    float ai = 0.0f;
};

enum AITweak { NoTweak = 0, AggressionTweak = 1, GroundAggressionTweak = 2, FollowupTweak = 3 };
constexpr uint32_t kUnspecifiedUnit = std::numeric_limits<uint32_t>::max();

// Shared object IDs make this occasional variation identical on every peer.
// No random rolls or party-size changes may turn a unit into a new AI build.
extern "C" AITweak lich_party_TweakForUnit(uint32_t shared_id);

extern "C" float lich_party_HumanAIAmount(int participants);
extern "C" float lich_party_AIAmount(int humans, double pressure, int rate);

extern "C" float lich_party_ExtraPlayers(int participants);

// Fixed twentieths keep mixed-party stat weights exact. The main
// human is the unchanged baseline; each additional human weighs four bots.
extern "C" int lich_party_PartyAllyUnits(int humans, int bots);

extern "C" float lich_party_EffectivePartySize(int humans, int bots);

extern "C" float lich_party_ExtraPlayersForParty(int humans, int bots);

// Preserve authored species, stats and difficulty. These are independent
// multipliers; vitality is effective health, not health bars above 100%.
extern "C" Factors lich_party_ForExtraPlayers(float extra, int ai_humans, bool boss, int strength, bool stats, bool ai_enabled, uint32_t shared_id);

// Legacy callers retain the original unweighted participant model.
extern "C" Factors lich_party_ForPlayers(int participants, bool boss, int strength, bool stats, bool ai_enabled, uint32_t shared_id);

extern "C" Factors lich_party_ForParty(int humans, int bots, bool boss, int strength, bool stats, bool ai_enabled, uint32_t shared_id);

// Counts grow eagerly, then logarithmically. Unlike stat scaling, another
// human contributes two bots here. Round only after the species/boss factor.
extern "C" int lich_party_ExtraEnemiesForParty(int humans, int bots, int original_count, bool boss, int strength);
}  // namespace CampaignDifficulty

// Deterministic encounter equipment plans. Apache-2.0.

#include <algorithm>
#include <cmath>
#include <cstdint>

namespace CampaignEquipment {
enum Region { Front = 1, Back = 2, Head = 4, LeftForearm = 8, RightForearm = 16,
              LeftShoulder = 32, RightShoulder = 64, LeftThigh = 128, RightThigh = 256 };
constexpr int kAllRegions = 511;
enum Weapon { Unarmed = 0, Dagger = 1, Sword = 3, Spear = 4 };
struct Plan { int armor_regions = 0; Weapon weapon = Unarmed; };
extern "C" uint32_t lich_loadout_Mix(uint32_t value);
extern "C" double lich_loadout_Roll(uint32_t seed, uint32_t stream);
// Cubic onset, followed by a logarithmically slowing approach to saturation.
extern "C" double lich_loadout_Ease(double amount, double delay, double softness);
extern "C" double lich_loadout_Intensity(double effective_pressure, float weighted_allies);
extern "C" double lich_loadout_ArmoredFraction(double intensity);
// Material ranks follow the same frozen encounter intensity as coverage. Use a
// separate deterministic draw per slot so mixed suits are possible.
extern "C" int lich_loadout_ArmorTier(uint32_t seed, unsigned slot, double intensity);
extern "C" double lich_loadout_ArmedFraction(double intensity);
// Attach matrices include inverse bind translation but no character scale.
// Retarget offsets around the reference bone anchor, not around model origin.
extern "C" float lich_loadout_RetargetAnchor(float position, float reference_bind, float reference_com, float reference_scale, float target_bind, float target_com, float target_scale, float target_model_scale);
extern "C" Plan lich_loadout_ForUnit(uint32_t seed, double intensity, bool armor, bool weapons, bool wolf);
extern "C" int lich_loadout_Pieces(int mask);
extern "C" uint32_t lich_loadout_ExtraSeed(uint32_t source, uint32_t hotspot, int goal, int slot);
extern "C" int lich_loadout_ArmedCount(int count, double intensity);
extern "C" Weapon lich_loadout_WaveWeapon(uint32_t base, int slot, int count, double intensity, bool wolf);
}  // namespace CampaignEquipment

// Shared currency for wave composition, authored encounters and AI loadouts. Apache-2.0.

namespace DifficultyDirector {
// Nibbles store purchased ranks in the save. Preserve their order.
enum Option { Endurance, Power, Training, Protection, Armament, ThrowDistance, ThrowSpeed, OptionCount };
constexpr int limits[] = {12, 8, 6, 9, 3, 6, 6};
extern "C" int lich_director_Rank(int plan, Option option);
// A dagger costs one point. Replacing it with a sword, then a spear,
// costs four more points at each step.
extern "C" int lich_director_RankPrice(Option option, int rank);
extern "C" int lich_director_Cost(int plan);
extern "C" int lich_director_Options(const CampaignDifficulty::Sample& s);
extern "C" int lich_director_Credits(const CampaignDifficulty::Sample& s);
extern "C" int lich_director_Buy(int credits, int options, uint32_t seed);
extern "C" CampaignDifficulty::Factors lich_director_Factors(int plan, float pressure, int ai_rate);
extern "C" CampaignEquipment::Plan lich_director_Equipment(int plan, uint32_t seed, int reserved);
}

#include <Online/friendly_progression.h>
// Borrow the original inline API from all three translation units that use it.
// Arithmetic and ordering live in src/economy.rs.
// Preserve every caller's C++ signature and stored slot index.
#ifndef LICH_ARMOR_API
#define LICH_ARMOR_API
#include <array>
#include <string>
class Object;
namespace ArmorProtection {
void ApplyMaterial(Object&,int);
enum Material {Wood=1, Chitin=2, Dog=3, Grey=4, Leather=Wood, Reinforced=Chitin, Metal=Dog};
using Coverage=std::array<int,9>;
extern "C" {
bool lich_armor_guard(unsigned);
int lich_material_next(unsigned,int);
int lich_material_restore(unsigned,int,bool);
const char* lich_material_name(int);
int lich_material(const char*,size_t,int);
float lich_armor_rating(const int*);
}
}
#endif

#include <algorithm>
#include <cmath>
#include <cstddef>
namespace FriendlyProgression {
struct RankGains {
    double first, minimum;
    double Next(int) const;
    double Total(int) const;
};
struct Wallet {
    static constexpr double kMaxExactXP = 9007199254740991.;
    double held = 0., pooled = 0., commit_amount = 0.;
    unsigned commit_serial = 0;
    void Earn(double, bool);
    void Lose(double, bool);
    void Commit();
};
struct LichInjury {unsigned seat; int quote; double missing, cost;};
static_assert(sizeof(RankGains)==16 && sizeof(Wallet)==32 && offsetof(Wallet,commit_serial)==24 &&
              sizeof(LichInjury)==24 && offsetof(LichInjury,missing)==8);
extern "C" {
double lich_gain_next(RankGains,int);
double lich_gain_total(RankGains,int);
float lich_gain_factor(RankGains,int,bool);
float lich_fall_factor(RankGains,int);
int lich_stat_price(int,double,double,double);
int lich_armor_price(unsigned,int);
int lich_recruit_price(int,double,double);
double lich_reward_chance(int);
double lich_reward_budget(int,double);
double lich_reward_ratio(double,double);
double lich_reward(double,double,double,double,double,double);
void lich_earn(Wallet*,double,bool);
void lich_lose(Wallet*,double,bool);
void lich_commit(Wallet*);
int lich_heal_ceiling(unsigned,double,double);
int lich_heal_price(float,bool,int);
void lich_heal_all(LichInjury*,size_t,double);
}
constexpr int kMaxRank=50, kMinimumGainRank=20;

}

#include <Online/session_saves.h>
#include <Online/survival_equipment.h>
#include <Scripting/angelscript/lobby_bindings.h>
#include <Scripting/angelscript/add_on/scriptarray/scriptarray.h>

#include <UserInput/keyTranslator.h>
#include <UserInput/input.h>

#include <Graphics/textures.h>
#include <Graphics/render_backend.h>
#include <Graphics/Vulkan/vk_ngx.h>
#include <Graphics/Vulkan/vk_rt.h>
#include <Graphics/sky.h>
#include <Graphics/particles.h>
#include <Graphics/bonetransform.h>
#include <Graphics/flares.h>

#include <Math/enginemath.h>
#include <Math/mat3.h>
#include <Math/mat4.h>
#include <Math/vec2math.h>
#include <Math/vec3math.h>
#include <Math/ivec2math.h>
#include <Math/ivec3.h>
#include <Math/ivec4.h>

#include <Internal/common.h>
#include <Internal/file_descriptor.h>
#include <Internal/dialogues.h>
#include <Internal/config.h>
#include <Internal/filesystem.h>
#include <Internal/profiler.h>
#include <Internal/modloading.h>
#include <Internal/message.h>
#include <Internal/varstring.h>

#include <Online/online.h>

#include <Online/online_utility.h>
#include <Online/online_datastructures.h>

#include <Scripting/scriptlogging.h>
#include <Scripting/angelscript/add_on/scriptarray/scriptarray.h>

#include <Main/scenegraph.h>
#include <Game/level.h>
#include <Main/engine.h>

#include <GUI/dimgui/settings_screen.h>
#include <GUI/progression_ui.h>
#include <GUI/IMUI/im_image.h>
#include <GUI/gui.h>
#include <GUI/player_menu_context.h>

#include <Utility/strings.h>
#include <Utility/assert.h>

#include <Editors/map_editor.h>
#include <Editors/actors_editor.h>

#include <Compat/compat.h>
#include <AI/navmesh.h>
#include <Version/version.h>
#include <Memory/allocation.h>
#include <Steam/steamworks.h>
#include <Asset/Asset/levelinfo.h>

#include <angelscript.h>
#include <imgui.h>
#include <GUI/dimgui/imgui_impl_sdl_gl3.h>

#include <cmath>
#include <iostream>
#include <sstream>
#include <stack>

#ifdef max
#undef max
#endif

extern std::stack<ASContext*> active_context_stack;
extern Timer game_timer;
extern Timer ui_timer;
extern Config default_config;

static_assert(sizeof(uint32_t)==4, "Check socket_id_invalid storage");
static_assert(SOCKET_ID_INVALID == 0xFFFFFFFFu, "Invalid socket value");

// Function implementation with native calling convention

float AS_GetMoveXAxis(int controller_id);

float AS_GetMoveYAxis(int controller_id);

void AS_ActivateKeyboardEvents();

void AS_DeactivateKeyboardEvents();

const std::string AS_GetClipboard();

void AS_SetClipboard(const std::string& text);

void AS_StartTextInput();

void AS_StopTextInput();

float AS_GetLookXAxis(int controller_id);

float AS_GetLookYAxis(int controller_id);

void AS_SetGrabMouse(bool grab);

bool AS_GetDebugKeysEnabled();

bool AS_EditorEnabled();

std::string AS_GetStringDescriptionForBinding(const std::string& type, const std::string& name);

void ASDisplayError(const std::string& title, const std::string& contents);

float as_min(float a, float b);

float as_max(float a, float b);

int as_min_int(int a, int b);

int as_max_int(int a, int b);

float asPow(float a, float b);

// As AngelScript doesn't allow bitwise manipulation of float types we'll provide a couple of
// functions for converting float values to IEEE 754 formatted values etc. This also allow us to
// provide a platform agnostic representation to the script so the scripts don't have to worry
// about whether the CPU uses IEEE 754 floats or some other representation
float fpFromIEEE(asUINT raw);
asUINT fpToIEEE(float fp);
double fpFromIEEE(asQWORD raw);
asQWORD fpToIEEE(double fp);

static_assert(sizeof(uint32_t)==4, "Check uint32max storage");
static_assert(UINT32MAX == 0xFFFFFFFFu, "Unsigned limit");

#include "Math/quaternions.h"

/*
static void quatquatmultgeneric(asIScriptGeneric *gen) {
    quaternion *a = (quaternion*)gen->GetObject();
    quaternion *b = (quaternion*)gen->GetArgObject(0);
    quaternion prod = (*a)*(*b);
    gen->SetReturnObject(&prod);
}
*/

quaternion ASQuatMix(const quaternion& a, const quaternion& b, float alpha);

void AttachQuaternionFuncs(ASContext* context);


bool ASLoadFile(const std::string& path);

std::string ASGetFileLine();

void ASStartWriteFile();

void ASAddFileString(const std::string& str);

bool ASWriteFile(const std::string& path);

bool ASWriteFileKeepBackup(const std::string& path);

bool ASWriteFileToWriteDir(const std::string& path);

std::string ASGetLocalizedDialoguePath(const std::string& path);

void ASSetRotationPart(mat4 val, mat4* self);

mat4 ASGetRotationPart(mat4* self);

mat4 AStranspose(mat4 mat);

mat4 ASinvert(mat4 mat);

void AttachMatrixFuncs(ASContext* context);

void AttachVec3Funcs(ASContext* context);

void AttachVec2Funcs(ASContext* context);

void AttachVec4Funcs(ASContext* context);

void AttachIVec2Funcs(ASContext* context);

void AttachIVec3Funcs(ASContext* context);

void AttachIVec4Funcs(ASContext* context);

#include "Graphics/camera.h"
#include <Graphics/local_viewport.h>
#include <Physics/bulletworld.h>

Camera* GetCamera(int* id);

// Lobby screens are one-based. HUD images use bottom-left window pixels,
// even when a split view renders at a different internal resolution.

#include "Internal/timer.h"

#include "Physics/physics.h"

#include "Sound/sound.h"

void ASReloadMods();

const int as_sound_priority_max = _sound_priority_max;
const int as_sound_priority_very_high = _sound_priority_very_high;
const int as_sound_priority_high = _sound_priority_high;
const int as_sound_priority_med = _sound_priority_med;
const int as_sound_priority_low = _sound_priority_low;

void ASConnectParticles(unsigned a, unsigned b);

void ASTintParticle(unsigned id, const vec3& color);


void ASStartStopwatch();

void ASStopAndReportStopwatch();

void ASEnterTelemetryZone(const std::string& str);

void ASLeaveTelemetryZone();

/*void ASEnterTelemetryZoneProfiler( const std::string& str ) {
    LOGI << str << std::endl;
}

void ASLeaveTelemetryZoneProfiler() {
    LOGI << "Leave" << std::endl;
}*/

#include "Graphics/pxdebugdraw.h"

const int _delete_on_draw_val = _delete_on_draw;
const int _delete_on_update_val = _delete_on_update;
const int _persistent_val = _persistent;
const int _fade_val = _fade;

int ASDebugDrawRibbon2(int lifespan_int);

void ASDebugDrawClear(int which);

void ASDebugText(std::string key, std::string text, float time);

void ASSetTranslation(Object* obj, const vec3& vec);

bool ASIsSelected(Object* obj);

void ASSetSelected(Object* obj, bool val);

void ASSetEnabled(Object* obj, bool val);

void ASSetCollisionEnabled(Object* obj, bool val);

bool ASGetEnabled(Object* obj);

void ASDeselectAll();

CScriptArray* ASGetSelected();

void ASSetScale(Object* obj, const vec3& vec);

void ASSetRotation(Object* obj, const quaternion& quat);

void ASSetTranslationRotationFast(Object* obj, const vec3& vec, const quaternion& quat);

quaternion ASGetRotation(Object* obj);

EntityType ASGetType(Object* obj);

CScriptArray* ASGetObjectIDArrayType(int type);

CScriptArray* ASGetObjectIDArray();

void ASDeleteObjectID(int val);

void ASQueueDeleteObjectID(int val);

// Overgrowth Online (host): share an object a level script made while the level
// loaded (ASCreateObject shares only after the level started), so clients and
// late joiners have it under its id
void AS_Online_AnnounceObject(int id, const std::string& path);

int ASCreateObject2(const std::string& path);

int ASDuplicateObject(const Object* obj);

void ASSetPlayer(Object* obj, bool val);

bool ASGetPlayer(Object* obj);

int ASGetNumPaletteColors(Object* obj);

void SetPaletteColor(Object* obj, int which, const vec3& color);

void SetTint(Object* obj, const vec3& color);

bool ConnectTo(Object* obj, Object* other);

bool Disconnect(Object* obj, Object* other);

void AttachItem(Object* movement_object_base, Object* item_object_base, int type, bool mirrored);

ScriptParams* GetScriptParams(Object* obj);

std::string GetLabel(Object* obj);

void ASUpdateScriptParams(Object* obj);

void SetBit(int* flags, int bit, bool val);

void ASSetCopyable(Object* obj, bool val);

void ASSetSelectable(Object* obj, bool val);

void ASSetDeletable(Object* obj, bool val);

void ASSetRotatable(Object* obj, bool val);

void ASSetTranslatable(Object* obj, bool val);

void ASSetScalable(Object* obj, bool val);

void ASSetEditorLabel(Object* obj, std::string value);

std::string ASGetEditorLabel(Object* obj);

void ASSetEditorLabelScale(Object* obj, float scale);

float ASGetEditorLabelScale(Object* obj);

mat4 ASGetTransform(Object* object);

CScriptArray* ASGetChildren(Object* obj);

void ASClearTemporaryDecals();

void ResetLevel();

int ASGetNumCharacters();

int ASGetNumHotspots();

void Breakpoint(int val);

MovementObject* ASReadCharacter(int which);

Hotspot* ASReadHotspot(int which);

MovementObject* ASReadCharacterID(int which);

int ASGetNumItems();

ItemObject* ASReadItem(int which);

ItemObject* ASReadItemID(int which);

EnvObject* ASReadEnvObjectID(int which);

bool ASObjectExists(int which);

bool ASMovementObjectExists(int id);

bool ASIsGroupDerived(int id);

#include "Scripting/angelscript/add_on/scriptarray/scriptarray.h"

void GetCharacters(CScriptArray* array);

void GetCharactersInHull(std::string path, mat4 transform, CScriptArray* array);

void GetObjectsInHull(std::string path, mat4 transform, CScriptArray* array);

#include "Objects/movementobject.h"
#include "Objects/itemobject.h"

bool ASDoesItemFitInItem(int a, int b);

float ASGetFriction(const vec3& pos);

void ASSetPaused(bool paused);

int ASFindFirstCharacterInGroup(int id);

#include "Game/level.h"

void ASClearUndoHistory();

void ASRibbonItemSetEnabled(const std::string& str, bool val);

void ASRibbonItemSetToggled(const std::string& str, bool val);

void ASRibbonItemFlash(const std::string& str);

bool ASMediaMode();

void ASSetMediaMode(bool val);

bool AS_ImGui_Begin(const std::string& name, int flags);

bool AS_ImGui_Begin2(const std::string& name, bool& open, int flags);

void AS_ImGui_End();

bool AS_ImGui_BeginChild(const std::string& str_id, const vec2& size, bool border, int extra_flags);

bool AS_ImGui_BeginChild2(unsigned int id, const vec2& size, bool border, int extra_flags);

void AS_ImGui_EndChild();

float AS_ImGui_GetContentRegionAvailWidth();

float AS_ImGui_GetWindowContentRegionWidth();

float AS_ImGui_GetWindowWidth();

float AS_ImGui_GetWindowHeight();

bool AS_ImGui_IsWindowCollapsed();

bool AS_ImGui_IsWindowAppearing();

void AS_ImGui_SetWindowFontScale(float scale);

void AS_ImGui_SetNextWindowPos(const vec2& pos, int cond);

void AS_ImGui_SetNextWindowPosCenter(int cond);

void AS_ImGui_SetNextWindowSize(const vec2& size, int cond);

void AS_ImGui_SetNextWindowContentSize(const vec2& size);

void AS_ImGui_SetNextWindowContentWidth(float width);

void AS_ImGui_SetNextWindowCollapsed(bool collapsed, int cond);

void AS_ImGui_SetNextWindowFocus();

void AS_ImGui_SetWindowPos(const vec2& pos, int cond);

void AS_ImGui_SetWindowSize(const vec2& size, int cond);

void AS_ImGui_SetWindowCollapsed(bool collapsed, int cond);

void AS_ImGui_SetWindowFocus();

void AS_ImGui_SetWindowPos2(const std::string& name, const vec2& pos, int cond);

void AS_ImGui_SetWindowSize2(const std::string& name, const vec2& size, int cond);

void AS_ImGui_SetWindowCollapsed2(const std::string& name, bool collapsed, int cond);

void AS_ImGui_SetWindowFocus2(const std::string& name);

float AS_ImGui_GetMouseWheel();

float AS_ImGui_GetScrollX();

float AS_ImGui_GetScrollY();

float AS_ImGui_GetScrollMaxX();

float AS_ImGui_GetScrollMaxY();

void AS_ImGui_SetScrollX(float scroll_x);

void AS_ImGui_SetScrollY(float scroll_y);

void AS_ImGui_SetScrollHere(float center_y_ratio = 0.5f);

void AS_ImGui_SetScrollFromPosY(float pos_y, float center_y_ratio = 0.5f);

void AS_ImGui_SetKeyboardFocusHere(int val);

void AS_ImGui_PushStyleColor(int idx, const vec4& color);

void AS_ImGui_PopStyleColor(int count);

void AS_ImGui_PushStyleVar(int idx, float val);

void AS_ImGui_PushStyleVar2(int idx, const vec2& value);

void AS_ImGui_PushStyleVar3(int idx, bool value);

void AS_ImGui_PushStyleVar4(int idx, int value);

void AS_ImGui_BeginDisabled(bool is_disabled);

void AS_ImGui_EndDisabled(bool is_disabled);

void AS_ImGui_PopStyleVar(int count);

uint32_t AS_ImGui_GetColorU32(uint32_t idx, float alpha_mul);

uint32_t AS_ImGui_GetColorU32_2(const vec3& col);

uint32_t AS_ImGui_GetColorU32_3(const vec4& col);

uint32_t AS_ImGui_GetColorU32_4(float r, float g, float b, float alpha_mul);

void AS_ImGui_PushItemWidth(float val);

void AS_ImGui_PopItemWidth();

float AS_ImGui_CalcItemWidth();

void AS_ImGui_PushTextWrapPos(float wrap_pos_x);

void AS_ImGui_PopTextWrapPos();

void AS_ImGui_PushAllowKeyboardFocus(bool allow_keyboard_focus);

void AS_ImGui_PopAllowKeyboardFocus();

void AS_ImGui_PushButtonRepeat(bool repeat);

void AS_ImGui_PopButtonRepeat();

void AS_ImGui_Separator();

void AS_ImGui_SameLine(float pos_x, float spacing_w);

void AS_ImGui_NewLine();

void AS_ImGui_Spacing();

void AS_ImGui_Dummy(const vec2& size);

void AS_ImGui_Indent(float indent_w);

void AS_ImGui_Unindent(float indent_w);

void AS_ImGui_BeginGroup();

void AS_ImGui_EndGroup();

float AS_ImGui_GetCursorPosX();

float AS_ImGui_GetCursorPosY();

void AS_ImGui_SetCursorPos(const vec2& local_pos);

void AS_ImGui_SetCursorPosX(float x);

void AS_ImGui_SetCursorPosY(float y);

void AS_ImGui_SetCursorScreenPos(const vec2& pos);

void AS_ImGui_AlignTextToFramePadding();

float AS_ImGui_GetTextLineHeight();

float AS_ImGui_GetTextLineHeightWithSpacing();

float AS_ImGui_GetFrameHeight();

float AS_ImGui_GetFrameHeightWithSpacing();

void AS_ImGui_Columns(int count, bool border);

void AS_ImGui_Columns2(int count, const std::string& id, bool border);

void AS_ImGui_NextColumn();

int AS_ImGui_GetColumnIndex();

float AS_ImGui_GetColumnOffset(int column_index);

void AS_ImGui_SetColumnOffset(int column_index, float offset_x);

float AS_ImGui_GetColumnWidth(int column_index);

void AS_ImGui_SetColumnWidth(int column_index, float width);

int AS_ImGui_GetColumnsCount();

void AS_ImGui_PushID(const std::string& str);

void AS_ImGui_PushID2(const void* ptr_id);

void AS_ImGui_PushID3(int int_id);

void AS_ImGui_PopID();

unsigned int AS_ImGui_GetID(const std::string& str_id);

unsigned int AS_ImGui_GetID2(const void* ptr_id);

void AS_ImGui_Text(const std::string& str);

void AS_ImGui_TextColored(const vec4& col, const std::string& str);

void AS_ImGui_TextDisabled(const std::string& label);

void AS_ImGui_TextWrapped(const std::string& label);

void AS_ImGui_LabelText(const std::string& str, const std::string& label);

void AS_ImGui_Bullet();

void AS_ImGui_BulletText(const std::string& label);

bool AS_ImGui_Button(const std::string& label, const vec2& size);

bool AS_ImGui_SmallButton(const std::string& label);

bool AS_ImGui_InvisibleButton(const std::string& str_id, const vec2& size);

void AS_ImGui_Image(const TextureAssetRef& user_texture_ref, const vec2& size, const vec2& uv0, const vec2& uv1, const vec4& tint_color, const vec4& border_color);

bool AS_ImGui_ImageButton(const TextureAssetRef& user_texture_ref, const vec2& size, const vec2& uv0, const vec2& uv1, int frame_padding, const vec4& background_color, const vec4& tint_color);

bool AS_ImGui_Checkbox(const std::string& label, bool& value);

bool AS_ImGui_CheckboxFlags(const std::string& label, unsigned int& flags, unsigned int flags_value);

bool AS_ImGui_RadioButton(const std::string& label, bool active);

bool AS_ImGui_RadioButton2(const std::string& label, int& value, int v_button);

bool AS_ImGui_BeginCombo(const std::string& label, const std::string& preview_value, int flags);

void AS_ImGui_EndCombo();

bool AS_ImGui_Combo(const std::string& label, int& current_item, const CScriptArray& items, int height_in_items);

bool AS_ImGui_Combo2(const std::string& label, int& current_item, const std::string& items_separated_by_zeros, int height_in_items);

bool AS_ImGui_ColorButton(const vec4& color, bool small_height, bool outline_border);

bool AS_ImGui_ColorButton2(const std::string& desc, const vec4& color, ImGuiColorEditFlags flags, const vec2& size);

bool AS_ImGui_ColorEdit3(const std::string& label, vec3& color);

bool AS_ImGui_ColorEdit4(const std::string& label, vec4& color, bool show_alpha);

bool AS_ImGui_ColorEdit4_2(const std::string& label, vec4& color, ImGuiColorEditFlags flags);

bool AS_ImGui_ColorPicker3(const std::string label, vec3& color, int flags);

bool AS_ImGui_ColorPicker4(const std::string label, vec4& color, int flags);

void AS_ImGui_ColorEditMode(int mode);

bool AS_ImGui_DragFloat(const std::string& label, float& value, float v_speed, float v_min, float v_max, const std::string& display_format, float power);

bool AS_ImGui_DragFloat2_Vector(const std::string& label, vec2& value, float v_speed, float v_min, float v_max, const std::string& display_format, float power);

bool AS_ImGui_DragFloat3_Vector(const std::string& label, vec3& value, float v_speed, float v_min, float v_max, const std::string& display_format, float power);

bool AS_ImGui_DragFloat4_Vector(const std::string& label, vec4& value, float v_speed, float v_min, float v_max, const std::string& display_format, float power);

bool AS_ImGui_DragFloatRange2_Vector(const std::string& label, float& v_current_min, float& v_current_max, float v_speed, float v_min, float v_max, const std::string& display_format);

bool AS_ImGui_DragFloatRange2_Vector2(const std::string& label, float& v_current_min, float& v_current_max, float v_speed, float v_min, float v_max, const std::string& display_format, const std::string& display_format_max, float power);

bool AS_ImGui_DragInt(const std::string& label, int& value, float v_speed, int v_min, int v_max, const std::string& display_format);

bool AS_ImGui_DragInt2_Vector(const std::string& label, ivec2& value, float v_speed, int v_min, int v_max, const std::string& display_format);

bool AS_ImGui_DragInt3_Vector(const std::string& label, ivec3& value, float v_speed, int v_min, int v_max, const std::string& display_format);

bool AS_ImGui_DragInt4_Vector(const std::string& label, ivec4& value, float v_speed, int v_min, int v_max, const std::string& display_format);

bool AS_ImGui_DragIntRange2_Vector(const std::string& label, int& v_current_min, int& v_current_max, float v_speed, int v_min, int v_max, const std::string& display_format);

bool AS_ImGui_DragIntRange2_Vector2(const std::string& label, int& v_current_min, int& v_current_max, float v_speed, int v_min, int v_max, const std::string& display_format, const std::string& display_format_max);

const int kBufSize = 262144;


bool AS_ImGui_InputText(const std::string& label, int flags);

std::string AS_ImGui_GetTextBuf();

void AS_ImGui_SetTextBuf(const std::string& contents);

bool AS_ImGui_InputText2(const std::string& label, std::string& text_buffer, int buffer_size, int flags);

int ImGui_TextInputCallback(ImGuiInputTextCallbackData* data);

bool AS_ImGui_InputTextMultiline(const std::string& label, const vec2& size, int flags);

bool AS_ImGui_InputTextMultiline2(const std::string& label, std::string& text_buffer, int buffer_size, const vec2& size, int flags);

bool AS_ImGui_InputFloat(const std::string& label, float& value, float step, float step_fast, const char* format, int extra_flags);

bool AS_ImGui_InputFloat2_Vector(const std::string& label, vec2& value, const char* format, int extra_flags);

bool AS_ImGui_InputFloat3_Vector(const std::string& label, vec3& value, const char* format, int extra_flags);

bool AS_ImGui_InputFloat4_Vector(const std::string& label, vec4& value, const char* format, int extra_flags);

bool AS_ImGui_InputInt(const std::string& label, int& value, int step, int step_fast, int extra_flags);

bool AS_ImGui_SliderFloat(const std::string& label, float& v, float v_min, float v_max, const std::string& display_format, float power);

bool AS_ImGui_SliderFloat2(const std::string& label, vec2& v, float v_min, float v_max, const std::string& display_format, float power);

bool AS_ImGui_SliderFloat3(const std::string& label, vec3& v, float v_min, float v_max, const std::string& display_format, float power);

bool AS_ImGui_SliderFloat4(const std::string& label, vec4& v, float v_min, float v_max, const std::string& display_format, float power);

bool AS_ImGui_SliderAngle(const std::string& label, float& v_rad, float v_degrees_min, float v_degrees_max);

bool AS_ImGui_SliderInt(const std::string& label, int& v, int v_min, int v_max, const std::string& display_format);

bool AS_ImGui_SliderInt2(const std::string& label, ivec2& v, int v_min, int v_max, const std::string& display_format);

bool AS_ImGui_SliderInt3(const std::string& label, ivec3& v, int v_min, int v_max, const std::string& display_format);

bool AS_ImGui_SliderInt4(const std::string& label, ivec4& v, int v_min, int v_max, const std::string& display_format);

bool AS_ImGui_TreeNode(const std::string& label);

bool AS_ImGui_TreeNode2(const std::string& str_id, const std::string& label);

bool AS_ImGui_TreeNode3(const void* ref, int typeId, const std::string& label);

bool AS_ImGui_TreeNodeEx(const std::string& label, int flags);

bool AS_ImGui_TreeNodeEx2(const std::string& str_id, int flags, const std::string& label);

bool AS_ImGui_TreeNodeEx3(const void* ref, int flags, const std::string& label);

void AS_ImGui_TreePush();

void AS_ImGui_TreePush2(const std::string& str_id);

void AS_ImGui_TreePush3(const void* ref, int typeId);

void AS_ImGui_TreePop();

void AS_ImGui_TreeAdvanceToLabelPos();

float AS_ImGui_GetTreeNodeToLabelSpacing();

void AS_ImGui_SetNextTreeNodeOpen(bool is_open, int cond);

bool AS_ImGui_CollapsingHeader(const std::string& label, int flags);

bool AS_ImGui_CollapsingHeader2(const std::string& label, bool& is_open, int flags);

bool AS_ImGui_Selectable(const std::string& name, bool selected, int flags, const vec2& size);

bool AS_ImGui_SelectableToggle(const std::string& name, bool& selected, int flags, const vec2& size);

bool AS_ImGui_ListBox(const std::string& label, int& current_item, const CScriptArray& items, int height_in_items);

bool AS_ImGui_ListBoxHeader(const std::string& label);

bool AS_ImGui_ListBoxHeader2(const std::string& label, const vec2& size);

bool AS_ImGui_ListBoxHeader3(const std::string& label, int items_count, int height_in_items);

void AS_ImGui_ListBoxFooter();

void AS_ImGui_SetTooltip(const std::string& text);

void AS_ImGui_BeginTooltip();

void AS_ImGui_EndTooltip();

bool AS_ImGui_BeginMenuBar();

void AS_ImGui_EndMenuBar();

bool AS_ImGui_BeginMenu(const std::string& label, bool enabled);

void AS_ImGui_EndMenu();

bool AS_ImGui_MenuItem(const std::string& label, bool selected, bool enabled);

void AS_ImGui_OpenPopup(const std::string& str_id);

void AS_ImGui_OpenPopupOnItemClick(const std::string& label, int mouse_button);

bool AS_ImGui_BeginPopup(const std::string& str_id);

bool AS_ImGui_BeginPopupModal(const std::string& name, int flags);

bool AS_ImGui_BeginPopupModal2(const std::string& name, bool& open, int flags);

bool AS_ImGui_BeginPopupContextItem(const std::string& str_id, int mouse_button);

bool AS_ImGui_BeginPopupContextWindow(bool also_over_items, int mouse_button);

bool AS_ImGui_BeginPopupContextWindow2(bool also_over_items, const std::string& str_id, int mouse_button);

bool AS_ImGui_BeginPopupContextVoid(int mouse_button);

bool AS_ImGui_BeginPopupContextVoid2(const std::string& str_id, int mouse_button);

void AS_ImGui_EndPopup();

bool AS_ImGui_IsPopupOpen(const std::string& str_id);

bool AS_ImGui_IsAnyPopupOpen();

bool AS_ImGui_IsItemFocused();
void AS_ImGui_PushMenuFont(bool heading);
void AS_ImGui_PopFont();

void AS_ImGui_CloseCurrentPopup();

bool AS_ImGui_IsItemHovered();

bool AS_ImGui_IsItemHoveredRect();

bool AS_ImGui_IsItemActive();

bool AS_ImGui_IsItemClicked(int mouse_button);

bool AS_ImGui_IsItemVisible();

bool AS_ImGui_IsAnyItemHovered();

bool AS_ImGui_IsAnyItemActive();

void AS_ImGui_SetItemAllowOverlap();

bool AS_ImGui_IsWindowHovered();

bool AS_ImGui_IsWindowFocused();

bool AS_ImGui_IsRootWindowFocused();

bool AS_ImGui_IsRootWindowOrAnyChildFocused();

bool AS_ImGui_IsRootWindowOrAnyChildHovered();

bool AS_ImGui_IsRectVisible(const vec2& size);

bool AS_ImGui_IsRectVisible2(const vec2& rect_min, const vec2& rect_max);

bool AS_ImGui_WantCaptureMouse();

bool AS_ImGui_IsPosHoveringAnyWindow(const vec2& pos);

float AS_ImGui_GetTime();

int AS_ImGui_GetFrameCount();

std::string AS_ImGui_GetStyleColorName(int idx);
//
// vec2 AS_ImGui_CalcItemRectClosestPoint(const vec2& pos, bool on_edge, float outward) {
//    ImVec2 temp_pos(pos[0], pos[1]);
//    ImVec2 result = ImGui::CalcItemRectClosestPoint(temp_pos, on_edge, outward);
//    return vec2(result.x, result.y);
//}

void AS_ImGui_CalcListClipping(int items_count, float items_height, int& out_items_display_start, int& out_items_display_end);

bool AS_ImGui_BeginChildFrame(unsigned int id, const vec2& size, int extra_flags);

void AS_ImGui_EndChildFrame();

unsigned int AS_ImGui_ColorConvertFloat4ToU32(const vec4& value);

void AS_ImGui_ColorConvertRGBtoHSV(float r, float g, float b, float& out_h, float& out_s, float& out_v);

void AS_ImGui_ColorConvertHSVtoRGB(float h, float s, float v, float& out_r, float& out_g, float& out_b);

int AS_ImGui_GetKeyIndex(int imgui_key);

bool AS_ImGui_IsKeyDown(int key_index);

bool AS_ImGui_IsKeyPressed(int key_index, bool repeat);

bool AS_ImGui_IsKeyReleased(int key_index);

bool AS_ImGui_IsMouseDown(int button);

bool AS_ImGui_IsMouseClicked(int button, bool repeat);

bool AS_ImGui_IsMouseDoubleClicked(int button);

bool AS_ImGui_IsMouseReleased(int button);

bool AS_ImGui_IsMouseHoveringWindow();

bool AS_ImGui_IsMouseHoveringAnyWindow();

bool AS_ImGui_IsMouseHoveringRect(const vec2& r_min, const vec2& r_max, bool clip);

bool AS_ImGui_IsMouseDragging(int button, float lock_threshold);

void AS_ImGui_ResetMouseDragDelta(int button);

int AS_ImGui_GetMouseCursor();

void AS_ImGui_SetMouseCursor(int type);

void AS_ImGui_CaptureKeyboardFromApp(bool capture);

void AS_ImGui_CaptureMouseFromApp(bool capture);

std::string AS_ImGui_GetClipboardText();

void AS_ImGui_SetClipboardText(const std::string& text);

bool ImGui_TryGetWindowDrawList(ImDrawList** draw_list);

void AS_ImDrawList_AddLine(const vec2& a, const vec2& b, uint32_t col, float thickness);

void AS_ImDrawList_AddRect(const vec2& a, const vec2& b, uint32_t col, float rounding, int rounding_corners_flags, float thickness);

void AS_ImDrawList_AddRectFilled(const vec2& a, const vec2& b, uint32_t col, float rounding, int rounding_corners_flags);

void AS_ImDrawList_AddRectFilledMultiColor(const vec2& a, const vec2& b, uint32_t col_upr_left, uint32_t col_upr_right, uint32_t col_bot_right, uint32_t col_bot_left);

void AS_ImDrawList_AddQuad(const vec2& a, const vec2& b, const vec2& c, const vec2& d, uint32_t col, float thickness);

void AS_ImDrawList_AddQuadFilled(const vec2& a, const vec2& b, const vec2& c, const vec2& d, uint32_t col);

void AS_ImDrawList_AddTriangle(const vec2& a, const vec2& b, const vec2& c, uint32_t col, float thickness);

void AS_ImDrawList_AddTriangleFilled(const vec2& a, const vec2& b, const vec2& c, uint32_t col);

void AS_ImDrawList_AddCircle(const vec2& center, float radius, uint32_t col, int num_segments, float thickness);

void AS_ImDrawList_AddCircleFilled(const vec2& center, float radius, uint32_t col, int num_segments);

void AS_ImDrawList_AddText(const vec2& pos, uint32_t col, const std::string& text);

void AS_ImDrawList_AddImage(const TextureAssetRef& user_texture_ref, const vec2& a, const vec2& b, const vec2& uv_a, const vec2& uv_b, uint32_t tint_color);

void AS_ImDrawList_AddImageQuad(const TextureAssetRef& user_texture_ref, const vec2& a, const vec2& b, const vec2& c, const vec2& d, const vec2& uv_a, const vec2& uv_b, const vec2& uv_c, const vec2& uv_d, uint32_t tint_color);

void AS_ImDrawList_AddImageRounded(const TextureAssetRef& user_texture_ref, const vec2& a, const vec2& b, const vec2& uv_a, const vec2& uv_b, uint32_t tint_color, float rounding, int rounding_corners);

void AS_ImDrawList_AddBezierCurve(const vec2& pos0, const vec2& cp0, const vec2& cp1, const vec2& pos1, uint32_t col, float thickness, int num_segments);

void AS_ImDrawList_PathClear();

void AS_ImDrawList_PathLineTo(const vec2& pos);

void AS_ImDrawList_PathLineToMergeDuplicate(const vec2& pos);

void AS_ImDrawList_PathFillConvex(uint32_t col);

void AS_ImDrawList_PathStroke(uint32_t col, bool closed, float thickness);

void AS_ImDrawList_PathArcTo(const vec2& center, float radius, float a_min, float a_max, int num_segments);

void AS_ImDrawList_PathArcToFast(const vec2& center, float radius, int a_min_of_12, int a_max_of_12);

void AS_ImDrawList_PathBezierCurveTo(const vec2& p1, const vec2& p2, const vec2& p3, int num_segments);

void AS_ImDrawList_PathRect(const vec2& rect_min, const vec2& rect_max, float rounding, int rounding_corners_flags);

void AS_ImGui_DrawSettings();

std::string GetUserPickedWritePath(const std::string& suffix, const std::string& default_path);

std::string GetUserPickedReadPath(const std::string& suffix, const std::string& default_path);

std::string AS_FindShortestPath(const std::string& path);

std::string AS_FindFilePath(const std::string& path);

// Register Dear ImGui functions to be accessible to an angelscript context

const int as_plant_movement_msg = _plant_movement_msg;
const int as_editor_msg = _editor_msg;

void ASPrintCallstack();

void ASSendMessageString(int type, std::string msg);

float ASatof(const std::string& str);

int ASatoi(const std::string& str);

bool AS_Online_IsActive();

// Overgrowth Online: an attack on a character another machine runs (aschar.as NetWasHit)

// Overgrowth Online: a throw, choke or drag takes the grabbed character for its length
bool AS_Online_TakeOver(int char_id, float max_seconds);

void AS_Online_ReleaseTakeOver(int char_id);

void AS_Online_SendKillMessage(uint32_t victim_id, uint32_t killer_id);

void AS_Online_SendChatMessage(const std::string& message);

void AS_Online_SendChatSystemMessage(const std::string& system_message);

void AS_Online_Host();

// Overgrowth Online: building a level together: the session in build mode (paused for everyone)

// Overgrowth Online: Build a level (multiplayer_build_menu.as)

// Overgrowth Online (host): a player's character up at `pos`, facing `facing`, on its machine

void AS_Online_PlaceAvatar(int char_id, const vec3& pos, const vec3& facing);

// Overgrowth Online: a co-op spawn spot for player `index` near `base` (see Online::SafeSpotNear)

// ... and whether there is one (Online::FindSafeSpot; `spot` is set only then)
bool AS_Online_CampaignEncounterDefeated(int hotspot, int goal);
int AS_Online_CampaignHumanCount();
int AS_Online_CampaignPartySize();
int AS_Online_CoopRosterSize();
bool AS_Online_CampaignIsMainCharacter(int avatar);
std::string AS_Online_CampaignWaitingText();
void AS_Online_ChallengeEncounterBegin(const std::string& key);
void AS_CaptureEnemyDifficulty(bool new_match);
int AS_SurvivalDirectorOptions(int team, int& credits);
float AS_EnemyTacticsBoost(int id);
void AS_FreezeSurvivalEnemy(int id, bool allow_weapons);

void AS_ProgressionCampaignLoop();
void AS_ProgressionArenaLoadouts();
float AS_WornArmorRating(int id);
void AS_Online_ChallengeEncounterWin(const std::string& key);
void AS_Online_ChallengeEncounterWipe(const std::string& key);
void AS_Online_ChallengeCompletion(const std::string& key);
int AS_Online_ChallengeReferenceAvatar();
float AS_Online_ChallengePressure();
bool AS_Online_GetEnemyDifficultySample(float& pressure, int& ai_rate, int& humans, int actor);
bool AS_Online_IsDifficultyEnemy(int id);

bool AS_Online_FindSafeSpot(const vec3& base, const vec3& facing, int index, vec3& spot);

// Spectating (Online::CoopSpectateUpdate): whose character we watch while ours
// is down ("" none), and the next player's
std::string AS_Online_Spectating();

void AS_Online_SpectateNext();

void AS_Online_SpectatePrevious();

bool AS_Online_RequestCheckpointRestart(int avatar);

bool AS_Online_OwnPlayerCharacter(int avatar);

int AS_Online_AuthoredArmorRegions(int avatar);

// Our own character choice and colours (mp_character, mp_fur, mp_cloth) again
void AS_Online_RestoreOwnCharacter();

// The file an object was made from ("Data/Items/..."): co-op copies of the host's weapons
std::string AS_Online_ObjectFile(int id);

void AS_Online_Connect(const std::string& ip);

bool AS_Online_IsClient();

void AS_Online_SetAvatarCameraAttachedMode(bool mode);

bool AS_Online_IsAvatarCameraAttached();

bool AS_Online_IsHosting();

void AS_Online_Close();

bool AS_Online_IsLobbyFull();

uint32_t AS_Online_RegisterState(std::string state);

void AS_Online_SendStateToPeer(uint32_t state, uint32_t avatar_id, const CScriptArray& data);

void AS_Online_RegisterStateCallback(uint32_t state, std::string function);

void ASCallStateMPCallback(uint32_t state, std::vector<char>& data);

bool AS_Online_IsValidPlayerName(const std::string& name);

bool AS_Online_NetFrameworkHasFriendInviteOverlay();

// Overgrowth Online: Join a friend (see SteamworksMatchmaking::FriendGames)
bool AS_Online_SteamFriendsAvailable();

// Overgrowth Online: the server browser (Online::PublicGames)
void AS_Online_RequestPublicGames();

std::string AS_Online_PublicGames();

std::string AS_Online_GetVersion();

bool AS_Online_JoinPublicGame(const std::string& lobby);

std::string AS_Online_FriendGames();

bool AS_Online_JoinFriend(const std::string& steam_id);

void AS_Online_ActivateInviteDialog();

void AS_Online_AddSyncState(uint32_t state, const CScriptArray& data);

void AS_Online_SendState(uint32_t state, const CScriptArray& data);

bool AS_Online_HasActiveIncompatibleMods();

std::string AS_Online_GetActiveIncompatibleModsString();

// ---- Overgrowth Online: the script API for mods (Docs/Markdown/Overgrowth Online Script API.md) ----
// Players by the API's ids: the host 0, guests 1.. (-1: none); object ids by this machine's ids

void ASWriteString(SavedChunk* chunk, const std::string& str);

std::string ASReadString(SavedChunk* chunk);

/*******
 *
 * JSON suport
 *
 */

#include "JSON/jsonhelper.h"

std::string AS_GetConfigValueString(std::string string);

float AS_GetConfigValueFloat(const std::string& string);

bool AS_GetConfigValueBool(const std::string& string);

namespace {

}

void AS_SetConfigValueString(std::string key, std::string value);

void AS_SetConfigValueBool(std::string key, bool value);

void AS_SetConfigValueInt(std::string key, int value);

int AS_GetConfigValueInt(std::string string);

void AS_SetConfigValueFloat(std::string key, float value);

int AS_GetMonitorCount();

// Overgrowth Online (RT): what the ray tracing can use on this PC, for the settings menu:
// 1 the Vulkan renderer runs, 2 its GPU ray traces, 4 NVIDIA NRD is there, 8 DLSS Ray
// Reconstruction is, 16 reflections and 32 GI are supported
int AS_RayTracingSupport();

void AS_ReloadStaticValues();

uint32_t AS_GetLengthInBytesForNCodepoints(const std::string& utf8in, uint32_t codepoint_index);

uint32_t AS_GetCodepointCount(const std::string& utf8in);

bool AS_DirectoryExists(std::string& in);

bool AS_FileExists(std::string& in);

// Data parsed from the level structure
struct ASLevelDetails {
    char name[128];
};

uint32_t ASWorkshopSubscribedNotInstalledCount();

uint32_t ASWorkshopDownloadingCount();

uint32_t ASWorkshopDownloadPendingCount();

uint32_t ASWorkshopNeedsUpdateCount();

float ASWorkshopTotalDownloadProgress();

static_assert(sizeof(lc::TreeLayout<std::map<std::string, std::string>>::Node)==96 && sizeof(lc::TreeLayout<std::map<std::string, std::string>>::Value)==64 && __builtin_offsetof(lc::TreeLayout<std::map<std::string, std::string>>::Value,second)==32, "Rust Tree entry");
static_assert(sizeof(lc::TreeLayout<std::map<std::string, int32_t>>::Node)==72 && sizeof(lc::TreeLayout<std::map<std::string, int32_t>>::Value)==40 && __builtin_offsetof(lc::TreeLayout<std::map<std::string, int32_t>>::Value,second)==32, "Rust Tree entry");

void ASStorageSetString(std::string index, std::string value);

bool ASStorageHasString(std::string index);

std::string ASStorageGetString(std::string index);

void ASStorageSetInt32(std::string index, int32_t value);

bool ASStorageHasInt32(std::string index);

int32_t ASStorageGetInt32(std::string index);

// Routine for storing angelscript data over the course of single run.

namespace { namespace check_AS_S_MESSAGE_INFO_TYPE { using lc_type=asSMessageInfo; static_assert(__builtin_offsetof(lc_type, type)==16, "Check AS_S_MESSAGE_INFO_TYPE offset"); } }
namespace { namespace check_AS_S_MESSAGE_INFO_SECTION { using lc_type=asSMessageInfo; static_assert(__builtin_offsetof(lc_type, section)==0, "Check AS_S_MESSAGE_INFO_SECTION offset"); } }
namespace { namespace check_AS_S_MESSAGE_INFO_ROW { using lc_type=asSMessageInfo; static_assert(__builtin_offsetof(lc_type, row)==8, "Check AS_S_MESSAGE_INFO_ROW offset"); } }
namespace { namespace check_AS_S_MESSAGE_INFO_COL { using lc_type=asSMessageInfo; static_assert(__builtin_offsetof(lc_type, col)==12, "Check AS_S_MESSAGE_INFO_COL offset"); } }
namespace { namespace check_AS_S_MESSAGE_INFO_MESSAGE { using lc_type=asSMessageInfo; static_assert(__builtin_offsetof(lc_type, message)==24, "Check AS_S_MESSAGE_INFO_MESSAGE offset"); } }
namespace { namespace check_ALLOCATION_STACK { using lc_type=Allocation; static_assert(__builtin_offsetof(lc_type, stack)==0, "Check ALLOCATION_STACK offset"); } }
namespace { namespace check_PLAYER_STATE_PING { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, ping)==60, "Check PLAYER_STATE_PING offset"); } }
namespace { namespace check_PLAYER_STATE_PLAYERNAME { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, playername)==24, "Check PLAYER_STATE_PLAYERNAME offset"); } }
namespace { namespace check_PLAYER_STATE_OBJECT_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, object_id)==56, "Check PLAYER_STATE_OBJECT_ID offset"); } }
namespace { namespace check_PLAYER_STATE_TEAM { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, team)==12, "Check PLAYER_STATE_TEAM offset"); } }
namespace { namespace check_PLAYER_STATE_PLAYER_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, player_id)==0, "Check PLAYER_STATE_PLAYER_ID offset"); } }
namespace { namespace check_PLAYER_STATE_LOCAL_INDEX { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, local_index)==8, "Check PLAYER_STATE_LOCAL_INDEX offset"); } }
namespace { namespace check_PLAYER_STATE_SCREEN { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, screen)==16, "Check PLAYER_STATE_SCREEN offset"); } }
namespace { namespace check_PLAYER_STATE_IS_BOT { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, is_bot)==21, "Check PLAYER_STATE_IS_BOT offset"); } }
namespace { namespace check_SCENE_GRAPH_LEVEL { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, level)==40, "Check SCENE_GRAPH_LEVEL offset"); } }
namespace { namespace check_ENGINE_CURRENT_MENU_PLAYER { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, current_menu_player)==88, "Check ENGINE_CURRENT_MENU_PLAYER offset"); } }
namespace { namespace check_PLAYER_INPUT_KEY_DOWN { using lc_type=PlayerInput; static_assert(__builtin_offsetof(lc_type, key_down)==8, "Check PLAYER_INPUT_KEY_DOWN offset"); } }
namespace { namespace check_KEY_STATE_DEPTH { using lc_type=KeyState; static_assert(__builtin_offsetof(lc_type, depth)==8, "Check KEY_STATE_DEPTH offset"); } }
namespace { namespace check_CONTEXT_INPUT_ID { using lc_type=PlayerMenuUI::Context; static_assert(__builtin_offsetof(lc_type, input_id)==0, "Check CONTEXT_INPUT_ID offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const std::string, KeyState>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND offset"); } }
namespace { namespace check_KEY_STATE_DEPTH_COUNT { using lc_type=KeyState; static_assert(__builtin_offsetof(lc_type, depth_count)==4, "Check KEY_STATE_DEPTH_COUNT offset"); } }
namespace { namespace check_KEY_STATE_COUNT { using lc_type=KeyState; static_assert(__builtin_offsetof(lc_type, count)==0, "Check KEY_STATE_COUNT offset"); } }
namespace { namespace check_MOUSE_MOUSE_DOWN { using lc_type=Mouse; static_assert(__builtin_offsetof(lc_type, mouse_down_)==180, "Check MOUSE_MOUSE_DOWN offset"); } }
namespace { namespace check_MOUSE_WHEEL_DELTA_Y { using lc_type=Mouse; static_assert(__builtin_offsetof(lc_type, wheel_delta_y_)==164, "Check MOUSE_WHEEL_DELTA_Y offset"); } }
namespace { namespace check_MOUSE_WHEEL_DELTA_X { using lc_type=Mouse; static_assert(__builtin_offsetof(lc_type, wheel_delta_x_)==160, "Check MOUSE_WHEEL_DELTA_X offset"); } }
namespace { namespace check_INPUT_DEBUG_KEYS { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, debug_keys)==1, "Check INPUT_DEBUG_KEYS offset"); } }
namespace { namespace check_ENGINE_CURRENT_ENGINE_STATE { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, current_engine_state_)==368, "Check ENGINE_CURRENT_ENGINE_STATE offset"); } }
namespace { namespace check_ENGINE_STATE_TYPE { using lc_type=EngineState; static_assert(__builtin_offsetof(lc_type, type)==0, "Check ENGINE_STATE_TYPE offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<const int, ReferenceCounter<Input::JoystickStruct>>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_JOYSTICK_STRUCT_PLAYER_INPUT { using lc_type=Input::JoystickStruct; static_assert(__builtin_offsetof(lc_type, player_input)==432, "Check JOYSTICK_STRUCT_PLAYER_INPUT offset"); } }
namespace { namespace check_KEYBOARD_PRESS_S_ID { using lc_type=Keyboard::KeyboardPress; static_assert(__builtin_offsetof(lc_type, s_id)==0, "Check KEYBOARD_PRESS_S_ID offset"); } }
namespace { namespace check_KEYBOARD_PRESS_KEYCODE { using lc_type=Keyboard::KeyboardPress; static_assert(__builtin_offsetof(lc_type, keycode)==4, "Check KEYBOARD_PRESS_KEYCODE offset"); } }
namespace { namespace check_KEYBOARD_PRESS_SCANCODE { using lc_type=Keyboard::KeyboardPress; static_assert(__builtin_offsetof(lc_type, scancode)==8, "Check KEYBOARD_PRESS_SCANCODE offset"); } }
namespace { namespace check_KEYBOARD_PRESS_MOD { using lc_type=Keyboard::KeyboardPress; static_assert(__builtin_offsetof(lc_type, mod)==12, "Check KEYBOARD_PRESS_MOD offset"); } }
namespace { namespace check_INPUT_LAST_KEYBOARD_EVENT_TIME { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, last_keyboard_event_time)==12, "Check INPUT_LAST_KEYBOARD_EVENT_TIME offset"); } }
namespace { namespace check_INPUT_LAST_MOUSE_EVENT_TIME { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, last_mouse_event_time)==8, "Check INPUT_LAST_MOUSE_EVENT_TIME offset"); } }
namespace { namespace check_INPUT_LAST_CONTROLLER_EVENT_TIME { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, last_controller_event_time)==4, "Check INPUT_LAST_CONTROLLER_EVENT_TIME offset"); } }
namespace { namespace check_MOUSE_PRESS_S_ID { using lc_type=Mouse::MousePress; static_assert(__builtin_offsetof(lc_type, s_id)==0, "Check MOUSE_PRESS_S_ID offset"); } }
namespace { namespace check_MOUSE_PRESS_BUTTON { using lc_type=Mouse::MousePress; static_assert(__builtin_offsetof(lc_type, button)==4, "Check MOUSE_PRESS_BUTTON offset"); } }
namespace { namespace check_JOYSTICK_PRESS_S_ID { using lc_type=Joystick::JoystickPress; static_assert(__builtin_offsetof(lc_type, s_id)==0, "Check JOYSTICK_PRESS_S_ID offset"); } }
namespace { namespace check_JOYSTICK_PRESS_INPUT { using lc_type=Joystick::JoystickPress; static_assert(__builtin_offsetof(lc_type, input)==4, "Check JOYSTICK_PRESS_INPUT offset"); } }
namespace { namespace check_JOYSTICK_PRESS_DEPTH { using lc_type=Joystick::JoystickPress; static_assert(__builtin_offsetof(lc_type, depth)==8, "Check JOYSTICK_PRESS_DEPTH offset"); } }
namespace { namespace check_QUATERNION_ENTRIES { using lc_type=quaternion; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check QUATERNION_ENTRIES offset"); } }
namespace { namespace check_SCENE_GRAPH_PRIMARY_LIGHT { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, primary_light)==0, "Check SCENE_GRAPH_PRIMARY_LIGHT offset"); } }
namespace { namespace check_SCENE_LIGHT_POS { using lc_type=SceneLight; static_assert(__builtin_offsetof(lc_type, pos)==0, "Check SCENE_LIGHT_POS offset"); } }
namespace { namespace check_SCENE_GRAPH_FLARES { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, flares)==56, "Check SCENE_GRAPH_FLARES offset"); } }
namespace { namespace check_FLARES_FLARES { using lc_type=Flares; static_assert(__builtin_offsetof(lc_type, flares)==8, "Check FLARES_FLARES offset"); } }
namespace { namespace check_FLARE_POSITION { using lc_type=Flare; static_assert(__builtin_offsetof(lc_type, position)==24, "Check FLARE_POSITION offset"); } }
namespace { namespace check_SCENE_LIGHT_COLOR { using lc_type=SceneLight; static_assert(__builtin_offsetof(lc_type, color)==12, "Check SCENE_LIGHT_COLOR offset"); } }
namespace { namespace check_FLARE_COLOR { using lc_type=Flare; static_assert(__builtin_offsetof(lc_type, color)==68, "Check FLARE_COLOR offset"); } }
namespace { namespace check_SCENE_LIGHT_INTENSITY { using lc_type=SceneLight; static_assert(__builtin_offsetof(lc_type, intensity)==24, "Check SCENE_LIGHT_INTENSITY offset"); } }
namespace { namespace check_SCENE_GRAPH_SKY { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, sky)==48, "Check SCENE_GRAPH_SKY offset"); } }
namespace { namespace check_SKY_SKY_TINT { using lc_type=Sky; static_assert(__builtin_offsetof(lc_type, sky_tint)==2980, "Check SKY_SKY_TINT offset"); } }
namespace { namespace check_SKY_SKY_BASE_TINT { using lc_type=Sky; static_assert(__builtin_offsetof(lc_type, sky_base_tint)==2992, "Check SKY_SKY_BASE_TINT offset"); } }
namespace { namespace check_FLARE_DIFFUSE { using lc_type=Flare; static_assert(__builtin_offsetof(lc_type, diffuse)==52, "Check FLARE_DIFFUSE offset"); } }
namespace { namespace check_GRAPHICS_HDR_WHITE_POINT { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, hdr_white_point)==988, "Check GRAPHICS_HDR_WHITE_POINT offset"); } }
namespace { namespace check_GRAPHICS_HDR_BLACK_POINT { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, hdr_black_point)==992, "Check GRAPHICS_HDR_BLACK_POINT offset"); } }
namespace { namespace check_GRAPHICS_HDR_BLOOM_MULT { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, hdr_bloom_mult)==996, "Check GRAPHICS_HDR_BLOOM_MULT offset"); } }
namespace { namespace check_BONE_TRANSFORM_ROTATION { using lc_type=BoneTransform; static_assert(__builtin_offsetof(lc_type, rotation)==0, "Check BONE_TRANSFORM_ROTATION offset"); } }
namespace { namespace check_BONE_TRANSFORM_ORIGIN { using lc_type=BoneTransform; static_assert(__builtin_offsetof(lc_type, origin)==16, "Check BONE_TRANSFORM_ORIGIN offset"); } }
namespace { namespace check_MAT4_ENTRIES { using lc_type=mat4; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check MAT4_ENTRIES offset"); } }
namespace { namespace check_MAT3_ENTRIES { using lc_type=mat3; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check MAT3_ENTRIES offset"); } }
namespace { namespace check_VEC3_ENTRIES { using lc_type=vec3; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check VEC3_ENTRIES offset"); } }
namespace { namespace check_VEC2_ENTRIES { using lc_type=vec2; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check VEC2_ENTRIES offset"); } }
namespace { namespace check_VEC4_ENTRIES { using lc_type=vec4; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check VEC4_ENTRIES offset"); } }
namespace { namespace check_IVEC2_ENTRIES { using lc_type=ivec2; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check IVEC2_ENTRIES offset"); } }
namespace { namespace check_IVEC3_ENTRIES { using lc_type=ivec3; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check IVEC3_ENTRIES offset"); } }
namespace { namespace check_IVEC4_ENTRIES { using lc_type=ivec4; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check IVEC4_ENTRIES offset"); } }
namespace { namespace check_CAMERA_NEAR_BLUR_AMOUNT { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, near_blur_amount)==660, "Check CAMERA_NEAR_BLUR_AMOUNT offset"); } }
namespace { namespace check_CAMERA_NEAR_SHARP_DIST { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, near_sharp_dist)==668, "Check CAMERA_NEAR_SHARP_DIST offset"); } }
namespace { namespace check_CAMERA_NEAR_BLUR_TRANSITION_SIZE { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, near_blur_transition_size)==676, "Check CAMERA_NEAR_BLUR_TRANSITION_SIZE offset"); } }
namespace { namespace check_CAMERA_FAR_BLUR_AMOUNT { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, far_blur_amount)==664, "Check CAMERA_FAR_BLUR_AMOUNT offset"); } }
namespace { namespace check_CAMERA_FAR_SHARP_DIST { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, far_sharp_dist)==672, "Check CAMERA_FAR_SHARP_DIST offset"); } }
namespace { namespace check_CAMERA_FAR_BLUR_TRANSITION_SIZE { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, far_blur_transition_size)==680, "Check CAMERA_FAR_BLUR_TRANSITION_SIZE offset"); } }
namespace { namespace check_CAMERA_TINT { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, tint)==572, "Check CAMERA_TINT offset"); } }
namespace { namespace check_CAMERA_VIGNETTE_TINT { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, vignette_tint)==584, "Check CAMERA_VIGNETTE_TINT offset"); } }
namespace { namespace check_GRAPHICS_WINDOW_DIMS { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, window_dims)==1748, "Check GRAPHICS_WINDOW_DIMS offset"); } }
namespace { namespace check_RECT_LEFT { using lc_type=LocalViewports::Rect; static_assert(__builtin_offsetof(lc_type, left)==0, "Check RECT_LEFT offset"); } }
namespace { namespace check_RECT_RIGHT { using lc_type=LocalViewports::Rect; static_assert(__builtin_offsetof(lc_type, right)==8, "Check RECT_RIGHT offset"); } }
namespace { namespace check_RECT_BOTTOM { using lc_type=LocalViewports::Rect; static_assert(__builtin_offsetof(lc_type, bottom)==4, "Check RECT_BOTTOM offset"); } }
namespace { namespace check_RECT_TOP { using lc_type=LocalViewports::Rect; static_assert(__builtin_offsetof(lc_type, top)==12, "Check RECT_TOP offset"); } }
namespace { namespace check_SCENE_GRAPH_BULLET_WORLD { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, bullet_world_)==33400, "Check SCENE_GRAPH_BULLET_WORLD offset"); } }
namespace { namespace check_GRAPHICS_CONFIG { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, config_)==100, "Check GRAPHICS_CONFIG offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CAMERA_ID { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, camera_id)==1212, "Check MOVEMENT_OBJECT_CAMERA_ID offset"); } }
namespace { namespace check_ENGINE_MENU_PAUSED { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, menu_paused)==81, "Check ENGINE_MENU_PAUSED offset"); } }
namespace { namespace check_TIMER_TIMESTEP { using lc_type=Timer; static_assert(__builtin_offsetof(lc_type, timestep)==8, "Check TIMER_TIMESTEP offset"); } }
namespace { namespace check_TIMER_GAME_TIME { using lc_type=Timer; static_assert(__builtin_offsetof(lc_type, game_time)==16, "Check TIMER_GAME_TIME offset"); } }
namespace { namespace check_PHYSICS_GRAVITY { using lc_type=Physics; static_assert(__builtin_offsetof(lc_type, gravity)==0, "Check PHYSICS_GRAVITY offset"); } }
namespace { namespace check_SOUND_PLAY_INFO_PATH { using lc_type=SoundPlayInfo; static_assert(__builtin_offsetof(lc_type, path)==48, "Check SOUND_PLAY_INFO_PATH offset"); } }
namespace { namespace check_SOUND_PLAY_INFO_FLAGS { using lc_type=SoundPlayInfo; static_assert(__builtin_offsetof(lc_type, flags)==45, "Check SOUND_PLAY_INFO_FLAGS offset"); } }
namespace { namespace check_SOUND_PLAY_INFO_LOOPING { using lc_type=SoundPlayInfo; static_assert(__builtin_offsetof(lc_type, looping)==44, "Check SOUND_PLAY_INFO_LOOPING offset"); } }
namespace { namespace check_SOUND_PLAY_INFO_VOLUME { using lc_type=SoundPlayInfo; static_assert(__builtin_offsetof(lc_type, volume)==28, "Check SOUND_PLAY_INFO_VOLUME offset"); } }
namespace { namespace check_SOUND_PLAY_INFO_POSITION { using lc_type=SoundPlayInfo; static_assert(__builtin_offsetof(lc_type, position)==0, "Check SOUND_PLAY_INFO_POSITION offset"); } }
namespace { namespace check_SOUND_GROUP_PLAY_INFO_FLAGS { using lc_type=SoundGroupPlayInfo; static_assert(__builtin_offsetof(lc_type, flags)==148, "Check SOUND_GROUP_PLAY_INFO_FLAGS offset"); } }
namespace { namespace check_SOUND_GROUP_PLAY_INFO_GAIN { using lc_type=SoundGroupPlayInfo; static_assert(__builtin_offsetof(lc_type, gain)==24, "Check SOUND_GROUP_PLAY_INFO_GAIN offset"); } }
namespace { namespace check_SOUND_GROUP_PLAY_INFO_PRIORITY { using lc_type=SoundGroupPlayInfo; static_assert(__builtin_offsetof(lc_type, priority)==149, "Check SOUND_GROUP_PLAY_INFO_PRIORITY offset"); } }
namespace { namespace check_ONLINE_ONLINE_SESSION { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, online_session)==2736, "Check ONLINE_ONLINE_SESSION offset"); } }
namespace { namespace check_ONLINE_SESSION_PLAYER_STATES { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, player_states)==448, "Check ONLINE_SESSION_PLAYER_STATES offset"); } }
namespace { namespace check_PAIR_SECOND_3 { using lc_type=std::pair<const unsigned int, PlayerState>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_3 offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<const unsigned int, PlayerState>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_PEER_CONN_ID { using lc_type=Peer; static_assert(__builtin_offsetof(lc_type, conn_id)==1, "Check PEER_CONN_ID offset"); } }
namespace { namespace check_PATH_VALID { using lc_type=Path; static_assert(__builtin_offsetof(lc_type, valid)==4104, "Check PATH_VALID offset"); } }
namespace { namespace check_PAIR_FIRST_2 { using lc_type=std::pair<const std::string, float>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_2 offset"); } }
namespace { namespace check_PAIR_SECOND_4 { using lc_type=std::pair<const std::string, float>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_4 offset"); } }
namespace { namespace check_SCENE_GRAPH_PARTICLE_SYSTEM { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, particle_system)==256, "Check SCENE_GRAPH_PARTICLE_SYSTEM offset"); } }
namespace { namespace check_AS_CONTEXT_PROFILER { using lc_type=ASContext; static_assert(__builtin_offsetof(lc_type, profiler)==4392, "Check AS_CONTEXT_PROFILER offset"); } }
namespace { namespace check_AS_CONTEXT_GUI { using lc_type=ASContext; static_assert(__builtin_offsetof(lc_type, gui)==8880, "Check AS_CONTEXT_GUI offset"); } }
namespace { namespace check_OBJECT_PERMISSION_FLAGS { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, permission_flags)==40, "Check OBJECT_PERMISSION_FLAGS offset"); } }
namespace { namespace check_OBJECT_ENABLED { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, enabled_)==45, "Check OBJECT_ENABLED offset"); } }
namespace { namespace check_SCENE_GRAPH_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, objects_)==13120, "Check SCENE_GRAPH_OBJECTS offset"); } }
namespace { namespace check_SCENE_GRAPH_MAP_EDITOR { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, map_editor)==32, "Check SCENE_GRAPH_MAP_EDITOR offset"); } }
namespace { namespace check_SCENE_GRAPH_OBJECT_IDS_TO_DELETE { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, object_ids_to_delete)==13552, "Check SCENE_GRAPH_OBJECT_IDS_TO_DELETE offset"); } }
namespace { namespace check_OBJECT_EXCLUDE_FROM_UNDO { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, exclude_from_undo)==227, "Check OBJECT_EXCLUDE_FROM_UNDO offset"); } }
namespace { namespace check_OBJECT_EXCLUDE_FROM_SAVE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, exclude_from_save)==228, "Check OBJECT_EXCLUDE_FROM_SAVE offset"); } }
namespace { namespace check_OBJECT_ONLINE_LOCAL { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, online_local)==229, "Check OBJECT_ONLINE_LOCAL offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_IS_PLAYER { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, is_player)==1488, "Check MOVEMENT_OBJECT_IS_PLAYER offset"); } }
namespace { namespace check_LABELED_COLOR_COLOR { using lc_type=LabeledColor; static_assert(__builtin_offsetof(lc_type, color)==32, "Check LABELED_COLOR_COLOR offset"); } }
namespace { namespace check_DECAL_OBJECT_COLOR_TINT_COMPONENT { using lc_type=DecalObject; static_assert(__builtin_offsetof(lc_type, color_tint_component_)==648, "Check DECAL_OBJECT_COLOR_TINT_COMPONENT offset"); } }
namespace { namespace check_COLOR_TINT_COMPONENT_TINT { using lc_type=ColorTintComponent; static_assert(__builtin_offsetof(lc_type, tint_)==12, "Check COLOR_TINT_COMPONENT_TINT offset"); } }
namespace { namespace check_ATTACHMENT_SLOT_MIRRORED { using lc_type=AttachmentSlot; static_assert(__builtin_offsetof(lc_type, mirrored)==32, "Check ATTACHMENT_SLOT_MIRRORED offset"); } }
namespace { namespace check_ATTACHMENT_SLOT_TYPE { using lc_type=AttachmentSlot; static_assert(__builtin_offsetof(lc_type, type)==12, "Check ATTACHMENT_SLOT_TYPE offset"); } }
namespace { namespace check_ATTACHMENT_SLOT_ATTACHMENT_REF { using lc_type=AttachmentSlot; static_assert(__builtin_offsetof(lc_type, attachment_ref)==16, "Check ATTACHMENT_SLOT_ATTACHMENT_REF offset"); } }
namespace { namespace check_OBJECT_EDITOR_LABEL { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, editor_label)==176, "Check OBJECT_EDITOR_LABEL offset"); } }
namespace { namespace check_OBJECT_EDITOR_LABEL_OFFSET { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, editor_label_offset)==208, "Check OBJECT_EDITOR_LABEL_OFFSET offset"); } }
namespace { namespace check_OBJECT_EDITOR_LABEL_SCALE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, editor_label_scale)==220, "Check OBJECT_EDITOR_LABEL_SCALE offset"); } }
namespace { namespace check_OBJECT_PARENT { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, parent)==240, "Check OBJECT_PARENT offset"); } }
namespace { namespace check_GROUP_CHILDREN { using lc_type=Group; static_assert(__builtin_offsetof(lc_type, children)==648, "Check GROUP_CHILDREN offset"); } }
namespace { namespace check_CHILD_DIRECT_PTR { using lc_type=Group::Child; static_assert(__builtin_offsetof(lc_type, direct_ptr)==0, "Check CHILD_DIRECT_PTR offset"); } }
namespace { namespace check_PLACEHOLDER_OBJECT_EDITOR_DISPLAY_NAME { using lc_type=PlaceholderObject; static_assert(__builtin_offsetof(lc_type, editor_display_name)==648, "Check PLACEHOLDER_OBJECT_EDITOR_DISPLAY_NAME offset"); } }
namespace { namespace check_PLACEHOLDER_OBJECT_UNSAVED_CHANGES { using lc_type=PlaceholderObject; static_assert(__builtin_offsetof(lc_type, unsaved_changes)==680, "Check PLACEHOLDER_OBJECT_UNSAVED_CHANGES offset"); } }
namespace { namespace check_SCENE_GRAPH_DYNAMIC_DECALS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, dynamic_decals)==33320, "Check SCENE_GRAPH_DYNAMIC_DECALS offset"); } }
namespace { namespace check_SCENE_GRAPH_MOVEMENT_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, movement_objects_)==13336, "Check SCENE_GRAPH_MOVEMENT_OBJECTS offset"); } }
namespace { namespace check_SCENE_GRAPH_HOTSPOTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, hotspots_)==13432, "Check SCENE_GRAPH_HOTSPOTS offset"); } }
namespace { namespace check_SCENE_GRAPH_ITEM_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, item_objects_)==13408, "Check SCENE_GRAPH_ITEM_OBJECTS offset"); } }
namespace { namespace check_SCENE_GRAPH_ABSTRACT_BULLET_WORLD { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, abstract_bullet_world_)==33408, "Check SCENE_GRAPH_ABSTRACT_BULLET_WORLD offset"); } }
namespace { namespace check_CONTACT_INFO_CALLBACK_CONTACT_INFO { using lc_type=ContactInfoCallback; static_assert(__builtin_offsetof(lc_type, contact_info)==24, "Check CONTACT_INFO_CALLBACK_CONTACT_INFO offset"); } }
namespace { namespace check_CONTACT_INFO_OBJECT { using lc_type=ContactInfo; static_assert(__builtin_offsetof(lc_type, object)==0, "Check CONTACT_INFO_OBJECT offset"); } }
namespace { namespace check_BULLET_OBJECT_OWNER_OBJECT { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, owner_object)==208, "Check BULLET_OBJECT_OWNER_OBJECT offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_VISIBLE { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, visible)==1216, "Check MOVEMENT_OBJECT_VISIBLE offset"); } }
namespace { namespace check_ASSET_PATH { using lc_type=Asset; static_assert(__builtin_offsetof(lc_type, path_)==16, "Check ASSET_PATH offset"); } }
namespace { namespace check_ENGINE_INTERLEVEL_DATA { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, interlevel_data)==4536, "Check ENGINE_INTERLEVEL_DATA offset"); } }
namespace { namespace check_IM_VEC2_X { using lc_type=ImVec2; static_assert(__builtin_offsetof(lc_type, x)==0, "Check IM_VEC2_X offset"); } }
namespace { namespace check_IM_VEC2_Y { using lc_type=ImVec2; static_assert(__builtin_offsetof(lc_type, y)==4, "Check IM_VEC2_Y offset"); } }
namespace { namespace check_IM_GUI_IO_DISPLAY_SIZE { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, DisplaySize)==8, "Check IM_GUI_IO_DISPLAY_SIZE offset"); } }
namespace { namespace check_IM_GUI_IO_MOUSE_WHEEL { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, MouseWheel)==312, "Check IM_GUI_IO_MOUSE_WHEEL offset"); } }
namespace { namespace check_IM_VEC4_X { using lc_type=ImVec4; static_assert(__builtin_offsetof(lc_type, x)==0, "Check IM_VEC4_X offset"); } }
namespace { namespace check_IM_VEC4_Y { using lc_type=ImVec4; static_assert(__builtin_offsetof(lc_type, y)==4, "Check IM_VEC4_Y offset"); } }
namespace { namespace check_IM_VEC4_Z { using lc_type=ImVec4; static_assert(__builtin_offsetof(lc_type, z)==8, "Check IM_VEC4_Z offset"); } }
namespace { namespace check_IM_VEC4_W { using lc_type=ImVec4; static_assert(__builtin_offsetof(lc_type, w)==12, "Check IM_VEC4_W offset"); } }
namespace { namespace check_IM_GUI_INPUT_TEXT_CALLBACK_DATA_CURSOR_POS { using lc_type=ImGuiInputTextCallbackData; static_assert(__builtin_offsetof(lc_type, CursorPos)==44, "Check IM_GUI_INPUT_TEXT_CALLBACK_DATA_CURSOR_POS offset"); } }
namespace { namespace check_IM_GUI_INPUT_TEXT_CALLBACK_DATA_SELECTION_START { using lc_type=ImGuiInputTextCallbackData; static_assert(__builtin_offsetof(lc_type, SelectionStart)==48, "Check IM_GUI_INPUT_TEXT_CALLBACK_DATA_SELECTION_START offset"); } }
namespace { namespace check_IM_GUI_INPUT_TEXT_CALLBACK_DATA_SELECTION_END { using lc_type=ImGuiInputTextCallbackData; static_assert(__builtin_offsetof(lc_type, SelectionEnd)==52, "Check IM_GUI_INPUT_TEXT_CALLBACK_DATA_SELECTION_END offset"); } }
namespace { namespace check_IM_GUI_IO_WANT_CAPTURE_MOUSE { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, WantCaptureMouse)==916, "Check IM_GUI_IO_WANT_CAPTURE_MOUSE offset"); } }
namespace { namespace check_IM_GUI_WINDOW_DRAW_LIST { using lc_type=ImGuiWindow; static_assert(__builtin_offsetof(lc_type, DrawList)==616, "Check IM_GUI_WINDOW_DRAW_LIST offset"); } }
namespace { namespace check_INPUT_IGNORE_MOUSE_FRAME { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, ignore_mouse_frame)==16, "Check INPUT_IGNORE_MOUSE_FRAME offset"); } }
namespace { namespace check_NAV_PATH_WAYPOINTS { using lc_type=NavPath; static_assert(__builtin_offsetof(lc_type, waypoints)==0, "Check NAV_PATH_WAYPOINTS offset"); } }
namespace { namespace check_NAV_PATH_SUCCESS { using lc_type=NavPath; static_assert(__builtin_offsetof(lc_type, success)==48, "Check NAV_PATH_SUCCESS offset"); } }
namespace { namespace check_SCENE_GRAPH_LEVEL_PATH { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, level_path_)==712, "Check SCENE_GRAPH_LEVEL_PATH offset"); } }
namespace { namespace check_MAP_EDITOR_STATE { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, state_)==0, "Check MAP_EDITOR_STATE offset"); } }
namespace { namespace check_CONTEXT_LOCAL_INDEX { using lc_type=PlayerMenuUI::Context; static_assert(__builtin_offsetof(lc_type, local_index)==4, "Check CONTEXT_LOCAL_INDEX offset"); } }
namespace { namespace check_ENGINE_PAUSED { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, paused)==47, "Check ENGINE_PAUSED offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CONTROLLER_ID { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, controller_id)==1208, "Check MOVEMENT_OBJECT_CONTROLLER_ID offset"); } }
namespace { namespace check_PLAYER_INPUT_ENABLED { using lc_type=PlayerInput; static_assert(__builtin_offsetof(lc_type, enabled)==0, "Check PLAYER_INPUT_ENABLED offset"); } }
namespace { namespace check_SAMPLE_PRESSURE { using lc_type=CampaignDifficulty::Sample; static_assert(__builtin_offsetof(lc_type, pressure)==8, "Check SAMPLE_PRESSURE offset"); } }
namespace { namespace check_SAMPLE_AI_RATE { using lc_type=CampaignDifficulty::Sample; static_assert(__builtin_offsetof(lc_type, ai_rate)==20, "Check SAMPLE_AI_RATE offset"); } }
namespace { namespace check_SAMPLE_HUMANS { using lc_type=CampaignDifficulty::Sample; static_assert(__builtin_offsetof(lc_type, humans)==0, "Check SAMPLE_HUMANS offset"); } }
namespace { namespace check_SAMPLE_AI { using lc_type=CampaignDifficulty::Sample; static_assert(__builtin_offsetof(lc_type, ai)==17, "Check SAMPLE_AI offset"); } }
namespace { namespace check_OBJECT_OBJ_FILE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, obj_file)==144, "Check OBJECT_OBJ_FILE offset"); } }
namespace { namespace check_SAVED_CHUNK_DESC { using lc_type=SavedChunk; static_assert(__builtin_offsetof(lc_type, desc)==16, "Check SAVED_CHUNK_DESC offset"); } }
namespace { namespace check_PAIR_FIRST_3 { using lc_type=std::pair<Path, int>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_3 offset"); } }
namespace { namespace check_PAIR_SECOND_5 { using lc_type=std::pair<Path, int>; static_assert(__builtin_offsetof(lc_type, second)==4108, "Check PAIR_SECOND_5 offset"); } }
namespace { namespace check_RESOLUTION_W { using lc_type=Resolution; static_assert(__builtin_offsetof(lc_type, w)==0, "Check RESOLUTION_W offset"); } }
namespace { namespace check_RESOLUTION_H { using lc_type=Resolution; static_assert(__builtin_offsetof(lc_type, h)==4, "Check RESOLUTION_H offset"); } }
namespace { namespace check_PARAMETER_TYPE { using lc_type=ModInstance::Parameter; static_assert(__builtin_offsetof(lc_type, type)==33, "Check PARAMETER_TYPE offset"); } }
namespace { namespace check_PARAMETER_PARAMETERS { using lc_type=ModInstance::Parameter; static_assert(__builtin_offsetof(lc_type, parameters)==184, "Check PARAMETER_PARAMETERS offset"); } }
namespace { namespace check_PARAMETER_NAME { using lc_type=ModInstance::Parameter; static_assert(__builtin_offsetof(lc_type, name)==0, "Check PARAMETER_NAME offset"); } }
namespace { namespace check_PARAMETER_VALUE { using lc_type=ModInstance::Parameter; static_assert(__builtin_offsetof(lc_type, value)==50, "Check PARAMETER_VALUE offset"); } }
namespace { namespace check_AS_LEVEL_DETAILS_NAME { using lc_type=ASLevelDetails; static_assert(__builtin_offsetof(lc_type, name)==0, "Check AS_LEVEL_DETAILS_NAME offset"); } }
namespace { namespace check_MENU_ITEM_TITLE { using lc_type=ModInstance::MenuItem; static_assert(__builtin_offsetof(lc_type, title)==0, "Check MENU_ITEM_TITLE offset"); } }
namespace { namespace check_MENU_ITEM_CATEGORY { using lc_type=ModInstance::MenuItem; static_assert(__builtin_offsetof(lc_type, category)==65, "Check MENU_ITEM_CATEGORY offset"); } }
namespace { namespace check_MENU_ITEM_PATH { using lc_type=ModInstance::MenuItem; static_assert(__builtin_offsetof(lc_type, path)==98, "Check MENU_ITEM_PATH offset"); } }
namespace { namespace check_MENU_ITEM_THUMBNAIL { using lc_type=ModInstance::MenuItem; static_assert(__builtin_offsetof(lc_type, thumbnail)==355, "Check MENU_ITEM_THUMBNAIL offset"); } }
namespace { namespace check_ITEM_TITLE { using lc_type=ModInstance::Item; static_assert(__builtin_offsetof(lc_type, title)==0, "Check ITEM_TITLE offset"); } }
namespace { namespace check_ITEM_CATEGORY { using lc_type=ModInstance::Item; static_assert(__builtin_offsetof(lc_type, category)==129, "Check ITEM_CATEGORY offset"); } }
namespace { namespace check_ITEM_PATH { using lc_type=ModInstance::Item; static_assert(__builtin_offsetof(lc_type, path)==258, "Check ITEM_PATH offset"); } }
namespace { namespace check_ITEM_THUMBNAIL { using lc_type=ModInstance::Item; static_assert(__builtin_offsetof(lc_type, thumbnail)==515, "Check ITEM_THUMBNAIL offset"); } }
namespace { namespace check_MOD_INSTANCE_MODSOURCE { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, modsource)==256, "Check MOD_INSTANCE_MODSOURCE offset"); } }
namespace { namespace check_MOD_INSTANCE_ID { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, id)==296, "Check MOD_INSTANCE_ID offset"); } }
namespace { namespace check_MOD_INSTANCE_NAME { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, name)==361, "Check MOD_INSTANCE_NAME offset"); } }
namespace { namespace check_MOD_INSTANCE_AUTHOR { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, author)==588, "Check MOD_INSTANCE_AUTHOR offset"); } }
namespace { namespace check_MOD_INSTANCE_CATEGORY { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, category)==490, "Check MOD_INSTANCE_CATEGORY offset"); } }
namespace { namespace check_MOD_INSTANCE_DESCRIPTION { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, description)==717, "Check MOD_INSTANCE_DESCRIPTION offset"); } }
namespace { namespace check_MOD_INSTANCE_VERSION { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, version)==555, "Check MOD_INSTANCE_VERSION offset"); } }
namespace { namespace check_MOD_INSTANCE_PATH { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, path)==264, "Check MOD_INSTANCE_PATH offset"); } }
namespace { namespace check_MOD_INSTANCE_THUMBNAIL { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, thumbnail)==8717, "Check MOD_INSTANCE_THUMBNAIL offset"); } }
namespace { namespace check_MOD_INSTANCE_MAIN_MENU_ITEMS { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, main_menu_items)==8992, "Check MOD_INSTANCE_MAIN_MENU_ITEMS offset"); } }
namespace { namespace check_MOD_INSTANCE_ITEMS { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, items)==9016, "Check MOD_INSTANCE_ITEMS offset"); } }
namespace { namespace check_MOD_INSTANCE_CAMPAIGNS { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, campaigns)==9064, "Check MOD_INSTANCE_CAMPAIGNS offset"); } }
namespace { namespace check_LEVEL_TITLE { using lc_type=ModInstance::Level; static_assert(__builtin_offsetof(lc_type, title)==33, "Check LEVEL_TITLE offset"); } }
namespace { namespace check_LEVEL_ID { using lc_type=ModInstance::Level; static_assert(__builtin_offsetof(lc_type, id)==0, "Check LEVEL_ID offset"); } }
namespace { namespace check_LEVEL_SUPPORTS_ONLINE { using lc_type=ModInstance::Level; static_assert(__builtin_offsetof(lc_type, supports_online)==613, "Check LEVEL_SUPPORTS_ONLINE offset"); } }
namespace { namespace check_LEVEL_REQUIRES_ONLINE { using lc_type=ModInstance::Level; static_assert(__builtin_offsetof(lc_type, requires_online)==614, "Check LEVEL_REQUIRES_ONLINE offset"); } }
namespace { namespace check_LEVEL_THUMBNAIL { using lc_type=ModInstance::Level; static_assert(__builtin_offsetof(lc_type, thumbnail)==98, "Check LEVEL_THUMBNAIL offset"); } }
namespace { namespace check_LEVEL_PATH { using lc_type=ModInstance::Level; static_assert(__builtin_offsetof(lc_type, path)==355, "Check LEVEL_PATH offset"); } }
namespace { namespace check_LEVEL_COMPLETION_OPTIONAL { using lc_type=ModInstance::Level; static_assert(__builtin_offsetof(lc_type, completion_optional)==612, "Check LEVEL_COMPLETION_OPTIONAL offset"); } }
namespace { namespace check_LEVEL_PARAMETER { using lc_type=ModInstance::Level; static_assert(__builtin_offsetof(lc_type, parameter)==616, "Check LEVEL_PARAMETER offset"); } }
namespace { namespace check_CAMPAIGN_PARAMETER { using lc_type=ModInstance::Campaign; static_assert(__builtin_offsetof(lc_type, parameter)==952, "Check CAMPAIGN_PARAMETER offset"); } }
namespace { namespace check_CAMPAIGN_ID { using lc_type=ModInstance::Campaign; static_assert(__builtin_offsetof(lc_type, id)==0, "Check CAMPAIGN_ID offset"); } }
namespace { namespace check_CAMPAIGN_TITLE { using lc_type=ModInstance::Campaign; static_assert(__builtin_offsetof(lc_type, title)==65, "Check CAMPAIGN_TITLE offset"); } }
namespace { namespace check_CAMPAIGN_SUPPORTS_ONLINE { using lc_type=ModInstance::Campaign; static_assert(__builtin_offsetof(lc_type, supports_online)==1160, "Check CAMPAIGN_SUPPORTS_ONLINE offset"); } }
namespace { namespace check_CAMPAIGN_REQUIRES_ONLINE { using lc_type=ModInstance::Campaign; static_assert(__builtin_offsetof(lc_type, requires_online)==1161, "Check CAMPAIGN_REQUIRES_ONLINE offset"); } }
namespace { namespace check_CAMPAIGN_THUMBNAIL { using lc_type=ModInstance::Campaign; static_assert(__builtin_offsetof(lc_type, thumbnail)==130, "Check CAMPAIGN_THUMBNAIL offset"); } }
namespace { namespace check_CAMPAIGN_MAIN_SCRIPT { using lc_type=ModInstance::Campaign; static_assert(__builtin_offsetof(lc_type, main_script)==644, "Check CAMPAIGN_MAIN_SCRIPT offset"); } }
namespace { namespace check_CAMPAIGN_MENU_SCRIPT { using lc_type=ModInstance::Campaign; static_assert(__builtin_offsetof(lc_type, menu_script)==387, "Check CAMPAIGN_MENU_SCRIPT offset"); } }
namespace { namespace check_CAMPAIGN_ATTRIBUTES { using lc_type=ModInstance::Campaign; static_assert(__builtin_offsetof(lc_type, attributes)==904, "Check CAMPAIGN_ATTRIBUTES offset"); } }
namespace { namespace check_ATTRIBUTE_ID { using lc_type=ModInstance::Attribute; static_assert(__builtin_offsetof(lc_type, id)==0, "Check ATTRIBUTE_ID offset"); } }
namespace { namespace check_ATTRIBUTE_VALUE { using lc_type=ModInstance::Attribute; static_assert(__builtin_offsetof(lc_type, value)==33, "Check ATTRIBUTE_VALUE offset"); } }
namespace { namespace check_CAMPAIGN_LEVELS { using lc_type=ModInstance::Campaign; static_assert(__builtin_offsetof(lc_type, levels)==928, "Check CAMPAIGN_LEVELS offset"); } }
namespace { namespace check_MOD_INSTANCE_LEVELS { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, levels)==9040, "Check MOD_INSTANCE_LEVELS offset"); } }
static_assert(
    sizeof(PlayerState)==72 &&
    __builtin_offsetof(PlayerState,playername)==24 &&
    std::is_same<decltype(PlayerState::playername),std::string>::value, "Check PlayerState destruction");
static_assert(sizeof(SceneGraph*) == 8, "Global layout of the_scenegraph");
static_assert(std::has_virtual_destructor<DiskFileDescriptor>::value, "Check DiskFileDescriptor destruction");
static_assert(sizeof(std::vector<char>) == 24, "Global layout of file_buf");
static_assert(sizeof(int) == 4, "Global layout of file_index");
static_assert(std::has_virtual_destructor<DecalObject>::value, "Check decal_object delete");
static_assert(sizeof(char[kBufSize]) == 262144, "Global layout of buf");
static_assert(sizeof(int) == 4, "Global layout of imgui_text_input_CursorPos");
static_assert(sizeof(int) == 4, "Global layout of imgui_text_input_SelectionStart");
static_assert(sizeof(int) == 4, "Global layout of imgui_text_input_SelectionEnd");
static_assert(
    sizeof(NavPath)==56 &&
    __builtin_offsetof(NavPath,waypoints)==0 &&
    std::is_trivially_destructible<decltype(NavPath::waypoints)::value_type>::value &&
    sizeof(decltype(NavPath::waypoints))==24 &&
    alignof(decltype(NavPath::waypoints)::value_type)<=alignof(long double) &&
    __builtin_offsetof(NavPath,flags)==24 &&
    std::is_trivially_destructible<decltype(NavPath::flags)::value_type>::value &&
    sizeof(decltype(NavPath::flags))==24 &&
    alignof(decltype(NavPath::flags)::value_type)<=alignof(long double), "Check NavPath destruction");
static_assert(sizeof(ModInstance::MenuItem)==612, "Check menu_item defaults");
static_assert(sizeof(ModInstance::Item)==772, "Check mod_item defaults");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<Joystick::JoystickPress>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<Keyboard::KeyboardPress>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<ModID>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<ModInstance *>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<Mouse::MousePress>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<Object *>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<Resolution>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<vec3>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::list<AttachmentSlot>) == 24, "container ABI");
static_assert(sizeof(std::vector<EntityDescription>) == 24, "container ABI");
static_assert(sizeof(std::vector<Joystick::JoystickPress>) == 24, "container ABI");
static_assert(sizeof(std::vector<Keyboard::KeyboardPress>) == 24, "container ABI");
static_assert(sizeof(std::vector<Mouse::MousePress>) == 24, "container ABI");
static_assert(sizeof(std::vector<Object *>) == 24, "container ABI");
static_assert(sizeof(std::vector<vec3>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(EntityDescription) == 48, "Element size for EntityDescription");
static_assert(sizeof(LabeledColor)==48, "Rust element width");
static_assert(sizeof(vec3) == 12, "Element size for vec3");

#include "hash_node.h"

#include "method.h"
using LichField = lich_method::Field;
LICH_SLOT(world, group_get_top_down_complete_children, Group, &Group::GetTopDownCompleteChildren, LichField::none, LichField::address);
LICH_SLOT(world, group_set_translation_rotation_fast, Group, &Group::SetTranslationRotationFast, LichField::none, LichField::address, LichField::address);
static_assert(std::is_trivially_copy_constructible<vec2>::value && std::is_trivially_destructible<vec2>::value &&
              sizeof(vec2) == 8 && alignof(vec2) == 4 && offsetof(vec2, entries) == 0, "script vector ABI");
static_assert(std::is_trivially_copy_constructible<vec3>::value && std::is_trivially_destructible<vec3>::value &&
              sizeof(vec3) == 12 && alignof(vec3) == 4 && offsetof(vec3, entries) == 0, "script vector ABI");
static_assert(std::is_trivially_copy_constructible<vec4>::value && std::is_trivially_destructible<vec4>::value &&
              sizeof(vec4) == 16 && alignof(vec4) == 4 && offsetof(vec4, entries) == 0, "script vector ABI");
static_assert(std::is_trivially_copy_constructible<ivec2>::value && std::is_trivially_destructible<ivec2>::value &&
              sizeof(ivec2) == 8 && alignof(ivec2) == 4 && offsetof(ivec2, entries) == 0, "script vector ABI");

// System V AMD64 returns large or nontrivial classes indirectly. The Rust callback
// constructs the result directly in the caller's storage and returns its
// address. Do not silently switch one of these types to register return.
template<class T> constexpr bool script_indirect_result =
    !std::is_trivially_copy_constructible<T>::value || !std::is_trivially_destructible<T>::value;
static_assert(sizeof(ASLevelDetails) == 128 && alignof(ASLevelDetails) == 1, "script return ABI");
static_assert(script_indirect_result<AssetRef<TextureAsset>>, "script return ABI");
static_assert(script_indirect_result<BoneTransform>, "script return ABI");
static_assert(script_indirect_result<ModInstance::Campaign>, "script return ABI");
static_assert(script_indirect_result<ModInstance::Level>, "script return ABI");
static_assert(script_indirect_result<ModInstance::Parameter>, "script return ABI");
static_assert(script_indirect_result<mat4>, "script return ABI");
static_assert(script_indirect_result<quaternion>, "script return ABI");
static_assert(script_indirect_result<std::string>, "script return ABI");
static_assert(script_indirect_result<NavPath> && script_indirect_result<NavPoint>, "script nav ABI");

static_assert(std::is_trivially_destructible<ModID>::value, "Rust static storage lifetime");
static_assert(std::is_trivially_destructible<ModInstance::Item>::value, "Rust static storage lifetime");
static_assert(std::is_trivially_destructible<ModInstance::MenuItem>::value, "Rust static storage lifetime");
static_assert(std::is_trivially_destructible<NavPoint>::value, "Rust static storage lifetime");
static_assert(std::is_trivially_destructible<quaternion>::value, "Rust static storage lifetime");

static_assert(__builtin_offsetof(Engine, forced_split_screen_mode) == 40 && sizeof(((Engine*)nullptr)->forced_split_screen_mode) == 4, "Check ENGINE_FORCED_SPLIT_SCREEN_MODE view");

static_assert(sizeof(NavPath) == 56, "Rust construction layout");
static_assert(sizeof(ivec3) == 12, "Rust construction layout");
static_assert(sizeof(vec4) == 16 && sizeof(quaternion) == 16, "Rust construction layout");
static_assert(sizeof(ivec3) == 12 && sizeof(ivec4) == 16, "Rust construction layout");

// Accessors used by gui/imgui.rs read the same installed ImGui context.
static_assert(__builtin_offsetof(ImGuiContext, CurrentWindow)==7192, "ImGui current window changed");
static_assert(__builtin_offsetof(ImGuiWindow, WriteAccessed)==144, "ImGui write marker changed");
static_assert(ImGuiPopupFlags_NoOpenOverItems == 64 && ImGuiDataType_Float == 8, "ImGui API changed");

// Check that the class still has the nontrivial members described to the VM.
namespace {
namespace traits_check {
using T=PlayerState;
static_assert(std::is_class<T>::value);
static_assert(std::is_default_constructible<T>::value && !std::is_trivially_default_constructible<T>::value);
static_assert(std::is_destructible<T>::value && !std::is_trivially_destructible<T>::value);
static_assert(std::is_copy_constructible<T>::value && !std::is_trivially_copy_constructible<T>::value);
static_assert((std::is_copy_assignable<T>::value && !std::is_trivially_copy_assignable<T>::value)==true);
static_assert(asOBJ_APP_CLASS_CDAK==0x1f00);
}
}

static_assert(__builtin_offsetof(SimpleJSONWrapper,root)==0);
