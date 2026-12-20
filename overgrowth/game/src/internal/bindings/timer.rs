//! Host time sources. Frame history and fixed updates live in the game.
unsafe extern "C" {
    #[link_name = "_Z15SDL_TS_GetTicksv"]
    pub(super) fn sdl_ts_get_ticks() -> u32;
    #[link_name = "lich_sim_millis"]
    pub(super) fn lich_sim_millis(a0: u32) -> u32;
    #[link_name = "_Z16GetPrecisionTimev"]
    pub(super) fn get_precision_time() -> u64;
}
