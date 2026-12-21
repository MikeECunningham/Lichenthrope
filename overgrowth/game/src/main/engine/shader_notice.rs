// SPDX-License-Identifier: Apache-2.0
//! Menu shader warmup. The notice belongs to the thread drawing the menu.
#![forbid(unsafe_code)]
use super::{
    IM_GUI_COND_ALWAYS, IM_GUI_WINDOW_FLAGS_ALWAYS_AUTO_RESIZE, IM_GUI_WINDOW_FLAGS_NO_DECORATION,
    IM_GUI_WINDOW_FLAGS_NO_FOCUS_ON_APPEARING, IM_GUI_WINDOW_FLAGS_NO_INPUTS,
    IM_GUI_WINDOW_FLAGS_NO_NAV, IM_GUI_WINDOW_FLAGS_NO_SAVED_SETTINGS,
};
use lichenthrope_interface::{pos2, vec2};

#[derive(Default, Clone, Copy)]
struct Notice {
    last_busy: Option<u32>,
    ready: Option<u32>,
}

impl Notice {
    fn visible(&mut self, now: u32, busy: bool) -> bool {
        if busy {
            self.last_busy = Some(now);
            self.ready = None;
            return true;
        }
        if let Some(previous) = self.last_busy.take()
            && now.wrapping_sub(previous) <= 1000
        {
            self.ready = Some(now);
        }
        if self
            .ready
            .is_some_and(|start| now.wrapping_sub(start) < 2000)
        {
            true
        } else {
            self.ready = None;
            false
        }
    }
}

pub(super) fn draw() {
    thread_local! { static NOTICE: std::cell::Cell<Notice> = const {
        std::cell::Cell::new(Notice { last_busy: None, ready: None })
    }; }
    let progress = crate::graphics::graphics::warm_up_progress();
    let mut status = NOTICE.get();
    let visible = status.visible(lichenthrope_platform::ticks(), progress.is_some());
    NOTICE.set(status);
    if !visible {
        return;
    }
    crate::gui::controls::with(|ui| {
        let scale = ui.state.io.font_global_scale;
        let gap = 16. * scale;
        let at = pos2(ui.state.io.display_size[0] - gap, gap);
        ui.next.position = Some((at, IM_GUI_COND_ALWAYS as i32, vec2(1., 0.)));
        ui.next.alpha = Some(0.7);
        let flags = IM_GUI_WINDOW_FLAGS_NO_DECORATION
            | IM_GUI_WINDOW_FLAGS_NO_INPUTS
            | IM_GUI_WINDOW_FLAGS_ALWAYS_AUTO_RESIZE
            | IM_GUI_WINDOW_FLAGS_NO_SAVED_SETTINGS
            | IM_GUI_WINDOW_FLAGS_NO_FOCUS_ON_APPEARING
            | IM_GUI_WINDOW_FLAGS_NO_NAV;
        if ui.begin("##shader_notice", None, flags as i32) {
            if let Some((kind, done, total)) = progress {
                ui.label("Compiling shaders", None, false);
                let size = vec2(280. * scale, 0.);
                if total > 0 {
                    let label = format!("{kind} {done} / {total}");
                    ui.progress(done as f32 / total as f32, size, Some(&label));
                } else {
                    ui.progress(0., size, Some(kind));
                }
            } else {
                ui.label("Shaders ready", None, false);
            }
        }
        ui.end();
    });
}

#[test]
fn ready_expires_after_two_seconds_even_when_the_clock_wraps() {
    let mut state = Notice::default();
    assert!(!state.visible(0, false));
    assert!(state.visible(u32::MAX - 14, true));
    assert!(state.visible(u32::MAX - 5, false));
    assert!(state.visible(1993, false));
    assert!(!state.visible(1994, false));
    assert!(state.visible(2000, true));
    assert!(!state.visible(4000, false));
}
