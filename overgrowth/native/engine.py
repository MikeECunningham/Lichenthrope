"""Private Engine members stay private. Expose a borrowed, synchronous view."""
from hashlib import sha256
from pathlib import Path
import re

SOURCE = "Source/Main/engine.cpp"


def enum_from_rust(path, name):
    # One discriminant list, checked before the native compiler sees it.
    path = Path(path)
    rust = path.parents[1] / "src" / (path.stem + ".rs")
    print(f"cargo:rerun-if-changed={rust}")
    items = rust.read_text().split(f"enum {name} {{")[1].split("}")[0]
    if not re.fullmatch(r"(?:\s*[A-Za-z_]\w*\s*,)+\s*", items):
        raise ValueError(f"Expected fieldless {name} with sequential discriminants")
    return f"enum class {name} : int {{{items}}};\n"


def patch(source):
    if sha256(source.encode()).hexdigest() != "8ae7e91b6c87fc5fc3f38b9eb2d28b3526be877e597266d6d95384e4bd301390":
        raise ValueError("Audit Engine::Update against the new upstream source")
    # Hand transport keys to the Rust viewer before game controls or the
    # editor can consume them. The same events pass through in live games.
    event = "                    ProcessEventImGui(&event);"
    draw = "                ProgressionUI::Draw(*this);"
    if source.count(event)!=1 or source.count(draw)!=1:
        raise ValueError("Review replay control and draw placement")
    source = """extern "C" bool lich_viewer_command(int,bool,bool);
extern "C" void lich_viewer_draw(float,float);
""" + source.replace(event, """                    if ((event.type==SDL_KEYDOWN || event.type==SDL_KEYUP) &&
                        lich_viewer_command(event.key.keysym.scancode,false,event.type==SDL_KEYDOWN && !event.key.repeat)) continue;
                    if ((event.type==SDL_CONTROLLERBUTTONDOWN || event.type==SDL_CONTROLLERBUTTONUP) &&
                        lich_viewer_command(event.cbutton.button,true,event.type==SDL_CONTROLLERBUTTONDOWN)) continue;
""" + event).replace(draw,draw+"""
                if(ImGui::GetCurrentContext()){
                    auto dims=ImGui::GetIO().DisplaySize;
                    lich_viewer_draw(dims.x,dims.y);
                }""")
    start, body = source.split("void Engine::Update() {")
    start += Path(__file__).with_name("chronicle.inc").read_text()
    start += enum_from_rust(__file__, "EngineOp") + """
extern "C" void lich_update(void*, int, int(*)(void*, EngineOp, size_t));
struct LichState { bool skip, same_type, same_id; };
static_assert(sizeof(LichState) == 3 && kEngineStateActionPopState == 1 &&
              kEngineStateActionPopUntilType == 2 && kEngineStateActionPopUntilID == 3,
              "Update lich_destination");
extern "C" size_t lich_destination(int, const LichState*, size_t);
void Engine::Update() {"""
    before, transition = body.split("        bool found = false;", 1)
    before += transition[transition.index("        std::deque<EngineState> final_pop;"):
                         transition.index("            std::deque<EngineState> local_popped_past;")]
    before += """
            if (esa.type == kEngineStateActionPushState) {
                state_history.push_front(current_engine_state_);
                pushed_current_to_history = true;
                new_engine_state = esa.state;
            } else {
                std::vector<LichState> candidates;
                candidates.reserve(state_history.size());
                for (const auto& item : state_history)
                    candidates.push_back({item.pop_past, item.type == esa.state.type, item.id == esa.state.id});
                size_t next = lich_destination(esa.type, candidates.data(), candidates.size());
                if (next < state_history.size()) {
                    for (size_t i = 0; i < next; ++i) {
                        final_pop.push_front(state_history.front());
                        state_history.pop_front();
                    }
                    new_engine_state = state_history.front();
                    state_history.pop_front();
                } else if (esa.allow_game_exit) {
                    Input::Instance()->RequestQuit();
                }
            }

"""
    rest = transition[transition.index("            if (pushed_current_to_history == false)"):]
    pre, remaining = rest.split("    sound.UpdateGameTimestep(game_timer.timestep);", 1)
    tail = remaining[remaining.index("    ScriptableCampaign* sc = GetCurrentCampaign();"):]
    for n, signature in enumerate(["LoadLevel(Path queued_level)", "LoadLevelData(const Path& level_path)", "LoadScreenLoop(bool loading_in_progress)"]):
        match = "void Engine::" + signature + " {"
        if tail.count(match) != 1:
            raise ValueError("Level loader entry point changed")
        tail = tail.replace(match, match + f"\n    LichStream level_stream({n});")
    tail = tail.replace("game_timer.game_time += game_timer.timestep;", "if (!lich_fixed_simulation()) game_timer.game_time += game_timer.timestep;")
    tail=tail.replace("    ModLoading::Instance().InitMods();","    ModLoading::Instance().InitMods();\n    lich_rules_ready();")
    tail=tail.replace("    level_loaded_ = false;\n    DebugDraw::Instance()->Dispose();","""    if(level_loaded_) lich_finish_film();
    level_loaded_ = false;
    DebugDraw::Instance()->Dispose();""")
    tail=tail.replace("            ClearLoadedLevel();\n            forced_split_screen_mode", """            ClearLoadedLevel();
            if(lich_fixed_simulation() && !Online::Instance()->IsActive()){
                game_timer.frame_count=0; game_timer.game_time=0;
                game_timer.CancelTimedSlowMotion();
            }
            forced_split_screen_mode""")
    tail=tail.replace("            SessionSaves::SceneLoaded();","""            SessionSaves::SceneLoaded();
            if(!Online::Instance()->IsActive() && !Online::Instance()->LobbyHonourMode() &&
               !SessionSaves::Loading() && !GetCurrentCampaign() &&
               scenegraph_->map_editor->state_==MapEditor::kInGame &&
               !config["load_all_levels"].toBool() && !config["quit_after_load"].toBool() &&
               !config["level_load_stress"].toBool())
                lich_auto_film(level_path.GetOriginalPathStr(),config["no_dialogues"].toBool());""")
    return start + before + pre + Path(__file__).with_suffix(".inc").read_text() + "\n" + tail
