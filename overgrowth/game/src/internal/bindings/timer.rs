//! Host time sources. Frame history and fixed updates live in the game.
pub(super) use crate::host_time::ticks as sdl_ts_get_ticks;
pub(super) use crate::host_time::precise as get_precision_time;
