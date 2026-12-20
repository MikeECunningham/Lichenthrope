// SPDX-License-Identifier: Apache-2.0
//! Item, decal and scenery color adjustments use the same component.
use super::*;
mod base {
    unsafe extern "C" {

        #[link_name = "_ZN7Phoenix9Component20ReceiveObjectMessageEN10OBJECT_MSG4TypeEz"]
        pub(super) fn receive();
    }
    crate::class::root_class!("N7Phoenix9ComponentE";
        lichenthrope_storage::abstract_method,lichenthrope_storage::abstract_method,receive,lichenthrope_storage::abstract_method,
        std::ptr::null::<()>(),std::ptr::null::<()>());
    unsafe extern "C" fn deliver(obj: crate::Ptr, kind: u32, args: crate::Ptr) {
        unsafe {
            crate::objects::message::with_cursor(args, |args| {
                crate::dispatch::world::color_tint_component_receive_object_message_va_list(
                    obj, kind, args,
                )
            });
        }
    }
    crate::variadic::entry!(
        "_ZN7Phoenix9Component20ReceiveObjectMessageEN10OBJECT_MSG4TypeEz",
        deliver
    );
}

crate::class::derived_class!("18ColorTintComponent","N7Phoenix9ComponentE";
    color_tint_component_set_from_description, color_tint_component_save_to_xml,
    base::receive, color_tint_component_receive_object_message_va_list, complete,
    deleting, color_tint_component_add_to_description);

pub(crate) unsafe extern "C" fn init(dst: Ptr) {
    unsafe {
        dst.cast::<*const ()>().write(VIRTUALS);
        dst.add(8).cast::<u32>().write(0);
        dst.add(12).cast::<[f32; 3]>().write([1.; 3]);
        dst.add(24).cast::<f32>().write(0.);
    }
}

unsafe extern "C" fn complete(_: Ptr) {}
unsafe extern "C" fn deleting(dst: Ptr) {
    unsafe { crate::view::allocations::delete_scalar::<32>(dst) }
}
