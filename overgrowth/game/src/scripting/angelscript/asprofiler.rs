//! Scripting/angelscript/asprofiler from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: asprofiler.cpp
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
#[path = "bindings/asprofiler.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, array_element, c_text, view};

const AS_PROFILER_ENABLED: usize = 0;
const AS_PROFILER_SCRIPT_FUNCTION_TIMES: usize = 8;
const AS_PROFILER_ID_COUNTER: usize = 40;
const AS_PROFILER_WINDOW_COUNTER: usize = 44;
const AS_PROFILER_LAST_ACTIVE_ZONE: usize = 56;
const AS_PROFILER_ACTIVE_ZONE: usize = 64;
const AS_PROFILER_ZONE_TIMES: usize = 72;
const ZONE_TIME_NAME: usize = 0;
const ZONE_TIME_TIMES: usize = 32;
const AS_PROFILER_CONTEXT: usize = 48;
const AS_CONTEXT_CURRENT_SCRIPT: usize = 12064;
const ZONE_TIME_PARENT: usize = 64;
const ZONE_TIME_ID: usize = 96;
const ZONE_TIME_CHILDREN: usize = 72;
const ZONE_TIME_TEMP_TIME: usize = 56;
const AS_PROFILER_LAST_SCRIPT_FUNCTION_ZONE: usize = 32;
const WARNING: u32 = 8u32;
const ERROR: u32 = 16u32;

// ASProfiler::ASProfiler
pub(crate) unsafe extern "C" fn initialize_as_profiler_as_profiler(this: Ptr) {
    unsafe {
        *this.add(AS_PROFILER_ENABLED).cast::<bool>() = false;
        ffi::init_vector(this.add(AS_PROFILER_SCRIPT_FUNCTION_TIMES));
        *this.add(AS_PROFILER_ID_COUNTER).cast::<i32>() = 0i32;
        *this.add(AS_PROFILER_WINDOW_COUNTER).cast::<i32>() = 0i32;
        *this.add(AS_PROFILER_LAST_ACTIVE_ZONE).cast::<Ptr>() = NULL;
        *this.add(AS_PROFILER_ACTIVE_ZONE).cast::<Ptr>() = NULL;
        ffi::init_vector_2(this.add(AS_PROFILER_ZONE_TIMES));
    }
}

// ASProfiler::~ASProfiler
pub(crate) unsafe extern "C" fn destroy_as_profiler_as_profiler(this: Ptr) {
    unsafe {
        {
            let range1: Ptr = this.add(AS_PROFILER_ZONE_TIMES);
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
                    let zone_time: Ptr = view::cursor(begin1);
                    {
                        ffi::as_profiler_delete_zone(this, *zone_time.cast::<Ptr>());
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        view::owners::free(this.add(AS_PROFILER_ZONE_TIMES));
        view::records::live::PROFILES.free(this.add(AS_PROFILER_SCRIPT_FUNCTION_TIMES));
    }
}

// ASProfiler::Update
pub(crate) unsafe extern "C" fn as_profiler_update(this: Ptr) {
    unsafe {
        if *this.add(AS_PROFILER_WINDOW_COUNTER).cast::<i32>() == 60i32 {
            {
                let range2: Ptr = this.add(AS_PROFILER_ZONE_TIMES);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let zone_time: Ptr = view::cursor(begin2);
                        {
                            ffi::as_profiler_move_forward(this, *zone_time.cast::<Ptr>());
                        }
                    }
                    view::advance_cursor(begin2, 8);
                }
            }
            {
                let range2_2: Ptr = this.add(AS_PROFILER_SCRIPT_FUNCTION_TIMES);
                let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_2 = begin2_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<104>(range2_2).first);
                });
                let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_2 = end2_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<104>(range2_2).last);
                });
                while view::cursor(begin2_2) != view::cursor(end2_2) {
                    {
                        let script_function_time: Ptr = view::cursor(begin2_2);
                        {
                            ffi::as_profiler_move_forward(this, script_function_time);
                        }
                    }
                    view::advance_cursor(begin2_2, 104);
                }
            }
            *this.add(AS_PROFILER_WINDOW_COUNTER).cast::<i32>() = 0i32;
        } else {
            {
                let place = this.add(AS_PROFILER_WINDOW_COUNTER);
                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
            };
        }
    }
}

// TimeGetter
pub(crate) unsafe extern "C" fn time_getter(data: Ptr, idx: i32) -> f32 {
    unsafe { (*(array_element::<8>(data, idx as isize)).cast::<u64>() as f32) * 0.001_f32 }
}

// ASProfiler::Draw
pub(crate) unsafe extern "C" fn as_profiler_draw(this: Ptr) {
    unsafe {
        if *this.add(AS_PROFILER_ACTIVE_ZONE).cast::<Ptr>() != NULL {
            {
                crate::logging::Line::new(WARNING, b"__", b"asprofiler.cpp", 62)
                    .text((*this.add(AS_PROFILER_ACTIVE_ZONE).cast::<Ptr>()).add(ZONE_TIME_NAME))
                    .bytes(b" isn't closed before drawing the AS profiler, have you forgotten to close it? It will be automatically closed")
                    .newline();
            }
            *this.add(AS_PROFILER_ACTIVE_ZONE).cast::<Ptr>() = NULL;
        }
        let mut zone_time: u64 = 0i32 as u64;
        {
            let range1: Ptr = this.add(AS_PROFILER_ZONE_TIMES);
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
                    let i: Ptr = view::cursor(begin1);
                    {
                        zone_time = zone_time.wrapping_add(
                            *(view::elements::<8>((*i.cast::<Ptr>()).add(ZONE_TIME_TIMES)).back())
                                .cast::<u64>(),
                        );
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        ffi::sprintf(
            ffi::global_buffer(),
            c_text(c"%s: %f###%p"),
            ffi::path_get_original_path(
                (*this.add(AS_PROFILER_CONTEXT).cast::<Ptr>()).add(AS_CONTEXT_CURRENT_SCRIPT),
            ),
            ((zone_time as f32) * 0.001_f32) as f64,
            *this.add(AS_PROFILER_CONTEXT).cast::<Ptr>(),
        );
        if ffi::im_gui_tree_node(ffi::global_buffer()) {
            {
                let range2: Ptr = this.add(AS_PROFILER_SCRIPT_FUNCTION_TIMES);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<104>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<104>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let script_function_time: Ptr = view::cursor(begin2);
                        {
                            let zone: Ptr = script_function_time;
                            crate::gui::dimgui::format::text(crate::gui::controls::string(
                                view::characters(zone.add(ZONE_TIME_NAME)).first,
                            ));
                            {
                                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                                ffi::im_gui_plot_histogram(
                                    c_text(c""),
                                    crate::scripting::angelscript::asprofiler::time_getter
                                        as *const () as Ptr,
                                    view::elements::<8>(zone.add(ZONE_TIME_TIMES)).first,
                                    10i32,
                                    0i32,
                                    NULL,
                                    0.0f32,
                                    5000.0f32,
                                    tmp_2.create(|dst| {
                                        ffi::init_im_vec2(dst, 0i32 as f32, 40_f32);
                                    }),
                                );
                            }
                        }
                    }
                    view::advance_cursor(begin2, 104);
                }
            }
            {
                let range2_2: Ptr = this.add(AS_PROFILER_ZONE_TIMES);
                let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_2 = begin2_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2_2).first);
                });
                let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_2 = end2_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2_2).last);
                });
                while view::cursor(begin2_2) != view::cursor(end2_2) {
                    {
                        let zone_time_2: Ptr = view::cursor(begin2_2);
                        {
                            ffi::as_profiler_draw_zone(this, *zone_time_2.cast::<Ptr>());
                        }
                    }
                    view::advance_cursor(begin2_2, 8);
                }
            }
            ffi::im_gui_tree_pop();
        }
    }
}

// ASProfiler::AddContext
pub(crate) unsafe extern "C" fn as_profiler_add_context(mut context: Ptr) {
    unsafe {
        let mut add: bool = true;
        {
            let range1: Ptr = ffi::global_active_contexts();
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).last);
            });
            'cycle_1: while view::cursor(begin1) != view::cursor(end1) {
                {
                    let active_context: Ptr = view::cursor(begin1);
                    {
                        if *active_context.cast::<Ptr>() == context {
                            add = false;
                            break 'cycle_1;
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        if add {
            ffi::vector_push_back(
                ffi::global_active_contexts(),
                (&raw mut context).cast::<u8>(),
            );
        }
    }
}

// ASProfiler::RemoveContext
pub(crate) unsafe extern "C" fn as_profiler_remove_context(context: Ptr) {
    unsafe {
        {
            let mut i: u64 = 0i32 as u64;
            'cycle_1: while i < view::elements::<8>(ffi::global_active_contexts()).len() {
                {
                    if *(view::elements::<8>(ffi::global_active_contexts()).get(i)).cast::<Ptr>()
                        == context
                    {
                        {
                            let tmp = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                            tmp_4.create(|dst| {
                                ffi::vector_erase(
                                    dst,
                                    ffi::global_active_contexts(),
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
                                                                ffi::global_active_contexts(),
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
                        break 'cycle_1;
                    }
                }
                i = i.wrapping_add(1u64);
            }
        }
    }
}

// ASProfiler::GetActiveContexts
pub(crate) unsafe extern "C" fn as_profiler_get_active_contexts() -> Ptr {
    unsafe { ffi::global_active_contexts() }
}

// ASProfiler::SetContext
pub(crate) unsafe extern "C" fn as_profiler_set_context(this: Ptr, context: Ptr) {
    unsafe {
        *this.add(AS_PROFILER_CONTEXT).cast::<Ptr>() = context;
    }
}

// ASProfiler::ASEnterTelemetryZone
pub(crate) unsafe extern "C" fn as_profiler_as_enter_telemetry_zone(this: Ptr, str_value: Ptr) {
    unsafe {
        if !(*this.add(AS_PROFILER_ENABLED).cast::<bool>()) {
            return;
        }
        let mut found: bool = false;
        if *this.add(AS_PROFILER_ACTIVE_ZONE).cast::<Ptr>() == NULL {
            {
                let range2: Ptr = this.add(AS_PROFILER_ZONE_TIMES);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2).last);
                });
                'cycle_1: while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let zone_time: Ptr = view::cursor(begin2);
                        {
                            if ffi::std_equal(
                                (*zone_time.cast::<Ptr>()).add(ZONE_TIME_NAME),
                                str_value,
                            ) {
                                *this.add(AS_PROFILER_ACTIVE_ZONE).cast::<Ptr>() =
                                    *zone_time.cast::<Ptr>();
                                found = true;
                                break 'cycle_1;
                            }
                        }
                    }
                    view::advance_cursor(begin2, 8);
                }
            }
            if !found {
                let mut new_zone: Ptr = ffi::new_zone_time();
                ffi::basic_string_assign(new_zone.add(ZONE_TIME_NAME), str_value);
                *new_zone.add(ZONE_TIME_PARENT).cast::<Ptr>() = NULL;
                {
                    let tmp = std::pin::pin!(Storage::<8>::new(None));
                    ffi::vector_resize(
                        new_zone.add(ZONE_TIME_TIMES),
                        10i32 as u64,
                        tmp.put(0i32 as u64),
                    );
                }
                *new_zone.add(ZONE_TIME_ID).cast::<i32>() = {
                    let place = this.add(AS_PROFILER_ID_COUNTER);
                    let previous = *place.cast::<i32>();
                    *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                    previous
                };
                ffi::vector_push_back_2(
                    this.add(AS_PROFILER_ZONE_TIMES),
                    (&raw mut new_zone).cast::<u8>(),
                );
                *this.add(AS_PROFILER_ACTIVE_ZONE).cast::<Ptr>() =
                    *(view::elements::<8>(this.add(AS_PROFILER_ZONE_TIMES)).back()).cast::<Ptr>();
            }
        } else {
            {
                let range2_2: Ptr =
                    (*this.add(AS_PROFILER_ACTIVE_ZONE).cast::<Ptr>()).add(ZONE_TIME_CHILDREN);
                let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2_2 = begin2_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2_2).first);
                });
                let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2_2 = end2_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2_2).last);
                });
                'cycle_2: while view::cursor(begin2_2) != view::cursor(end2_2) {
                    {
                        let i: Ptr = view::cursor(begin2_2);
                        {
                            if ffi::std_equal((*i.cast::<Ptr>()).add(ZONE_TIME_NAME), str_value) {
                                *this.add(AS_PROFILER_ACTIVE_ZONE).cast::<Ptr>() = *i.cast::<Ptr>();
                                found = true;
                                break 'cycle_2;
                            }
                        }
                    }
                    view::advance_cursor(begin2_2, 8);
                }
            }
            if !found {
                let mut new_zone_2: Ptr = ffi::new_zone_time();
                ffi::basic_string_assign(new_zone_2.add(ZONE_TIME_NAME), str_value);
                *new_zone_2.add(ZONE_TIME_PARENT).cast::<Ptr>() =
                    *this.add(AS_PROFILER_ACTIVE_ZONE).cast::<Ptr>();
                {
                    let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::vector_resize(
                        new_zone_2.add(ZONE_TIME_TIMES),
                        10i32 as u64,
                        tmp_2.put(0i32 as u64),
                    );
                }
                *new_zone_2.add(ZONE_TIME_ID).cast::<i32>() = {
                    let place = this.add(AS_PROFILER_ID_COUNTER);
                    let previous = *place.cast::<i32>();
                    *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                    previous
                };
                ffi::vector_push_back_2(
                    (*this.add(AS_PROFILER_ACTIVE_ZONE).cast::<Ptr>()).add(ZONE_TIME_CHILDREN),
                    (&raw mut new_zone_2).cast::<u8>(),
                );
                *this.add(AS_PROFILER_ACTIVE_ZONE).cast::<Ptr>() = *(view::elements::<8>(
                    (*this.add(AS_PROFILER_ACTIVE_ZONE).cast::<Ptr>()).add(ZONE_TIME_CHILDREN),
                )
                .back())
                .cast::<Ptr>();
            }
        }
        *((*this.add(AS_PROFILER_ACTIVE_ZONE).cast::<Ptr>()).add(ZONE_TIME_TEMP_TIME))
            .cast::<u64>() = ffi::get_precision_time();
    }
}

// ASProfiler::ASLeaveTelemetryZone
pub(crate) unsafe extern "C" fn as_profiler_as_leave_telemetry_zone(this: Ptr) {
    unsafe {
        let end_time: u64 = ffi::get_precision_time();
        if !(*this.add(AS_PROFILER_ENABLED).cast::<bool>()) {
            return;
        } else {
            if *this.add(AS_PROFILER_ACTIVE_ZONE).cast::<Ptr>() == NULL {
                if *this.add(AS_PROFILER_LAST_ACTIVE_ZONE).cast::<Ptr>() == NULL {
                    {
                        crate::logging::Line::new(ERROR, b"__", b"asprofiler.cpp", 168)
                            .bytes(b"LeaveTelemetryZone called from script file without calling EnterTelemetryZone first, no last active zone")
                            .newline();
                    }
                } else {
                    {
                        crate::logging::Line::new(ERROR, b"__", b"asprofiler.cpp", 170)
                            .bytes(b"LeaveTelemetryZone called from script file without calling EnterTelemetryZone first, last active zone was ")
                            .text((*this.add(AS_PROFILER_LAST_ACTIVE_ZONE).cast::<Ptr>()).add(ZONE_TIME_NAME))
                            .newline();
                    }
                }
                return;
            }
        }
        let mut duration: u64 = ffi::to_nanoseconds(end_time).wrapping_sub(ffi::to_nanoseconds(
            *((*this.add(AS_PROFILER_ACTIVE_ZONE).cast::<Ptr>()).add(ZONE_TIME_TEMP_TIME))
                .cast::<u64>(),
        ));
        *(view::elements::<8>(
            (*this.add(AS_PROFILER_ACTIVE_ZONE).cast::<Ptr>()).add(ZONE_TIME_TIMES),
        )
        .get(10i32.wrapping_sub(1i32) as u64))
        .cast::<u64>() = *(ffi::std_max(
            (&raw mut duration).cast::<u8>(),
            view::elements::<8>(
                (*this.add(AS_PROFILER_ACTIVE_ZONE).cast::<Ptr>()).add(ZONE_TIME_TIMES),
            )
            .get(10i32.wrapping_sub(1i32) as u64),
        ))
        .cast::<u64>();
        *this.add(AS_PROFILER_LAST_ACTIVE_ZONE).cast::<Ptr>() =
            *this.add(AS_PROFILER_ACTIVE_ZONE).cast::<Ptr>();
        *this.add(AS_PROFILER_ACTIVE_ZONE).cast::<Ptr>() =
            *((*this.add(AS_PROFILER_ACTIVE_ZONE).cast::<Ptr>()).add(ZONE_TIME_PARENT))
                .cast::<Ptr>();
    }
}

// ASProfiler::CallScriptFunction
pub(crate) unsafe extern "C" fn as_profiler_call_script_function(this: Ptr, str_value: Ptr) {
    unsafe {
        if !(*this.add(AS_PROFILER_ENABLED).cast::<bool>()) {
            return;
        }
        let mut zone: Ptr = NULL;
        {
            let range1: Ptr = this.add(AS_PROFILER_SCRIPT_FUNCTION_TIMES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<104>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<104>(range1).last);
            });
            'cycle_1: while view::cursor(begin1) != view::cursor(end1) {
                {
                    let script_function_time: Ptr = view::cursor(begin1);
                    {
                        if ffi::strcmp(
                            view::characters(script_function_time.add(ZONE_TIME_NAME)).first,
                            str_value,
                        ) == 0i32
                        {
                            zone = script_function_time;
                            break 'cycle_1;
                        }
                    }
                }
                view::advance_cursor(begin1, 104);
            }
        }
        if zone.is_null() {
            let new_zone_storage = std::pin::pin!(Storage::<104>::new(Some(ffi::drop_zone_time)));
            let new_zone = new_zone_storage.create(|dst| {
                ffi::init_zone_time(dst);
            });
            ffi::basic_string_assign_2(new_zone.add(ZONE_TIME_NAME), str_value);
            *new_zone.add(ZONE_TIME_PARENT).cast::<Ptr>() = NULL;
            *new_zone.add(ZONE_TIME_ID).cast::<i32>() = 1i32.wrapping_neg();
            ffi::vector_resize_2(new_zone.add(ZONE_TIME_TIMES), 10i32 as u64);
            ffi::vector_push_back_3(this.add(AS_PROFILER_SCRIPT_FUNCTION_TIMES), new_zone);
            zone = view::elements::<104>(this.add(AS_PROFILER_SCRIPT_FUNCTION_TIMES)).back();
        }
        *this
            .add(AS_PROFILER_LAST_SCRIPT_FUNCTION_ZONE)
            .cast::<Ptr>() = zone;
        *zone.add(ZONE_TIME_TEMP_TIME).cast::<u64>() = ffi::get_precision_time();
    }
}

// ASProfiler::LeaveScriptFunction
pub(crate) unsafe extern "C" fn as_profiler_leave_script_function(this: Ptr) {
    unsafe {
        let end_time: u64 = ffi::get_precision_time();
        if !(*this.add(AS_PROFILER_ENABLED).cast::<bool>()) {
            return;
        }
        if (*this
            .add(AS_PROFILER_LAST_SCRIPT_FUNCTION_ZONE)
            .cast::<Ptr>())
        .is_null()
        {
            return;
        }
        let mut duration: u64 = ffi::to_nanoseconds(end_time).wrapping_sub(ffi::to_nanoseconds(
            *((*this
                .add(AS_PROFILER_LAST_SCRIPT_FUNCTION_ZONE)
                .cast::<Ptr>())
            .add(ZONE_TIME_TEMP_TIME))
            .cast::<u64>(),
        ));
        *(view::elements::<8>(
            (*this
                .add(AS_PROFILER_LAST_SCRIPT_FUNCTION_ZONE)
                .cast::<Ptr>())
            .add(ZONE_TIME_TIMES),
        )
        .get(10i32.wrapping_sub(1i32) as u64))
        .cast::<u64>() = *(ffi::std_max(
            (&raw mut duration).cast::<u8>(),
            view::elements::<8>(
                (*this
                    .add(AS_PROFILER_LAST_SCRIPT_FUNCTION_ZONE)
                    .cast::<Ptr>())
                .add(ZONE_TIME_TIMES),
            )
            .get(10i32.wrapping_sub(1i32) as u64),
        ))
        .cast::<u64>();
        *this
            .add(AS_PROFILER_LAST_SCRIPT_FUNCTION_ZONE)
            .cast::<Ptr>() = NULL;
    }
}

// ASProfiler::DeleteZone
pub(crate) unsafe extern "C" fn as_profiler_delete_zone(this: Ptr, zone: Ptr) {
    unsafe {
        {
            let range1: Ptr = zone.add(ZONE_TIME_CHILDREN);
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
                    let i: Ptr = view::cursor(begin1);
                    {
                        ffi::as_profiler_delete_zone(this, *i.cast::<Ptr>());
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        ffi::delete_as_profiler_zone_time(zone);
    }
}

// ASProfiler::MoveForward
pub(crate) unsafe extern "C" fn as_profiler_move_forward(this: Ptr, zone: Ptr) {
    unsafe {
        ffi::memmove(
            view::elements::<8>(zone.add(ZONE_TIME_TIMES)).first,
            (view::elements::<8>(zone.add(ZONE_TIME_TIMES)).first)
                .wrapping_offset((1i32 as isize) * 8),
            8u64.wrapping_mul(10i32.wrapping_sub(1i32) as u64),
        );
        *(view::elements::<8>(zone.add(ZONE_TIME_TIMES)).get(10i32.wrapping_sub(1i32) as u64))
            .cast::<u64>() = 0i32 as u64;
        {
            let range1: Ptr = zone.add(ZONE_TIME_CHILDREN);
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
                    let i: Ptr = view::cursor(begin1);
                    {
                        ffi::as_profiler_move_forward(this, *i.cast::<Ptr>());
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
    }
}

// ASProfiler::DrawZone
pub(crate) unsafe extern "C" fn as_profiler_draw_zone(this: Ptr, zone: Ptr) {
    unsafe {
        let zone_time: u64 = *(view::elements::<8>(zone.add(ZONE_TIME_TIMES)).back()).cast::<u64>();
        ffi::sprintf_2(
            ffi::global_buffer(),
            c_text(c"%s: %f###%d"),
            view::characters(zone.add(ZONE_TIME_NAME)).first,
            ((zone_time as f32) * 0.001_f32) as f64,
            *zone.add(ZONE_TIME_ID).cast::<i32>(),
        );
        if ffi::im_gui_tree_node(ffi::global_buffer()) {
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_gui_plot_histogram(
                    c_text(c""),
                    crate::scripting::angelscript::asprofiler::time_getter as *const () as Ptr,
                    view::elements::<8>(zone.add(ZONE_TIME_TIMES)).first,
                    10i32,
                    0i32,
                    NULL,
                    0.0f32,
                    5000.0f32,
                    tmp.create(|dst| {
                        ffi::init_im_vec2(dst, 0i32 as f32, 40_f32);
                    }),
                );
            }
            {
                let range2: Ptr = zone.add(ZONE_TIME_CHILDREN);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let i: Ptr = view::cursor(begin2);
                        {
                            ffi::as_profiler_draw_zone(this, *i.cast::<Ptr>());
                        }
                    }
                    view::advance_cursor(begin2, 8);
                }
            }
            ffi::im_gui_tree_pop();
        }
    }
}

pub(crate) unsafe extern "C" fn max_window_size() -> i32 {
    60
}

pub(crate) unsafe extern "C" fn time_history_size() -> i32 {
    10
}
