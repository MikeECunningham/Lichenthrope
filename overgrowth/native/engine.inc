// Copyright 2022 Wolfire Games LLC. Apache-2.0.
// Engine::Update's private native storage and script API.
float saved_interp = 0, saved_time = 0;
uint32_t saved_ticks = 0;
int saved_steps = 0;
auto native = [&](EngineOp action, size_t index) -> int {
    switch (action) {
        case EngineOp::Sound:
            sound.UpdateGameTimestep(game_timer.timestep);
            sound.Update();
            break;
        case EngineOp::ShuttingDown: return Online::Instance()->IsAwaitingShutdown();
        case EngineOp::StopNetwork: Online::Instance()->StopMultiplayer(); break;
        case EngineOp::Online: return Online::Instance()->IsActive();
        case EngineOp::Receive: Online::Instance()->CheckPendingMessages(); break;
        case EngineOp::Loaded: return level_loaded_;
        case EngineOp::Waiting: return waiting_for_input_;
        case EngineOp::QuietAssets: GetAssetManager()->SetLoadWarningMode(false, "", ""); break;
        case EngineOp::LevelAssets:
            GetAssetManager()->SetLoadWarningMode(true, "Main Game Mode", scenegraph_->level_path_.GetOriginalPath());
            break;
        case EngineOp::UiInput: UpdateControls(ui_timer.timestep, false); break;
        case EngineOp::UiClock: ui_timer.Update(); break;
        case EngineOp::MenuActive: return scriptable_menu_ != nullptr;
        case EngineOp::MenuUpdate: scriptable_menu_->Update(); break;
        case EngineOp::MenuClosing: return scriptable_menu_->IsDeleteScheduled();
        case EngineOp::DeleteMenu: delete scriptable_menu_; scriptable_menu_ = nullptr; break;
        case EngineOp::StatePending: return !queued_engine_state_.empty();
        case EngineOp::Popups: {
            std::vector<std::pair<std::string, std::string>> popups;
            {
                std::lock_guard<std::mutex> lock(popup_mutex_);
                popups.swap(pending_popups_);
            }
            for (const auto& p : popups) scriptable_menu_->QueueBasicPopup(p.first, p.second);
            break;
        }
        case EngineOp::MenuSound: sound.UpdateGameTimescale(1.0f); break;
        case EngineOp::LoadingInputPending: return last_loading_input_time < finished_loading_time;
        case EngineOp::HasTip: return load_screen_tip[0] != 0;
        case EngineOp::SkipPause: return config["skip_loading_pause"].toNumber<bool>();
        case EngineOp::NoDialogs: return config["no_dialogues"].toNumber<bool>();
        case EngineOp::Interrupted: return interrupt_loading;
        case EngineOp::IsClient: return Online::Instance()->IsClient();
        case EngineOp::MapStart: return Online::Instance()->ForceMapStartOnLoad();
        case EngineOp::ClearWait: waiting_for_input_ = false; break;
        case EngineOp::Wait: waiting_for_input_ = true; break;
        case EngineOp::StartPaused: return config["test_start_paused"].toNumber<bool>();
        case EngineOp::Pause: user_paused = true; CommitPause(); break;
        case EngineOp::Playing: return scenegraph_->map_editor->state_ == MapEditor::kInGame;
        case EngineOp::Paused: return paused;
        case EngineOp::HasSlowMo: return game_timer.HasTimedSlowMotion();
        case EngineOp::AllowCinema: return Online::Instance()->AllowsSoloCinematics();
        case EngineOp::CancelSlowMo: game_timer.CancelTimedSlowMotion(); break;
        case EngineOp::GameSteps:
            return game_timer.updates_since_last_frame = game_timer.GetStepsNeeded(SDL_TS_GetTicks());
        case EngineOp::BeginTick:
            saved_interp = game_timer.timestep_error;
            saved_time = game_timer.wall_time;
            saved_ticks = game_timer.wall_ticks;
            saved_steps = game_timer.updates_since_last_frame;
            game_timer.timestep_error = 0;
            // Legacy network pose buffers receive packets outside this tick
            // and sample them inside it. Keep both operations on one clock.
            if (!Online::Instance()->IsActive() || Online::Instance()->IsLocalOnlySession()) {
                game_timer.wall_ticks = lich_sim_millis(saved_ticks);
                game_timer.wall_time = game_timer.wall_ticks * 0.001f;
            }
            game_timer.updates_since_last_frame = 1;
            // Scripts read the same eye position and facing even between draws.
            for (int id=0; id<ActiveCameras::NumCameras(); ++id)
                if (auto* cam = ActiveCameras::GetCamera(id)) cam->applyViewpoint();
            for (auto& cam : ActiveCameras::Instance()->GetVirtualCameras()) cam.applyViewpoint();
            break;
        case EngineOp::SeatCount: return Input::Instance()->GetNumLocalPlayers();
        case EngineOp::WarnDesync:
            gui.AddDebugText("_desync", "WARNING: SIMULATION DESYNC. First mismatch at tick " + std::to_string(index), 8.0f);
            break;
        case EngineOp::Capture: LichInputs(true); break;
        case EngineOp::Inject: LichInputs(false); break;
        case EngineOp::FlushCharacters: LichFlushCharacters(scenegraph_); break;
        case EngineOp::PredictionAnchor: return lich_prediction_anchor(scenegraph_, &game_timer, index!=0);
        case EngineOp::Checkpoint: lich_checkpoint(scenegraph_, &game_timer); break;
        case EngineOp::Observe:
            LichMeasure(scenegraph_);
            break;
        case EngineOp::EndTick:
            game_timer.timestep_error = saved_interp;
            game_timer.wall_time = saved_time;
            game_timer.wall_ticks = saved_ticks;
            game_timer.updates_since_last_frame = saved_steps;
            break;
        case EngineOp::Stop:
            if (lich_menu_film()) {
                if (!IsStateQueued()) {
                    EngineStateAction back;
                    back.type=kEngineStateActionPopState;
                    back.allow_game_exit=false;
                    QueueState(back);
                }
            } else Input::Instance()->RequestQuit();
            break;
        case EngineOp::Avatar: avatar_control_manager.Update(); break;
        case EngineOp::DebugDraw:
            DebugDraw::Instance()->Update(game_timer.timestep);
            DebugDrawAux::Instance()->Update(game_timer.timestep);
            break;
        case EngineOp::GameClock: game_timer.Update(); break;
        case EngineOp::Controls: UpdateControls(game_timer.timestep, false); break;
        case EngineOp::Flares: scenegraph_->flares.Update(game_timer.timestep); break;
        case EngineOp::Scene: scenegraph_->Update(game_timer.timestep, game_timer.game_time); break;
        case EngineOp::Camera: ActiveCameras::Get()->getCameraObject()->Update(game_timer.timestep); break;
        case EngineOp::UiCamera: ActiveCameras::Get()->getCameraObject()->Update(ui_timer.timestep); break;
        case EngineOp::SyncObjects: Online::Instance()->UpdateObjects(scenegraph_); break;
        case EngineOp::SyncMeshes:
            for (auto eo : scenegraph_->visible_static_meshes_) eo->Update(game_timer.timestep);
            break;
        case EngineOp::Editor: scenegraph_->map_editor->Update(&cursor); break;
        case EngineOp::Bake:
            if (kLightProbeEnabled && KeyCommand::CheckPressed(Input::Instance()->getKeyboard(),
                    KeyCommand::kBakeGI, KIMF_MENU | KIMF_LEVEL_EDITOR_GENERAL))
                scenegraph_->map_editor->BakeLightProbes(0);
            break;
        case EngineOp::Effects: particle_types.Update(game_timer.timestep); break;
        case EngineOp::Level: scenegraph_->level->Update(paused); break;
        case EngineOp::PausedCharacters:
            for (auto& actor : scenegraph_->movement_objects_) {
                auto* mo = static_cast<MovementObject*>(actor);
                if (mo->controlled && scenegraph_->map_editor->state_ == MapEditor::kInGame) mo->UpdatePaused();
            }
            break;
        case EngineOp::Toggle: HandleRabbotToggleControls(); break;
        case EngineOp::DeleteCount: return scenegraph_->object_ids_to_delete.size();
        case EngineOp::DeleteAt: {
            int id = scenegraph_->object_ids_to_delete[index];
            if (id >= 0) scenegraph_->map_editor->DeleteID(id);
            break;
        }
        case EngineOp::ClearDeletes: scenegraph_->object_ids_to_delete.clear(); break;
        case EngineOp::Profiles: for (auto* ctx : ASProfiler::GetActiveContexts()) ctx->profiler.Update(); break;
        case EngineOp::GameSound:
            sound.UpdateGameTimescale(powf(game_timer.time_scale / current_global_scale_mult, 0.5f)); break;
        case EngineOp::FinishLevel: level_updated_ = min(10, level_updated_ + 1); break;
    }
    return 0;
};
lich_update(&native, num_ui_timesteps, [](void* context, EngineOp action, size_t i) {
    return (*static_cast<decltype(native)*>(context))(action, i);
});
