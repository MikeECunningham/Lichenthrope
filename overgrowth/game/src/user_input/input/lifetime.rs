// SPDX-License-Identifier: Apache-2.0
//! Local input is shared by UI, script bindings and the simulation's input
//! sampler. It must survive scene reloads. Replays inject into this same state.
use super::*;
use crate::{
    OnceValue,
    user_input::{keyboard, mouse},
    view::{
        handles::Joystick,
        nodes::{Field, Injected, Int, KeyBits, Ordered, Text, Two},
        records,
    },
};

const WIDTH: usize = 5584;
const NAMES: usize = 32;
const KEYBOARD_STATUS: usize = INPUT_KEYBOARD + 8;
type InjectedKeys = Ordered<Text, Injected>;
type Bindings = Ordered<Text, Ordered<Text, Text>>;
type Joysticks = Ordered<Int, Joystick>;
static DEVICE: OnceValue<WIDTH> = OnceValue::new(Some(release));

pub(crate) unsafe extern "C" fn instance() -> Ptr {
    unsafe { DEVICE.get(|p| init(p)) }
}

unsafe extern "C" fn init(p: Ptr) {
    unsafe {
        p.write_bytes(0, WIDTH);
        Ordered::<Text, Text>::init(p.add(NAMES));
        InjectedKeys::init(p.add(INPUT_INJECTED_KEYS));
        Ordered::<Int, InjectedKeys>::init(p.add(INPUT_INJECTED_PLAYER_KEYS));
        Ordered::<Int, Two>::init(p.add(INPUT_INJECTED_PLAYER_LOOK));
        Ordered::<Int, Int>::init(p.add(INPUT_POLLED_MENU_SOURCES));
        Ordered::<Int>::init(p.add(INPUT_CONTROLLER_JOIN_PRESSES));
        p.add(INPUT_KEYBOARD_MENU_SHARED).cast::<bool>().write(true);
        p.add(INPUT_LAST_CONTROLLER_BUTTON_INSTANCE)
            .cast::<i32>()
            .write(-1);
        Bindings::init(p.add(INPUT_BINDINGS));
        Joysticks::init(p.add(INPUT_OPEN_JOYSTICKS));
        keyboard::initialize_keyboard_keyboard(p.add(INPUT_KEYBOARD));
        mouse::initialize_mouse_mouse(p.add(INPUT_MOUSE));
        initialize_input_input(p);
    }
}

unsafe extern "C" fn release(p: Ptr) {
    unsafe {
        Ordered::<Int, KeyBits>::release(p.add(KEYBOARD_STATUS));
        Joysticks::release(p.add(INPUT_OPEN_JOYSTICKS));
        records::live::INPUTS.free(p.add(INPUT_PLAYER_INPUTS));
        Bindings::release(p.add(INPUT_BINDINGS));
        records::WORD.free(p.add(INPUT_LOCAL_PLAYER_INPUTS));
        Ordered::<Int>::release(p.add(INPUT_CONTROLLER_JOIN_PRESSES));
        Ordered::<Int, Int>::release(p.add(INPUT_POLLED_MENU_SOURCES));
        Ordered::<Int, Two>::release(p.add(INPUT_INJECTED_PLAYER_LOOK));
        Ordered::<Int, InjectedKeys>::release(p.add(INPUT_INJECTED_PLAYER_KEYS));
        InjectedKeys::release(p.add(INPUT_INJECTED_KEYS));
        Ordered::<Text, Text>::release(p.add(NAMES));
    }
}
