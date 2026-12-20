// Imports for Main/main. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::memory::allocation::og_malloc as og_malloc;
pub(super) use crate::memory::allocation::og_free as og_free;
pub(super) use crate::testing::test_bridge::test_bridge_instance as test_bridge_instance;
pub(super) use crate::testing::test_bridge::test_bridge_pump as test_bridge_pump;
pub(super) use crate::main::engine::engine_update as engine_update;
pub(super) use crate::graphics::graphics::graphics_swap_to_screen as graphics_swap_to_screen;
pub(super) use crate::graphics::graphics::graphics_clear_gl_state as graphics_clear_gl_state;
pub(super) use crate::version::version::get_build_version as get_build_version;
pub(super) use crate::version::version::get_build_id_string as get_build_id_string;
pub(super) use crate::main::engine::engine_initialize as engine_initialize;
pub(super) use crate::internal::dialogues::dialog_initialize as dialog_initialize;
pub(super) use crate::internal::crashreport::crash_report_install as crash_report_install;
pub(super) use crate::testing::sampler::sampler_init as sampler_init;
pub(super) use crate::testing::test_bridge::test_bridge_start as test_bridge_start;
pub(super) use crate::internal::filesystem::clear_cache as clear_cache;
pub(super) use crate::game::savefile::save_file_execute_queued_write as save_file_execute_queued_write;
pub(super) use crate::testing::test_bridge::test_bridge_stop as test_bridge_stop;
pub(super) use crate::main::engine::engine_dispose as engine_dispose;
pub(super) use crate::memory::allocation::allocation_init as allocation_init;
pub(super) use crate::compat::platformsetup::set_up_environment as set_up_environment;
pub(super) use crate::version::version::get_build_timestamp as get_build_timestamp;
pub(super) use crate::version::version::get_arch as get_arch;
pub(super) use crate::version::version::get_platform as get_platform;
pub(super) use crate::internal::crashreport::crash_report_set_folder as crash_report_set_folder;
pub(super) use crate::compat::platformsetup::dispose_environment as dispose_environment;
pub(super) use crate::memory::allocation::allocation_dispose as allocation_dispose;
pub(super) use crate::logging::logdata::log_system_flush as log_system_flush;
pub(super) use crate::main::altmain::dds_convert_main as dds_convert_main;

pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::sdk::std_add as std_add;
pub(super) use crate::text::assign_c as basic_string_assign;
pub(super) use crate::internal::filesystem::get_logfile_path as get_logfile_path;
pub(super) use crate::internal::filesystem::get_write_path as get_write_path;
pub(super) use crate::globals::global_alloc;
pub(super) use crate::globals::global_config;
pub(super) use crate::globals::global_core_game_mod_id;
pub(super) use crate::globals::global_g_game_data_dir;
pub(super) use crate::globals::global_g_launch_lobby;
pub(super) use crate::globals::global_g_profiler_ctx;
pub(super) use crate::services::graphics_instance;
unsafe extern "C" {
    #[link_name = "_Z20RegisterMainThreadIDv"] pub(super) fn register_main_thread_id();
    #[link_name = "time"] pub(super) fn time(a0: Ptr) -> i64;
    #[link_name = "_Z12rand_ts_seedj"] pub(super) fn rand_ts_seed(a0: u32);
    #[link_name = "lich_tiles_set_allocator"] pub(super) fn dt_alloc_set_custom(a0: Ptr, a1: Ptr);
}
pub(super) use crate::view::delete::engine as delete_engine;
pub(super) use crate::main::engine::lifetime::new_engine as new_engine;
