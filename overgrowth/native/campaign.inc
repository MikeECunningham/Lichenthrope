// Adapted from Source/Game/scriptablecampaign.cpp, Copyright 2022 Wolfire Games LLC.
// SPDX-License-Identifier: Apache-2.0
namespace {
struct CampaignHooks {
    ASFunctionHandle init, message, resize, update, dispose;
    ASFunctionHandle enter_campaign, enter_level, leave_campaign, leave_level;
};

struct CampaignSetup {
    void (*bind_message)(ASContext*, const char*);
    void (*attach[9])(ASContext*);
    ASFunctionHandle (*register_hook)(ASContext*, const char*, bool);
    void (*publish)(ScriptableCampaign*, const CampaignHooks&);
    void (*docs)(ASContext*, const char*);
    void (*load)(ASContext*, const Path*);
    void (*call)(ASContext*, ASFunctionHandle);
};

struct CampaignScript {
    void (*call)(ASContext*, ASFunctionHandle);
    void (*message)(ASContext*, ASFunctionHandle, std::string*);
    void (*resize)(ASContext*, ASFunctionHandle, int, int);
    void (*destroy)(ASContext*);
};
enum class CampaignEvent : uint32_t { Call, Message, Resize, Dispose };
const CampaignScript script_calls{
    [](ASContext* ctx, ASFunctionHandle id) { ctx->CallScriptFunction(id); },
    [](ASContext* ctx, ASFunctionHandle id, std::string* message) {
        ASArglist args;
        args.AddObject(message);
        ctx->CallScriptFunction(id, &args);
    },
    [](ASContext* ctx, ASFunctionHandle id, int width, int height) {
        ASArglist args;
        args.Add(width);
        args.Add(height);
        ctx->CallScriptFunction(id, &args);
    },
    [](ASContext* ctx) { delete ctx; }
};
}  // namespace

extern "C" {
    void lich_campaign_init(ScriptableCampaign*, ASContext*, const Path*, const CampaignSetup&);
    void lich_campaign_event(ASContext*, const CampaignScript&, CampaignEvent, ASFunctionHandle,
                             std::string* = nullptr, int = 0, int = 0);
}

ScriptableCampaign::ScriptableCampaign() : as_context(nullptr), as_funcs{} {}
ScriptableCampaign::~ScriptableCampaign() = default;

void ScriptableCampaign::Initialize(Path script_path, std::string id) {
    campaign_id = id;
    ASData data;
    as_context = new ASContext("scriptable_campaign", data);
    lich_campaign_init(this, as_context, &script_path, {
        [](ASContext* ctx, const char* declaration) {
            ctx->RegisterGlobalFunction(declaration, asFUNCTION(ASSendLevelMessage), asCALL_CDECL);
        },
        { AttachLevelSet, AttachLevelXML, AttachUIQueries, AttachTokenIterator,
          AttachSimpleFile, AttachInterlevelData, AttachEngine, AttachOnline,
          [](ASContext* ctx) { AttachSaveFile(ctx, &Engine::Instance()->save_file_); } },
        [](ASContext* ctx, const char* declaration, bool required) {
            return ctx->RegisterExpectedFunction(declaration, required);
        },
        [](ScriptableCampaign* self, const CampaignHooks& h) {
            auto& f = self->as_funcs;
            f.init = h.init;
            f.receive_message = h.message;
            f.set_window_dimensions = h.resize;
            f.update = h.update;
            f.dispose = h.dispose;
            f.enter_campaign = h.enter_campaign;
            f.enter_level = h.enter_level;
            f.leave_campaign = h.leave_campaign;
            f.leave_level = h.leave_level;
        },
        [](ASContext* ctx, const char* filename) {
            char path[kPathSize];
            FormatString(path, kPathSize, "%s%s", GetWritePath(CoreGameModID).c_str(), filename);
            ctx->ExportDocs(path);
        },
        [](ASContext* ctx, const Path* path) { ctx->LoadScript(*path); },
        script_calls.call
    });
}

void ScriptableCampaign::Dispose() {
    lich_campaign_event(as_context, script_calls, CampaignEvent::Dispose, as_funcs.dispose);
    as_context = nullptr;
}
void ScriptableCampaign::Update() {
    lich_campaign_event(as_context, script_calls, CampaignEvent::Call, as_funcs.update);
}
void ScriptableCampaign::EnterCampaign() {
    lich_campaign_event(as_context, script_calls, CampaignEvent::Call, as_funcs.enter_campaign);
}
void ScriptableCampaign::EnterLevel() {
    lich_campaign_event(as_context, script_calls, CampaignEvent::Call, as_funcs.enter_level);
}
void ScriptableCampaign::LeaveCampaign() {
    lich_campaign_event(as_context, script_calls, CampaignEvent::Call, as_funcs.leave_campaign);
}
void ScriptableCampaign::LeaveLevel() {
    lich_campaign_event(as_context, script_calls, CampaignEvent::Call, as_funcs.leave_level);
}
void ScriptableCampaign::ReceiveMessage(std::string message) {
    lich_campaign_event(as_context, script_calls, CampaignEvent::Message, as_funcs.receive_message, &message);
}
void ScriptableCampaign::WindowResized(ivec2 value) {
    lich_campaign_event(as_context, script_calls, CampaignEvent::Resize, as_funcs.set_window_dimensions,
                        nullptr, value[0], value[1]);
}
std::string ScriptableCampaign::GetCampaignID() {
    return campaign_id;
}
