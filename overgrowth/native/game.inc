// Overgrowth, Copyright 2022 Wolfire Games LLC, Apache-2.0.
// Platform boundary for the Rust frame schedule. No engine pointer survives
// the environment, and every call runs on the thread owning the graphics context.
extern "C" {
uint32_t lich_clock_seed(uint32_t);
bool lich_quitting(const Engine* engine) { return engine->quitting_; }
void lich_begin_frame(Engine* engine) {
    STIMING_STARTFRAME();
    STIMING_START_COARSE(STUpdate);
    TestBridge::Instance()->Pump(engine);
}
void lich_engine_update(Engine* engine) {
    engine->Update();
    STIMING_END_COARSE(STUpdate);
}
int lich_frame_limit() {
    auto& cfg = Graphics::Instance()->config_;
    return (g_draw_vr || cfg.vSync() || !cfg.limit_fps_in_game()) ? 0 : cfg.max_frame_rate();
}
uint32_t lich_ticks() { return SDL_TS_GetTicks(); }
void lich_draw(Engine* engine) {
    STIMING_START_COARSE(STDraw);
    engine->Draw();
}
void lich_draw_complete() { STIMING_END_COARSE(STDraw); }
void lich_present() {
    STIMING_START_COARSE(STDrawSwap);
    Graphics::Instance()->SwapToScreen();
    STIMING_END_COARSE(STDrawSwap);
    Graphics::Instance()->ClearGLState();
}
void lich_frame_complete() {
    STIMING_ENDFRAME();
    SDL_Delay(0);
    PROFILER_TICK(g_profiler_ctx);
}
}

// Process-scoped handlers must live outside the crash reporter's callback.
// The wrapper only borrows command-line storage for the duration of the call.
struct LichLaunch {
    const char *write, *work, *data, *lobby;
    int port;
    bool debug, spam, clear_log, disable_render, clear_cache, dry_run;
};
static const LichLaunch* launch;

static LogTypeMask log_mask() {
    LogTypeMask mask = LogSystem::info | LogSystem::warning | LogSystem::error | LogSystem::fatal;
    if (launch->debug) mask |= LogSystem::debug;
    if (launch->spam) mask |= LogSystem::spam;
    return mask;
}

extern "C" {
void lich_run_session(const LichLaunch*);
const char* lich_version() { return GetBuildVersion(); }
const char* lich_build_id() { return GetBuildIDString(); }
void lich_load_config(const char* text) {
    std::stringstream stream(text);
    config.Load(stream, false, true);
}
Engine* lich_create_engine() {
    PROFILER_ENTER(g_profiler_ctx, "Engine initialize");
    BulletJobs::ClaimMainThread();
    return new Engine();
}
void lich_initialize(Engine* engine) { engine->Initialize(); }
void lich_init_workers() { Jobs::Init(); }
void lich_init_physics() { BulletJobs::Install(); }
void lich_init_dialogs() { Dialog::Initialize(); }
void lich_reinstall_reporter() {
    CrashReportInstall();
    PROFILER_LEAVE(g_profiler_ctx);
}
void lich_test_bridge(int port) {
    Sampler::Init();
    TestBridge::Instance()->Start(port);
}
void lich_cache(bool dry) { ClearCache(dry); }
void lich_write_save(Engine* engine) {
    STIMING_FINALIZE();
    engine->save_file_.ExecuteQueuedWrite();
}
void lich_stop_bridge() { TestBridge::Instance()->Stop(); }
void lich_stop_workers() { Jobs::Shutdown(); }
void lich_dispose(Engine* engine) { engine->Dispose(); delete engine; }
}

static int with_environment(int, char** argv) {
    RegisterMainThreadID();
    rand_ts_seed(lich_clock_seed((unsigned int)time(nullptr)));
    alloc.Init();
    dtAllocSetCustom(dtAllocReplacement, dtFreeReplacement);
    rcAllocSetCustom(rcAllocReplacement, rcFreeReplacement);
    ProfilerContext profiler;
    profiler.Init(&alloc.stack);
    g_profiler_ctx = &profiler;
    SetUpEnvironment(argv[0], launch->write, launch->work);
    FileHandler file_log(GetLogfilePath(), launch->clear_log ? 0 : 10 * 1024 * 1024, 40 * 1024 * 1024);
    STIMING_INIT(GetWritePath(CoreGameModID).c_str());
    STIMING_ADDVISUALIZATION(STUpdate, vec3(0.7,0.3,0.3),
                             STDraw, vec3(0.3,0.7,0.3), STDrawSwap, vec3(0.3,0.3,0.7));
    STIMING_SETVISUALIZATIONSCALE(16, 32);
    STIMING_INITVISUALIZATION();
    LogSystem::RegisterLogHandler(log_mask(), &file_log);
    LOGI << "Starting program. Version " << GetBuildVersion() << "_" << GetBuildIDString()
         << " " << GetBuildTimestamp() << " " << GetArch() << " " << GetPlatform() << std::endl;
    CrashReportSetFolder(GetWritePath(CoreGameModID) + "crashes/", GetLogfilePath());
    lich_run_session(launch);
    profiler.Dispose(&alloc.stack);
    LOGI << "Program terminated successfully." << std::endl;
    DisposeEnvironment();
    LogSystem::DeregisterLogHandler(&file_log);
    alloc.Dispose();
    LogSystem::Flush();
    return 0;
}

extern "C" int lich_platform(int argc, char** argv, const LichLaunch* options, int mode) {
#if ENABLE_FPU_SIGNALS == 1
    feenableexcept(FE_INVALID | FE_OVERFLOW);
#endif
    launch = options;
    g_launch_lobby = launch->lobby;
    g_game_data_dir = launch->data;
    ConsoleHandler console;
    int result = 1;
    LogSystem::RegisterLogHandler(log_mask(), &console);
    if (mode == 1) {
        result = DDSConvertMain(argc, argv, launch->write, launch->work);
    } else if (mode == 2) {
#ifdef UNIT_TESTS
        result = RunUnitTests();
#else
        LOGE << "Unit tests disabled in this build." << std::endl;
#endif
    } else {
        LogSystem::RegisterLogHandler(log_mask(), &ram_handler);
        result = RunWithCrashReport(argc, argv, with_environment);
        LogSystem::DeregisterLogHandler(&ram_handler);
    }
    LogSystem::DeregisterLogHandler(&console);
    launch = nullptr;
    return result;
}
