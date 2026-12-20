//! GUI/IMUI/im_support from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: im_support.cpp
//      Developer: Wolfire Games LLC
//    Description: A set of support function and defines for putting together
//                 `ad hoc'/overlay GUIs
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
#[path = "bindings/im_support.rs"]
mod ffi;
use crate::{Ptr, Storage, view};

const SCREEN_METRICS_MAIN_SIZE: usize = 0;
const SCREEN_METRICS_FOUR_THREE: usize = 8;
const SCREEN_METRICS_GUI_SPACE: usize = 16;
const SCREEN_METRICS_RENDER_OFFSET: usize = 24;
const SCREEN_METRICS_SCREEN_SIZE: usize = 40;
const SCREEN_METRICS_GU_ITO_SCREEN_X_SCALE: usize = 32;
const SCREEN_METRICS_GU_ITO_SCREEN_Y_SCALE: usize = 36;
const IM_REFERENCE_COUNT_TRACKER_TOTAL_REF_COUNT_OBJS: usize = 8;
const IM_REFERENCE_COUNT_TRACKER_TYPE_COUNTS: usize = 16;
const PAIR_SECOND: usize = 32;
const PAIR_FIRST: usize = 0;
const OK: u32 = 2u32;
const INFO: u32 = 4u32;

// ScreenMetrics::ScreenMetrics
pub(crate) unsafe extern "C" fn initialize_screen_metrics_screen_metrics(this: Ptr) {
    unsafe {
        (view::Components::<2>([2560_f32, 1440_f32])).store(this.add(SCREEN_METRICS_MAIN_SIZE));
        (view::Components::<2>([2560_f32, 1920_f32])).store(this.add(SCREEN_METRICS_FOUR_THREE));
        (view::Components::<2>([2560_f32, 1440_f32])).store(this.add(SCREEN_METRICS_GUI_SPACE));
        (view::Components::<2>([0i32 as f32, 0i32 as f32]))
            .store(this.add(SCREEN_METRICS_RENDER_OFFSET));
        (view::Components::<2>::splat(0.0)).store(this.add(SCREEN_METRICS_SCREEN_SIZE));
        ffi::screen_metrics_compute_factors(this);
    }
}

// ScreenMetrics::getScreenWidth
pub(crate) unsafe extern "C" fn screen_metrics_get_screen_width(_this: Ptr) -> f32 {
    unsafe { ffi::player_menu_ui_width() as f32 }
}

// ScreenMetrics::getScreenHeight
pub(crate) unsafe extern "C" fn screen_metrics_get_screen_height(_this: Ptr) -> f32 {
    unsafe { ffi::player_menu_ui_height() as f32 }
}

// ScreenMetrics::getMetrics
pub(crate) unsafe extern "C" fn screen_metrics_get_metrics(
    this: Ptr,
) -> crate::view::Components<2> {
    unsafe {
        ffi::screen_metrics_compute_factors(this);
        crate::view::Components::<2>::load(this.add(SCREEN_METRICS_SCREEN_SIZE))
    }
}

// ScreenMetrics::checkMetrics
pub(crate) unsafe extern "C" fn screen_metrics_check_metrics(this: Ptr, metrics: Ptr) -> bool {
    unsafe {
        if (*this
            .add(SCREEN_METRICS_SCREEN_SIZE)
            .wrapping_add(0)
            .cast::<f32>()
            != ffi::screen_metrics_get_screen_width(this))
            || (*this
                .add(SCREEN_METRICS_SCREEN_SIZE)
                .wrapping_add(4)
                .cast::<f32>()
                != ffi::screen_metrics_get_screen_height(this))
        {
            ffi::screen_metrics_compute_factors(this);
        }
        if (*this
            .add(SCREEN_METRICS_SCREEN_SIZE)
            .wrapping_add(0)
            .cast::<f32>()
            != *metrics.wrapping_add(0).cast::<f32>())
            || (*this
                .add(SCREEN_METRICS_SCREEN_SIZE)
                .wrapping_add(4)
                .cast::<f32>()
                != *metrics.wrapping_add(4).cast::<f32>())
        {
            view::Components::<2>::load(this.add(SCREEN_METRICS_SCREEN_SIZE)).store(metrics);
            true
        } else {
            false
        }
    }
}

// ScreenMetrics::computeFactors
pub(crate) unsafe extern "C" fn screen_metrics_compute_factors(this: Ptr) {
    unsafe {
        let max_aspect_ratio: f32 = 16.0f32 / 9.0f32;
        let mut aspect_ratio: f32 = ffi::screen_metrics_get_screen_width(this)
            / ffi::screen_metrics_get_screen_height(this);
        if aspect_ratio > max_aspect_ratio {
            aspect_ratio = max_aspect_ratio;
        }
        *this
            .add(SCREEN_METRICS_GUI_SPACE)
            .wrapping_add(0)
            .cast::<f32>() = 2560_f32;
        *this
            .add(SCREEN_METRICS_GUI_SPACE)
            .wrapping_add(4)
            .cast::<f32>() = 2560_f32 * (1.0f32 / aspect_ratio);
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            view::Components::<2>::load(tmp.create(|dst| {
                (view::Components::<2>([
                    (ffi::screen_metrics_get_screen_height(this) * aspect_ratio),
                    ffi::screen_metrics_get_screen_height(this),
                ]))
                .store(dst);
            }))
            .store(this.add(SCREEN_METRICS_SCREEN_SIZE));
        }
        *this.add(SCREEN_METRICS_GU_ITO_SCREEN_X_SCALE).cast::<f32>() = *this
            .add(SCREEN_METRICS_SCREEN_SIZE)
            .wrapping_add(0)
            .cast::<f32>()
            / *this
                .add(SCREEN_METRICS_GUI_SPACE)
                .wrapping_add(0)
                .cast::<f32>();
        *this.add(SCREEN_METRICS_GU_ITO_SCREEN_Y_SCALE).cast::<f32>() = *this
            .add(SCREEN_METRICS_SCREEN_SIZE)
            .wrapping_add(4)
            .cast::<f32>()
            / *this
                .add(SCREEN_METRICS_GUI_SPACE)
                .wrapping_add(4)
                .cast::<f32>();
        {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            view::Components::<2>::load(tmp_2.create(|dst| {
                (view::Components::<2>([
                    ((ffi::screen_metrics_get_screen_width(this)
                        - (ffi::screen_metrics_get_screen_height(this) * aspect_ratio))
                        / 2.0f32),
                    0.0f32,
                ]))
                .store(dst);
            }))
            .store(this.add(SCREEN_METRICS_RENDER_OFFSET));
        }
    }
}

// ScreenMetrics::GUIToScreen
pub(crate) unsafe extern "C" fn screen_metrics_gui_to_screen(
    this: Ptr,
    mut pos: crate::view::Components<2>,
) -> crate::view::Components<2> {
    let pos = (&raw mut pos).cast::<u8>();

    unsafe {
        view::Components::<2>([
            (*pos.wrapping_add(0).cast::<f32>()
                * *this.add(SCREEN_METRICS_GU_ITO_SCREEN_X_SCALE).cast::<f32>()),
            (*pos.wrapping_add(4).cast::<f32>()
                * *this.add(SCREEN_METRICS_GU_ITO_SCREEN_Y_SCALE).cast::<f32>()),
        ])
    }
}

// parseInt

// IMDisplayError
pub(crate) unsafe extern "C" fn im_display_error(error_title: Ptr, error_message: Ptr) {
    unsafe {
        ffi::display_error(
            view::characters(error_title).first,
            view::characters(error_message).first,
            OK,
        );
    }
}

// IMReferenceCountTracker::addRefCountObject

// Register a new ref counted object
pub(crate) unsafe extern "C" fn im_reference_count_tracker_add_ref_count_object(
    this: Ptr,
    class_name: Ptr,
) {
    unsafe {
        {
            let place = this.add(IM_REFERENCE_COUNT_TRACKER_TOTAL_REF_COUNT_OBJS);
            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
        };
        let find_it_storage = std::pin::pin!(Storage::<8>::new(None));
        let find_it = find_it_storage.create(|dst| {
            ffi::map_find(
                dst,
                this.add(IM_REFERENCE_COUNT_TRACKER_TYPE_COUNTS),
                class_name,
            );
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_equal_2(
                find_it,
                tmp.create(|dst| {
                    ffi::map_end(dst, this.add(IM_REFERENCE_COUNT_TRACKER_TYPE_COUNTS));
                }),
            )
        } {
            *(ffi::map_at(this.add(IM_REFERENCE_COUNT_TRACKER_TYPE_COUNTS), class_name))
                .cast::<i32>() = 1i32;
        } else {
            {
                let place =
                    ffi::map_at(this.add(IM_REFERENCE_COUNT_TRACKER_TYPE_COUNTS), class_name);
                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
            };
        }
    }
}

// IMReferenceCountTracker::removeRefCountObject

// Register the destruction of a ref counted object
pub(crate) unsafe extern "C" fn im_reference_count_tracker_remove_ref_count_object(
    this: Ptr,
    class_name: Ptr,
) {
    unsafe {
        {
            let place = this.add(IM_REFERENCE_COUNT_TRACKER_TOTAL_REF_COUNT_OBJS);
            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_sub(1i32);
        };
        let find_it_storage = std::pin::pin!(Storage::<8>::new(None));
        let find_it = find_it_storage.create(|dst| {
            ffi::map_find(
                dst,
                this.add(IM_REFERENCE_COUNT_TRACKER_TYPE_COUNTS),
                class_name,
            );
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_equal_2(
                find_it,
                tmp.create(|dst| {
                    ffi::map_end(dst, this.add(IM_REFERENCE_COUNT_TRACKER_TYPE_COUNTS));
                }),
            )
        } {
            {
                crate::logging::Line::new(INFO, b"__", b"im_support.cpp", 212)
                    .bytes(b"removeRefCountObject with an object never registered")
                    .newline();
            }
        } else {
            {
                let place =
                    ffi::map_at(this.add(IM_REFERENCE_COUNT_TRACKER_TYPE_COUNTS), class_name);
                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_sub(1i32);
            };
        }
    }
}

// IMReferenceCountTracker::logSanityCheck

// Display a message if there are still live objects
pub(crate) unsafe extern "C" fn im_reference_count_tracker_log_sanity_check(this: Ptr) {
    unsafe {
        if *this
            .add(IM_REFERENCE_COUNT_TRACKER_TOTAL_REF_COUNT_OBJS)
            .cast::<i32>()
            == 0i32
        {
            {
                crate::logging::Line::new(INFO, b"__", b"im_support.cpp", 221)
                    .bytes(b"No live IMGUI elements")
                    .newline();
            }
        } else {
            {
                crate::logging::Line::new(INFO, b"__", b"im_support.cpp", 223)
                    .bytes(b"Error: There still ")
                    .number(
                        (this.add(IM_REFERENCE_COUNT_TRACKER_TOTAL_REF_COUNT_OBJS))
                            .cast::<i32>()
                            .read(),
                    )
                    .bytes(b" LIVE IMGUI elements")
                    .newline();
            }
            {
                let range2: Ptr = this.add(IM_REFERENCE_COUNT_TRACKER_TYPE_COUNTS);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    ffi::map_begin(dst, range2);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    ffi::map_end(dst, range2);
                });
                while ffi::std_different(begin2, end2) {
                    {
                        let type_count: Ptr = ffi::rb_tree_iterator_star(begin2);
                        {
                            if *type_count.add(PAIR_SECOND).cast::<i32>() != 0i32 {
                                {
                                    crate::logging::Line::new(INFO, b"__", b"im_support.cpp", 227)
                                        .text(type_count.add(PAIR_FIRST))
                                        .bytes(b": ")
                                        .number((type_count.add(PAIR_SECOND)).cast::<i32>().read())
                                        .newline();
                                }
                            }
                        }
                    }
                    ffi::rb_tree_iterator_next(begin2);
                }
            }
        }
    }
}

// IMReferenceCountTracker::~IMReferenceCountTracker
pub(crate) unsafe extern "C" fn destroy_im_reference_count_tracker_im_reference_count_tracker(
    this: Ptr,
) {
    unsafe {
        this.cast::<*const ()>().write(tracker::POINTER);
        ffi::im_reference_count_tracker_log_sanity_check(this);
        Counts::release(this.add(IM_REFERENCE_COUNT_TRACKER_TYPE_COUNTS));
    }
}

use crate::storage::OnceValue;
use crate::view::nodes::{Field, Int, Ordered, Text};
type Counts = Ordered<Text, Int>;
mod tracker {
    pub(super) const POINTER: *const () = VIRTUALS;
    crate::class::root_class!("23IMReferenceCountTracker";
        super::destroy_im_reference_count_tracker_im_reference_count_tracker,super::delete_tracker);
}
unsafe extern "C" fn destroy_base(this: Ptr) {
    unsafe {
        destroy_im_reference_count_tracker_im_reference_count_tracker(this);
    }
}
unsafe extern "C" fn delete_tracker(this: Ptr) {
    unsafe {
        destroy_base(this);
        view::allocations::delete_scalar::<64>(this);
    }
}

pub(crate) unsafe extern "C" fn global_screen_metrics() -> Ptr {
    static SCREEN: OnceValue<48> = OnceValue::new(None);
    unsafe { SCREEN.get(|p| initialize_screen_metrics_screen_metrics(p)) }
}

pub(crate) unsafe extern "C" fn global_i_mref_count_tracker() -> Ptr {
    static TRACKER: OnceValue<64> = OnceValue::new(Some(destroy_base));
    unsafe {
        TRACKER.get(|p| {
            p.cast::<*const ()>().write(tracker::POINTER);
            p.add(IM_REFERENCE_COUNT_TRACKER_TOTAL_REF_COUNT_OBJS)
                .cast::<i32>()
                .write(0);
            Counts::init(p.add(IM_REFERENCE_COUNT_TRACKER_TYPE_COUNTS));
        })
    }
}
