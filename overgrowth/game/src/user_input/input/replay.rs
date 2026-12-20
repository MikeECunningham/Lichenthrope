//! Local physical devices are independent of the recorded input table.
use super::*;

/// The replay may create more (or fewer) logical players than are watching.
/// Freeze controller ownership before it installs its simulated input table.
pub(crate) unsafe fn viewer_devices() -> std::collections::BTreeMap<i32, usize> {
    let mut result = std::collections::BTreeMap::new();
    unsafe {
        let input = crate::services::input_instance();
        let keyboard = crate::view::fields::input_local_keyboard_player_index(input);
        if keyboard >= 0 {
            result.insert(-1, keyboard as usize);
        }
        let devices = input.add(INPUT_OPEN_JOYSTICKS);
        let mut it = 0usize;
        let mut end = 0usize;
        let current = (&raw mut it).cast();
        let last = (&raw mut end).cast();
        ffi::map_begin(current, devices);
        ffi::map_end(last, devices);
        while ffi::std_different(current, last) {
            let entry = ffi::rb_tree_const_iterator_star(current);
            let joystick = ffi::reference_counter_get_const(entry.add(PAIR_SECOND));
            let input_id = joystick
                .add(JOYSTICK_STRUCT_PLAYER_INPUT)
                .cast::<i32>()
                .read();
            let seat = input_local_player_index_for_input_id(input, input_id);
            if input_id >= 0 && seat >= 0 && seat != keyboard {
                result.insert(entry.add(PAIR_FIRST).cast::<i32>().read(), seat as usize);
            }
            ffi::rb_tree_const_iterator_next(current);
        }
    }
    result
}

// Intercept physical camera controls before gameplay, console and seat-join
// bindings. Unconsumed transport keys continue to lich_viewer_command.
pub(crate) unsafe fn viewer_pointer_event(event: Ptr) -> bool {
    use crate::spectator;
    const AXIS: u32 = SDL_JOYAXISMOTION;
    const DOWN: u32 = SDL_JOYBUTTONDOWN;
    const UP: u32 = SDL_JOYBUTTONUP;
    if !spectator::active() {
        return false;
    }
    unsafe {
        let kind = event.add(SDL_EVENT_TYPE).cast::<u32>().read();
        if kind == SDL_WINDOWEVENT
            && *event.add(SDL_EVENT_WINDOW + SDL_WINDOW_EVENT_EVENT) as u32
                == SDL_WINDOWEVENT_FOCUS_LOST
        {
            spectator::focus_lost();
            lich_viewer_pointer(3, 0, 0);
            return false;
        }
        if matches!(kind, SDL_JOYDEVICEADDED | SDL_JOYDEVICEREMOVED) {
            spectator::focus_lost();
            return false;
        }
        let device = match kind {
            SDL_KEYDOWN | SDL_KEYUP | SDL_MOUSEBUTTONDOWN | SDL_MOUSEBUTTONUP | SDL_MOUSEMOTION => {
                -1
            }
            AXIS | DOWN | UP => event.add(8).cast::<i32>().read(),
            _ => return false,
        };
        if kind == AXIS {
            spectator::axis(
                device,
                *event.add(12) as usize,
                event.add(16).cast::<i16>().read(),
            );
            return true;
        }
        if !spectator::device(device) {
            return true;
        }
        let cursor = viewer_cursor();
        let x = event.add(SDL_MOUSE_MOTION_EVENT_X).cast::<i32>().read();
        let y = event.add(SDL_MOUSE_MOTION_EVENT_Y).cast::<i32>().read();
        match kind {
            SDL_MOUSEMOTION => {
                let dx = event.add(SDL_MOUSE_MOTION_EVENT_XREL).cast::<i32>().read();
                let dy = event.add(SDL_MOUSE_MOTION_EVENT_YREL).cast::<i32>().read();
                spectator::motion(dx, dy, cursor);
                if cursor {
                    lich_viewer_pointer(0, x, y);
                }
                true
            }
            SDL_MOUSEBUTTONDOWN | SDL_MOUSEBUTTONUP => {
                let button = *event.add(SDL_EVENT_BUTTON + SDL_MOUSE_BUTTON_EVENT_BUTTON);
                let down = kind == SDL_MOUSEBUTTONDOWN;
                if button == 1 && cursor && lich_viewer_pointer(if down { 1 } else { 2 }, x, y) {
                    return true;
                }
                spectator::button(button, down);
                true
            }
            SDL_KEYDOWN | SDL_KEYUP => {
                let key = event
                    .add(SDL_KEYBOARD_EVENT_KEYSYM + SDL_KEYSYM_SCANCODE)
                    .cast::<i32>()
                    .read();
                spectator::input(key, kind == SDL_KEYDOWN, false)
            }
            DOWN | UP => spectator::input(*event.add(12) as i32, kind == DOWN, true),
            _ => false,
        }
    }
}
