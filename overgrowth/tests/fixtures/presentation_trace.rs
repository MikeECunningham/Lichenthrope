//! Original renderer ABI for the comparison program only. Production
//! chooses its backend per graphics context.
#[path = "../../src/presentation.rs"]
mod presentation;
#[path = "../../game/src/graphics/state.rs"]
mod state;

#[unsafe(no_mangle)]
static mut g_render_backend: i32 = 0;

#[unsafe(export_name = "_ZN6VkStub5NewIdEv")]
extern "C" fn next_id() -> u32 {
    state::next_render_id()
}

#[unsafe(export_name = "_ZN7GLStateC1Ev")]
unsafe extern "C" fn init(out: *mut u8) {
    unsafe { state::init(out) }
}

#[unsafe(export_name = "_ZN7GLStateC2Ev")]
unsafe extern "C" fn init_base(out: *mut u8) {
    unsafe { state::init(out) }
}
