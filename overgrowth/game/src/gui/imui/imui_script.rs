//! GUI/IMUI/imui_script from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: imui_script.cpp
//      Developer: Wolfire Games LLC
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
//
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
#[path = "bindings/imui_script.rs"]
mod ffi;
mod contexts;
mod elements;
use super::handles;
use crate::scripting::angelscript::callable::HostCall;
use crate::{NULL, Ptr, Storage, c_text, view};
pub(crate) use contexts::clear_contexts;
use contexts::{as_create_imui_context, as_dispose_imui_context, as_get_imui_context};

const IM_MESSAGE_NAME: usize = 0;
const CONTROLLER_ITEM_EXECUTE_ON_SELECT: usize = 48;
const CONTROLLER_ITEM_SKIP_SHOW_BORDER: usize = 49;
const GUI_STATE_MOUSE_POSITION: usize = 0;
const GUI_STATE_LEFT_MOUSE_STATE: usize = 8;
const FONT_SETUP_FONT_NAME: usize = 0;
const FONT_SETUP_SIZE: usize = 32;
const FONT_SETUP_COLOR: usize = 36;
const FONT_SETUP_ROTATION: usize = 52;
const FONT_SETUP_SHADOWED: usize = 56;
const SCREEN_METRICS_GUI_SPACE: usize = 16;
const SCREEN_METRICS_SCREEN_SIZE: usize = 40;
const SCREEN_METRICS_GU_ITO_SCREEN_X_SCALE: usize = 32;
const SCREEN_METRICS_GU_ITO_SCREEN_Y_SCALE: usize = 36;
const IMGUI_GUISTATE: usize = 436;
const IMGUI_MENU_INPUT_PLAYER: usize = 432;
const K_NOTHING: u32 = 0u32;
const K_HOT: u32 = 1u32;
const K_ACTIVE: u32 = 2u32;
const K_MOUSE_UP: u32 = 0u32;
const K_MOUSE_DOWN: u32 = 1u32;
const K_MOUSE_STILL_UP: u32 = 2u32;
const K_MOUSE_STILL_DOWN: u32 = 3u32;
const K_TEXT_SHADOW: u32 = 1u32;
const AS_OBJ_VALUE: u32 = 2u32;
const AS_OBJ_APP_CLASS_CDAK: u32 = 7936u32;
const AS_CALL_THISCALL: u32 = 3u32;
const AS_BEHAVE_CONSTRUCT: u32 = 0u32;
const AS_BEHAVE_DESTRUCT: u32 = 2u32;
const AS_OBJ_REF: u32 = 1u32;
const AS_OBJ_NOCOUNT: u32 = 262144u32;
const DO_VERTICAL: u32 = 0u32;
const DO_HORIZONTAL: u32 = 1u32;
const CA_TOP: u32 = 0u32;
const CA_LEFT: u32 = 0u32;
const CA_CENTER: u32 = 1u32;
const CA_RIGHT: u32 = 2u32;
const CA_BOTTOM: u32 = 2u32;
const CONTAINER_EXPANSION_STATIC: u32 = 0u32;
const CONTAINER_EXPANSION_EXPAND: u32 = 1u32;
const CONTAINER_EXPANSION_INHERIT_MAX: u32 = 2u32;
const AS_BEHAVE_ADDREF: u32 = 5u32;
const AS_BEHAVE_RELEASE: u32 = 6u32;
const AS_BEHAVE_FACTORY: u32 = 3u32;
const LINEAR_TWEEN: u32 = 0u32;
const IN_QUAD_TWEEN: u32 = 1u32;
const OUT_QUAD_TWEEN: u32 = 2u32;
const IN_OUT_QUAD_TWEEN: u32 = 3u32;
const OUT_IN_QUAD_TWEEN: u32 = 4u32;
const IN_CUBIC_TWEEN: u32 = 5u32;
const OUT_CUBIC_TWEEN: u32 = 6u32;
const IN_OUT_CUBIC_TWEEN: u32 = 7u32;
const OUT_IN_CUBIC_TWEEN: u32 = 8u32;
const IN_QUART_TWEEN: u32 = 9u32;
const OUT_QUART_TWEEN: u32 = 10u32;
const IN_OUT_QUART_TWEEN: u32 = 11u32;
const OUT_IN_QUART_TWEEN: u32 = 12u32;
const IN_QUINT_TWEEN: u32 = 13u32;
const OUT_QUINT_TWEEN: u32 = 14u32;
const IN_OUT_QUINT_TWEEN: u32 = 15u32;
const OUT_IN_QUINT_TWEEN: u32 = 16u32;
const IN_SINE_TWEEN: u32 = 17u32;
const OUT_SINE_TWEEN: u32 = 18u32;
const IN_OUT_SINE_TWEEN: u32 = 19u32;
const OUT_IN_SINE_TWEEN: u32 = 20u32;
const IN_EXPO_TWEEN: u32 = 21u32;
const OUT_EXPO_TWEEN: u32 = 22u32;
const IN_OUT_EXPO_TWEEN: u32 = 23u32;
const OUT_IN_EXPO_TWEEN: u32 = 24u32;
const IN_CIRC_TWEEN: u32 = 25u32;
const OUT_CIRC_TWEEN: u32 = 26u32;
const IN_OUT_CIRC_TWEEN: u32 = 27u32;
const OUT_IN_CIRC_TWEEN: u32 = 28u32;
const OUT_BOUNCE_TWEEN: u32 = 29u32;
const IN_BOUNCE_TWEEN: u32 = 30u32;
const IN_OUT_BOUNCE_TWEEN: u32 = 31u32;
const OUT_IN_BOUNCE_TWEEN: u32 = 32u32;
const AS_CALL_CDECL_OBJLAST: u32 = 4u32;
const AS_OBJ_NOHANDLE: u32 = 16u32;

// IMUIImageDefaultConstructor
pub(crate) unsafe extern "C" fn imui_image_default_constructor(self_value: Ptr) {
    unsafe {
        {
            let placement = self_value;
            ffi::init_imui_image(placement);
            placement
        };
    }
}

// IMUIImageFileNameConstructor
pub(crate) unsafe extern "C" fn imui_image_file_name_constructor(self_value: Ptr, filename: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            {
                let placement = self_value;
                ffi::init_imui_image_2(
                    placement,
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, filename);
                    }),
                );
                placement
            };
        }
    }
}

// IMUIImageCopyConstructor
pub(crate) unsafe extern "C" fn imui_image_copy_constructor(self_value: Ptr, other: Ptr) {
    unsafe {
        {
            let placement = self_value;
            ffi::init_imui_image_3(placement, other);
            placement
        };
    }
}

// IMUIImageAssign
pub(crate) unsafe extern "C" fn imui_image_assign(self_value: Ptr, other: Ptr) -> Ptr {
    unsafe { ffi::imui_image_assign(self_value, other) }
}

// IMUIImageDestructor
pub(crate) unsafe extern "C" fn imui_image_destructor(self_value: Ptr) {
    unsafe {
        ffi::imui_image_imui_image(self_value);
    }
}

// IMUITextDefaultConstructor
pub(crate) unsafe extern "C" fn imui_text_default_constructor(self_value: Ptr) {
    unsafe {
        {
            let placement = self_value;
            ffi::init_imui_text(placement);
            placement
        };
    }
}

// IMUITextCopyConstructor
pub(crate) unsafe extern "C" fn imui_text_copy_constructor(self_value: Ptr, other: Ptr) {
    unsafe {
        {
            let placement = self_value;
            ffi::init_imui_text_2(placement, other);
            placement
        };
    }
}

// IMUITextAssign
pub(crate) unsafe extern "C" fn imui_text_assign(self_value: Ptr, other: Ptr) -> Ptr {
    unsafe { ffi::imui_text_assign(self_value, other) }
}

// IMUITextDestructor
pub(crate) unsafe extern "C" fn imui_text_destructor(self_value: Ptr) {
    unsafe {
        ffi::imui_text_imui_text(self_value);
    }
}

// AS_GetFloatingContents
pub(crate) unsafe extern "C" fn as_get_floating_contents(element: Ptr) -> Ptr {
    unsafe {
        let ctx: Ptr = ffi::as_get_active_context();
        let engine: Ptr = ffi::as_i_script_context_get_engine(ctx);
        let array_type: Ptr = ffi::as_i_script_engine_get_type_info_by_id(
            engine,
            ffi::as_i_script_engine_get_type_id_by_decl(engine, c_text(c"array<IMElement@>")),
        );
        let array: Ptr = ffi::c_script_array_create(array_type, 0i32 as u32);
        let vals_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let vals = vals_storage.create(|dst| {
            ffi::im_container_get_floating_contents(dst, element);
        });
        ffi::c_script_array_reserve(array, view::elements::<8>(vals).len() as u32);
        {
            let range1: Ptr = vals;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let val: Ptr = view::cursor(begin1);
                    {
                        ffi::c_script_array_insert_last(array, val);
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        array
    }
}

// AS_GetContainers
pub(crate) unsafe extern "C" fn as_get_containers(element: Ptr) -> Ptr {
    unsafe {
        let ctx: Ptr = ffi::as_get_active_context();
        let engine: Ptr = ffi::as_i_script_context_get_engine(ctx);
        let array_type: Ptr = ffi::as_i_script_engine_get_type_info_by_id(
            engine,
            ffi::as_i_script_engine_get_type_id_by_decl(engine, c_text(c"array<IMContainer@>")),
        );
        let array: Ptr = ffi::c_script_array_create(array_type, 0i32 as u32);
        let count: u32 = ffi::im_divider_get_container_count(element);
        ffi::c_script_array_reserve(array, count);
        {
            let mut i: u32 = 0i32 as u32;
            while i < count {
                {
                    let mut container: Ptr = ffi::im_divider_get_container_at(element, i);
                    ffi::im_element_release(container);
                    ffi::c_script_array_insert_last(array, (&raw mut container).cast::<u8>());
                }
                i = i.wrapping_add(1u32);
            }
        }
        array
    }
}

// AS_CreateIMGUI
pub(crate) unsafe extern "C" fn as_create_imgui() -> Ptr {
    unsafe { ffi::new_imgui() }
}

// AttachIMUI
pub(crate) unsafe extern "C" fn attach_imui(ctx: Ptr) {
    unsafe {
        ffi::as_context_register_enum(ctx, c_text(c"UIState"));
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"UIState"),
            c_text(c"kNothing"),
            K_NOTHING as i32,
        );
        ffi::as_context_register_enum_value(ctx, c_text(c"UIState"), c_text(c"kHot"), K_HOT as i32);
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"UIState"),
            c_text(c"kActive"),
            K_ACTIVE as i32,
        );
        ffi::as_context_register_enum(ctx, c_text(c"UIMouseState"));
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"UIMouseState"),
            c_text(c"kMouseUp"),
            K_MOUSE_UP as i32,
        );
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"UIMouseState"),
            c_text(c"kMouseDown"),
            K_MOUSE_DOWN as i32,
        );
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"UIMouseState"),
            c_text(c"kMouseStillUp"),
            K_MOUSE_STILL_UP as i32,
        );
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"UIMouseState"),
            c_text(c"kMouseStillDown"),
            K_MOUSE_STILL_DOWN as i32,
        );
        ffi::as_context_register_enum(ctx, c_text(c"TextFlags"));
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"TextFlags"),
            c_text(c"kTextShadow"),
            K_TEXT_SHADOW as i32,
        );
        ffi::as_context_register_object_type(
            ctx,
            c_text(c"IMUIImage"),
            120u64 as i32,
            ((AS_OBJ_VALUE as i32) | (AS_OBJ_APP_CLASS_CDAK as i32)) as u32,
        );
        HostCall::Method(crate::gui::imui::imui::imui_renderable_set_position as *const ()).method(
            ctx,
            c"IMUIImage",
            c"void setPosition( vec3 newPos )",
            None,
        );
        HostCall::Method(crate::gui::imui::imui::imui_renderable_set_color as *const ()).method(
            ctx,
            c"IMUIImage",
            c"void setColor( vec4 newColor )",
            None,
        );
        HostCall::Method(crate::gui::imui::imui::imui_renderable_set_rotation as *const ()).method(
            ctx,
            c"IMUIImage",
            c"void setRotation( float newRotation )",
            None,
        );
        HostCall::Method(crate::gui::imui::imui::imui_renderable_set_clipping as *const ()).method(
            ctx,
            c"IMUIImage",
            c"void setClipping( vec2 offset, vec2 size )",
            None,
        );
        HostCall::Method(crate::gui::imui::imui::imui_renderable_disable_clipping as *const ())
            .method(ctx, c"IMUIImage", c"void disableClipping()", None);
        // from IMUIImage
        HostCall::ObjectFirst(
            crate::gui::imui::imui_script::imui_image_default_constructor as *const (),
        )
        .behaviour(ctx, c"IMUIImage", AS_BEHAVE_CONSTRUCT, c"void f()", None);
        HostCall::ObjectFirst(
            crate::gui::imui::imui_script::imui_image_file_name_constructor as *const (),
        )
        .behaviour(
            ctx,
            c"IMUIImage",
            AS_BEHAVE_CONSTRUCT,
            c"void f( string filename )",
            None,
        );
        HostCall::ObjectFirst(
            crate::gui::imui::imui_script::imui_image_copy_constructor as *const (),
        )
        .behaviour(
            ctx,
            c"IMUIImage",
            AS_BEHAVE_CONSTRUCT,
            c"void f( const IMUIImage &in other )",
            None,
        );
        HostCall::ObjectFirst(crate::gui::imui::imui_script::imui_image_assign as *const ())
            .method(
                ctx,
                c"IMUIImage",
                c"IMUIImage& opAssign(const IMUIImage &in other)",
                None,
            );
        HostCall::ObjectFirst(crate::gui::imui::imui_script::imui_image_destructor as *const ())
            .behaviour(ctx, c"IMUIImage", AS_BEHAVE_DESTRUCT, c"void f()", None);
        HostCall::Method(crate::gui::imui::imui::imui_image_load_image as *const ()).method(
            ctx,
            c"IMUIImage",
            c"bool loadImage( string filename )",
            None,
        );
        HostCall::Method(crate::gui::imui::imui::imui_image_is_valid as *const ()).method(
            ctx,
            c"IMUIImage",
            c"bool isValid() const",
            None,
        );
        HostCall::Method(crate::gui::imui::imui::imui_image_get_texture_width as *const ()).method(
            ctx,
            c"IMUIImage",
            c"float getTextureWidth() const",
            None,
        );
        HostCall::Method(crate::gui::imui::imui::imui_image_get_texture_height as *const ())
            .method(ctx, c"IMUIImage", c"float getTextureHeight() const", None);
        HostCall::Method(crate::gui::imui::imui::imui_image_set_render_offset as *const ()).method(
            ctx,
            c"IMUIImage",
            c"void setRenderOffset( vec2 offset, vec2 size )",
            None,
        );
        HostCall::Method(crate::gui::imui::imui::imui_image_set_render_size as *const ()).method(
            ctx,
            c"IMUIImage",
            c"void setRenderSize( vec2 size )",
            None,
        );
        ffi::as_context_register_object_type(
            ctx,
            c_text(c"IMUIText"),
            176u64 as i32,
            ((AS_OBJ_VALUE as i32) | (AS_OBJ_APP_CLASS_CDAK as i32)) as u32,
        );
        HostCall::Method(crate::gui::imui::imui::imui_renderable_set_position as *const ()).method(
            ctx,
            c"IMUIText",
            c"void setPosition( vec3 newPos )",
            None,
        );
        HostCall::Method(crate::gui::imui::imui::imui_renderable_set_color as *const ()).method(
            ctx,
            c"IMUIText",
            c"void setColor( vec4 newColor )",
            None,
        );
        HostCall::Method(crate::gui::imui::imui::imui_text_set_rotation as *const ()).method(
            ctx,
            c"IMUIText",
            c"void setRotation( float newRotation )",
            None,
        );
        HostCall::Method(crate::gui::imui::imui::imui_renderable_set_clipping as *const ()).method(
            ctx,
            c"IMUIText",
            c"void setClipping( vec2 offset, vec2 size )",
            None,
        );
        HostCall::Method(crate::gui::imui::imui::imui_renderable_disable_clipping as *const ())
            .method(ctx, c"IMUIText", c"void disableClipping()", None);
        // from IMUIText
        HostCall::ObjectFirst(
            crate::gui::imui::imui_script::imui_text_default_constructor as *const (),
        )
        .behaviour(ctx, c"IMUIText", AS_BEHAVE_CONSTRUCT, c"void f()", None);
        HostCall::ObjectFirst(
            crate::gui::imui::imui_script::imui_text_copy_constructor as *const (),
        )
        .behaviour(
            ctx,
            c"IMUIText",
            AS_BEHAVE_CONSTRUCT,
            c"void f( const IMUIText &in other )",
            None,
        );
        HostCall::ObjectFirst(crate::gui::imui::imui_script::imui_text_assign as *const ()).method(
            ctx,
            c"IMUIText",
            c"IMUIText& opAssign(const IMUIText &in other)",
            None,
        );
        HostCall::ObjectFirst(crate::gui::imui::imui_script::imui_text_destructor as *const ())
            .behaviour(ctx, c"IMUIText", AS_BEHAVE_DESTRUCT, c"void f()", None);
        HostCall::Method(crate::gui::imui::imui::dimensions as *const ()).method(
            ctx,
            c"IMUIText",
            c"vec2 getDimensions() const",
            None,
        );
        HostCall::Method(crate::gui::imui::imui::bounding_box as *const ()).method(
            ctx,
            c"IMUIText",
            c"vec2 getBoundingBoxDimensions() const",
            None,
        );
        HostCall::Method(crate::gui::imui::imui::imui_text_set_text as *const ()).method(
            ctx,
            c"IMUIText",
            c"void setText( const string &in _text )",
            None,
        );
        HostCall::Method(crate::gui::imui::imui::render_flags as *const ()).method(
            ctx,
            c"IMUIText",
            c"void setRenderFlags( int newFlags )",
            None,
        );
        ffi::as_context_register_object_type(
            ctx,
            c_text(c"IMUIContext"),
            0i32,
            ((AS_OBJ_REF as i32) | (AS_OBJ_NOCOUNT as i32)) as u32,
        );
        HostCall::Cdecl(crate::gui::imui::imui_script::as_create_imui_context as *const ())
            .function(ctx, c"int CreateIMUIContext()", None);
        HostCall::Cdecl(crate::gui::imui::imui_script::as_get_imui_context as *const ()).function(
            ctx,
            c"IMUIContext@ GetIMUIContext(int id)",
            None,
        );
        HostCall::Cdecl(crate::gui::imui::imui_script::as_dispose_imui_context as *const ())
            .function(ctx, c"void DisposeIMUIContext(int id)", None);
        HostCall::Method(crate::gui::imui::imui::imui_context_update_controls as *const ()).method(
            ctx,
            c"IMUIContext",
            c"void UpdateControls()",
            None,
        );
        HostCall::Method(crate::gui::imui::imui::imui_context_do_button as *const ()).method(
            ctx,
            c"IMUIContext",
            c"bool DoButton(int, vec2, vec2, UIState &out)",
            None,
        );
        HostCall::Method(crate::gui::imui::imui::imui_context_init as *const ()).method(
            ctx,
            c"IMUIContext",
            c"void Init()",
            None,
        );
        HostCall::Method(crate::gui::imui::imui::imui_context_get_mouse_position as *const ())
            .method(ctx, c"IMUIContext", c"vec2 getMousePosition()", None);
        HostCall::Method(crate::gui::imui::imui::imui_context_get_left_mouse_state as *const ())
            .method(
                ctx,
                c"IMUIContext",
                c"UIMouseState getLeftMouseState()",
                None,
            );
        HostCall::Method(crate::gui::imui::imui::imui_context_queue_image as *const ()).method(
            ctx,
            c"IMUIContext",
            c"void queueImage( IMUIImage &in newImage  )",
            None,
        );
        HostCall::Method(crate::gui::imui::imui::imui_context_queue_text as *const ()).method(
            ctx,
            c"IMUIContext",
            c"void queueText( IMUIText &in newText )",
            None,
        );
        HostCall::Method(crate::gui::imui::imui::imui_context_make_text as *const ()).method(
            ctx,
            c"IMUIContext",
            c"IMUIText makeText( string &in fontName, int size, int fontFlags, int renderFlags = 0 )",
            None,
        );
        HostCall::Method(crate::gui::imui::imui::imui_context_render as *const ()).method(
            ctx,
            c"IMUIContext",
            c"void render()",
            None,
        );
        HostCall::Method(crate::gui::imui::imui::imui_context_clear_text_atlases as *const ())
            .method(ctx, c"IMUIContext", c"void clearTextAtlases()", None);
        ffi::as_context_register_global_property(
            ctx,
            c_text(c"const float UNDEFINEDSIZE"),
            (&raw const crate::gui::imui::UNDEFINED_SIZE).cast_mut().cast(),
        );
        ffi::as_context_register_global_property(
            ctx,
            c_text(c"const int UNDEFINEDSIZEI"),
            (&raw const crate::gui::imui::UNDEFINED_SIZE_I).cast_mut().cast(),
        );
        ffi::as_context_register_enum(ctx, c_text(c"DividerOrientation"));
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"DividerOrientation"),
            c_text(c"DOVertical"),
            DO_VERTICAL as i32,
        );
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"DividerOrientation"),
            c_text(c"DOHorizontal"),
            DO_HORIZONTAL as i32,
        );
        ffi::as_context_register_enum(ctx, c_text(c"ContainerAlignment"));
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"ContainerAlignment"),
            c_text(c"CATop"),
            CA_TOP as i32,
        );
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"ContainerAlignment"),
            c_text(c"CALeft"),
            CA_LEFT as i32,
        );
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"ContainerAlignment"),
            c_text(c"CACenter"),
            CA_CENTER as i32,
        );
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"ContainerAlignment"),
            c_text(c"CARight"),
            CA_RIGHT as i32,
        );
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"ContainerAlignment"),
            c_text(c"CABottom"),
            CA_BOTTOM as i32,
        );
        ffi::as_context_register_enum(ctx, c_text(c"ExpansionPolicy"));
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"ExpansionPolicy"),
            c_text(c"ContainerExpansionStatic"),
            CONTAINER_EXPANSION_STATIC as i32,
        );
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"ExpansionPolicy"),
            c_text(c"ContainerExpansionExpand"),
            CONTAINER_EXPANSION_EXPAND as i32,
        );
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"ExpansionPolicy"),
            c_text(c"ContainerExpansionInheritMax"),
            CONTAINER_EXPANSION_INHERIT_MAX as i32,
        );
        ffi::as_context_register_object_type(ctx, c_text(c"IMMessage"), 0i32, AS_OBJ_REF);
        HostCall::Method(super::message::add_ref as *const ()).behaviour(
            ctx,
            c"IMMessage",
            AS_BEHAVE_ADDREF,
            c"void f()",
            None,
        );
        HostCall::Method(super::message::release_message as *const ()).behaviour(
            ctx,
            c"IMMessage",
            AS_BEHAVE_RELEASE,
            c"void f()",
            None,
        );
        ffi::as_context_register_object_property(
            ctx,
            c_text(c"IMMessage"),
            c_text(c"string name"),
            IM_MESSAGE_NAME as i32,
        );
        HostCall::Cdecl(super::message::create as *const ()).behaviour(
            ctx,
            c"IMMessage",
            AS_BEHAVE_FACTORY,
            c"IMMessage@ f( const string &in name)",
            None,
        );
        HostCall::Cdecl(super::message::make_int as *const ()).behaviour(
            ctx,
            c"IMMessage",
            AS_BEHAVE_FACTORY,
            c"IMMessage@ f( const string &in name, int param )",
            None,
        );
        HostCall::Cdecl(super::message::make_float as *const ()).behaviour(
            ctx,
            c"IMMessage",
            AS_BEHAVE_FACTORY,
            c"IMMessage@ f( const string &in name, float param )",
            None,
        );
        HostCall::Cdecl(super::message::make_string as *const ()).behaviour(
            ctx,
            c"IMMessage",
            AS_BEHAVE_FACTORY,
            c"IMMessage@ f( const string &in name, const string &in param )",
            None,
        );
        HostCall::Method(super::message::num_ints as *const ()).method(
            ctx,
            c"IMMessage",
            c"int numInts()",
            None,
        );
        HostCall::Method(super::message::num_floats as *const ()).method(
            ctx,
            c"IMMessage",
            c"int numFloats()",
            None,
        );
        HostCall::Method(super::message::num_strings as *const ()).method(
            ctx,
            c"IMMessage",
            c"int numStrings()",
            None,
        );
        HostCall::Method(super::message::add_int as *const ()).method(
            ctx,
            c"IMMessage",
            c"void addInt( int param )",
            None,
        );
        HostCall::Method(super::message::add_float as *const ()).method(
            ctx,
            c"IMMessage",
            c"void addFloat( float param )",
            None,
        );
        HostCall::Method(super::message::add_string as *const ()).method(
            ctx,
            c"IMMessage",
            c"void addString( const string &in param )",
            None,
        );
        HostCall::Method(super::message::get_int as *const ()).method(
            ctx,
            c"IMMessage",
            c"int getInt( int index ) ",
            None,
        );
        HostCall::Method(super::message::get_float as *const ()).method(
            ctx,
            c"IMMessage",
            c"float getFloat( int index ) ",
            None,
        );
        HostCall::Method(super::message::get_string as *const ()).method(
            ctx,
            c"IMMessage",
            c"string getString( int index ) ",
            None,
        );
        ffi::as_context_register_object_type(ctx, c_text(c"CItem"), 0i32, AS_OBJ_REF);
        HostCall::Cdecl(super::message::create_controller as *const ()).behaviour(
            ctx,
            c"CItem",
            AS_BEHAVE_FACTORY,
            c"CItem@ f()",
            None,
        );
        HostCall::Method(super::message::controller_add_ref as *const ()).behaviour(
            ctx,
            c"CItem",
            AS_BEHAVE_ADDREF,
            c"void f()",
            None,
        );
        HostCall::Method(super::message::controller_release as *const ()).behaviour(
            ctx,
            c"CItem",
            AS_BEHAVE_RELEASE,
            c"void f()",
            None,
        );
        ffi::as_context_register_object_property(
            ctx,
            c_text(c"CItem"),
            c_text(c"bool execute_on_select"),
            CONTROLLER_ITEM_EXECUTE_ON_SELECT as i32,
        );
        ffi::as_context_register_object_property(
            ctx,
            c_text(c"CItem"),
            c_text(c"bool skip_show_border"),
            CONTROLLER_ITEM_SKIP_SHOW_BORDER as i32,
        );
        HostCall::Method(super::message::set_message as *const ()).method(
            ctx,
            c"CItem",
            c"void setMessage(IMMessage@ message)",
            None,
        );
        HostCall::Method(super::message::set_message_on_select as *const ()).method(
            ctx,
            c"CItem",
            c"void setMessageOnSelect(IMMessage@ message)",
            None,
        );
        HostCall::Method(super::message::set_messages as *const ()).method(
            ctx,
            c"CItem",
            c"void setMessages(IMMessage@ message, IMMessage@ message_on_select, IMMessage@ message_left, IMMessage@ message_right, IMMessage@ message_up, IMMessage@ message_down)",
            None,
        );
        HostCall::Method(super::message::get_message::<0> as *const ()).method(
            ctx,
            c"CItem",
            c"IMMessage@ getMessage()",
            None,
        );
        HostCall::Method(super::message::get_message::<1> as *const ()).method(
            ctx,
            c"CItem",
            c"IMMessage@ getMessageOnSelect()",
            None,
        );
        HostCall::Method(super::message::get_message::<2> as *const ()).method(
            ctx,
            c"CItem",
            c"IMMessage@ getMessageLeft()",
            None,
        );
        HostCall::Method(super::message::get_message::<3> as *const ()).method(
            ctx,
            c"CItem",
            c"IMMessage@ getMessageRight()",
            None,
        );
        HostCall::Method(super::message::get_message::<4> as *const ()).method(
            ctx,
            c"CItem",
            c"IMMessage@ getMessageUp()",
            None,
        );
        HostCall::Method(super::message::get_message::<5> as *const ()).method(
            ctx,
            c"CItem",
            c"IMMessage@ getMessageDown()",
            None,
        );
        HostCall::Method(super::message::is_active as *const ()).method(
            ctx,
            c"CItem",
            c"bool isActive()",
            None,
        );
        ffi::as_context_register_object_type(
            ctx,
            c_text(c"GUIState"),
            0i32,
            ((AS_OBJ_REF as i32) | (AS_OBJ_NOCOUNT as i32)) as u32,
        );
        ffi::as_context_register_object_property(
            ctx,
            c_text(c"GUIState"),
            c_text(c"vec2 mousePosition"),
            GUI_STATE_MOUSE_POSITION as i32,
        );
        ffi::as_context_register_object_property(
            ctx,
            c_text(c"GUIState"),
            c_text(c"UIMouseState leftMouseState"),
            GUI_STATE_LEFT_MOUSE_STATE as i32,
        );
        HostCall::Cdecl(crate::gui::imui::style::hex_color as *const ()).function(
            ctx,
            c"vec4 HexColor(const string &in hex)",
            None,
        );
        ffi::as_context_register_object_type(
            ctx,
            c_text(c"FontSetup"),
            64u64 as i32,
            ((AS_OBJ_VALUE as i32) | (AS_OBJ_APP_CLASS_CDAK as i32)) as u32,
        );
        HostCall::ObjectFirst(crate::gui::imui::style::default_font as *const ()).behaviour(
            ctx,
            c"FontSetup",
            AS_BEHAVE_CONSTRUCT,
            c"void f()",
            None,
        );
        HostCall::ObjectFirst(crate::gui::imui::style::font as *const ()).behaviour(
            ctx,
            c"FontSetup",
            AS_BEHAVE_CONSTRUCT,
            c"void f( const string &in _name, int32 _size, vec4 _color, bool _shadowed = false )",
            None,
        );
        HostCall::ObjectFirst(crate::gui::imui::style::copy_font as *const ()).behaviour(
            ctx,
            c"FontSetup",
            AS_BEHAVE_CONSTRUCT,
            c"void f( const FontSetup &in other )",
            None,
        );
        HostCall::ObjectFirst(crate::gui::imui::style::assign_font as *const ()).method(
            ctx,
            c"FontSetup",
            c"FontSetup& opAssign(const FontSetup &in other)",
            None,
        );
        HostCall::ObjectFirst(crate::text::destroy as *const ()).behaviour(
            ctx,
            c"FontSetup",
            AS_BEHAVE_DESTRUCT,
            c"void f()",
            None,
        );
        ffi::as_context_register_object_property(
            ctx,
            c_text(c"FontSetup"),
            c_text(c"string fontName"),
            FONT_SETUP_FONT_NAME as i32,
        );
        ffi::as_context_register_object_property(
            ctx,
            c_text(c"FontSetup"),
            c_text(c"int size"),
            FONT_SETUP_SIZE as i32,
        );
        ffi::as_context_register_object_property(
            ctx,
            c_text(c"FontSetup"),
            c_text(c"vec4 color"),
            FONT_SETUP_COLOR as i32,
        );
        ffi::as_context_register_object_property(
            ctx,
            c_text(c"FontSetup"),
            c_text(c"float rotation"),
            FONT_SETUP_ROTATION as i32,
        );
        ffi::as_context_register_object_property(
            ctx,
            c_text(c"FontSetup"),
            c_text(c"bool shadowed"),
            FONT_SETUP_SHADOWED as i32,
        );
        ffi::as_context_register_object_type(
            ctx,
            c_text(c"SizePolicy"),
            24u64 as i32,
            ((AS_OBJ_VALUE as i32) | (AS_OBJ_APP_CLASS_CDAK as i32)) as u32,
        );
        HostCall::ObjectFirst(crate::gui::imui::style::default_policy as *const ()).behaviour(
            ctx,
            c"SizePolicy",
            AS_BEHAVE_CONSTRUCT,
            c"void f()",
            None,
        );
        HostCall::ObjectFirst(crate::gui::imui::style::policy as *const ()).behaviour(
            ctx,
            c"SizePolicy",
            AS_BEHAVE_CONSTRUCT,
            c"void f( float _defaultSize )",
            None,
        );
        HostCall::ObjectFirst(crate::gui::imui::style::drop_policy as *const ()).behaviour(
            ctx,
            c"SizePolicy",
            AS_BEHAVE_DESTRUCT,
            c"void f()",
            None,
        );
        HostCall::ObjectFirst(crate::gui::imui::style::copy_policy as *const ()).behaviour(
            ctx,
            c"SizePolicy",
            AS_BEHAVE_CONSTRUCT,
            c"void f( const SizePolicy &in other )",
            None,
        );
        HostCall::ObjectFirst(crate::gui::imui::style::assign_policy as *const ()).method(
            ctx,
            c"SizePolicy",
            c"IMUIText& opAssign(const SizePolicy &in other)",
            None,
        );
        HostCall::Method(crate::gui::imui::im_container::size_policy_expand as *const ()).method(
            ctx,
            c"SizePolicy",
            c"SizePolicy expand( float _maxSize = UNDEFINEDSIZE )",
            None,
        );
        HostCall::Method(crate::gui::imui::im_container::size_policy_inherit_max as *const ())
            .method(ctx, c"SizePolicy", c"SizePolicy inheritMax()", None);
        HostCall::Method(crate::gui::imui::im_container::size_policy_static_max as *const ())
            .method(ctx, c"SizePolicy", c"SizePolicy staticMax()", None);
        HostCall::Method(crate::gui::imui::im_container::size_policy_overflow_clip as *const ())
            .method(
                ctx,
                c"SizePolicy",
                c"SizePolicy overflowClip( bool shouldClip )",
                None,
            );
        ffi::as_context_register_enum(ctx, c_text(c"IMTweenType"));
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"IMTweenType"),
            c_text(c"linearTween"),
            LINEAR_TWEEN as i32,
        );
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"IMTweenType"),
            c_text(c"inQuadTween"),
            IN_QUAD_TWEEN as i32,
        );
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"IMTweenType"),
            c_text(c"outQuadTween"),
            OUT_QUAD_TWEEN as i32,
        );
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"IMTweenType"),
            c_text(c"inOutQuadTween"),
            IN_OUT_QUAD_TWEEN as i32,
        );
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"IMTweenType"),
            c_text(c"outInQuadTween"),
            OUT_IN_QUAD_TWEEN as i32,
        );
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"IMTweenType"),
            c_text(c"inCubicTween"),
            IN_CUBIC_TWEEN as i32,
        );
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"IMTweenType"),
            c_text(c"outCubicTween"),
            OUT_CUBIC_TWEEN as i32,
        );
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"IMTweenType"),
            c_text(c"inOutCubicTween"),
            IN_OUT_CUBIC_TWEEN as i32,
        );
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"IMTweenType"),
            c_text(c"outInCubicTween"),
            OUT_IN_CUBIC_TWEEN as i32,
        );
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"IMTweenType"),
            c_text(c"inQuartTween"),
            IN_QUART_TWEEN as i32,
        );
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"IMTweenType"),
            c_text(c"outQuartTween"),
            OUT_QUART_TWEEN as i32,
        );
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"IMTweenType"),
            c_text(c"inOutQuartTween"),
            IN_OUT_QUART_TWEEN as i32,
        );
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"IMTweenType"),
            c_text(c"outInQuartTween"),
            OUT_IN_QUART_TWEEN as i32,
        );
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"IMTweenType"),
            c_text(c"inQuintTween"),
            IN_QUINT_TWEEN as i32,
        );
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"IMTweenType"),
            c_text(c"outQuintTween"),
            OUT_QUINT_TWEEN as i32,
        );
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"IMTweenType"),
            c_text(c"inOutQuintTween"),
            IN_OUT_QUINT_TWEEN as i32,
        );
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"IMTweenType"),
            c_text(c"outInQuintTween"),
            OUT_IN_QUINT_TWEEN as i32,
        );
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"IMTweenType"),
            c_text(c"inSineTween"),
            IN_SINE_TWEEN as i32,
        );
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"IMTweenType"),
            c_text(c"outSineTween"),
            OUT_SINE_TWEEN as i32,
        );
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"IMTweenType"),
            c_text(c"inOutSineTween"),
            IN_OUT_SINE_TWEEN as i32,
        );
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"IMTweenType"),
            c_text(c"outInSineTween"),
            OUT_IN_SINE_TWEEN as i32,
        );
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"IMTweenType"),
            c_text(c"inExpoTween"),
            IN_EXPO_TWEEN as i32,
        );
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"IMTweenType"),
            c_text(c"outExpoTween"),
            OUT_EXPO_TWEEN as i32,
        );
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"IMTweenType"),
            c_text(c"inOutExpoTween"),
            IN_OUT_EXPO_TWEEN as i32,
        );
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"IMTweenType"),
            c_text(c"outInExpoTween"),
            OUT_IN_EXPO_TWEEN as i32,
        );
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"IMTweenType"),
            c_text(c"inCircTween"),
            IN_CIRC_TWEEN as i32,
        );
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"IMTweenType"),
            c_text(c"outCircTween"),
            OUT_CIRC_TWEEN as i32,
        );
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"IMTweenType"),
            c_text(c"inOutCircTween"),
            IN_OUT_CIRC_TWEEN as i32,
        );
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"IMTweenType"),
            c_text(c"outInCircTween"),
            OUT_IN_CIRC_TWEEN as i32,
        );
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"IMTweenType"),
            c_text(c"outBounceTween"),
            OUT_BOUNCE_TWEEN as i32,
        );
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"IMTweenType"),
            c_text(c"inBounceTween"),
            IN_BOUNCE_TWEEN as i32,
        );
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"IMTweenType"),
            c_text(c"inOutBounceTween"),
            IN_OUT_BOUNCE_TWEEN as i32,
        );
        ffi::as_context_register_enum_value(
            ctx,
            c_text(c"IMTweenType"),
            c_text(c"outInBounceTween"),
            OUT_IN_BOUNCE_TWEEN as i32,
        );
        handles::register_bases(ctx);
        ffi::as_context_register_object_type(ctx, c_text(c"IMFadeIn"), 0i32, AS_OBJ_REF);
        HostCall::Cdecl(crate::gui::imui::factory::fade_in as *const ()).behaviour(
            ctx,
            c"IMFadeIn",
            AS_BEHAVE_FACTORY,
            c"IMFadeIn@ f(uint64 time, IMTweenType _tweener)",
            None,
        );
        handles::derived::<0>(ctx); // IMFadeIn
        ffi::as_context_register_object_type(ctx, c_text(c"IMMoveIn"), 0i32, AS_OBJ_REF);
        HostCall::Cdecl(crate::gui::imui::factory::move_in as *const ()).behaviour(
            ctx,
            c"IMMoveIn",
            AS_BEHAVE_FACTORY,
            c"IMMoveIn@ f(uint64 time, vec2 offset, IMTweenType _tweener)",
            None,
        );
        handles::derived::<1>(ctx); // IMMoveIn
        ffi::as_context_register_object_type(
            ctx,
            c_text(c"IMChangeTextFadeOutIn"),
            0i32,
            AS_OBJ_REF,
        );
        HostCall::Cdecl(crate::gui::imui::factory::change_text_fade_out_in as *const ()).behaviour(
            ctx,
            c"IMChangeTextFadeOutIn",
            AS_BEHAVE_FACTORY,
            c"IMChangeTextFadeOutIn@ f(uint64 time, const string &in _targetText, IMTweenType _tweenerOut, IMTweenType _tweenerIn)",
            None,
        );
        handles::derived::<2>(ctx); // IMChangeTextFadeOutIn
        ffi::as_context_register_object_type(
            ctx,
            c_text(c"IMChangeImageFadeOutIn"),
            0i32,
            AS_OBJ_REF,
        );
        HostCall::Cdecl(crate::gui::imui::factory::change_image_fade_out_in as *const ()).behaviour(
            ctx,
            c"IMChangeImageFadeOutIn",
            AS_BEHAVE_FACTORY,
            c"IMChangeImageFadeOutIn@ f(uint64 time, const string &in _targetImage, IMTweenType _tweenerOut, IMTweenType _tweenerIn)",
            None,
        );
        handles::derived::<3>(ctx); // IMChangeImageFadeOutIn
        ffi::as_context_register_object_type(ctx, c_text(c"IMPulseAlpha"), 0i32, AS_OBJ_REF);
        HostCall::Cdecl(crate::gui::imui::factory::pulse_alpha as *const ()).behaviour(
            ctx,
            c"IMPulseAlpha",
            AS_BEHAVE_FACTORY,
            c"IMPulseAlpha@ f(float lower, float upper, float _speed)",
            None,
        );
        handles::derived::<4>(ctx); // IMPulseAlpha
        ffi::as_context_register_object_type(ctx, c_text(c"IMPulseBorderAlpha"), 0i32, AS_OBJ_REF);
        HostCall::Cdecl(crate::gui::imui::factory::pulse_border_alpha as *const ()).behaviour(
            ctx,
            c"IMPulseBorderAlpha",
            AS_BEHAVE_FACTORY,
            c"IMPulseBorderAlpha@ f(float lower, float upper, float _speed)",
            None,
        );
        handles::derived::<5>(ctx); // IMPulseBorderAlpha
        ffi::as_context_register_object_type(ctx, c_text(c"IMMouseOverScale"), 0i32, AS_OBJ_REF);
        HostCall::Cdecl(crate::gui::imui::factory::mouse_over_scale as *const ()).behaviour(
            ctx,
            c"IMMouseOverScale",
            AS_BEHAVE_FACTORY,
            c"IMMouseOverScale@ f(uint64 time, float offset, IMTweenType _tweener)",
            None,
        );
        handles::derived::<6>(ctx); // IMMouseOverScale
        ffi::as_context_register_object_type(ctx, c_text(c"IMMouseOverMove"), 0i32, AS_OBJ_REF);
        HostCall::Cdecl(crate::gui::imui::factory::mouse_over_move as *const ()).behaviour(
            ctx,
            c"IMMouseOverMove",
            AS_BEHAVE_FACTORY,
            c"IMMouseOverMove@ f(uint64 time, vec2 offset, IMTweenType _tweener)",
            None,
        );
        handles::derived::<7>(ctx); // IMMouseOverMove
        ffi::as_context_register_object_type(
            ctx,
            c_text(c"IMMouseOverShowBorder"),
            0i32,
            AS_OBJ_REF,
        );
        HostCall::Cdecl(crate::gui::imui::factory::mouse_over_show_border as *const ()).behaviour(
            ctx,
            c"IMMouseOverShowBorder",
            AS_BEHAVE_FACTORY,
            c"IMMouseOverShowBorder@ f()",
            None,
        );
        handles::derived::<8>(ctx); // IMMouseOverShowBorder
        ffi::as_context_register_object_type(
            ctx,
            c_text(c"IMMouseOverPulseColor"),
            0i32,
            AS_OBJ_REF,
        );
        HostCall::Cdecl(crate::gui::imui::factory::mouse_over_pulse_color as *const ()).behaviour(
            ctx,
            c"IMMouseOverPulseColor",
            AS_BEHAVE_FACTORY,
            c"IMMouseOverPulseColor@ f(vec4 first, vec4 second, float _speed)",
            None,
        );
        handles::derived::<9>(ctx); // IMMouseOverPulseColor
        ffi::as_context_register_object_type(
            ctx,
            c_text(c"IMMouseOverPulseBorder"),
            0i32,
            AS_OBJ_REF,
        );
        HostCall::Cdecl(crate::gui::imui::factory::mouse_over_pulse_border as *const ()).behaviour(
            ctx,
            c"IMMouseOverPulseBorder",
            AS_BEHAVE_FACTORY,
            c"IMMouseOverPulseBorder@ f(vec4 first, vec4 second, float _speed)",
            None,
        );
        handles::derived::<10>(ctx); // IMMouseOverPulseBorder
        ffi::as_context_register_object_type(
            ctx,
            c_text(c"IMMouseOverPulseBorderAlpha"),
            0i32,
            AS_OBJ_REF,
        );
        HostCall::Cdecl(crate::gui::imui::factory::mouse_over_pulse_border_alpha as *const ())
            .behaviour(
                ctx,
                c"IMMouseOverPulseBorderAlpha",
                AS_BEHAVE_FACTORY,
                c"IMMouseOverPulseBorderAlpha@ f(vec4 first, vec4 second, float _speed)",
                None,
            );
        handles::derived::<11>(ctx); // IMMouseOverPulseBorderAlpha
        ffi::as_context_register_object_type(
            ctx,
            c_text(c"IMFixedMessageOnMouseOver"),
            0i32,
            AS_OBJ_REF,
        );
        HostCall::Cdecl(crate::gui::imui::factory::fixed_message_on_mouse_over as *const ()).behaviour(
            ctx,
            c"IMFixedMessageOnMouseOver",
            AS_BEHAVE_FACTORY,
            c"IMFixedMessageOnMouseOver@ f(IMMessage@ _enterMessage, IMMessage@ _overMessage, IMMessage@ _leaveMessage)",
            None,
        );
        handles::derived::<12>(ctx); // IMFixedMessageOnMouseOver
        ffi::as_context_register_object_type(ctx, c_text(c"IMMouseOverFadeIn"), 0i32, AS_OBJ_REF);
        HostCall::Cdecl(crate::gui::imui::factory::mouse_over_fade_in as *const ()).behaviour(
            ctx,
            c"IMMouseOverFadeIn",
            AS_BEHAVE_FACTORY,
            c"IMMouseOverFadeIn@ f(uint64 time, IMTweenType _tweener, float targetAlpha = 1.0f)",
            None,
        );
        handles::derived::<13>(ctx); // IMMouseOverFadeIn
        ffi::as_context_register_object_type(ctx, c_text(c"IMMouseOverSound"), 0i32, AS_OBJ_REF);
        HostCall::Cdecl(crate::gui::imui::factory::mouse_over_sound as *const ()).behaviour(
            ctx,
            c"IMMouseOverSound",
            AS_BEHAVE_FACTORY,
            c"IMMouseOverSound@ f(const string &in audioFile)",
            None,
        );
        handles::derived::<14>(ctx); // IMMouseOverSound
        ffi::as_context_register_object_type(
            ctx,
            c_text(c"IMFixedMessageOnClick"),
            0i32,
            AS_OBJ_REF,
        );
        HostCall::Cdecl(crate::gui::imui::factory::fixed_message_on_click as *const ()).behaviour(
            ctx,
            c"IMFixedMessageOnClick",
            AS_BEHAVE_FACTORY,
            c"IMFixedMessageOnClick@ f(IMMessage@ _enterMessage, IMMessage@ _overMessage, IMMessage@ _leaveMessage)",
            None,
        );
        HostCall::Cdecl(crate::gui::imui::factory::fixed_message_on_click as *const ()).behaviour(
            ctx,
            c"IMFixedMessageOnClick",
            AS_BEHAVE_FACTORY,
            c"IMFixedMessageOnClick@ f(const string &in messageName)",
            None,
        );
        HostCall::Cdecl(crate::gui::imui::factory::fixed_message_on_click_int as *const ())
            .behaviour(
                ctx,
                c"IMFixedMessageOnClick",
                AS_BEHAVE_FACTORY,
                c"IMFixedMessageOnClick@ f(const string &in messageName, int param)",
                None,
            );
        HostCall::Cdecl(crate::gui::imui::factory::fixed_message_on_click_string as *const ())
            .behaviour(
                ctx,
                c"IMFixedMessageOnClick",
                AS_BEHAVE_FACTORY,
                c"IMFixedMessageOnClick@ f(const string &in messageName, const string &in param)",
                None,
            );
        HostCall::Cdecl(crate::gui::imui::factory::fixed_message_on_click_float as *const ())
            .behaviour(
                ctx,
                c"IMFixedMessageOnClick",
                AS_BEHAVE_FACTORY,
                c"IMFixedMessageOnClick@ f(const string &in messageName, float param)",
                None,
            );
        HostCall::Cdecl(crate::gui::imui::factory::fixed_message_on_click_message as *const ())
            .behaviour(
                ctx,
                c"IMFixedMessageOnClick",
                AS_BEHAVE_FACTORY,
                c"IMFixedMessageOnClick@ f(IMMessage@ message)",
                None,
            );
        handles::derived::<15>(ctx); // IMFixedMessageOnClick
        ffi::as_context_register_object_type(ctx, c_text(c"IMSoundOnClick"), 0i32, AS_OBJ_REF);
        HostCall::Cdecl(crate::gui::imui::factory::sound_on_click as *const ()).behaviour(
            ctx,
            c"IMSoundOnClick",
            AS_BEHAVE_FACTORY,
            c"IMSoundOnClick@ f(const string &in audioFile)",
            None,
        );
        handles::derived::<16>(ctx); // IMSoundOnClick
        ffi::as_context_register_funcdef(ctx, c_text(c"void OnClickCallback()"));
        ffi::as_context_register_object_type(ctx, c_text(c"IMFuncOnClick"), 0i32, AS_OBJ_REF);
        HostCall::Cdecl(crate::gui::imui::factory::func_on_click as *const ()).behaviour(
            ctx,
            c"IMFuncOnClick",
            AS_BEHAVE_FACTORY,
            c"IMFuncOnClick@ f(OnClickCallback@ func)",
            None,
        );
        handles::derived::<17>(ctx); // IMFuncOnClick
        elements::element(ctx);
        elements::spacer(ctx);
        HostCall::Cdecl(crate::gui::imui::factory::spacer_static as *const ()).behaviour(
            ctx,
            c"IMSpacer",
            AS_BEHAVE_FACTORY,
            c"IMSpacer@ f( DividerOrientation _orientation, float size)",
            None,
        );
        HostCall::Cdecl(crate::gui::imui::factory::spacer_dynamic as *const ()).behaviour(
            ctx,
            c"IMSpacer",
            AS_BEHAVE_FACTORY,
            c"IMSpacer@ f(DividerOrientation _orientation )",
            None,
        );
        elements::container(ctx);
        HostCall::Cdecl(crate::gui::imui::factory::container_named as *const ()).behaviour(
            ctx,
            c"IMContainer",
            AS_BEHAVE_FACTORY,
            c"IMContainer@ f(const string &in name, SizePolicy sizeX = SizePolicy(), SizePolicy sizeY  = SizePolicy())",
            None,
        );
        HostCall::Cdecl(crate::gui::imui::factory::container_unnamed as *const ()).behaviour(
            ctx,
            c"IMContainer",
            AS_BEHAVE_FACTORY,
            c"IMContainer@ f( SizePolicy sizeX = SizePolicy(), SizePolicy sizeY  = SizePolicy())",
            None,
        );
        HostCall::Method(crate::gui::imui::im_container::im_container_set_size_policy as *const ())
            .method(
                ctx,
                c"IMContainer",
                c"void setSizePolicy( SizePolicy sizeX, SizePolicy sizeY )",
                None,
            );
        HostCall::Method(crate::gui::imui::im_container::im_container_clear as *const ()).method(
            ctx,
            c"IMContainer",
            c"void clear()",
            None,
        );
        HostCall::Method(crate::gui::imui::im_container::im_container_add_floating_element as *const ()).method(
            ctx,
            c"IMContainer",
            c"void addFloatingElement( IMElement@ element, const string &in name, vec2 position, int z = -1 )",
            None,
        );
        HostCall::Method(crate::gui::imui::im_container::im_container_set_element as *const ())
            .method(
                ctx,
                c"IMContainer",
                c"void setElement( IMElement@ element )",
                None,
            );
        HostCall::Method(crate::gui::imui::im_container::im_container_set_alignment as *const ())
            .method(
            ctx,
            c"IMContainer",
            c"void setAlignment( ContainerAlignment xAlignment, ContainerAlignment yAlignment )",
            None,
        );
        HostCall::Method(crate::gui::imui::im_container::im_container_remove_element as *const ())
            .method(
                ctx,
                c"IMContainer",
                c"IMElement@ removeElement( const string &in name )",
                None,
            );
        HostCall::Method(crate::gui::imui::im_container::im_container_move_element as *const ())
            .method(
                ctx,
                c"IMContainer",
                c"void moveElement( const string &in name, vec2 newPos )",
                None,
            );
        HostCall::Method(
            crate::gui::imui::im_container::im_container_move_element_relative as *const (),
        )
        .method(
            ctx,
            c"IMContainer",
            c"void moveElementRelative( const string &in name, vec2 posChange )",
            None,
        );
        HostCall::Method(
            crate::gui::imui::im_container::im_container_get_element_position as *const (),
        )
        .method(
            ctx,
            c"IMContainer",
            c"vec2 getElementPosition( const string &in name )",
            None,
        );
        HostCall::Method(
            crate::gui::imui::im_container::im_container_set_background_image as *const (),
        )
        .method(
            ctx,
            c"IMContainer",
            c"void setBackgroundImage( const string &in fileName, vec4 color )",
            None,
        );
        HostCall::Method(elements::contents as *const ()).method(
            ctx,
            c"IMContainer",
            c"IMElement@ getContents( )",
            None,
        );
        HostCall::ObjectFirst(crate::gui::imui::imui_script::as_get_floating_contents as *const ())
            .method(
                ctx,
                c"IMContainer",
                c"array<IMElement@>@ getFloatingContents( )",
                None,
            );
        elements::divider(ctx);
        HostCall::Cdecl(crate::gui::imui::factory::divider_named as *const ()).behaviour(
            ctx,
            c"IMDivider",
            AS_BEHAVE_FACTORY,
            c"IMDivider@ f(const string &in name, DividerOrientation _orientation = DOVertical)",
            None,
        );
        HostCall::Cdecl(crate::gui::imui::factory::divider_unnamed as *const ()).behaviour(
            ctx,
            c"IMDivider",
            AS_BEHAVE_FACTORY,
            c"IMDivider@ f( DividerOrientation _orientation = DOVertical)",
            None,
        );
        HostCall::Method(crate::gui::imui::im_divider::im_divider_set_alignment as *const ()).method(
            ctx,
            c"IMDivider",
            c"void setAlignment( ContainerAlignment xAlignment, ContainerAlignment yAlignment, bool reposition = true )",
            None,
        );
        HostCall::Method(crate::gui::imui::im_divider::im_divider_clear as *const ()).method(
            ctx,
            c"IMDivider",
            c"void clear()",
            None,
        );
        HostCall::Method(crate::gui::imui::im_divider::im_divider_append_spacer as *const ())
            .method(
                ctx,
                c"IMDivider",
                c"IMSpacer@ appendSpacer( float _size )",
                None,
            );
        HostCall::Method(
            crate::gui::imui::im_divider::im_divider_append_dynamic_spacer as *const (),
        )
        .method(ctx, c"IMDivider", c"IMSpacer@ appendDynamicSpacer()", None);
        HostCall::Method(crate::gui::imui::im_divider::im_divider_get_container_count as *const ())
            .method(ctx, c"IMDivider", c"uint getContainerCount()", None);
        HostCall::Method(crate::gui::imui::im_divider::im_divider_get_container_at as *const ())
            .method(
                ctx,
                c"IMDivider",
                c"IMContainer@ getContainerAt( uint i )",
                None,
            );
        HostCall::Method(crate::gui::imui::im_divider::im_divider_get_container_of as *const ())
            .method(
                ctx,
                c"IMDivider",
                c"IMContainer@ getContainerOf( const string &in _name )",
                None,
            );
        HostCall::ObjectFirst(crate::gui::imui::imui_script::as_get_containers as *const ())
            .method(
                ctx,
                c"IMDivider",
                c"array<IMContainer@>@ getContainers()",
                None,
            );
        HostCall::Method(crate::gui::imui::im_divider::im_divider_append as *const ()).method(
            ctx,
            c"IMDivider",
            c"IMContainer@ append( IMElement@ newElement, float containerSize = UNDEFINEDSIZE )",
            None,
        );
        HostCall::Method(crate::gui::imui::im_divider::orientation as *const ()).method(
            ctx,
            c"IMDivider",
            c"DividerOrientation getOrientation()",
            None,
        );
        elements::text_selection_list(ctx);
        HostCall::Cdecl(crate::gui::imui::factory::text_selection_list as *const ()).behaviour(
            ctx,
            c"IMTextSelectionList",
            AS_BEHAVE_FACTORY,
            c"IMTextSelectionList@ f(const string &in _name, FontSetup _fontSetup, float _betweenSpace, IMMouseOverBehavior@ _mouseOver = null )",
            None,
        );
        HostCall::Method(
            crate::gui::imui::im_selection_list::im_text_selection_list_set_alignment as *const (),
        )
        .method(
            ctx,
            c"IMTextSelectionList",
            c"void setAlignment( ContainerAlignment xAlignment, ContainerAlignment yAlignment )",
            None,
        );
        HostCall::Method(
            crate::gui::imui::im_selection_list::im_text_selection_list_set_item_update_behaviour
                as *const (),
        )
        .method(
            ctx,
            c"IMTextSelectionList",
            c"void setItemUpdateBehaviour( IMUpdateBehavior@ behavior )",
            None,
        );
        HostCall::Method(crate::gui::imui::im_selection_list::im_text_selection_list_add_entry as *const ()).method(
            ctx,
            c"IMTextSelectionList",
            c"void addEntry( const string &in name, const string &in text, const string &in message )",
            None,
        );
        HostCall::Method(crate::gui::imui::im_selection_list::im_text_selection_list_add_entry_param as *const ()).method(
            ctx,
            c"IMTextSelectionList",
            c"void addEntry( const string &in name, const string &in text, const string &in message, const string &in param )",
            None,
        );
        elements::image(ctx);
        HostCall::Cdecl(crate::gui::imui::factory::image as *const ()).behaviour(
            ctx,
            c"IMImage",
            AS_BEHAVE_FACTORY,
            c"IMImage@ f(const string &in name, DividerOrientation _orientation = DOVertical)",
            None,
        );
        HostCall::Method(crate::gui::imui::im_image::im_image_set_skip_aspect_fitting as *const ())
            .method(
                ctx,
                c"IMImage",
                c"void setSkipAspectFitting(bool val)",
                None,
            );
        HostCall::Method(crate::gui::imui::im_image::im_image_set_center as *const ()).method(
            ctx,
            c"IMImage",
            c"void setCenter(bool val)",
            None,
        );
        HostCall::Method(crate::gui::imui::im_image::im_image_set_image_file as *const ()).method(
            ctx,
            c"IMImage",
            c"void setImageFile( const string &in _fileName )",
            None,
        );
        HostCall::Method(crate::gui::imui::im_image::im_image_scale_to_size_x as *const ()).method(
            ctx,
            c"IMImage",
            c"void scaleToSizeX( float newSize )",
            None,
        );
        HostCall::Method(crate::gui::imui::im_image::im_image_scale_to_size_y as *const ()).method(
            ctx,
            c"IMImage",
            c"void scaleToSizeY( float newSize )",
            None,
        );
        HostCall::Method(crate::gui::imui::im_image::im_image_set_rotation as *const ()).method(
            ctx,
            c"IMImage",
            c"void setRotation( float _rotation )",
            None,
        );
        HostCall::Method(crate::gui::imui::im_image::im_image_get_rotation as *const ()).method(
            ctx,
            c"IMImage",
            c"float getRotation()",
            None,
        );
        HostCall::Method(crate::gui::imui::im_image::im_image_set_image_offset as *const ())
            .method(
                ctx,
                c"IMImage",
                c"void setImageOffset( vec2 offset, vec2 size )",
                None,
            );
        elements::text(ctx);
        HostCall::Cdecl(crate::gui::imui::factory::text_named as *const ()).behaviour(
            ctx,
            c"IMText",
            AS_BEHAVE_FACTORY,
            c"IMText@ f(const string &in name)",
            None,
        );
        HostCall::Cdecl(crate::gui::imui::factory::text_unnamed as *const ()).behaviour(
            ctx,
            c"IMText",
            AS_BEHAVE_FACTORY,
            c"IMText@ f(const string &in _text, const string &in _fontName, int _fontSize, vec4 _color = vec4(1.0f))",
            None,
        );
        HostCall::Cdecl(crate::gui::imui::factory::text_fontsetup as *const ()).behaviour(
            ctx,
            c"IMText",
            AS_BEHAVE_FACTORY,
            c"IMText@ f(const string &in _text, FontSetup _fontSetup)",
            None,
        );
        HostCall::Method(crate::gui::imui::im_text::im_text_set_font as *const ()).method(
            ctx,
            c"IMText",
            c"void setFont( FontSetup _fontSetup )",
            None,
        );
        HostCall::Method(crate::gui::imui::im_text::im_text_set_font_by_name as *const ()).method(
            ctx,
            c"IMText",
            c"void setFontByName( const string &in _fontName, int _fontSize )",
            None,
        );
        HostCall::Method(crate::gui::imui::im_text::im_text_set_text as *const ()).method(
            ctx,
            c"IMText",
            c"void setText( const string &in _text )",
            None,
        );
        HostCall::Method(crate::gui::imui::im_text::im_text_get_text as *const ()).method(
            ctx,
            c"IMText",
            c"string getText()",
            None,
        );
        HostCall::Method(crate::gui::imui::im_text::im_text_set_shadowed as *const ()).method(
            ctx,
            c"IMText",
            c"void setShadowed( bool shouldShadow = true )",
            None,
        );
        HostCall::Method(crate::gui::imui::im_text::im_text_set_rotation as *const ()).method(
            ctx,
            c"IMText",
            c"void setRotation( float _rotation )",
            None,
        );
        HostCall::Method(crate::gui::imui::im_text::im_text_get_rotation as *const ()).method(
            ctx,
            c"IMText",
            c"float getRotation()",
            None,
        );
        HostCall::Method(crate::gui::imui::im_text::im_text_update_engine_text_object as *const ())
            .method(ctx, c"IMText", c"void updateEngineTextObject()", None);
        ffi::as_context_register_object_type(
            ctx,
            c_text(c"ScreenMetrics"),
            0i32,
            ((AS_OBJ_REF as i32) | (AS_OBJ_NOHANDLE as i32)) as u32,
        );
        ffi::as_context_register_object_property(
            ctx,
            c_text(c"ScreenMetrics"),
            c_text(c"vec2 GUISpace"),
            SCREEN_METRICS_GUI_SPACE as i32,
        );
        ffi::as_context_register_object_property(
            ctx,
            c_text(c"ScreenMetrics"),
            c_text(c"vec2 screenSize"),
            SCREEN_METRICS_SCREEN_SIZE as i32,
        );
        ffi::as_context_register_object_property(
            ctx,
            c_text(c"ScreenMetrics"),
            c_text(c"float GUItoScreenXScale"),
            SCREEN_METRICS_GU_ITO_SCREEN_X_SCALE as i32,
        );
        ffi::as_context_register_object_property(
            ctx,
            c_text(c"ScreenMetrics"),
            c_text(c"float GUItoScreenYScale"),
            SCREEN_METRICS_GU_ITO_SCREEN_Y_SCALE as i32,
        );
        HostCall::Method(crate::gui::imui::im_support::screen_metrics_get_metrics as *const ())
            .method(ctx, c"ScreenMetrics", c"vec2 getMetrics()", None);
        HostCall::Method(crate::gui::imui::im_support::screen_metrics_check_metrics as *const ())
            .method(
                ctx,
                c"ScreenMetrics",
                c"bool checkMetrics( vec2 &in metrics )",
                None,
            );
        HostCall::Method(crate::gui::imui::im_support::screen_metrics_compute_factors as *const ())
            .method(ctx, c"ScreenMetrics", c"void computeFactors()", None);
        HostCall::Method(crate::gui::imui::im_support::screen_metrics_gui_to_screen as *const ())
            .method(
                ctx,
                c"ScreenMetrics",
                c"vec2 GUIToScreen( const vec2 pos )",
                None,
            );
        HostCall::Method(
            crate::gui::imui::im_support::screen_metrics_get_screen_width as *const (),
        )
        .method(ctx, c"ScreenMetrics", c"float getScreenWidth()", None);
        HostCall::Method(
            crate::gui::imui::im_support::screen_metrics_get_screen_height as *const (),
        )
        .method(ctx, c"ScreenMetrics", c"float getScreenHeight()", None);
        ffi::as_context_register_global_property(
            ctx,
            c_text(c"ScreenMetrics screenMetrics"),
            ffi::global_screen_metrics(),
        );
        ffi::as_context_register_object_type(ctx, c_text(c"IMGUI"), 0i32, AS_OBJ_REF);
        HostCall::Method(crate::gui::imui::imgui::imgui_add_ref as *const ()).behaviour(
            ctx,
            c"IMGUI",
            AS_BEHAVE_ADDREF,
            c"void f()",
            None,
        );
        HostCall::Method(crate::gui::imui::imgui::imgui_release as *const ()).behaviour(
            ctx,
            c"IMGUI",
            AS_BEHAVE_RELEASE,
            c"void f()",
            None,
        );
        ffi::as_context_register_object_property(
            ctx,
            c_text(c"IMGUI"),
            c_text(c"GUIState guistate"),
            IMGUI_GUISTATE as i32,
        );
        ffi::as_context_register_object_property(
            ctx,
            c_text(c"IMGUI"),
            c_text(c"int menuInputPlayer"),
            IMGUI_MENU_INPUT_PLAYER as i32,
        );
        HostCall::Method(crate::gui::imui::imgui::imgui_set_background_layers as *const ()).method(
            ctx,
            c"IMGUI",
            c"void setBackgroundLayers( uint numLayers )",
            None,
        );
        HostCall::Method(crate::gui::imui::imgui::imgui_set_foreground_layers as *const ()).method(
            ctx,
            c"IMGUI",
            c"void setForegroundLayers( uint numLayers )",
            None,
        );
        HostCall::Method(crate::gui::imui::imgui::imgui_set_header_height as *const ()).method(
            ctx,
            c"IMGUI",
            c"void setHeaderHeight( float _headerSize )",
            None,
        );
        HostCall::Method(crate::gui::imui::imgui::imgui_set_footer_height as *const ()).method(
            ctx,
            c"IMGUI",
            c"void setFooterHeight( float _footerSize )",
            None,
        );
        HostCall::Method(crate::gui::imui::imgui::imgui_set_header_panels as *const ()).method(
            ctx,
            c"IMGUI",
            c"void setHeaderPanels( float first = 0, float second = 0, float third = 0 )",
            None,
        );
        HostCall::Method(crate::gui::imui::imgui::imgui_set_main_panels as *const ()).method(
            ctx,
            c"IMGUI",
            c"void setMainPanels( float first = 0, float second = 0, float third = 0 )",
            None,
        );
        HostCall::Method(crate::gui::imui::imgui::imgui_set_footer_panels as *const ()).method(
            ctx,
            c"IMGUI",
            c"void setFooterPanels( float first = 0, float second = 0, float third = 0 )",
            None,
        );
        HostCall::Method(crate::gui::imui::imgui::imgui_setup as *const ()).method(
            ctx,
            c"IMGUI",
            c"void setup()",
            None,
        );
        HostCall::Method(crate::gui::imui::imgui::imgui_clear as *const ()).method(
            ctx,
            c"IMGUI",
            c"void clear()",
            None,
        );
        HostCall::Method(crate::gui::imui::imgui::imgui_set_guides as *const ()).method(
            ctx,
            c"IMGUI",
            c"void setGuides( bool setting )",
            None,
        );
        HostCall::Method(crate::gui::imui::imgui::imgui_report_error as *const ()).method(
            ctx,
            c"IMGUI",
            c"void reportError( const string &in newError )",
            None,
        );
        HostCall::Method(crate::gui::imui::imgui::imgui_receive_message as *const ()).method(
            ctx,
            c"IMGUI",
            c"void receiveMessage( IMMessage@ message )",
            None,
        );
        HostCall::Method(crate::gui::imui::imgui::imgui_get_message_queue_size as *const ())
            .method(ctx, c"IMGUI", c"uint getMessageQueueSize()", None);
        HostCall::Method(crate::gui::imui::imgui::imgui_get_next_message as *const ()).method(
            ctx,
            c"IMGUI",
            c"IMMessage@ getNextMessage()",
            None,
        );
        {
            let tmp_310 = std::pin::pin!(Storage::<40>::new(None));
            ffi::as_context_register_object_method(
                ctx,
                c_text(c"IMGUI"),
                c_text(c"IMContainer@ getMain( uint panel = 0 )"),
                tmp_310.create(|dst| {
                    crate::scripting::angelscript::callable::bound(
                        dst,
                        elements::panel::<{ elements::MAIN }> as *const () as Ptr,
                    );
                }),
                AS_CALL_THISCALL,
            );
        }
        {
            let tmp_311 = std::pin::pin!(Storage::<40>::new(None));
            ffi::as_context_register_object_method(
                ctx,
                c_text(c"IMGUI"),
                c_text(c"IMContainer@ getFooter( uint panel = 0 )"),
                tmp_311.create(|dst| {
                    crate::scripting::angelscript::callable::bound(
                        dst,
                        elements::panel::<{ elements::FOOTER }> as *const () as Ptr,
                    );
                }),
                AS_CALL_THISCALL,
            );
        }
        {
            let tmp_312 = std::pin::pin!(Storage::<40>::new(None));
            ffi::as_context_register_object_method(
                ctx,
                c_text(c"IMGUI"),
                c_text(c"IMContainer@ getHeader( uint panel = 0 )"),
                tmp_312.create(|dst| {
                    crate::scripting::angelscript::callable::bound(
                        dst,
                        elements::panel::<{ elements::HEADER }> as *const () as Ptr,
                    );
                }),
                AS_CALL_THISCALL,
            );
        }
        HostCall::Method(crate::gui::imui::imgui::imgui_get_background_layer as *const ()).method(
            ctx,
            c"IMGUI",
            c"IMContainer@ getBackgroundLayer( uint layerNum = 0 )",
            None,
        );
        HostCall::Method(crate::gui::imui::imgui::imgui_get_foreground_layer as *const ()).method(
            ctx,
            c"IMGUI",
            c"IMContainer@ getForegroundLayer( uint layerNum = 0 )",
            None,
        );
        HostCall::Method(crate::gui::imui::imgui::imgui_on_relayout as *const ()).method(
            ctx,
            c"IMGUI",
            c"void onRelayout()",
            None,
        );
        HostCall::Method(crate::gui::imui::imgui::imgui_update as *const ()).method(
            ctx,
            c"IMGUI",
            c"void update()",
            None,
        );
        HostCall::Method(crate::gui::imui::imgui::imgui_do_screen_resize as *const ()).method(
            ctx,
            c"IMGUI",
            c"void doScreenResize()",
            None,
        );
        HostCall::Method(crate::gui::imui::imgui::imgui_render as *const ()).method(
            ctx,
            c"IMGUI",
            c"void render()",
            None,
        );
        HostCall::Method(crate::gui::imui::imgui::imgui_find_element as *const ()).method(
            ctx,
            c"IMGUI",
            c"IMElement@ findElement( const string &in elementName )",
            None,
        );
        HostCall::Method(crate::gui::imui::imgui::imgui_get_unique_name as *const ()).method(
            ctx,
            c"IMGUI",
            c"string getUniqueName( const string &in type = \x22Unkowntype\x22)",
            None,
        );
        HostCall::Method(crate::gui::imui::imgui::imgui_draw_box as *const ()).method(
            ctx,
            c"IMGUI",
            c"void drawBox( vec2 boxPos, vec2 boxSize, vec4 boxColor, int zOrder, bool shouldClip = false, vec2 currentClipPos = vec2(UNDEFINEDSIZE, UNDEFINEDSIZE), vec2 currentClipSize = vec2(UNDEFINEDSIZE, UNDEFINEDSIZE) )",
            None,
        );
        HostCall::Cdecl(crate::gui::imui::imui_script::as_create_imgui as *const ()).function(
            ctx,
            c"IMGUI@ CreateIMGUI()",
            None,
        );
        ffi::as_context_docs_close_brace(ctx);
    }
}
