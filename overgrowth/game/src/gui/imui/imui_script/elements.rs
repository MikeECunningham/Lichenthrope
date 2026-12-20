//! AngelScript interface shared by the menu widget hierarchy.
//! Port of GUI/IMUI/imui_script.cpp. Copyright 2022 Wolfire Games LLC.
//! SPDX-License-Identifier: Apache-2.0
use super::*;
use crate::gui::imui::im_element::im_element_add_ref;
use crate::scripting::angelscript::{ascontext, callable};
use std::ffi::CStr;

// Each supported widget inherits the primary IMElement base. The order of
// registration is part of the script API. Keep each signature next to its
// address point in the SDK vtable, including gaps for unexposed methods.
// Direct methods receive an IMElement pointer without any base adjustment.
use crate::gui::imui::im_element as element;
enum Target {
    Slot(usize),
    Direct(*const ()),
}

const METHODS: &[(&CStr, Target)] = &[
    (c"string getElementTypeName()", Target::Slot(2)),
    (c"void setColor( vec4 _color )", Target::Slot(4)),
    (c"vec4 getColor()", Target::Slot(5)),
    (c"vec4 getBaseColor()", Target::Slot(6)),
    (c"void setEffectColor( vec4 _color )", Target::Slot(7)),
    (c"vec4 getEffectColor()", Target::Slot(8)),
    (c"void clearColorEffect()", Target::Slot(9)),
    (c"void setR( float value )", Target::Slot(10)),
    (c"float getR()", Target::Slot(11)),
    (c"void setG( float value )", Target::Slot(12)),
    (c"float getG()", Target::Slot(13)),
    (c"void setB( float value )", Target::Slot(14)),
    (c"float getB()", Target::Slot(15)),
    (c"void setAlpha( float value )", Target::Slot(16)),
    (c"float getAlpha()", Target::Slot(17)),
    (c"void setEffectR( float value )", Target::Slot(18)),
    (c"float getEffectR()", Target::Slot(19)),
    (c"void clearEffectR()", Target::Slot(20)),
    (c"void setEffectG( float value )", Target::Slot(21)),
    (c"float getEffectG()", Target::Slot(22)),
    (c"void clearEffectG()", Target::Slot(23)),
    (c"void setEffectB( float value )", Target::Slot(24)),
    (c"float getEffectB()", Target::Slot(25)),
    (c"void clearEffectB()", Target::Slot(26)),
    (c"void setEffectAlpha( float value )", Target::Slot(27)),
    (c"float getEffectAlpha()", Target::Slot(28)),
    (c"void clearEffectAlpha()", Target::Slot(29)),
    (c"void showBorder( bool _border = true )", Target::Slot(30)),
    (c"void setBorderSize( float _borderSize )", Target::Slot(31)),
    (c"void setBorderColor( vec4 _color )", Target::Slot(32)),
    (c"vec4 getBorderColor()", Target::Slot(33)),
    (c"void setBorderR( float value )", Target::Slot(34)),
    (c"float getBorderR()", Target::Slot(35)),
    (c"void setBorderG( float value )", Target::Slot(36)),
    (c"float getBorderG()", Target::Slot(37)),
    (c"void setBorderB( float value )", Target::Slot(38)),
    (c"float getBorderB()", Target::Slot(39)),
    (c"void setBorderAlpha( float value )", Target::Slot(40)),
    (c"float getBorderAlpha()", Target::Slot(41)),
    (c"void setZOrdering( int z )", Target::Slot(42)),
    (c"int getZOrdering()", Target::Slot(43)),
    (c"void renderAbove( IMElement@ element )", Target::Slot(44)),
    (c"void renderBelow( IMElement@ element )", Target::Slot(45)),
    (c"void setVisible( bool _show )", Target::Slot(46)),
    (c"void setClip( bool _clip )", Target::Slot(47)),
    (c"vec2 getScreenPosition()", Target::Slot(49)),
    (c"void addUpdateBehavior( IMUpdateBehavior@ behavior, const string &in behaviorName )", Target::Slot(51)),
    (c"bool removeUpdateBehavior( const string &in behaviorName )", Target::Slot(52)),
    (c"bool hasUpdateBehavior(const string &in behaviorName)", Target::Slot(53)),
    (c"void clearUpdateBehaviors()", Target::Slot(54)),
    (c"void addMouseOverBehavior( IMMouseOverBehavior@ behavior, const string &in behaviorName )", Target::Slot(55)),
    (c"bool removeMouseOverBehavior( const string &in behaviorName )", Target::Slot(56)),
    (c"void clearMouseOverBehaviors()", Target::Slot(57)),
    (c"void addLeftMouseClickBehavior( IMMouseClickBehavior@ behavior, const string &in behaviorName )", Target::Slot(58)),
    (c"bool removeLeftMouseClickBehavior( const string &in behaviorName )", Target::Slot(59)),
    (c"void clearLeftMouseClickBehaviors()", Target::Slot(60)),
    (c"void sendMouseDownToChildren( bool send = true )", Target::Direct(element::send_mouse_down_to_children as *const ())),
    (c"void sendMouseOverToChildren( bool send = true )", Target::Direct(element::send_mouse_over_to_children as *const ())),
    (c"void setPauseBehaviors( bool pause )", Target::Slot(92)),
    (c"bool isMouseOver()", Target::Direct(element::im_element_is_mouse_over as *const ())),
    (c"void setName( const string &in _name )", Target::Slot(66)),
    (c"string getName()", Target::Slot(67)),
    (c"void setPadding( float U, float D, float L, float R)", Target::Slot(68)),
    (c"void setPaddingU( float paddingSize )", Target::Slot(69)),
    (c"void setPaddingD( float paddingSize )", Target::Slot(70)),
    (c"void setPaddingL( float paddingSize )", Target::Slot(71)),
    (c"void setPaddingR( float paddingSize )", Target::Slot(72)),
    (c"void setDisplacement( vec2 newDisplacement = vec2(0,0) )", Target::Slot(73)),
    (c"void setDisplacementX( float newDisplacement = 0 )", Target::Slot(74)),
    (c"void setDisplacementY( float newDisplacement = 0 )", Target::Slot(75)),
    (c"vec2 getDisplacement( vec2 newDisplacement = vec2(0,0) )", Target::Slot(76)),
    (c"float getDisplacementX()", Target::Slot(77)),
    (c"float getDisplacementY()", Target::Slot(78)),
    (c"void setDefaultSize( vec2 newDefault )", Target::Slot(79)),
    (c"vec2 getDefaultSize()", Target::Slot(80)),
    (c"void setSize( const vec2 _size )", Target::Slot(83)),
    (c"void setSizeX( const float x )", Target::Slot(84)),
    (c"void setSizeY( const float y )", Target::Slot(85)),
    (c"vec2 getSize()", Target::Slot(86)),
    (c"float getSizeX()", Target::Slot(87)),
    (c"float getSizeY()", Target::Slot(88)),
    (c"void sendMessage( IMMessage@ theMessage )", Target::Slot(89)),
    (c"IMElement@ findElement( const string &in elementName )", Target::Slot(90)),
    (c"IMElement@ getParent()", Target::Direct(parent as *const ())),
    (c"void setMouseOver(bool hovered)", Target::Direct(element::im_element_set_script_mouse_over as *const ())),
];

type Cast = unsafe extern "C" fn(Ptr) -> Ptr;

use crate::gui::imui::{im_container::IM_CONTAINER_CONTENTS, im_element::IM_ELEMENT_PARENT, imgui};

unsafe fn script_handle(field: Ptr) -> Ptr {
    let child = unsafe { field.cast::<Ptr>().read() };
    if !child.is_null() {
        unsafe { im_element_add_ref(child) };
    }
    child
}

unsafe extern "C" fn parent(widget: Ptr) -> Ptr {
    unsafe { script_handle(widget.add(IM_ELEMENT_PARENT)) }
}

pub(super) unsafe extern "C" fn contents(container: Ptr) -> Ptr {
    unsafe { script_handle(container.add(IM_CONTAINER_CONTENTS)) }
}

pub(super) unsafe extern "C" fn panel<const OFFSET: usize>(gui: Ptr, index: u32) -> Ptr {
    let panels = unsafe { view::elements::<8>(gui.add(OFFSET)) };
    let index = u64::from(index);
    if index >= panels.len() {
        return NULL;
    }
    unsafe { script_handle(panels.get(index)) }
}

pub(super) const MAIN: usize = imgui::IMGUI_MAIN;
pub(super) const HEADER: usize = imgui::IMGUI_HEADER;
pub(super) const FOOTER: usize = imgui::IMGUI_FOOTER;

unsafe fn register(ctx: Ptr, name: &'static CStr, cast_name: &'static CStr, down: Cast, up: Cast) {
    unsafe {
        let class = c_text(name);
        ascontext::as_context_register_object_type(ctx, class, 0, AS_OBJ_REF, NULL);
        ascontext::as_context_register_object_property(
            ctx,
            class,
            c_text(c"CItem controllerItem"),
            element::IM_ELEMENT_CONTROLLER,
            NULL,
        );

        for (behavior, entry) in [
            (AS_BEHAVE_ADDREF, im_element_add_ref as *const ()),
            (AS_BEHAVE_RELEASE, element::im_element_release as *const ()),
        ] {
            let method = std::pin::pin!(Storage::<40>::new(None));
            let callback = method.create(|out| callable::bound(out, entry as Ptr));
            ascontext::as_context_register_object_behaviour(
                ctx,
                class,
                behavior,
                c_text(c"void f()"),
                callback,
                AS_CALL_THISCALL,
                NULL,
            );
        }
        for &(declaration, ref target) in METHODS {
            let method = std::pin::pin!(Storage::<40>::new(None));
            let callback = method.create(|out| match target {
                Target::Slot(slot) => callable::virtual_method(out, *slot),
                Target::Direct(entry) => callable::bound(out, *entry as Ptr),
            });
            ascontext::as_context_register_object_method(
                ctx,
                class,
                c_text(declaration),
                callback,
                AS_CALL_THISCALL,
                NULL,
            );
        }
        for (object, declaration, address) in [
            (c_text(c"IMElement"), c_text(cast_name), down),
            (class, c_text(c"IMElement@ opImplCast()"), up),
        ] {
            let method = std::pin::pin!(Storage::<40>::new(None));
            let callback = method.create(|out| callable::global(out, address as Ptr));
            ascontext::as_context_register_object_method(
                ctx,
                object,
                declaration,
                callback,
                AS_CALL_CDECL_OBJLAST,
                NULL,
            );
        }
    }
}

// Each successful cast creates a script handle. The native conversion may
// return null for an unrelated widget. Never retain a failed cast.
unsafe fn handle(source: Ptr, convert: Cast, retain: unsafe extern "C" fn(Ptr)) -> Ptr {
    if source.is_null() {
        return NULL;
    }
    unsafe {
        let value = convert(source);
        if !value.is_null() {
            retain(value);
        }
        value
    }
}

unsafe extern "C" fn identity(p: Ptr) -> Ptr {
    p
}
macro_rules! widget {
    ($key:ident, $convert:path, $name:literal, $cast:literal) => {
        pub(super) unsafe fn $key(ctx: Ptr) {
            unsafe extern "C" fn down(p: Ptr) -> Ptr {
                unsafe { handle(p, $convert, im_element_add_ref) }
            }
            unsafe extern "C" fn up(p: Ptr) -> Ptr {
                unsafe { handle(p, identity, im_element_add_ref) }
            }
            unsafe { register(ctx, $name, $cast, down, up) }
        }
    };
}

widget!(element, identity, c"IMElement", c"IMElement@ opCast()");
widget!(
    spacer,
    view::cast::spacer,
    c"IMSpacer",
    c"IMSpacer@ opCast()"
);
widget!(
    container,
    view::cast::widget_container,
    c"IMContainer",
    c"IMContainer@ opCast()"
);
widget!(
    divider,
    view::cast::widget_divider,
    c"IMDivider",
    c"IMDivider@ opCast()"
);
// The list inherits the divider API, but the downcast needs a real list.
widget!(
    text_selection_list,
    view::cast::widget_text_selection_list,
    c"IMTextSelectionList",
    c"IMTextSelectionList@ opCast()"
);
widget!(
    image,
    view::cast::widget_image,
    c"IMImage",
    c"IMImage@ opCast()"
);
widget!(
    text,
    view::cast::widget_text,
    c"IMText",
    c"IMText@ opCast()"
);

#[cfg(test)]
mod tests {
    use super::*;

    unsafe extern "C" fn correct(p: Ptr) -> Ptr {
        p
    }
    unsafe extern "C" fn unrelated(_: Ptr) -> Ptr {
        NULL
    }
    unsafe extern "C" fn count(p: Ptr) {
        unsafe { *p += 1 };
    }

    #[test]
    fn panel_handles_preserve_identity_and_count_only_non_null_entries() {
        use crate::gui::imui::im_element::IM_ELEMENT_REF_COUNT;
        // A 3-slot panel vector, with both non-null slots aliasing the same widget.
        let mut widget = [0usize; 60];
        let child = widget.as_mut_ptr().cast::<u8>();
        let mut slots = [child, NULL, child];
        let mut gui = [0usize; 28];
        let base = gui.as_mut_ptr().cast::<u8>();
        unsafe {
            let range = base.add(MAIN).cast::<*mut Ptr>();
            range.write(slots.as_mut_ptr());
            range.add(1).write(slots.as_mut_ptr().add(3));
            range.add(2).write(range.add(1).read());
            assert_eq!(panel::<MAIN>(base, 0), child);
            assert_eq!(panel::<MAIN>(base, 1), NULL);
            assert_eq!(panel::<MAIN>(base, 2), child);
            assert_eq!(panel::<MAIN>(base, u32::MAX), NULL);
            assert_eq!(panel::<HEADER>(base, 0), NULL);
            assert_eq!(panel::<FOOTER>(base, 0), NULL);
            assert_eq!(parent(child), NULL);
            assert_eq!(contents(child), NULL);
            assert_eq!(child.add(IM_ELEMENT_REF_COUNT).cast::<i32>().read(), 2);
        }
    }

    #[test]
    fn only_a_successful_conversion_creates_a_new_handle() {
        let mut refs = 0u8;
        let widget = &raw mut refs;
        unsafe {
            assert_eq!(handle(NULL, correct, count), NULL);
            assert_eq!(handle(widget, unrelated, count), NULL);
            assert_eq!(refs, 0);
            assert_eq!(handle(widget, correct, count), widget);
            assert_eq!(refs, 1);
        }
    }
}
