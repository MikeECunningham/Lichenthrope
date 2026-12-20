// Adapted from Source/UserInput/input.cpp, Copyright 2022 Wolfire Games LLC.
// Modified by Overgrowth Online (crxhvrd). SPDX-License-Identifier: Apache-2.0

namespace {
struct InputLabel {
    const char* bytes;
    size_t len;
};
InputLabel label(const std::string& s) { return {s.data(), s.size()}; }
struct InputDevices {
    int source;
    bool use_controller, poll_pad, gameplay_pad, keyboard, shared_menu;
};
struct PadAction {
    const char* redirect;
    float depth;
    bool accepted;
};
struct InputBinding {
    int physical;
    const char* menu_action;
};
enum class InputFilter : int { Ignore, Playing, MouseMenu, KeyboardMenu };
static_assert(sizeof(KeyState) == 12 && offsetof(KeyState, count) == 0 &&
              offsetof(KeyState, depth_count) == 4 && offsetof(KeyState, depth) == 8,
              "Update input.rs for this engine's KeyState layout");
static_assert(int(Input::MenuInputSource::Mouse) == 0 && int(Input::MenuInputSource::Keyboard) == 1 &&
              int(Input::MenuInputSource::Controller) == 2, "Menu source values changed");
static_assert(ControllerInput::X == 2 && ControllerInput::LB == 13 && ControllerInput::RB == 14 &&
              ControllerInput::L_STICK_X == 15 && ControllerInput::L_STICK_Y == 16 &&
              ControllerInput::R_STICK_X == 17 && ControllerInput::R_STICK_Y == 18 &&
              ControllerInput::L_TRIGGER == 19 && ControllerInput::R_TRIGGER == 20 &&
              ControllerInput::L_STICK_XN == 22 && ControllerInput::L_STICK_XP == 23 &&
              ControllerInput::L_STICK_YN == 24 && ControllerInput::L_STICK_YP == 25 &&
              ControllerInput::R_STICK_XN == 26 && ControllerInput::R_STICK_XP == 27 &&
              ControllerInput::R_STICK_YN == 28 && ControllerInput::R_STICK_YP == 29 &&
              ControllerInput::NONE == 30, "Controller input values changed");
extern "C" {
    void lich_input_begin(KeyState*, InputLabel, bool);
    void lich_input_key_down(KeyState*);
    void lich_input_analog(KeyState*, float, float);
    bool lich_input_inject(KeyState*, float, float, int*);
    void lich_input_mouse(KeyState*, KeyState*, int*, float, bool, bool);
    void lich_input_injected_look(KeyState*, KeyState*, float*);
    bool lich_input_finish(KeyState*, InputLabel, bool, bool);
    InputDevices lich_input_devices(int, bool, bool, int, unsigned, bool, bool, float);
    PadAction lich_input_pad(const InputDevices*, InputLabel, float, bool, float, bool, bool);
    InputFilter lich_input_filter(const InputDevices*, InputLabel, InputLabel);
    void lich_input_fixed_bindings(Joystick*, void (*)(Joystick*, int, const char*));
    InputBinding lich_input_binding(int, InputLabel);
}
}  // namespace

void Input::ApplyInjectedInput(PlayerInput& control, int controller_id) {
    auto keys_it = injected_player_keys_.find(controller_id);
    auto* keys = controller_id == 0 ? &injected_keys_ :
                 keys_it != injected_player_keys_.end() ? &keys_it->second : nullptr;
    if (keys) {
        for (auto it = keys->begin(); it != keys->end();) {
            if (lich_input_inject(&control.key_down[it->first], it->second.depth,
                                  KeyState::kDepthThreshold, &it->second.steps_left)) {
                it = keys->erase(it);
            } else {
                ++it;
            }
        }
    }
    auto look_it = injected_player_look_.find(controller_id);
    float* look = controller_id == 0 ? injected_look_ :
                  look_it != injected_player_look_.end() ? look_it->second.data() : nullptr;
    if (look && (look[0] != 0.0f || look[1] != 0.0f)) {
        lich_input_injected_look(&control.key_down["look_right"], &control.key_down["look_down"], look);
    }
}

void Input::ProcessController(int controller_id, float timestep) {
    PlayerInput* control = GetController(controller_id);
    if (!control || control->remote_controlled || !control->enabled) return;

    const bool keyboard = controller_id == GetLocalPlayerInputID(keyboard_local_player_);
    const uint64_t last_mkb = keyboard || (controller_id == 0 && keyboard_menu_shared_)
                              ? mouse_keyboard_menu_activity_.serial : 0;
    const uint64_t last_pad = LastMenuControllerPress(controller_id);
    const MenuInputSource source = GetMenuInputSource(controller_id);
    const bool changed = polled_menu_sources_[controller_id] != source;
    polled_menu_sources_[controller_id] = source;
    auto& kd = control->key_down;
    for (auto& entry : kd) lich_input_begin(&entry.second, label(entry.first), changed);

    float max_depth = 0.0f;
    if (!use_controller_input_) {
        for (const auto& entry : open_joysticks_) {
            const auto& pad = entry.second.GetConst();
            if (pad.player_input != controller_id) continue;
            for (const auto& button : pad.joystick.buttons_down_) {
                max_depth = std::max(max_depth, button.second);
            }
        }
    }
    const auto devices = lich_input_devices(int(source), keyboard, keyboard_menu_shared_, controller_id,
                                            num_players_, allow_controller_input_, use_controller_input_, max_depth);
    use_controller_input_ = devices.use_controller;
    if (devices.poll_pad) {
        const std::string profile = "gamepad_" + std::to_string(std::max(0, LocalPlayerIndexForInputID(controller_id)));
        const bool invert_x = config[profile + "_invert_x_look"].toNumber<bool>();
        const bool invert_y = config[profile + "_invert_y_look"].toNumber<bool>();
        for (const auto& entry : open_joysticks_) {
            const auto& pad = entry.second.GetConst();
            if (pad.player_input != controller_id) continue;
            const auto& joystick = pad.joystick;
            for (const auto& button : joystick.buttons_down_) {
                if (!button.second) continue;
                const auto mapped = lich_input_pad(&devices, label(button.first), button.second,
                    joystick.MenuBindingPredates(button.first, last_mkb), joystick.look_sensitivity_, invert_x, invert_y);
                if (!mapped.accepted) continue;
                KeyState& key = mapped.redirect ? kd[mapped.redirect] : kd[button.first];
                lich_input_analog(&key, mapped.depth, KeyState::kDepthThreshold);
            }
        }
    }
    if (keyboard || controller_id == 0) {
        for (const auto& entry : bindings_["key"]) {
            const auto filter = lich_input_filter(&devices, label(entry.first), label(entry.second));
            if (filter == InputFilter::Ignore) continue;
            if (filter == InputFilter::KeyboardMenu &&
                menu_key_presses_[StringToSDLScancode(entry.second)] < std::max(last_pad, last_menu_pointer_activity_))
                continue;
            if (IsKeyDown(entry.second.c_str(), filter == InputFilter::Playing ? KIMF_PLAYING : KIMF_ANY)) {
                lich_input_key_down(&kd[entry.first]);
                use_controller_input_ = false;
            }
        }
        if (keyboard && keyboard_.isScancodeDown(SDL_SCANCODE_P, KIMF_PLAYING))
            lich_input_key_down(&kd["menu_pause_shortcut"]);
        if (controller_id == 0) keyboard_.Update(timestep);
        if (keyboard && in_focus_) {
            lich_input_mouse(&kd["look_right"], &kd["look_down"], mouse_.delta_, mouse_sensitivity_,
                             invert_x_mouse_look_, invert_y_mouse_look_);
        }
    }
    ApplyInjectedInput(*control, controller_id);
    const bool shopping = FriendlyProgression::ShopOpen();
    auto& held = control->held_in_shop;
    for (auto& entry : kd) {
        const bool before = held.count(entry.first) != 0;
        const bool after = lich_input_finish(&entry.second, label(entry.first), shopping, before);
        if (after != before) {
            if (after) held.insert(entry.first);
            else held.erase(entry.first);
        }
    }
}

void Input::ProcessBindings() {
    for (auto& entry : open_joysticks_) {
        auto& js = *entry.second.operator->();
        js.joystick.ClearBinding();
        if (js.player_input < 0 || js.gamepad_bind.empty()) continue;
        lich_input_fixed_bindings(&js.joystick, [](Joystick* pad, int input, const char* name) {
            pad->ProcessBinding(static_cast<ControllerInput::Input>(input), name);
        });
        const std::string profile = "gamepad_" + std::to_string(LocalPlayerIndexForInputID(js.player_input));
        for (const auto& binding : bindings_[profile]) {
            const auto input = SDLStringToController(binding.second.c_str());
            const auto mapped = lich_input_binding(input, label(binding.first));
            if (mapped.physical < 0 || static_cast<size_t>(mapped.physical) >= js.gamepad_bind.size() ||
                js.gamepad_bind[mapped.physical].bindType == SDL_CONTROLLER_BINDTYPE_NONE) continue;
            js.joystick.ProcessBinding(input, binding.first);
            if (mapped.menu_action) js.joystick.ProcessBinding(input, mapped.menu_action);
        }
    }
}
