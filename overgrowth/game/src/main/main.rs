//! Main-thread platform and game lifecycle, ported from Overdone Main/main.cpp.
//! Bindings own the native class layout. The Rust owner is unique and drains
//! pending save operations and worker tasks before releasing the scene.
// Copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

#[rustfmt::skip]
#[path = "bindings/main.rs"]
mod ffi;

use crate::{NULL, Ptr, Storage, c_text};
use std::{ffi::CStr, ptr::NonNull};

// Checked against the SDK at compile time in abi/main_main.cpp.
const ENGINE_QUITTING: usize = 46;
const ENGINE_SAVE_FILE: usize = 256;

const INFO: u32 = 4;
const WARNING: u32 = 8;
const ERROR: u32 = 16;
const FATAL: u32 = 32;
const DEBUG: u32 = 2;
const SPAM: u32 = 1;

/// Paths and switches live only for the duration of a platform session.
/// In particular, no global pointer retains the command-line options.
pub struct Launch<'a> {
    pub write: &'a CStr,
    pub work: &'a CStr,
    pub data: &'a CStr,
    pub lobby: &'a CStr,
    pub port: u16,
    pub debug: bool,
    pub spam: bool,
    pub clear_log: bool,
    pub clear_cache: bool,
    pub dry_run: bool,
}

pub enum Mode {
    Game,
    ConvertTextures,
    Diagnostics(fn() -> i32),
}

impl Launch<'_> {
    fn log_mask(&self) -> u32 {
        let mut mask = INFO | WARNING | ERROR | FATAL;
        if self.debug {
            mask |= DEBUG;
        }
        if self.spam {
            mask |= SPAM;
        }
        mask
    }
}

fn text(s: &CStr) -> Ptr {
    s.as_ptr().cast_mut().cast()
}

unsafe extern "C" fn dt_alloc_replacement(size: u64, _hint: u32) -> Ptr {
    unsafe { ffi::og_malloc(size, 4) }
}
unsafe extern "C" fn dt_free_replacement(ptr: Ptr) {
    unsafe { ffi::og_free(ptr) }
}

/// One live engine, confined to the thread that owns the window and graphics contexts.
/// The only constructor is private to the platform startup sequence.
pub struct Runtime {
    pub(super) engine: NonNull<u8>,
}

impl Runtime {
    unsafe fn start(options: &Launch<'_>) -> Self {
        // SAFETY: the platform and allocation contexts are initialized. Physics
        // claims the main thread before any task pool can submit work to it.
        unsafe {
            lichenthrope_physics::physics::claim_main_thread();
            let engine = NonNull::new(ffi::new_engine()).expect("engine allocation");
            ffi::engine_initialize(engine.as_ptr());
            let available =
                std::thread::available_parallelism().map_or(1, |n| n.get().min(64) as i32);
            let (workers, physics) =
                crate::internal::config::variant::worker_settings(available - 1);
            crate::job::start(available, workers);
            lichenthrope_physics::physics::install_worker_pool(physics);
            ffi::dialog_initialize();
            ffi::crash_report_install();
            if options.port != 0 {
                ffi::sampler_init();
                ffi::test_bridge_start(ffi::test_bridge_instance(), options.port.into());
            }
            if options.clear_cache {
                ffi::clear_cache(false)
            }
            if options.dry_run {
                ffi::clear_cache(true)
            }
            Self { engine }
        }
    }

    pub fn quitting(&self) -> bool {
        // SAFETY: the checked bool field remains live until Drop.
        unsafe {
            self.engine
                .as_ptr()
                .add(ENGINE_QUITTING)
                .cast::<bool>()
                .read()
        }
    }

    /// An interactive unsaved edit is the sole reason to draw while
    /// presentation is disabled. Never discard changes for a batch run.
    pub fn needs_save_prompt(&self) -> bool {
        let engine = self.engine.as_ptr();
        unsafe { super::engine::needs_save_prompt(engine) }
    }

    pub fn pump(&mut self) {
        unsafe { ffi::test_bridge_pump(ffi::test_bridge_instance(), self.engine.as_ptr()) }
    }

    pub fn update(&mut self, driver: &mut impl crate::Driver) {
        unsafe { ffi::engine_update(self.engine.as_ptr(), driver) }
    }

    pub fn present(&mut self) {
        unsafe {
            let graphics = ffi::graphics_instance();
            ffi::graphics_swap_to_screen(graphics);
            ffi::graphics_clear_gl_state(graphics);
        }
    }
}

impl Drop for Runtime {
    fn drop(&mut self) {
        // SAFETY: the platform environment outlives this owner. Queued saves
        // can still access assets. No worker may outlive its script or scene.
        unsafe {
            let engine = self.engine.as_ptr();
            ffi::save_file_execute_queued_write(engine.add(ENGINE_SAVE_FILE));
            ffi::test_bridge_stop(ffi::test_bridge_instance());
            crate::job::shutdown();
            ffi::engine_dispose(engine);
            ffi::delete_engine(engine);
        }
    }
}

/// # Safety
/// Call on the main thread before starting the engine.
pub unsafe fn version() -> String {
    unsafe {
        let build = CStr::from_ptr(ffi::get_build_version().cast()).to_string_lossy();
        let id = CStr::from_ptr(ffi::get_build_id_string().cast()).to_string_lossy();
        if id == "none" {
            build.into_owned()
        } else {
            format!("{build}_{id}")
        }
    }
}

/// # Safety
/// Call only on the main thread, before startup or while simulation is suspended
/// for a map transition. No thread may have a live borrow of the configuration.
pub unsafe fn load_config(config: &CStr) {
    unsafe {
        crate::internal::config::apply_launch_config(ffi::global_config(), config.to_bytes());
    }
}

unsafe fn log(parts: &[Ptr]) {
    unsafe {
        let mut row = crate::logging::Line::new(INFO, b"__", b"platform.rs", line!() as i32);
        for &part in parts {
            row.c_string(part);
        }
        row.newline();
    }
}

unsafe fn crash_folder() {
    unsafe {
        let base = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let folder = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let log = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let path = base.create(|dst| ffi::get_write_path(dst, ffi::global_core_game_mod_id()));
        let crashes = folder.create(|dst| ffi::std_add(dst, path, c_text(c"crashes/")));
        let file = log.create(|dst| ffi::get_logfile_path(dst));
        ffi::crash_report_set_folder(crashes, file);
    }
}

unsafe fn game(options: &Launch<'_>, executable: Ptr, run: impl FnOnce(Runtime) -> Runtime) {
    const MIB: u64 = 1024 * 1024;
    unsafe {
        ffi::crash_report_install();
        ffi::register_main_thread_id();
        ffi::rand_ts_seed(crate::random::clock_seed(ffi::time(NULL) as u32));
        let alloc = ffi::global_alloc();
        ffi::allocation_init(alloc);
        ffi::dt_alloc_set_custom(
            self::dt_alloc_replacement as *const () as Ptr,
            self::dt_free_replacement as *const () as Ptr,
        );
        let context = std::pin::pin!(Storage::<1>::new(None));
        let profiler = context.zeroed();
        let profiler_slot = ffi::global_g_profiler_ctx().cast::<Ptr>();
        profiler_slot.write(profiler);
        ffi::set_up_environment(executable, text(options.write), text(options.work));
        {
            let name = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let path = name.create(|dst| ffi::get_logfile_path(dst));
            let retain = if options.clear_log { 0 } else { 10 * MIB };
            crate::logging::logdata::register_file(
                options.log_mask(),
                crate::text::bytes(path),
                retain,
                40 * MIB,
            );
        }
        let space = c_text(c" ");
        log(&[
            c_text(c"Starting program. Version "),
            ffi::get_build_version(),
            c_text(c"_"),
            ffi::get_build_id_string(),
            space,
            ffi::get_build_timestamp(),
            space,
            ffi::get_arch(),
            space,
            ffi::get_platform(),
        ]);
        crash_folder();

        // The callback temporarily places the owner in Bevy's non-send storage.
        // It must return it before the platform allocator is torn down.
        drop(run(Runtime::start(options)));

        profiler_slot.write(NULL);
        log(&[c_text(c"Program terminated successfully.")]);
        ffi::dispose_environment();
        crate::logging::logdata::unregister_file();
        ffi::allocation_dispose(alloc);
        ffi::log_system_flush();
    }
}

/// Enter the platform exactly once. The texture converter and diagnostics
/// suite run without a game window or a worker pool.
///
/// # Safety
/// Must run on the process main thread. No other platform session may exist.
/// The platform can modify argv[0] during executable path resolution.
pub unsafe fn launch(
    options: Launch<'_>,
    mode: Mode,
    arguments: &mut [Vec<u8>],
    run: impl FnOnce(Runtime) -> Runtime,
) -> Result<i32, String> {
    let count = arguments
        .len()
        .try_into()
        .map_err(|_| "argument count overflow")?;
    if arguments.is_empty()
        || arguments
            .iter()
            .any(|s| CStr::from_bytes_with_nul(s).is_err())
    {
        return Err("Invalid platform arguments".into());
    }
    let mut argv: Vec<_> = arguments.iter_mut().map(Vec::as_mut_ptr).collect();
    argv.push(NULL);
    unsafe {
        ffi::basic_string_assign(ffi::global_g_launch_lobby(), text(options.lobby));
        ffi::basic_string_assign(ffi::global_g_game_data_dir(), text(options.data));
        crate::logging::logdata::configure(options.log_mask(), matches!(&mode, Mode::Game));
        let code = match mode {
            Mode::Game => {
                game(&options, argv[0], run);
                0
            }
            Mode::ConvertTextures => ffi::dds_convert_main(
                count,
                argv.as_mut_ptr().cast(),
                text(options.write),
                text(options.work),
            ),
            Mode::Diagnostics(run_checks) => run_checks(),
        };
        crate::logging::logdata::configure(0, false);
        Ok(code)
    }
}
