//! Utility/imgui_macros from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: imgui_macros.cpp
//      Developer: Wolfire Games LLC
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
//
//   Copyright 2022 Wolfire Games LLC
//
//   Licensed under the Apache License, Version 2.0 (the "License");
//   you may not use this file except in compliance with the License.
//   You may obtain a copy of the License at
//
//       http://www.apache.org/licenses/LICENSE-2.0
//
//   Unless required by applicable law or agreed to in writing, software
//   distributed under the License is distributed on an "AS IS" BASIS,
//   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//   See the License for the specific language governing permissions and
//   limitations under the License.
//
//-----------------------------------------------------------------------------

#[rustfmt::skip]
#[path = "bindings/imgui_macros.rs"]
mod ffi;
use crate::Ptr;

// ImGui_TooltipMenuItem
pub(crate) unsafe extern "C" fn im_gui_tooltip_menu_item(
    body: Ptr,
    shortcut: Ptr,
    tooltip: Ptr,
) -> bool {
    unsafe {
        let mut ret: bool = false;
        if ffi::im_gui_menu_item(body, shortcut) {
            ret = true;
        }
        if ffi::im_gui_is_item_hovered() {
            crate::gui::dimgui::format::tooltip(crate::gui::controls::string(tooltip));
        }
        ret
    }
}
