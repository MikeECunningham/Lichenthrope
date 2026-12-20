//! GUI/IMUI/im_events from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: im_events.cpp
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
#[path = "bindings/im_events.rs"]
mod ffi;
use crate::{Ptr, Storage, view};

const IM_EVENTS_LISTENERS: usize = 0;

// IMEvents::RegisterListener
pub(crate) unsafe extern "C" fn im_events_register_listener(this: Ptr, mut listener: Ptr) {
    unsafe {
        ffi::vector_push_back(
            this.add(IM_EVENTS_LISTENERS),
            (&raw mut listener).cast::<u8>(),
        );
    }
}

// IMEvents::DeRegisterListener
pub(crate) unsafe extern "C" fn im_events_de_register_listener(this: Ptr, listener: Ptr) {
    unsafe {
        {
            let mut i: i32 = (view::elements::<8>(this.add(IM_EVENTS_LISTENERS)).len())
                .wrapping_sub(1i32 as u64) as i32;
            while i >= 0i32 {
                {
                    if *(view::elements::<8>(this.add(IM_EVENTS_LISTENERS)).get(i as u64))
                        .cast::<Ptr>()
                        == listener
                    {
                        {
                            let tmp = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                            tmp_4.create(|dst| {
                                ffi::vector_erase(
                                    dst,
                                    this.add(IM_EVENTS_LISTENERS),
                                    tmp_3.create(|dst| {
                                        ffi::init_normal_iterator(
                                            dst,
                                            tmp_2.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::cursor(tmp.create(|dst| {
                                                        view::set_pointer(
                                                            dst,
                                                            view::elements::<8>(
                                                                this.add(IM_EVENTS_LISTENERS),
                                                            )
                                                            .first,
                                                        );
                                                    }))
                                                    .wrapping_offset(
                                                        ((i as i64) as isize).wrapping_mul(8),
                                                    ),
                                                );
                                            }),
                                        );
                                    }),
                                );
                            });
                        }
                    }
                }
                i = i.wrapping_sub(1i32);
            }
        }
    }
}

// IMEvents::TriggerDestroyed
pub(crate) unsafe extern "C" fn im_events_trigger_destroyed(this: Ptr, elem: Ptr) {
    unsafe {
        {
            let range1: Ptr = this.add(IM_EVENTS_LISTENERS);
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
                    let listener: Ptr = view::cursor(begin1);
                    {
                        ffi::im_event_listener_destroyed_im_element(*listener.cast::<Ptr>(), elem);
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
    }
}

// IMEvents::TriggerDestroyed
pub(crate) unsafe extern "C" fn im_events_trigger_destroyed_2(this: Ptr, imgui: Ptr) {
    unsafe {
        {
            let range1: Ptr = this.add(IM_EVENTS_LISTENERS);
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
                    let listener: Ptr = view::cursor(begin1);
                    {
                        ffi::im_event_listener_destroyed_imgui(*listener.cast::<Ptr>(), imgui);
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
    }
}

// There is no virtual destructor in the observer interface. Both the
// root GUI and the element classes start with these two callbacks.
pub(crate) mod listener {
    crate::class::root_class!("15IMEventListener"; lichenthrope_storage::abstract_method,lichenthrope_storage::abstract_method);
    pub(crate) unsafe fn initialize(p: crate::Ptr) {
        unsafe { p.cast::<*const ()>().write(VIRTUALS) }
    }
}
