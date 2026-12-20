// Copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
//! Adapters for AngelScript UI calls that expand optional arguments,
//! input strings, mutable selections and draw handles. Script vec2 and
//! vec4 inputs occupy the same contiguous f32 slots as UI vectors. The
//! receiving controls copy them with unaligned reads during this call.
use super::*;
use crate::gui::controls;
const _: () = {
    use crate::gui::imgui::{Vec2, Vec4};
    assert!(size_of::<Vec2>() == size_of::<view::Components<2>>());
    assert!(align_of::<Vec2>() == align_of::<view::Components<2>>());
    assert!(size_of::<Vec4>() == size_of::<view::Components<4>>());
    assert!(align_of::<Vec4>() == align_of::<view::Components<4>>());
};
// AS_ImGui_Begin
pub(super) unsafe extern "C" fn as_im_gui_begin(name: Ptr, flags: i32) -> bool {
    unsafe { ffi::im_gui_begin(view::characters(name).first, NULL, flags) }
}

// AS_ImGui_Begin2
pub(super) unsafe extern "C" fn as_im_gui_begin2(name: Ptr, open: Ptr, flags: i32) -> bool {
    unsafe { ffi::im_gui_begin(view::characters(name).first, open, flags) }
}

// AS_ImGui_BeginChild
pub(super) unsafe extern "C" fn as_im_gui_begin_child(
    str_id: Ptr,
    size: Ptr,
    border: bool,
    extra_flags: i32,
) -> bool {
    unsafe { ffi::im_gui_begin_child(view::characters(str_id).first, size, border, extra_flags) }
}

// AS_ImGui_SetNextWindowPosCenter
pub(super) extern "C" fn as_im_gui_set_next_window_pos_center(cond: i32) {
    let [width, height] = controls::display();
    controls::with(|ui| {
        ui.next.position = Some((
            lichenthrope_interface::pos2(width * 0.5, height * 0.5),
            cond,
            lichenthrope_interface::vec2(0.5, 0.5),
        ));
    });
}

// AS_ImGui_SetNextWindowContentWidth
pub(super) extern "C" fn as_im_gui_set_next_window_content_width(width: f32) {
    controls::with(|ui| ui.next.content = Some(lichenthrope_interface::vec2(width, 0.0)));
}

// AS_ImGui_SetWindowPos2
pub(super) unsafe extern "C" fn as_im_gui_set_window_pos2(name: Ptr, pos: Ptr, cond: i32) {
    unsafe {
        ffi::im_gui_set_window_pos_2(view::characters(name).first, pos, cond);
    }
}

// AS_ImGui_SetWindowSize2
pub(super) unsafe extern "C" fn as_im_gui_set_window_size2(name: Ptr, size: Ptr, cond: i32) {
    unsafe {
        ffi::im_gui_set_window_size_2(view::characters(name).first, size, cond);
    }
}

// AS_ImGui_SetWindowCollapsed2
pub(super) unsafe extern "C" fn as_im_gui_set_window_collapsed2(
    name: Ptr,
    collapsed: bool,
    cond: i32,
) {
    unsafe {
        ffi::im_gui_set_window_collapsed_2(view::characters(name).first, collapsed, cond);
    }
}

// AS_ImGui_SetWindowFocus2
pub(super) unsafe extern "C" fn as_im_gui_set_window_focus2(name: Ptr) {
    unsafe {
        ffi::im_gui_set_window_focus_2(view::characters(name).first);
    }
}

// AS_ImGui_GetMouseWheel
pub(super) extern "C" fn as_im_gui_get_mouse_wheel() -> f32 {
    controls::with(|ui| ui.input.wheel)
}

// AS_ImGui_PushStyleVar3
pub(super) unsafe extern "C" fn as_im_gui_push_style_var3(idx: i32, value: bool) {
    {
        ffi::im_gui_push_style_var(idx, value as i32 as f32);
    }
}

// AS_ImGui_PushStyleVar4
pub(super) unsafe extern "C" fn as_im_gui_push_style_var4(idx: i32, value: i32) {
    {
        ffi::im_gui_push_style_var(idx, value as f32);
    }
}

// AS_ImGui_GetStyleColorVec4
pub(super) unsafe extern "C" fn as_im_gui_get_style_color_vec4(idx: i32) -> view::Components<4> {
    let mut script_result = view::Components::<4>::splat(0.);
    let output: Ptr = std::ptr::from_mut(&mut script_result).cast();
    unsafe {
        let ret_storage_2 = std::pin::pin!(Storage::<16>::new(None));
        let ret = ret_storage_2.create(|dst| {
            copy_bytes(ffi::im_gui_get_style_color_vec4(idx), dst, 16);
        });
        (view::Components::<4>([
            *ret.add(IM_VEC4_X).cast::<f32>(),
            *ret.add(IM_VEC4_Y).cast::<f32>(),
            *ret.add(IM_VEC4_Z).cast::<f32>(),
            *ret.add(IM_VEC4_W).cast::<f32>(),
        ]))
        .store(output);
        script_result
    }
}

// AS_ImGui_GetColorU32
pub(super) unsafe extern "C" fn as_im_gui_get_color_u32(idx: u32, alpha_mul: f32) -> u32 {
    ffi::im_gui_get_color_u32(idx as i32, alpha_mul)
}

// AS_ImGui_GetColorU32_2
pub(super) extern "C" fn as_im_gui_get_color_u32_2(col: &[f32; 3]) -> u32 {
    let [r, g, b] = *col;
    controls::script_color([r, g, b, 1.0])
}

// AS_ImGui_GetColorU32_4
pub(super) extern "C" fn as_im_gui_get_color_u32_4(r: f32, g: f32, b: f32, alpha_mul: f32) -> u32 {
    controls::script_color([r, g, b, alpha_mul])
}

// AS_ImGui_GetDisplaySize
pub(super) unsafe extern "C" fn as_im_gui_get_display_size() -> view::Components<2> {
    let mut script_result = view::Components::<2>::splat(0.);
    let output: Ptr = std::ptr::from_mut(&mut script_result).cast();
    unsafe {
        let size_storage = std::pin::pin!(Storage::<8>::new(None));
        let size = size_storage.create(|dst| {
            dst.cast::<[f32; 2]>().write(controls::display());
        });
        (view::Components::<2>([
            *size.add(IM_VEC2_X).cast::<f32>(),
            *size.add(IM_VEC2_Y).cast::<f32>(),
        ]))
        .store(output);
        script_result
    }
}

// These four script methods have a result even though the UI operations
// return unit. Keep their declarations stable for precompiled mods.
pub(super) extern "C" fn script_columns(count: i32, border: bool) -> bool {
    controls::ui_columns(count, NULL, border);
    true
}
pub(super) unsafe extern "C" fn script_columns_named(count: i32, id: Ptr, border: bool) -> bool {
    controls::ui_columns(count, unsafe { view::characters(id).first }, border);
    true
}
pub(super) extern "C" fn script_next_column() -> bool {
    controls::ui_next_column();
    true
}
pub(super) extern "C" fn script_set_column_width(column_index: i32, width: f32) -> f32 {
    controls::ui_set_column_width(column_index, width);
    width
}
// AS_ImGui_PushID
pub(super) unsafe extern "C" fn as_im_gui_push_id(str_value: Ptr) {
    unsafe {
        ffi::im_gui_push_id(view::characters(str_value).first);
    }
}

// AS_ImGui_GetID
pub(super) unsafe extern "C" fn as_im_gui_get_id(str_id: Ptr) -> u32 {
    unsafe { ffi::im_gui_get_id(view::characters(str_id).first) }
}

// AS_ImGui_Text
pub(super) unsafe extern "C" fn as_im_gui_text(str_value: Ptr) {
    unsafe {
        crate::gui::dimgui::format::text(controls::string(view::characters(str_value).first));
    }
}

// AS_ImGui_TextColored
pub(super) unsafe extern "C" fn as_im_gui_text_colored(col: Ptr, str_value: Ptr) {
    unsafe {
        crate::gui::dimgui::format::colored(
            col,
            controls::string(view::characters(str_value).first),
        );
    }
}

// AS_ImGui_TextDisabled
pub(super) unsafe extern "C" fn as_im_gui_text_disabled(label: Ptr) {
    unsafe {
        crate::gui::dimgui::format::disabled(controls::string(view::characters(label).first));
    }
}

// AS_ImGui_TextWrapped
pub(super) unsafe extern "C" fn as_im_gui_text_wrapped(label: Ptr) {
    unsafe {
        crate::gui::dimgui::format::wrapped(controls::string(view::characters(label).first));
    }
}

// AS_ImGui_LabelText
pub(super) unsafe extern "C" fn as_im_gui_label_text(str_value: Ptr, label: Ptr) {
    unsafe {
        crate::gui::dimgui::format::label(
            view::characters(str_value).first,
            controls::string(view::characters(label).first),
        );
    }
}

// AS_ImGui_BulletText
pub(super) unsafe extern "C" fn as_im_gui_bullet_text(label: Ptr) {
    unsafe {
        crate::gui::dimgui::format::bullet(controls::string(view::characters(label).first));
    }
}

// AS_ImGui_Button
pub(super) unsafe extern "C" fn as_im_gui_button(label: Ptr, size: Ptr) -> bool {
    unsafe { ffi::im_gui_button(view::characters(label).first, size) }
}

// AS_ImGui_SmallButton
pub(super) unsafe extern "C" fn as_im_gui_small_button(label: Ptr) -> bool {
    unsafe { ffi::im_gui_small_button(view::characters(label).first) }
}

// AS_ImGui_InvisibleButton
pub(super) unsafe extern "C" fn as_im_gui_invisible_button(str_id: Ptr, size: Ptr) -> bool {
    unsafe { ffi::im_gui_invisible_button(view::characters(str_id).first, size) }
}

// AS_ImGui_Image
pub(super) unsafe extern "C" fn as_im_gui_image(
    user_texture_ref: Ptr,
    size: Ptr,
    uv0: Ptr,
    uv1: Ptr,
    tint_color: Ptr,
    border_color: Ptr,
) {
    unsafe {
        if ffi::asset_ref_valid(user_texture_ref) {
            ffi::textures_ensure_in_vram(ffi::textures_instance(), user_texture_ref);
            ffi::im_gui_image(
                ffi::textures_im_gui_texture_id(ffi::textures_instance(), user_texture_ref),
                size,
                uv0,
                uv1,
                tint_color,
                border_color,
            );
        }
    }
}

// AS_ImGui_ImageButton
pub(super) unsafe extern "C" fn as_im_gui_image_button(
    user_texture_ref: Ptr,
    size: Ptr,
    uv0: Ptr,
    uv1: Ptr,
    frame_padding: i32,
    background_color: Ptr,
    tint_color: Ptr,
) -> bool {
    unsafe {
        if ffi::asset_ref_valid(user_texture_ref) {
            ffi::textures_ensure_in_vram(ffi::textures_instance(), user_texture_ref);
            return ffi::im_gui_image_button(
                ffi::textures_im_gui_texture_id(ffi::textures_instance(), user_texture_ref),
                size,
                uv0,
                uv1,
                frame_padding,
                background_color,
                tint_color,
            );
        }
        false
    }
}

// AS_ImGui_Checkbox
pub(super) unsafe extern "C" fn as_im_gui_checkbox(label: Ptr, value: Ptr) -> bool {
    unsafe { ffi::im_gui_checkbox(view::characters(label).first, value) }
}

// AS_ImGui_CheckboxFlags
pub(super) unsafe extern "C" fn as_im_gui_checkbox_flags(
    label: Ptr,
    flags: Ptr,
    flags_value: u32,
) -> bool {
    unsafe { ffi::im_gui_checkbox_flags(view::characters(label).first, flags, flags_value) }
}

// AS_ImGui_RadioButton
pub(super) unsafe extern "C" fn as_im_gui_radio_button(label: Ptr, active: bool) -> bool {
    unsafe { ffi::im_gui_radio_button(view::characters(label).first, active) }
}

// AS_ImGui_RadioButton2
pub(super) unsafe extern "C" fn as_im_gui_radio_button2(
    label: Ptr,
    value: Ptr,
    v_button: i32,
) -> bool {
    unsafe { ffi::im_gui_radio_button_2(view::characters(label).first, value, v_button) }
}

// AS_ImGui_BeginCombo
pub(super) unsafe extern "C" fn as_im_gui_begin_combo(
    label: Ptr,
    preview_value: Ptr,
    flags: i32,
) -> bool {
    unsafe {
        ffi::im_gui_begin_combo(
            view::characters(label).first,
            view::characters(preview_value).first,
            flags,
        )
    }
}

// AS_ImGui_Combo
pub(super) unsafe extern "C" fn as_im_gui_combo(
    label: Ptr,
    current_item: Ptr,
    items: Ptr,
    height_in_items: i32,
) -> bool {
    unsafe {
        let items_count: i32 = ffi::c_script_array_get_size(items) as i32;
        let items_data_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_9)));
        let items_data = items_data_storage.create(|dst| {
            ffi::init_vector_8(dst);
        });
        ffi::vector_reserve_2(items_data, items_count as u64);
        {
            let mut n: i32 = 0i32;
            while n < items_count {
                {
                    {
                        let tmp = std::pin::pin!(Storage::<8>::new(None));
                        ffi::vector_push_back_3(
                            items_data,
                            tmp.put(
                                view::characters(ffi::c_script_array_at(items, n as u32)).first,
                            ),
                        );
                    }
                }
                n = n.wrapping_add(1i32);
            }
        }
        ffi::im_gui_combo(
            view::characters(label).first,
            current_item,
            view::elements::<8>(items_data).get(0i32 as u64),
            items_count,
            height_in_items,
        )
    }
}

// AS_ImGui_Combo2
pub(super) unsafe extern "C" fn as_im_gui_combo2(
    label: Ptr,
    current_item: Ptr,
    items_separated_by_zeros: Ptr,
    height_in_items: i32,
) -> bool {
    unsafe {
        ffi::im_gui_combo_2(
            view::characters(label).first,
            current_item,
            view::characters(items_separated_by_zeros).first,
            height_in_items,
        )
    }
}

// AS_ImGui_ColorButton
pub(super) unsafe extern "C" fn as_im_gui_color_button(
    color: Ptr,
    small_height: bool,
    _outline_border: bool,
) -> bool {
    unsafe { ffi::im_gui_color_button(c_text(c""), color, small_height as i32) }
}

// AS_ImGui_ColorButton2
pub(super) unsafe extern "C" fn as_im_gui_color_button2(
    desc: Ptr,
    color: Ptr,
    flags: i32,
    size: Ptr,
) -> bool {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_gui_color_button_2(
                view::characters(desc).first,
                color,
                flags,
                tmp.create(|dst| {
                    copy_bytes(size, dst, 8);
                }),
            )
        }
    }
}

// AS_ImGui_ColorEdit3
pub(super) unsafe extern "C" fn as_im_gui_color_edit3(label: Ptr, color: Ptr, flags: i32) -> bool {
    unsafe {
        ffi::im_gui_color_edit3(
            view::characters(label).first,
            color.add(VEC3_ENTRIES),
            flags,
        )
    }
}

// AS_ImGui_ColorEdit4
pub(super) unsafe extern "C" fn as_im_gui_color_edit4(
    label: Ptr,
    color: Ptr,
    show_alpha: bool,
) -> bool {
    unsafe {
        let mut flags: i32 = 1i32;
        if !show_alpha {
            flags = IM_GUI_COLOR_EDIT_FLAGS_NO_ALPHA as i32;
        }
        ffi::im_gui_color_edit4(
            view::characters(label).first,
            color.add(VEC4_ENTRIES),
            flags,
        )
    }
}

// AS_ImGui_ColorEdit4_2
pub(super) unsafe extern "C" fn as_im_gui_color_edit4_2(
    label: Ptr,
    color: Ptr,
    flags: i32,
) -> bool {
    unsafe {
        ffi::im_gui_color_edit4(
            view::characters(label).first,
            color.add(VEC4_ENTRIES),
            flags,
        )
    }
}

// AS_ImGui_ColorPicker3
pub(super) unsafe extern "C" fn as_im_gui_color_picker3(
    label: Ptr,
    color: Ptr,
    flags: i32,
) -> bool {
    unsafe {
        ffi::im_gui_color_picker3(
            view::characters(label).first,
            color.add(VEC3_ENTRIES),
            flags,
        )
    }
}

// AS_ImGui_ColorPicker4
pub(super) unsafe extern "C" fn as_im_gui_color_picker4(
    label: Ptr,
    color: Ptr,
    flags: i32,
) -> bool {
    unsafe {
        ffi::im_gui_color_picker4(
            view::characters(label).first,
            color.add(VEC4_ENTRIES),
            flags,
        )
    }
}

// AS_ImGui_ColorPicker4_2
pub(super) unsafe extern "C" fn as_im_gui_color_picker4_2(
    label: Ptr,
    color: Ptr,
    flags: i32,
    mut ref_color: view::Components<4>,
) -> bool {
    let ref_color: Ptr = std::ptr::from_mut(&mut ref_color).cast();
    unsafe {
        ffi::im_gui_color_picker4_2(
            view::characters(label).first,
            color.add(VEC4_ENTRIES),
            flags,
            ref_color.add(VEC4_ENTRIES),
        )
    }
}

// AS_ImGui_ColorEditMode
pub(super) unsafe extern "C" fn as_im_gui_color_edit_mode(mode: i32) {
    {
        {
            match mode {
                0i32 => {
                    ffi::im_gui_set_color_edit_options(IM_GUI_COLOR_EDIT_FLAGS_RGB as i32);
                }
                1i32 => {
                    ffi::im_gui_set_color_edit_options(IM_GUI_COLOR_EDIT_FLAGS_HSV as i32);
                }
                2i32 => {
                    ffi::im_gui_set_color_edit_options(IM_GUI_COLOR_EDIT_FLAGS_HEX as i32);
                }
                _ => {
                    ffi::im_gui_set_color_edit_options(IM_GUI_COLOR_EDIT_FLAGS_RGB as i32);
                }
            }
        }
    }
}

// AS_ImGui_DragFloat
pub(super) unsafe extern "C" fn as_im_gui_drag_float(
    label: Ptr,
    value: Ptr,
    v_speed: f32,
    v_min: f32,
    v_max: f32,
    display_format: Ptr,
    power: f32,
) -> bool {
    unsafe {
        ffi::im_gui_drag_float(
            view::characters(label).first,
            value,
            v_speed,
            v_min,
            v_max,
            view::characters(display_format).first,
            power,
        )
    }
}

// AS_ImGui_DragFloat2_Vector
pub(super) unsafe extern "C" fn as_im_gui_drag_float2_vector(
    label: Ptr,
    value: Ptr,
    v_speed: f32,
    v_min: f32,
    v_max: f32,
    display_format: Ptr,
    power: f32,
) -> bool {
    unsafe {
        ffi::im_gui_drag_float2(
            view::characters(label).first,
            value.add(VEC2_ENTRIES),
            v_speed,
            v_min,
            v_max,
            view::characters(display_format).first,
            power,
        )
    }
}

// AS_ImGui_DragFloat3_Vector
pub(super) unsafe extern "C" fn as_im_gui_drag_float3_vector(
    label: Ptr,
    value: Ptr,
    v_speed: f32,
    v_min: f32,
    v_max: f32,
    display_format: Ptr,
    power: f32,
) -> bool {
    unsafe {
        ffi::im_gui_drag_float3(
            view::characters(label).first,
            value.add(VEC3_ENTRIES),
            v_speed,
            v_min,
            v_max,
            view::characters(display_format).first,
            power,
        )
    }
}

// AS_ImGui_DragFloat4_Vector
pub(super) unsafe extern "C" fn as_im_gui_drag_float4_vector(
    label: Ptr,
    value: Ptr,
    v_speed: f32,
    v_min: f32,
    v_max: f32,
    display_format: Ptr,
    power: f32,
) -> bool {
    unsafe {
        ffi::im_gui_drag_float4(
            view::characters(label).first,
            value.add(VEC4_ENTRIES),
            v_speed,
            v_min,
            v_max,
            view::characters(display_format).first,
            power,
        )
    }
}

// AS_ImGui_DragFloatRange2_Vector
pub(super) unsafe extern "C" fn as_im_gui_drag_float_range2_vector(
    label: Ptr,
    v_current_min: Ptr,
    v_current_max: Ptr,
    v_speed: f32,
    v_min: f32,
    v_max: f32,
    display_format: Ptr,
) -> bool {
    unsafe {
        ffi::im_gui_drag_float_range2(
            view::characters(label).first,
            v_current_min,
            v_current_max,
            v_speed,
            v_min,
            v_max,
            view::characters(display_format).first,
        )
    }
}

// AS_ImGui_DragFloatRange2_Vector2
pub(super) unsafe extern "C" fn as_im_gui_drag_float_range2_vector2(
    label: Ptr,
    v_current_min: Ptr,
    v_current_max: Ptr,
    v_speed: f32,
    v_min: f32,
    v_max: f32,
    display_format: Ptr,
    display_format_max: Ptr,
    _power: f32,
) -> bool {
    unsafe {
        {
            crate::logging::Line::new(WARNING, b"as", b"economy_scripts.cpp", 4451)
                .bytes(b"This version of \x22ImGui_DragFloatRange2_Vector2\x22 is obsolete, use the version without the optional power parameter!")
                .newline();
        }
        ffi::im_gui_drag_float_range2_2(
            view::characters(label).first,
            v_current_min,
            v_current_max,
            v_speed,
            v_min,
            v_max,
            view::characters(display_format).first,
            view::characters(display_format_max).first,
        )
    }
}

// AS_ImGui_DragInt
pub(super) unsafe extern "C" fn as_im_gui_drag_int(
    label: Ptr,
    value: Ptr,
    v_speed: f32,
    v_min: i32,
    v_max: i32,
    display_format: Ptr,
) -> bool {
    unsafe {
        ffi::im_gui_drag_int(
            view::characters(label).first,
            value,
            v_speed,
            v_min,
            v_max,
            view::characters(display_format).first,
        )
    }
}

// AS_ImGui_DragInt2_Vector
pub(super) unsafe extern "C" fn as_im_gui_drag_int2_vector(
    label: Ptr,
    value: Ptr,
    v_speed: f32,
    v_min: i32,
    v_max: i32,
    display_format: Ptr,
) -> bool {
    unsafe {
        ffi::im_gui_drag_int2(
            view::characters(label).first,
            value.add(IVEC2_ENTRIES),
            v_speed,
            v_min,
            v_max,
            view::characters(display_format).first,
        )
    }
}

// AS_ImGui_DragInt3_Vector
pub(super) unsafe extern "C" fn as_im_gui_drag_int3_vector(
    label: Ptr,
    value: Ptr,
    v_speed: f32,
    v_min: i32,
    v_max: i32,
    display_format: Ptr,
) -> bool {
    unsafe {
        ffi::im_gui_drag_int3(
            view::characters(label).first,
            value.add(IVEC3_ENTRIES),
            v_speed,
            v_min,
            v_max,
            view::characters(display_format).first,
        )
    }
}

// AS_ImGui_DragInt4_Vector
pub(super) unsafe extern "C" fn as_im_gui_drag_int4_vector(
    label: Ptr,
    value: Ptr,
    v_speed: f32,
    v_min: i32,
    v_max: i32,
    display_format: Ptr,
) -> bool {
    unsafe {
        ffi::im_gui_drag_int4(
            view::characters(label).first,
            value.add(IVEC4_ENTRIES),
            v_speed,
            v_min,
            v_max,
            view::characters(display_format).first,
        )
    }
}

// AS_ImGui_DragIntRange2_Vector
pub(super) unsafe extern "C" fn as_im_gui_drag_int_range2_vector(
    label: Ptr,
    v_current_min: Ptr,
    v_current_max: Ptr,
    v_speed: f32,
    v_min: i32,
    v_max: i32,
    display_format: Ptr,
) -> bool {
    unsafe {
        ffi::im_gui_drag_int_range2(
            view::characters(label).first,
            v_current_min,
            v_current_max,
            v_speed,
            v_min,
            v_max,
            view::characters(display_format).first,
        )
    }
}

// AS_ImGui_DragIntRange2_Vector2
pub(super) unsafe extern "C" fn as_im_gui_drag_int_range2_vector2(
    label: Ptr,
    v_current_min: Ptr,
    v_current_max: Ptr,
    v_speed: f32,
    v_min: i32,
    v_max: i32,
    display_format: Ptr,
    display_format_max: Ptr,
) -> bool {
    unsafe {
        ffi::im_gui_drag_int_range2_2(
            view::characters(label).first,
            v_current_min,
            v_current_max,
            v_speed,
            v_min,
            v_max,
            view::characters(display_format).first,
            view::characters(display_format_max).first,
        )
    }
}

pub(super) mod draft;

// AngelScript exposes a precision integer. Modern ImGui expects a
// printf format string. Use the documented default for a negative
// precision and cap excessive precision before entering the formatter.
fn float_format(digits: i32) -> &'static std::ffi::CStr {
    const FORMATS: [&std::ffi::CStr; 10] = [
        c"%.0f", c"%.1f", c"%.2f", c"%.3f", c"%.4f", c"%.5f", c"%.6f", c"%.7f", c"%.8f", c"%.9f",
    ];
    FORMATS[if digits < 0 {
        3
    } else {
        digits.min(9) as usize
    }]
}

// AS_ImGui_InputFloat
pub(super) unsafe extern "C" fn as_im_gui_input_float(
    label: Ptr,
    value: Ptr,
    step: f32,
    step_fast: f32,
    decimal_precision: i32,
    extra_flags: i32,
) -> bool {
    unsafe {
        ffi::im_gui_input_float(
            view::characters(label).first,
            value,
            step,
            step_fast,
            c_text(float_format(decimal_precision)),
            extra_flags,
        )
    }
}

// AS_ImGui_InputFloat2_Vector
pub(super) unsafe extern "C" fn as_im_gui_input_float2_vector(
    label: Ptr,
    value: Ptr,
    decimal_precision: i32,
    extra_flags: i32,
) -> bool {
    unsafe {
        ffi::im_gui_input_float2(
            view::characters(label).first,
            value.add(VEC2_ENTRIES),
            c_text(float_format(decimal_precision)),
            extra_flags,
        )
    }
}

// AS_ImGui_InputFloat3_Vector
pub(super) unsafe extern "C" fn as_im_gui_input_float3_vector(
    label: Ptr,
    value: Ptr,
    decimal_precision: i32,
    extra_flags: i32,
) -> bool {
    unsafe {
        ffi::im_gui_input_float3(
            view::characters(label).first,
            value.add(VEC3_ENTRIES),
            c_text(float_format(decimal_precision)),
            extra_flags,
        )
    }
}

// AS_ImGui_InputFloat4_Vector
pub(super) unsafe extern "C" fn as_im_gui_input_float4_vector(
    label: Ptr,
    value: Ptr,
    decimal_precision: i32,
    extra_flags: i32,
) -> bool {
    unsafe {
        ffi::im_gui_input_float4(
            view::characters(label).first,
            value.add(VEC4_ENTRIES),
            c_text(float_format(decimal_precision)),
            extra_flags,
        )
    }
}

// AS_ImGui_InputInt
pub(super) unsafe extern "C" fn as_im_gui_input_int(
    label: Ptr,
    value: Ptr,
    step: i32,
    step_fast: i32,
    extra_flags: i32,
) -> bool {
    unsafe {
        ffi::im_gui_input_int(
            view::characters(label).first,
            value,
            step,
            step_fast,
            extra_flags,
        )
    }
}

// AS_ImGui_SliderFloat
pub(super) unsafe extern "C" fn as_im_gui_slider_float(
    label: Ptr,
    v: Ptr,
    v_min: f32,
    v_max: f32,
    display_format: Ptr,
    power: f32,
) -> bool {
    unsafe {
        ffi::im_gui_slider_float(
            view::characters(label).first,
            v,
            v_min,
            v_max,
            view::characters(display_format).first,
            power,
        )
    }
}

// AS_ImGui_SliderFloat2
pub(super) unsafe extern "C" fn as_im_gui_slider_float2(
    label: Ptr,
    v: Ptr,
    v_min: f32,
    v_max: f32,
    display_format: Ptr,
    power: f32,
) -> bool {
    unsafe {
        ffi::im_gui_slider_float2(
            view::characters(label).first,
            v.add(VEC2_ENTRIES),
            v_min,
            v_max,
            view::characters(display_format).first,
            power,
        )
    }
}

// AS_ImGui_SliderFloat3
pub(super) unsafe extern "C" fn as_im_gui_slider_float3(
    label: Ptr,
    v: Ptr,
    v_min: f32,
    v_max: f32,
    display_format: Ptr,
    power: f32,
) -> bool {
    unsafe {
        ffi::im_gui_slider_float3(
            view::characters(label).first,
            v.add(VEC3_ENTRIES),
            v_min,
            v_max,
            view::characters(display_format).first,
            power,
        )
    }
}

// AS_ImGui_SliderFloat4
pub(super) unsafe extern "C" fn as_im_gui_slider_float4(
    label: Ptr,
    v: Ptr,
    v_min: f32,
    v_max: f32,
    display_format: Ptr,
    power: f32,
) -> bool {
    unsafe {
        ffi::im_gui_slider_float4(
            view::characters(label).first,
            v.add(VEC4_ENTRIES),
            v_min,
            v_max,
            view::characters(display_format).first,
            power,
        )
    }
}

// AS_ImGui_SliderAngle
pub(super) unsafe extern "C" fn as_im_gui_slider_angle(
    label: Ptr,
    v_rad: Ptr,
    v_degrees_min: f32,
    v_degrees_max: f32,
) -> bool {
    unsafe {
        ffi::im_gui_slider_angle(
            view::characters(label).first,
            v_rad,
            v_degrees_min,
            v_degrees_max,
        )
    }
}

// AS_ImGui_SliderInt
pub(super) unsafe extern "C" fn as_im_gui_slider_int(
    label: Ptr,
    v: Ptr,
    v_min: i32,
    v_max: i32,
    display_format: Ptr,
) -> bool {
    unsafe {
        ffi::im_gui_slider_int(
            view::characters(label).first,
            v,
            v_min,
            v_max,
            view::characters(display_format).first,
        )
    }
}

// AS_ImGui_SliderInt2
pub(super) unsafe extern "C" fn as_im_gui_slider_int2(
    label: Ptr,
    v: Ptr,
    v_min: i32,
    v_max: i32,
    display_format: Ptr,
) -> bool {
    unsafe {
        ffi::im_gui_slider_int2(
            view::characters(label).first,
            v.add(IVEC2_ENTRIES),
            v_min,
            v_max,
            view::characters(display_format).first,
        )
    }
}

// AS_ImGui_SliderInt3
pub(super) unsafe extern "C" fn as_im_gui_slider_int3(
    label: Ptr,
    v: Ptr,
    v_min: i32,
    v_max: i32,
    display_format: Ptr,
) -> bool {
    unsafe {
        ffi::im_gui_slider_int3(
            view::characters(label).first,
            v.add(IVEC3_ENTRIES),
            v_min,
            v_max,
            view::characters(display_format).first,
        )
    }
}

// AS_ImGui_SliderInt4
pub(super) unsafe extern "C" fn as_im_gui_slider_int4(
    label: Ptr,
    v: Ptr,
    v_min: i32,
    v_max: i32,
    display_format: Ptr,
) -> bool {
    unsafe {
        ffi::im_gui_slider_int4(
            view::characters(label).first,
            v.add(IVEC4_ENTRIES),
            v_min,
            v_max,
            view::characters(display_format).first,
        )
    }
}

// AS_ImGui_TreeNode
pub(super) unsafe extern "C" fn as_im_gui_tree_node(label: Ptr) -> bool {
    unsafe { ffi::im_gui_tree_node(view::characters(label).first) }
}

// AS_ImGui_TreeNode2
pub(super) unsafe extern "C" fn as_im_gui_tree_node2(str_id: Ptr, label: Ptr) -> bool {
    unsafe {
        crate::gui::dimgui::format::tree(
            view::characters(str_id).first,
            controls::string(view::characters(label).first),
        )
    }
}

// AS_ImGui_TreeNode3
pub(super) unsafe extern "C" fn as_im_gui_tree_node3(
    ref_value: Ptr,
    _type_id: i32,
    label: Ptr,
) -> bool {
    unsafe {
        crate::gui::dimgui::format::tree_address(
            ref_value,
            controls::string(view::characters(label).first),
        )
    }
}

// AS_ImGui_TreeNodeEx
pub(super) unsafe extern "C" fn as_im_gui_tree_node_ex(label: Ptr, flags: i32) -> bool {
    unsafe { ffi::im_gui_tree_node_ex(view::characters(label).first, flags) }
}

// AS_ImGui_TreeNodeEx2
pub(super) unsafe extern "C" fn as_im_gui_tree_node_ex2(
    str_id: Ptr,
    flags: i32,
    label: Ptr,
) -> bool {
    unsafe {
        crate::gui::dimgui::format::tree_flags(
            view::characters(str_id).first,
            flags,
            controls::string(view::characters(label).first),
        )
    }
}

// AS_ImGui_TreeNodeEx3
pub(super) unsafe extern "C" fn as_im_gui_tree_node_ex3(
    ref_value: Ptr,
    flags: i32,
    label: Ptr,
) -> bool {
    unsafe {
        crate::gui::dimgui::format::tree_address_flags(
            ref_value,
            flags,
            controls::string(view::characters(label).first),
        )
    }
}

// AS_ImGui_TreePush
pub(super) unsafe extern "C" fn as_im_gui_tree_push() {
    {
        ffi::im_gui_tree_push(NULL);
    }
}

// AS_ImGui_TreePush2
pub(super) unsafe extern "C" fn as_im_gui_tree_push2(str_id: Ptr) {
    unsafe {
        ffi::im_gui_tree_push_2(view::characters(str_id).first);
    }
}

// AS_ImGui_TreePush3
pub(super) unsafe extern "C" fn as_im_gui_tree_push3(ref_value: Ptr, _type_id: i32) {
    {
        ffi::im_gui_tree_push(ref_value);
    }
}

// AS_ImGui_CollapsingHeader
pub(super) unsafe extern "C" fn as_im_gui_collapsing_header(label: Ptr, flags: i32) -> bool {
    unsafe { ffi::im_gui_collapsing_header(view::characters(label).first, flags) }
}

// AS_ImGui_CollapsingHeader2
pub(super) unsafe extern "C" fn as_im_gui_collapsing_header2(
    label: Ptr,
    is_open: Ptr,
    flags: i32,
) -> bool {
    unsafe { ffi::im_gui_collapsing_header_2(view::characters(label).first, is_open, flags) }
}

// AS_ImGui_Selectable
pub(super) unsafe extern "C" fn as_im_gui_selectable(
    name: Ptr,
    selected: bool,
    flags: i32,
    size: Ptr,
) -> bool {
    unsafe { ffi::im_gui_selectable(view::characters(name).first, selected, flags, size) }
}

// AS_ImGui_SelectableToggle
pub(super) unsafe extern "C" fn as_im_gui_selectable_toggle(
    name: Ptr,
    selected: Ptr,
    flags: i32,
    size: Ptr,
) -> bool {
    unsafe { ffi::im_gui_selectable_2(view::characters(name).first, selected, flags, size) }
}

// AS_ImGui_ListBox
pub(super) unsafe extern "C" fn as_im_gui_list_box(
    label: Ptr,
    current_item: Ptr,
    items: Ptr,
    height_in_items: i32,
) -> bool {
    unsafe {
        let items_count: i32 = ffi::c_script_array_get_size(items) as i32;
        let items_data_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_9)));
        let items_data = items_data_storage.create(|dst| {
            ffi::init_vector_8(dst);
        });
        ffi::vector_reserve_2(items_data, items_count as u64);
        {
            let mut n: i32 = 0i32;
            while n < items_count {
                {
                    {
                        let tmp = std::pin::pin!(Storage::<8>::new(None));
                        ffi::vector_push_back_3(
                            items_data,
                            tmp.put(
                                view::characters(ffi::c_script_array_at(items, n as u32)).first,
                            ),
                        );
                    }
                }
                n = n.wrapping_add(1i32);
            }
        }
        ffi::im_gui_list_box(
            view::characters(label).first,
            current_item,
            view::elements::<8>(items_data).first,
            items_count,
            height_in_items,
        )
    }
}

// AS_ImGui_ListBoxHeader
pub(super) unsafe extern "C" fn as_im_gui_list_box_header(label: Ptr) -> bool {
    unsafe { ffi::im_gui_begin_list_box_2(view::characters(label).first) }
}

// AS_ImGui_ListBoxHeader2
pub(super) unsafe extern "C" fn as_im_gui_list_box_header2(label: Ptr, size: Ptr) -> bool {
    unsafe { ffi::im_gui_begin_list_box(view::characters(label).first, size) }
}

// AS_ImGui_ListBoxHeader3
pub(super) unsafe extern "C" fn as_im_gui_list_box_header3(
    label: Ptr,
    _items_count: i32,
    _height_in_items: i32,
) -> bool {
    unsafe { ffi::im_gui_begin_list_box_2(view::characters(label).first) }
}

// AS_ImGui_SetTooltip
pub(super) unsafe extern "C" fn as_im_gui_set_tooltip(text: Ptr) {
    unsafe {
        crate::gui::dimgui::format::tooltip(controls::string(view::characters(text).first));
    }
}

// AS_ImGui_BeginMenu
pub(super) unsafe extern "C" fn as_im_gui_begin_menu(label: Ptr, enabled: bool) -> bool {
    unsafe { ffi::im_gui_begin_menu(view::characters(label).first, enabled) }
}

// AS_ImGui_MenuItem
pub(super) unsafe extern "C" fn as_im_gui_menu_item(
    label: Ptr,
    mut selected: bool,
    enabled: bool,
) -> bool {
    unsafe {
        ffi::im_gui_menu_item(
            view::characters(label).first,
            NULL,
            (&raw mut selected).cast::<u8>(),
            enabled,
        )
    }
}

// AS_ImGui_OpenPopup
pub(super) unsafe extern "C" fn as_im_gui_open_popup(str_id: Ptr) {
    unsafe {
        ffi::im_gui_open_popup(view::characters(str_id).first);
    }
}

// AS_ImGui_OpenPopupOnItemClick
pub(super) unsafe extern "C" fn as_im_gui_open_popup_on_item_click(label: Ptr, mouse_button: i32) {
    unsafe {
        ffi::im_gui_open_popup_on_item_click(view::characters(label).first, mouse_button);
    }
}

// AS_ImGui_BeginPopup
pub(super) unsafe extern "C" fn as_im_gui_begin_popup(str_id: Ptr) -> bool {
    unsafe { ffi::im_gui_begin_popup(view::characters(str_id).first) }
}

// AS_ImGui_BeginPopupModal
pub(super) unsafe extern "C" fn as_im_gui_begin_popup_modal(name: Ptr, flags: i32) -> bool {
    unsafe { ffi::im_gui_begin_popup_modal(view::characters(name).first, NULL, flags) }
}

// AS_ImGui_BeginPopupModal2
pub(super) unsafe extern "C" fn as_im_gui_begin_popup_modal2(
    name: Ptr,
    open: Ptr,
    flags: i32,
) -> bool {
    unsafe { ffi::im_gui_begin_popup_modal(view::characters(name).first, open, flags) }
}

// AS_ImGui_BeginPopupContextItem
pub(super) unsafe extern "C" fn as_im_gui_begin_popup_context_item(
    str_id: Ptr,
    mouse_button: i32,
) -> bool {
    unsafe { ffi::im_gui_begin_popup_context_item(view::characters(str_id).first, mouse_button) }
}

// AS_ImGui_BeginPopupContextWindow
pub(super) unsafe extern "C" fn as_im_gui_begin_popup_context_window(
    also_over_items: bool,
    mouse_button: i32,
) -> bool {
    unsafe {
        ffi::im_gui_begin_popup_context_window(NULL, also_over_items as i32, mouse_button != 0i32)
    }
}

// AS_ImGui_BeginPopupContextWindow2
pub(super) unsafe extern "C" fn as_im_gui_begin_popup_context_window2(
    also_over_items: bool,
    str_id: Ptr,
    mouse_button: i32,
) -> bool {
    unsafe {
        ffi::im_gui_begin_popup_context_window(
            view::characters(str_id).first,
            also_over_items as i32,
            mouse_button != 0i32,
        )
    }
}

// AS_ImGui_BeginPopupContextVoid
pub(super) unsafe extern "C" fn as_im_gui_begin_popup_context_void(mouse_button: i32) -> bool {
    unsafe { ffi::im_gui_begin_popup_context_void(NULL, mouse_button) }
}

// AS_ImGui_BeginPopupContextVoid2
pub(super) unsafe extern "C" fn as_im_gui_begin_popup_context_void2(
    str_id: Ptr,
    mouse_button: i32,
) -> bool {
    unsafe { ffi::im_gui_begin_popup_context_void(view::characters(str_id).first, mouse_button) }
}

// AS_ImGui_IsPopupOpen
pub(super) unsafe extern "C" fn as_im_gui_is_popup_open(str_id: Ptr) -> bool {
    unsafe { ffi::im_gui_is_popup_open(view::characters(str_id).first) }
}

// AS_ImGui_IsAnyPopupOpen
pub(super) unsafe extern "C" fn as_im_gui_is_any_popup_open() -> bool {
    unsafe { ffi::im_gui_is_popup_open_2(NULL, IM_GUI_POPUP_FLAGS_ANY_POPUP_ID as i32) }
}

// AS_ImGui_PushMenuFont
pub(super) unsafe extern "C" fn as_im_gui_push_menu_font(heading: bool) {
    unsafe {
        ffi::im_gui_push_font(ffi::im_gui_impl_sdl_gl3_menu_font(heading));
    }
}

// AS_ImGui_IsItemHoveredRect
pub(super) unsafe extern "C" fn as_im_gui_is_item_hovered_rect() -> bool {
    ffi::im_gui_is_item_hovered_2(IM_GUI_HOVERED_FLAGS_RECT_ONLY as i32)
}

// AS_ImGui_IsRootWindowFocused
pub(super) unsafe extern "C" fn as_im_gui_is_root_window_focused() -> bool {
    ffi::im_gui_is_window_focused_2(IM_GUI_FOCUSED_FLAGS_ROOT_WINDOW as i32)
}

// AS_ImGui_IsRootWindowOrAnyChildFocused
pub(super) unsafe extern "C" fn as_im_gui_is_root_window_or_any_child_focused() -> bool {
    ffi::im_gui_is_window_focused_2(IM_GUI_FOCUSED_FLAGS_ROOT_AND_CHILD_WINDOWS as i32)
}

// AS_ImGui_IsRootWindowOrAnyChildHovered
pub(super) unsafe extern "C" fn as_im_gui_is_root_window_or_any_child_hovered() -> bool {
    ffi::im_gui_is_window_hovered_2(IM_GUI_FOCUSED_FLAGS_ROOT_AND_CHILD_WINDOWS as i32)
}

// AS_ImGui_WantCaptureMouse
pub(super) extern "C" fn as_im_gui_want_capture_mouse() -> bool {
    controls::with(|ui| ui.state.io.want_capture_mouse)
}

// AS_ImGui_IsPosHoveringAnyWindow
pub(super) unsafe extern "C" fn as_im_gui_is_pos_hovering_any_window(_pos: Ptr) -> bool {
    unsafe {
        loop {
            {
                static mut once: bool = true;
                if once {
                    {
                        crate::logging::Line::new(WARNING, b"as", b"economy_scripts.cpp", 4857)
                            .bytes(b"Don't use IsPosHoveringAnyWindow, use WantCaptureMouse instead. Doesn't work as expected? Send in a ticket")
                            .newline();
                    }
                    once = false;
                }
            }
            if !false {
                break;
            }
        }
        as_im_gui_want_capture_mouse()
    }
}

// AS_ImGui_GetTime
pub(super) unsafe extern "C" fn as_im_gui_get_time() -> f32 {
    ffi::im_gui_get_time() as f32
}

// AS_ImGui_GetStyleColorName
pub(super) unsafe extern "C" fn as_im_gui_get_style_color_name(output: Ptr, idx: i32) -> Ptr {
    unsafe {
        ffi::init_basic_string_2(output, ffi::im_gui_get_style_color_name(idx));
        output
    }
}

// AS_ImGui_CalcTextSize
pub(super) unsafe extern "C" fn as_im_gui_calc_text_size(
    text: Ptr,
    hide_text_after_double_hash: bool,
    wrap_width: f32,
) -> view::Components<2> {
    let mut script_result = view::Components::<2>::splat(0.);
    let output: Ptr = std::ptr::from_mut(&mut script_result).cast();
    unsafe {
        let result_2_storage = std::pin::pin!(Storage::<8>::new(None));
        let result_2 = result_2_storage.create(|dst| {
            ffi::im_gui_calc_text_size(
                dst,
                view::characters(text).first,
                NULL,
                hide_text_after_double_hash,
                wrap_width,
            );
        });
        (view::Components::<2>([
            *result_2.add(IM_VEC2_X).cast::<f32>(),
            *result_2.add(IM_VEC2_Y).cast::<f32>(),
        ]))
        .store(output);
        script_result
    }
}

// AS_ImGui_ColorConvertU32ToFloat4
pub(super) unsafe extern "C" fn as_im_gui_color_convert_u32_to_float4(
    value: u32,
) -> view::Components<4> {
    let mut script_result = view::Components::<4>::splat(0.);
    let output: Ptr = std::ptr::from_mut(&mut script_result).cast();
    unsafe {
        let result_2_storage = std::pin::pin!(Storage::<16>::new(None));
        let result_2 = result_2_storage.create(|dst| {
            ffi::im_gui_color_convert_u32_to_float4(dst, value);
        });
        (view::Components::<4>([
            *result_2.add(IM_VEC4_X).cast::<f32>(),
            *result_2.add(IM_VEC4_Y).cast::<f32>(),
            *result_2.add(IM_VEC4_Z).cast::<f32>(),
            *result_2.add(IM_VEC4_W).cast::<f32>(),
        ]))
        .store(output);
        script_result
    }
}

// AS_ImGui_IsMouseHoveringWindow
pub(super) unsafe extern "C" fn as_im_gui_is_mouse_hovering_window() -> bool {
    {
        ffi::im_gui_is_window_hovered_2(
            (IM_GUI_HOVERED_FLAGS_ALLOW_WHEN_BLOCKED_BY_POPUP as i32)
                | (IM_GUI_HOVERED_FLAGS_ALLOW_WHEN_BLOCKED_BY_ACTIVE_ITEM as i32),
        )
    }
}

// AS_ImGui_IsMouseHoveringAnyWindow
pub(super) unsafe extern "C" fn as_im_gui_is_mouse_hovering_any_window() -> bool {
    ffi::im_gui_is_window_hovered_2(IM_GUI_HOVERED_FLAGS_ANY_WINDOW as i32)
}

// AS_ImGui_GetMouseDragDelta
pub(super) unsafe extern "C" fn as_im_gui_get_mouse_drag_delta(
    button: i32,
    lock_threshold: f32,
) -> view::Components<2> {
    let mut script_result = view::Components::<2>::splat(0.);
    let output: Ptr = std::ptr::from_mut(&mut script_result).cast();
    unsafe {
        let result_2_storage = std::pin::pin!(Storage::<8>::new(None));
        let result_2 = result_2_storage.create(|dst| {
            ffi::im_gui_get_mouse_drag_delta(dst, button, lock_threshold);
        });
        (view::Components::<2>([
            *result_2.add(IM_VEC2_X).cast::<f32>(),
            *result_2.add(IM_VEC2_Y).cast::<f32>(),
        ]))
        .store(output);
        script_result
    }
}

// AS_ImGui_GetClipboardText
pub(super) unsafe extern "C" fn as_im_gui_get_clipboard_text(output: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string_2(output, ffi::im_gui_get_clipboard_text());
        output
    }
}

// AS_ImGui_SetClipboardText
pub(super) unsafe extern "C" fn as_im_gui_set_clipboard_text(text: Ptr) {
    unsafe {
        ffi::im_gui_set_clipboard_text(view::characters(text).first);
    }
}

// A script can draw only inside a live window. Draw-list handles are
// opaque nonzero integers that never alias the interface's storage.
fn current_list() -> Option<Ptr> {
    controls::with(|ui| ui.window().map(|w| w.draw_list))
        .filter(|&layer| layer != 0)
        .map(|layer| std::ptr::without_provenance_mut(layer as usize))
}

// AS_ImDrawList_AddLine
pub(super) unsafe extern "C" fn as_im_draw_list_add_line(a: Ptr, b: Ptr, col: u32, thickness: f32) {
    unsafe {
        if let Some(draw_list) = current_list() {
            ffi::im_draw_list_add_line(draw_list, a, b, col, thickness);
        }
    }
}

// AS_ImDrawList_AddRect
pub(super) unsafe extern "C" fn as_im_draw_list_add_rect(
    a: Ptr,
    b: Ptr,
    col: u32,
    rounding: f32,
    rounding_corners_flags: i32,
    thickness: f32,
) {
    unsafe {
        if let Some(draw_list) = current_list() {
            ffi::im_draw_list_add_rect(
                draw_list,
                a,
                b,
                col,
                rounding,
                rounding_corners_flags,
                thickness,
            );
        }
    }
}

// AS_ImDrawList_AddRectFilled
pub(super) unsafe extern "C" fn as_im_draw_list_add_rect_filled(
    a: Ptr,
    b: Ptr,
    col: u32,
    rounding: f32,
    rounding_corners_flags: i32,
) {
    unsafe {
        if let Some(draw_list) = current_list() {
            ffi::im_draw_list_add_rect_filled(
                draw_list,
                a,
                b,
                col,
                rounding,
                rounding_corners_flags,
            );
        }
    }
}

// AS_ImDrawList_AddRectFilledMultiColor
pub(super) unsafe extern "C" fn as_im_draw_list_add_rect_filled_multi_color(
    a: Ptr,
    b: Ptr,
    col_upr_left: u32,
    col_upr_right: u32,
    col_bot_right: u32,
    col_bot_left: u32,
) {
    unsafe {
        if let Some(draw_list) = current_list() {
            ffi::im_draw_list_add_rect_filled_multi_color(
                draw_list,
                a,
                b,
                col_upr_left,
                col_upr_right,
                col_bot_right,
                col_bot_left,
            );
        }
    }
}

// AS_ImDrawList_AddQuad
pub(super) unsafe extern "C" fn as_im_draw_list_add_quad(
    a: Ptr,
    b: Ptr,
    c: Ptr,
    d: Ptr,
    col: u32,
    thickness: f32,
) {
    unsafe {
        if let Some(draw_list) = current_list() {
            ffi::im_draw_list_add_quad(draw_list, a, b, c, d, col, thickness);
        }
    }
}

// AS_ImDrawList_AddQuadFilled
pub(super) unsafe extern "C" fn as_im_draw_list_add_quad_filled(
    a: Ptr,
    b: Ptr,
    c: Ptr,
    d: Ptr,
    col: u32,
) {
    unsafe {
        if let Some(draw_list) = current_list() {
            ffi::im_draw_list_add_quad_filled(draw_list, a, b, c, d, col);
        }
    }
}

// AS_ImDrawList_AddTriangle
pub(super) unsafe extern "C" fn as_im_draw_list_add_triangle(
    a: Ptr,
    b: Ptr,
    c: Ptr,
    col: u32,
    thickness: f32,
) {
    unsafe {
        if let Some(draw_list) = current_list() {
            ffi::im_draw_list_add_triangle(draw_list, a, b, c, col, thickness);
        }
    }
}

// AS_ImDrawList_AddTriangleFilled
pub(super) unsafe extern "C" fn as_im_draw_list_add_triangle_filled(
    a: Ptr,
    b: Ptr,
    c: Ptr,
    col: u32,
) {
    unsafe {
        if let Some(draw_list) = current_list() {
            ffi::im_draw_list_add_triangle_filled(draw_list, a, b, c, col);
        }
    }
}

// AS_ImDrawList_AddCircle
pub(super) unsafe extern "C" fn as_im_draw_list_add_circle(
    center: Ptr,
    radius: f32,
    col: u32,
    num_segments: i32,
    thickness: f32,
) {
    unsafe {
        if let Some(draw_list) = current_list() {
            ffi::im_draw_list_add_circle(draw_list, center, radius, col, num_segments, thickness);
        }
    }
}

// AS_ImDrawList_AddCircleFilled
pub(super) unsafe extern "C" fn as_im_draw_list_add_circle_filled(
    center: Ptr,
    radius: f32,
    col: u32,
    num_segments: i32,
) {
    unsafe {
        if let Some(draw_list) = current_list() {
            ffi::im_draw_list_add_circle_filled(draw_list, center, radius, col, num_segments);
        }
    }
}

// AS_ImDrawList_AddText
pub(super) unsafe extern "C" fn as_im_draw_list_add_text(pos: Ptr, col: u32, text: Ptr) {
    unsafe {
        if let Some(draw_list) = current_list() {
            ffi::im_draw_list_add_text(draw_list, pos, col, view::characters(text).first);
        }
    }
}

// AS_ImDrawList_AddImage
pub(super) unsafe extern "C" fn as_im_draw_list_add_image(
    user_texture_ref: Ptr,
    a: Ptr,
    b: Ptr,
    uv_a: Ptr,
    uv_b: Ptr,
    tint_color: u32,
) {
    unsafe {
        if ffi::asset_ref_valid(user_texture_ref)
            && let Some(draw_list) = current_list()
        {
            ffi::textures_ensure_in_vram(ffi::textures_instance(), user_texture_ref);
            {
                ffi::im_draw_list_add_image(
                    draw_list,
                    ffi::textures_im_gui_texture_id(ffi::textures_instance(), user_texture_ref),
                    a,
                    b,
                    uv_a,
                    uv_b,
                    tint_color,
                );
            }
        }
    }
}

// AS_ImDrawList_AddImageQuad
pub(super) unsafe extern "C" fn as_im_draw_list_add_image_quad(
    user_texture_ref: Ptr,
    a: Ptr,
    b: Ptr,
    c: Ptr,
    d: Ptr,
    uv_a: Ptr,
    uv_b: Ptr,
    uv_c: Ptr,
    uv_d: Ptr,
    tint_color: u32,
) {
    unsafe {
        if ffi::asset_ref_valid(user_texture_ref)
            && let Some(draw_list) = current_list()
        {
            ffi::textures_ensure_in_vram(ffi::textures_instance(), user_texture_ref);
            {
                ffi::im_draw_list_add_image_quad(
                    draw_list,
                    ffi::textures_im_gui_texture_id(ffi::textures_instance(), user_texture_ref),
                    a,
                    b,
                    c,
                    d,
                    uv_a,
                    uv_b,
                    uv_c,
                    uv_d,
                    tint_color,
                );
            }
        }
    }
}

// AS_ImDrawList_AddImageRounded
pub(super) unsafe extern "C" fn as_im_draw_list_add_image_rounded(
    user_texture_ref: Ptr,
    a: Ptr,
    b: Ptr,
    uv_a: Ptr,
    uv_b: Ptr,
    tint_color: u32,
    rounding: f32,
    rounding_corners: i32,
) {
    unsafe {
        if ffi::asset_ref_valid(user_texture_ref)
            && let Some(draw_list) = current_list()
        {
            ffi::textures_ensure_in_vram(ffi::textures_instance(), user_texture_ref);
            {
                ffi::im_draw_list_add_image_rounded(
                    draw_list,
                    ffi::textures_im_gui_texture_id(ffi::textures_instance(), user_texture_ref),
                    a,
                    b,
                    uv_a,
                    uv_b,
                    tint_color,
                    rounding,
                    rounding_corners,
                );
            }
        }
    }
}

// AS_ImDrawList_AddBezierCurve
pub(super) unsafe extern "C" fn as_im_draw_list_add_bezier_curve(
    pos0: Ptr,
    cp0: Ptr,
    cp1: Ptr,
    pos1: Ptr,
    col: u32,
    thickness: f32,
    num_segments: i32,
) {
    unsafe {
        if let Some(draw_list) = current_list() {
            ffi::im_draw_list_add_bezier_curve(
                draw_list,
                pos0,
                cp0,
                cp1,
                pos1,
                col,
                thickness,
                num_segments,
            );
        }
    }
}

// AS_ImDrawList_PathClear
pub(super) extern "C" fn as_im_draw_list_path_clear() {
    if let Some(draw_list) = current_list() {
        ffi::im_draw_list_path_clear(draw_list);
    }
}

// AS_ImDrawList_PathLineTo
pub(super) unsafe extern "C" fn as_im_draw_list_path_line_to(pos: Ptr) {
    unsafe {
        if let Some(draw_list) = current_list() {
            ffi::im_draw_list_path_line_to(draw_list, pos);
        }
    }
}

// AS_ImDrawList_PathLineToMergeDuplicate
pub(super) unsafe extern "C" fn as_im_draw_list_path_line_to_merge_duplicate(pos: Ptr) {
    unsafe {
        if let Some(draw_list) = current_list() {
            ffi::im_draw_list_path_line_to_merge_duplicate(draw_list, pos);
        }
    }
}

// AS_ImDrawList_PathFillConvex
pub(super) extern "C" fn as_im_draw_list_path_fill_convex(col: u32) {
    if let Some(draw_list) = current_list() {
        ffi::im_draw_list_path_fill_convex(draw_list, col);
    }
}

// AS_ImDrawList_PathStroke
pub(super) extern "C" fn as_im_draw_list_path_stroke(col: u32, closed: bool, thickness: f32) {
    if let Some(draw_list) = current_list() {
        ffi::im_draw_list_path_stroke(draw_list, col, closed as i32, thickness);
    }
}

// AS_ImDrawList_PathArcTo
pub(super) unsafe extern "C" fn as_im_draw_list_path_arc_to(
    center: Ptr,
    radius: f32,
    a_min: f32,
    a_max: f32,
    num_segments: i32,
) {
    unsafe {
        if let Some(draw_list) = current_list() {
            ffi::im_draw_list_path_arc_to(draw_list, center, radius, a_min, a_max, num_segments);
        }
    }
}

// AS_ImDrawList_PathArcToFast
pub(super) unsafe extern "C" fn as_im_draw_list_path_arc_to_fast(
    center: Ptr,
    radius: f32,
    a_min_of_12: i32,
    a_max_of_12: i32,
) {
    unsafe {
        if let Some(draw_list) = current_list() {
            ffi::im_draw_list_path_arc_to_fast(draw_list, center, radius, a_min_of_12, a_max_of_12);
        }
    }
}

// AS_ImDrawList_PathBezierCurveTo
pub(super) unsafe extern "C" fn as_im_draw_list_path_bezier_curve_to(
    p1: Ptr,
    p2: Ptr,
    p3: Ptr,
    num_segments: i32,
) {
    unsafe {
        if let Some(draw_list) = current_list() {
            ffi::im_draw_list_path_bezier_curve_to(draw_list, p1, p2, p3, num_segments);
        }
    }
}

// AS_ImDrawList_PathRect
pub(super) unsafe extern "C" fn as_im_draw_list_path_rect(
    rect_min: Ptr,
    rect_max: Ptr,
    rounding: f32,
    rounding_corners_flags: i32,
) {
    unsafe {
        if let Some(draw_list) = current_list() {
            ffi::im_draw_list_path_rect(
                draw_list,
                rect_min,
                rect_max,
                rounding,
                rounding_corners_flags,
            );
        }
    }
}

// AS_ImGui_DrawSettings
pub(super) unsafe extern "C" fn as_im_gui_draw_settings() {
    unsafe {
        ffi::draw_settings_im_gui(*ffi::global_the_scenegraph().cast::<Ptr>(), IMGST_WINDOW);
    }
}
