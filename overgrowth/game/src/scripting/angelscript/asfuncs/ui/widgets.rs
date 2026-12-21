// SPDX-License-Identifier: Apache-2.0
//! Typed adapters for the original window and widget signatures. Handles
//! for generic tree IDs are compared by address and never dereferenced.
#![forbid(unsafe_code)]
use super::label;
use crate::{
    Ptr,
    gui::{
        controls::{self, with},
        dimgui::format,
    },
    math::script::operand::Arg,
    text::ScriptText as EngineText,
};
use lichenthrope_interface::{Vec2, rgba_float};

type Pair = Arg<[f32; 2]>;
type Flag = Arg<u8>;

fn edit_flag(slot: &Flag, f: impl FnOnce(&mut bool) -> bool) -> bool {
    let mut open = slot.read() != 0;
    let result = f(&mut open);
    slot.assign(open.into());
    result
}

pub extern "C" fn begin(name: &EngineText, flags: i32) -> bool {
    with(|u| u.begin(&label(name), None, flags))
}
pub extern "C" fn begin2(name: &EngineText, open: &Flag, flags: i32) -> bool {
    edit_flag(open, |active| {
        with(|u| u.begin(&label(name), Some(active), flags))
    })
}
pub extern "C" fn begin_child(name: &EngineText, size: &Pair, border: bool, flags: i32) -> bool {
    with(|u| u.begin_named_child(&label(name), size.read().into(), border, flags))
}
pub extern "C" fn set_window_pos2(name: &EngineText, at: &Pair, cond: i32) {
    with(|u| u.set_pos(u.window_id(Some(&label(name))), at.read().into(), cond));
}
pub extern "C" fn set_window_size2(name: &EngineText, size: &Pair, cond: i32) {
    with(|u| u.set_size(u.window_id(Some(&label(name))), size.read().into(), cond));
}
pub extern "C" fn set_window_collapsed2(name: &EngineText, collapsed: bool, cond: i32) {
    with(|u| u.set_collapsed(u.window_id(Some(&label(name))), collapsed, cond));
}
pub extern "C" fn set_window_focus2(name: &EngineText) {
    with(|u| u.focus(u.window_id(Some(&label(name)))));
}
pub extern "C" fn push_id(name: &EngineText) {
    with(|u| u.push_id(label(name).as_bytes()));
}
pub extern "C" fn get_id(name: &EngineText) -> u32 {
    with(|u| u.id(label(name).as_bytes()))
}

pub extern "C" fn text(value: &EngineText) {
    format::text(label(value));
}
pub extern "C" fn text_colored(color: &Arg<[f32; 4]>, value: &EngineText) {
    with(|u| u.label(&label(value), Some(rgba_float(color.read())), false));
}
pub extern "C" fn text_wrapped(value: &EngineText) {
    format::wrapped(label(value));
}
pub extern "C" fn text_disabled(value: &EngineText) {
    format::disabled(label(value));
}
pub extern "C" fn label_text(name: &EngineText, display: &EngineText) {
    format::named(&label(name), &label(display));
}
pub extern "C" fn bullet_text(value: &EngineText) {
    format::bullet(label(value));
}
pub extern "C" fn set_tooltip(value: &EngineText) {
    format::tooltip(label(value));
}
pub extern "C" fn button(name: &EngineText, size: &Pair) -> bool {
    with(|u| u.button(&label(name), size.read().into(), false, false, 0))
}
pub extern "C" fn small_button(name: &EngineText) -> bool {
    with(|u| u.button(&label(name), Vec2::ZERO, false, true, 0))
}
pub extern "C" fn invisible_button(name: &EngineText, size: &Pair) -> bool {
    with(|u| u.button(&label(name), size.read().into(), true, false, 0))
}
pub extern "C" fn checkbox(name: &EngineText, state: &Flag) -> bool {
    let old = state.read() != 0;
    let click = with(|u| u.check(&label(name), old, false));
    if click {
        state.assign((!old).into());
    }
    click
}
pub extern "C" fn checkbox_flags(name: &EngineText, state: &Arg<u32>, bits: u32) -> bool {
    let old = state.read();
    let checked = old & bits == bits;
    let click = with(|u| u.check(&label(name), checked, false));
    if click {
        state.assign(if checked { old & !bits } else { old | bits });
    }
    click
}
pub extern "C" fn radio_button(name: &EngineText, checked: bool) -> bool {
    with(|u| u.check(&label(name), checked, true))
}
pub extern "C" fn radio_button2(name: &EngineText, state: &Arg<i32>, index: i32) -> bool {
    let click = radio_button(name, state.read() == index);
    if click {
        state.assign(index);
    }
    click
}
pub extern "C" fn begin_combo(name: &EngineText, preview: &EngineText, flags: i32) -> bool {
    with(|u| u.begin_combo(&label(name), &label(preview), flags))
}

pub extern "C" fn tree_node(name: &EngineText) -> bool {
    tree_node_ex(name, 0)
}
pub extern "C" fn tree_node2(key: &EngineText, name: &EngineText) -> bool {
    tree_node_ex2(key, 0, name)
}
pub extern "C" fn tree_node3(address: Ptr, _type_id: i32, name: &EngineText) -> bool {
    format::tree_address(address, label(name))
}
pub extern "C" fn tree_node_ex(name: &EngineText, flags: i32) -> bool {
    let text = label(name);
    with(|u| u.tree(u.id(text.as_bytes()), &text, flags, false, None))
}
pub extern "C" fn tree_node_ex2(key: &EngineText, flags: i32, name: &EngineText) -> bool {
    with(|u| {
        u.tree(
            u.id(label(key).as_bytes()),
            &label(name),
            flags,
            false,
            None,
        )
    })
}
// AngelScript supplies the address AND type ID for every ?&in.
pub extern "C" fn tree_node_ex3(
    address: Ptr,
    _type_id: i32,
    flags: i32,
    name: &EngineText,
) -> bool {
    format::tree_address_flags(address, flags, label(name))
}
pub extern "C" fn tree_push() {
    controls::ui_tree_push_address(crate::NULL);
}
pub extern "C" fn tree_push2(key: &EngineText) {
    with(|u| u.tree_push(u.id(label(key).as_bytes())));
}
pub extern "C" fn tree_push3(address: Ptr, _type_id: i32) {
    controls::ui_tree_push_address(address);
}
pub extern "C" fn collapsing_header(name: &EngineText, flags: i32) -> bool {
    let text = label(name);
    with(|u| u.tree(u.id(text.as_bytes()), &text, flags, true, None))
}
pub extern "C" fn collapsing_header2(name: &EngineText, open: &Flag, flags: i32) -> bool {
    let text = label(name);
    edit_flag(open, |active| {
        with(|u| u.tree(u.id(text.as_bytes()), &text, flags, true, Some(active)))
    })
}
pub extern "C" fn selectable(name: &EngineText, selected: bool, flags: i32, size: &Pair) -> bool {
    with(|u| u.selectable(&label(name), selected, flags, size.read().into()))
}
pub extern "C" fn selectable_toggle(
    name: &EngineText,
    state: &Flag,
    flags: i32,
    size: &Pair,
) -> bool {
    let old = state.read() != 0;
    let click = selectable(name, old, flags, size);
    if click {
        state.assign((!old).into());
    }
    click
}
pub extern "C" fn list_box_header(name: &EngineText) -> bool {
    with(|u| u.begin_list(&label(name), Vec2::ZERO))
}
pub extern "C" fn list_box_header2(name: &EngineText, size: &Pair) -> bool {
    with(|u| u.begin_list(&label(name), size.read().into()))
}
pub extern "C" fn list_box_header3(name: &EngineText, _count: i32, _height: i32) -> bool {
    list_box_header(name)
}
pub extern "C" fn begin_menu(name: &EngineText, enabled: bool) -> bool {
    with(|u| u.menu(&label(name), enabled))
}
pub extern "C" fn menu_item(name: &EngineText, selected: bool, enabled: bool) -> bool {
    with(|u| u.menu_item(&label(name), "", selected, enabled))
}
pub extern "C" fn open_popup(name: &EngineText) {
    with(|u| u.open_popup(u.id(label(name).as_bytes()), u.input.at));
}
pub extern "C" fn open_popup_on_item_click(name: &EngineText, button: i32) {
    with(|u| {
        if u.last.hovered && u.input.button(button & 31).press.released {
            u.open_popup(u.context_id(Some(&label(name)), 0), u.input.at);
        }
    });
}
fn popup(name: &str, flags: i32, opened: Option<&mut bool>, modal: bool) -> bool {
    with(|u| u.begin_popup_id(u.id(name.as_bytes()), name, flags, opened, modal))
}
pub extern "C" fn begin_popup(name: &EngineText) -> bool {
    popup(&label(name), 0, None, false)
}
pub extern "C" fn begin_popup_modal(name: &EngineText, flags: i32) -> bool {
    popup(&label(name), flags, None, true)
}
pub extern "C" fn begin_popup_modal2(name: &EngineText, open: &Flag, flags: i32) -> bool {
    edit_flag(open, |active| {
        popup(&label(name), flags, Some(active), true)
    })
}
pub extern "C" fn begin_popup_context_item(name: &EngineText, button: i32) -> bool {
    with(|u| u.context_popup(Some(&label(name)), button, 0))
}
fn window_popup(name: Option<&str>, also_over_items: bool, mouse_button: i32) -> bool {
    let flags = mouse_button | if also_over_items { 0 } else { 1 << 6 };
    with(|u| u.context_popup(name, flags, 1))
}
pub extern "C" fn begin_popup_context_window(also_over_items: bool, button: i32) -> bool {
    window_popup(None, also_over_items, button)
}
pub extern "C" fn begin_popup_context_window2(
    also_over_items: bool,
    name: &EngineText,
    button: i32,
) -> bool {
    window_popup(Some(&label(name)), also_over_items, button)
}
pub extern "C" fn begin_popup_context_void(button: i32) -> bool {
    with(|u| u.context_popup(None, button, 2))
}
pub extern "C" fn begin_popup_context_void2(name: &EngineText, button: i32) -> bool {
    with(|u| u.context_popup(Some(&label(name)), button, 2))
}
pub extern "C" fn is_popup_open(name: &EngineText) -> bool {
    with(|u| u.popup_open(u.id(label(name).as_bytes()), 0))
}
pub extern "C" fn is_any_popup_open() -> bool {
    with(|u| u.popup_open(0, super::IM_GUI_POPUP_FLAGS_ANY_POPUP_ID as i32))
}
