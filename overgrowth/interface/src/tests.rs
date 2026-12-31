// SPDX-License-Identifier: Apache-2.0
use super::*;
fn linked(ui: &mut Interface) -> Vec<Item> {
    ui.new_frame(String::new);
    let mut buttons = Vec::new();
    for i in 0..2 {
        ui.next.position = Some((pos2(10. + i as f32 * 230., 20.), 1, Vec2::ZERO));
        ui.next.size = Some((vec2(222., 65.), 1));
        assert!(ui.begin(
            &format!("##panel{i}"),
            None,
            1 | 2 | 4 | 4096 | window::LINK
        ));
        let size = vec2(95., 32.);
        for j in 0..2 {
            if j > 0 {
                ui.same_line(0., 6.)
            }
            ui.button(if j == 0 { "A" } else { "B" }, size, false, false, 0);
            if i == 0 && j == 0 && ui.frame == 1 {
                ui.focus_here(-1);
            }
            buttons.push(ui.last);
        }
        ui.end();
    }
    ui.end_frame();
    buttons
}
#[test]
fn side_by_side_groups_align_contents_and_keep_the_tallest_group_height() {
    let mut ui = Interface::default();
    ui.new_frame(String::new);
    ui.next.size = Some((vec2(640., 420.), 1));
    assert!(ui.begin("rewards", None, 1 | 2 | 4));
    let start = ui.cursor();
    let spacing = ui.style.spacing().y;
    for (column, rows) in [2, 3, 1].into_iter().enumerate() {
        if column > 0 {
            ui.same_line(0., 8.);
        }
        ui.begin_group();
        let origin = start + vec2(158. * column as f32, 0.);
        assert_eq!(ui.cursor(), origin);
        ui.dummy(vec2(150., 28.));
        for row in 0..rows {
            assert_eq!(
                ui.cursor(),
                origin + vec2(0., 28. + spacing + row as f32 * (24. + spacing))
            );
            ui.dummy(vec2(65., 24.));
        }
        ui.end_group();
        assert_eq!(ui.last.rect.height(), 28. + (24. + spacing) * rows as f32);
    }
    assert_eq!(
        ui.cursor(),
        start + vec2(0., 28. + 3. * (24. + spacing) + spacing)
    );
    ui.end();
    ui.end_frame();
}

#[test]
fn navigation_crosses_windows_without_stealing_clicks() {
    let mut ui = Interface::default();
    let all = linked(&mut ui);
    assert_eq!(all[0].rect.min, pos2(18., 28.));
    assert_eq!(all[1].rect.min, pos2(119., 28.));
    assert_ne!(all[0].id, all[2].id);
    for step in 1..=2 {
        ui.state.io.nav_inputs[5] = 1.;
        linked(&mut ui);
        assert_eq!(ui.state.nav_id, all[step].id);
        linked(&mut ui);
    }
    ui.state.io.nav_inputs[0] = 1.;
    let activated = linked(&mut ui);
    assert!(activated[2].clicked);
    assert_eq!(ui.state.nav_input_source, 3);
    ui.state.io.mouse_pos = all[0].rect.center().into();
    ui.state.io.mouse_down[0] = true;
    assert!(linked(&mut ui)[0].active);
    ui.state.io.mouse_down[0] = false;
    let clicked = linked(&mut ui);
    assert!(clicked[0].clicked && !clicked[2].clicked);
    assert!(ui.state.nav_disable_highlight);
}
#[test]
fn unfocused_editor_bar_does_not_claim_game_menu_navigation() {
    let mut ui = Interface::default();
    let bar = |ui: &mut Interface| {
        ui.new_frame(String::new);
        assert!(ui.begin_main_menu());
        let open = ui.menu("File", true);
        let button = ui.last;
        if open {
            ui.end_popup();
        }
        ui.end();
        ui.end_frame();
        (button, open)
    };
    let (file, _) = bar(&mut ui);
    // Right and confirm are already consumed by the scripted Mods menu.
    for button in [5, 0, 0] {
        ui.state.io.nav_inputs[button] = 1.;
        assert!(!bar(&mut ui).1);
        assert_eq!(ui.state.nav_id, 0);
        bar(&mut ui);
    }
    // Explicit pointer interaction with the editor must still work.
    ui.state.io.mouse_pos = file.rect.center().into();
    ui.state.io.mouse_down[0] = true;
    bar(&mut ui);
    ui.state.io.mouse_down[0] = false;
    assert!(bar(&mut ui).1);
}

#[test]
fn opening_sources_with_confirm_does_not_start_typing() {
    let mut ui = Interface::default();
    let draw = |ui: &mut Interface, opening: bool| {
        ui.new_frame(String::new);
        ui.begin("Mod sources", None, 1);
        ui.edit("##folder", &mut String::new(), 256, None, 0);
        let field = ui.last.id;
        if opening {
            ui.focus_here(0);
        } else {
            ui.focus_here(-1);
        }
        ui.button("Rescan", vec2(90., 36.), false, false, 0);
        ui.end();
        ui.end_frame();
        field
    };
    // The script has already used this press to open the panel. The first
    // input rendered before Rescan can receive focus in that same frame.
    ui.state.io.nav_inputs[0] = 1.;
    draw(&mut ui, true);
    assert_eq!(ui.state.input_text_state, 0);
    let field = draw(&mut ui, false);
    assert_eq!(ui.state.nav_id, field);
    ui.state.io.nav_inputs[0] = 1.;
    draw(&mut ui, false);
    assert_eq!(ui.state.input_text_state, field);
}

#[test]
fn popup_blocks_controls_underneath() {
    let mut ui = Interface::default();
    for i in 0..4 {
        ui.state.io.mouse_pos = [25., 30.];
        ui.state.io.mouse_down[0] = i == 2;
        ui.new_frame(String::new);
        ui.next.position = Some((pos2(0., 0.), 1, Vec2::ZERO));
        ui.begin("##form", None, 1);
        assert!(!ui.button("under", vec2(100., 60.), false, false, 0));
        let id = ui.id("popup");
        if i == 0 {
            ui.open_popup(id, pos2(8., 8.))
        }
        if ui.begin_popup_id(id, "popup", 0, None, false) {
            let clicked = ui.button("top", vec2(90., 42.), false, false, 0);
            assert_eq!(clicked, i == 3);
            if clicked {
                ui.close_popup();
            }
            ui.end_popup();
        }
        ui.end();
        ui.end_frame();
    }
    assert!(ui.popups.is_empty());
}
#[test]
fn return_moves_between_variant_fields_without_editing_the_description() {
    for return_key in [13, 24] {
        let mut ui = Interface::default();
        let mut name = String::new();
        let mut about = String::new();
        ui.state.io.key_map[return_key] = 40;
        for step in 0..6 {
            ui.state.io.keys_down[40] = matches!(step, 2 | 4);
            ui.state.io.text = match step {
                1 => "Hunt",
                3 => "Line 1",
                5 => "Line 2",
                _ => "",
            }
            .to_owned();
            ui.new_frame(String::new);
            ui.begin("Rules", None, 1);
            if step == 0 {
                ui.focus_here(0);
            }
            let submitted = ui.edit("##variant_name", &mut name, 63, None, 32);
            assert_eq!(submitted, step == 2);
            if submitted {
                ui.focus_here(0);
            }
            ui.edit(
                "##variant_description",
                &mut about,
                512,
                Some(vec2(180., 64.)),
                0,
            );
            ui.end();
            ui.end_frame();
            assert!(ui.state.io.want_text_input);
        }
        assert_eq!(name, "Hunt");
        assert_eq!(about, "Line 1\nLine 2");
    }
}

#[test]
fn input_writes_utf8_without_cutting_a_character() {
    let mut ui = Interface::default();
    let mut name = String::new();
    for i in 0..3 {
        if i == 1 {
            ui.state.io.text = "éβ🙂".into();
        }
        ui.new_frame(String::new);
        ui.begin("Name", None, 1);
        if i == 0 {
            ui.focus_here(0);
        }
        ui.edit("##name", &mut name, 6, None, 0);
        ui.end();
        ui.end_frame();
    }
    assert_eq!(name, "éβ");
}
#[test]
fn script_style_is_scoped_and_disabled_widgets_are_skipped() {
    let mut ui = Interface::default();
    ui.new_frame(String::new);
    ui.begin("Test", None, 1);
    ui.style.push(0, [0.9, 0.]);
    ui.begin_disabled(true);
    ui.begin_disabled(false);
    assert!(ui.style.alpha < 0.8);
    assert!(!ui.button("disabled", vec2(80., 26.), false, false, 0));
    assert!(ui.widgets.is_empty());
    ui.end_disabled();
    ui.end_disabled();
    assert_eq!(ui.style.alpha, 0.9);
    ui.style.pop(1);
    assert_eq!(ui.style.alpha, 1.);
    ui.end();
    ui.end_frame();
}
#[test]
fn child_scroll_is_clamped_and_independent() {
    let mut ui = Interface::default();
    for i in 0..4 {
        ui.state.io.mouse_pos = [80., 90.];
        ui.state.io.mouse_wheel = if i == 2 { -1. } else { 0. };
        ui.new_frame(String::new);
        ui.begin("Top", None, 1);
        let child = ui.id("list");
        ui.begin_child(child, vec2(120., 80.), true, 0);
        for _ in 0..20 {
            ui.label("item", None, false);
        }
        if i >= 2 {
            assert!(ui.scroll().y > 0. && ui.scroll().y <= ui.scroll_max().y);
        }
        ui.end();
        assert_eq!(ui.scroll(), Vec2::ZERO);
        ui.end();
        ui.end_frame();
    }
}

#[test]
fn closing_chat_or_hiding_a_field_releases_text_capture() {
    let mut ui = Interface::default();
    let mut draft = String::new();
    for i in 0..5 {
        ui.new_frame(String::new);
        if i < 3 {
            ui.begin("Write", None, 1 | (1 << 18));
            if i == 0 {
                ui.focus_here(0);
            }
            assert!(!ui.chat_line(&mut draft, i == 0));
            ui.end();
        } else {
            ui.begin("Shop", None, 1);
            let mut other = String::new();
            ui.edit("##name", &mut other, 20, None, 0);
            ui.end();
        }
        ui.end_frame();
        assert_eq!(ui.state.io.want_text_input, i < 3, "frame {i}");
        assert_eq!(ui.state.active_id != 0, i < 3);
    }
}

#[test]
fn child_path_exposes_the_script_label_on_every_frame() {
    let mut ui = Interface::default();
    for _ in 0..3 {
        ui.new_frame(String::new);
        ui.begin("##lobby_browser", None, 1);
        let id = ui.id("##rules/options/");
        ui.begin_named_child("##rules/options/", vec2(200., 100.), false, 0);
        assert_eq!(
            ui.w().name.as_ref(),
            format!("##lobby_browser/##rules/options/_{id:08X}")
        );
        ui.end();
        ui.end();
        ui.end_frame();
    }
}

#[test]
fn disappearing_editor_releases_keys_without_a_click() {
    let mut ui = Interface::default();
    linked(&mut ui);
    ui.state.io.nav_inputs[5] = 1.;
    linked(&mut ui);
    assert_ne!(ui.state.nav_id, 0);
    assert!(ui.state.io.want_capture_keyboard);
    ui.state.io.nav_inputs[5] = 0.;
    ui.new_frame(String::new);
    ui.end_frame();
    assert_eq!(ui.state.nav_id, 0);
    assert_eq!(ui.focus_window, 0);
    assert!(!ui.state.io.want_capture_keyboard);
}

#[test]
fn delayed_popup_gets_its_first_frame_and_then_releases_capture() {
    let mut ui = Interface::default();
    ui.new_frame(String::new);
    let id = ui.id("editor tool");
    ui.open_popup(id, pos2(4., 4.));
    ui.end_frame();
    assert!(ui.state.io.want_capture_keyboard);
    ui.new_frame(String::new);
    assert!(ui.begin_popup_id(id, "editor tool", 0, None, true));
    ui.end_popup();
    ui.end_frame();
    assert!(ui.state.io.want_capture_keyboard);
    ui.new_frame(String::new);
    ui.end_frame();
    assert!(!ui.state.io.want_capture_keyboard);
    assert!(!ui.state.io.want_capture_mouse);
}

#[test]
fn directional_input_reaches_visible_rows_of_linked_children() {
    let mut ui = Interface::default();
    let draw = |ui: &mut Interface| {
        ui.new_frame(String::new);
        let mut items = Vec::new();
        // A wide list next to a button. Its second row aligns with the
        // button, but has been clipped out and must not steal focus.
        let flags = 1 | 2 | 4 | 4096 | window::LINK;
        ui.next.position = Some((pos2(5., 44.), 1, Vec2::ZERO));
        ui.next.size = Some((vec2(158., 50.), 1));
        ui.begin("Cards", None, flags);
        ui.button("Mode", vec2(115., 30.), false, false, 0);
        items.push(ui.last);
        if ui.frame == 1 {
            ui.focus_here(-1);
        }
        ui.end();
        ui.next.position = Some((pos2(200., 10.), 1, Vec2::ZERO));
        ui.next.size = Some((vec2(215., 125.), 1));
        ui.begin("Players", None, flags);
        ui.begin_named_child("list", vec2(185., 91.), false, 0);
        ui.begin_named_child("inner", vec2(175., 31.), false, 0);
        for name in ["One", "Two"] {
            ui.button(name, vec2(114., 30.), false, false, 0);
            items.push(ui.last);
        }
        ui.end();
        ui.end();
        ui.end();
        ui.end_frame();
        items
    };
    let items = draw(&mut ui);
    assert!(!items[2].visible);
    for (button, index) in [(5, 1), (7, 2), (4, 0)] {
        ui.state.io.nav_inputs[button] = 1.;
        draw(&mut ui);
        assert_eq!(ui.state.nav_id, items[index].id);
        draw(&mut ui);
    }
}

#[test]
fn controller_window_switch_previews_then_focuses_without_activating() {
    let mut ui = Interface::default();
    let buttons = linked(&mut ui);
    ui.state.io.nav_inputs[3] = 1.;
    linked(&mut ui);
    assert_eq!(ui.windowing_target(), Some(b"##panel0".as_slice()));
    ui.state.io.nav_inputs[3] = 1.;
    ui.state.io.nav_inputs[13] = 1.;
    linked(&mut ui);
    assert_eq!(ui.windowing_target(), Some(b"##panel1".as_slice()));
    assert_eq!(ui.state.nav_id, buttons[0].id);
    assert!(!linked(&mut ui).iter().any(|button| button.clicked));
    assert_eq!(ui.state.nav_id, buttons[2].id);
    assert!(ui.windowing_target().is_none());
    ui.state.io.nav_inputs[3] = 1.;
    ui.state.io.nav_inputs[12] = 1.;
    linked(&mut ui);
    assert_eq!(ui.windowing_target(), Some(b"##panel0".as_slice()));
    ui.cancel_navigation();
    linked(&mut ui);
    assert_eq!(ui.state.nav_id, buttons[2].id);
}

#[test]
fn a_modal_keeps_focus_through_a_roster_rebuild_and_child_menu() {
    let mut ui = Interface::default();
    let any_id = 1 << 7;
    let any_level = 1 << 8;
    for frame in 0..2 {
        ui.new_frame(String::new);
        ui.begin("Roster", None, 1);
        let parent = ui.current();
        ui.button("Player", vec2(120., 32.), false, false, 0);
        ui.focus(parent);
        ui.focus_here(-1);
        let panel = ui.id("Options");
        if frame == 0 {
            ui.open_popup(panel, pos2(40., 80.));
        } else {
            assert_eq!(ui.focus_window, panel);
            assert_ne!(ui.state.nav_id, ui.last.id);
        }
        assert!(ui.popup_open(0, any_id));
        assert!(ui.begin_popup_id(panel, "Options", 0, None, true));
        assert!(!ui.popup_open(0, any_id));
        assert!(ui.popup_open(panel, any_level));
        assert!(!ui.popup_open(parent, any_level));
        ui.button("Screen", vec2(120., 32.), false, false, 0);
        ui.focus_here(-1);
        let screens = ui.id("Screens");
        ui.open_popup(screens, pos2(70., 110.));
        assert!(ui.popup_open(0, any_id));
        assert!(ui.begin_popup_id(screens, "Screens", 0, None, false));
        assert!(ui.popup_open(0, any_id | any_level));
        assert!(!ui.popup_open(0, any_id));
        ui.close_popup();
        ui.end_popup();
        assert_eq!(ui.focus_window, panel);
        if frame == 1 {
            ui.close_popup();
            assert_eq!(ui.focus_window, parent);
        }
        ui.end_popup();
        ui.end();
        ui.end_frame();
    }
}
