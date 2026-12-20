// Imports for GUI/IMUI/im_events. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::view::iter::copy as init_normal_iterator;

crate::view::vector::bind!(crate::view::records::WIDE, vector_push_back, push(object: Ptr, a0: Ptr));
crate::view::vector::bind!(crate::view::records::WIDE, vector_erase, erase(dst: Ptr, object: Ptr, a0: Ptr));
pub(super) use crate::dispatch::widget::im_event_listener_destroyed_im_element as im_event_listener_destroyed_im_element;
pub(super) use crate::dispatch::widget::im_event_listener_destroyed_imgui as im_event_listener_destroyed_imgui;
