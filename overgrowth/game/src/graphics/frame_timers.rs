//! Graphics/frame_timers from Overdone. Modified and translated to Rust.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

#[rustfmt::skip]
#[path = "bindings/frame_timers.rs"]
mod ffi;

pub(crate) unsafe extern "C" fn release_slots(slots: Ptr) {
    unsafe {
        for index in (0..4).rev() {
            let slot = slots.add(index * 64);
            crate::view::vector::Ops::plain(4).free(slot.add(24));
            crate::view::vector::Ops::plain(24).free(slot);
        }
    }
}
use crate::{NULL, Ptr, Storage, array_element, c_text, copy_bytes, view, zero_bytes};

const FRAME_SLOT_USED: usize = 48;
const FRAME_SLOT_QUERIES: usize = 24;
const OPEN_ZONE: usize = 0;
const PAIR_SECOND: usize = 32;
const FRAME_SLOT_PENDING: usize = 56;
const FRAME_SLOT_RECORDS: usize = 0;
const RECORD_Q_END: usize = 8;
const RECORD_Q_BEGIN: usize = 4;
const RECORD_ZONE: usize = 0;
const ACC_GPU_NS: usize = 0;
const RECORD_CPU_MS: usize = 16;
const ACC_CPU_MS: usize = 8;
const ACC_CALLS: usize = 16;
const SNAPSHOT_WINDOW_S: usize = 0;
const SNAPSHOT_FRAMES: usize = 8;
const SNAPSHOT_FRAME_MS: usize = 16;
const SNAPSHOT_FRAME_MS_MAX: usize = 24;
const SNAPSHOT_FRAME_LIST: usize = 48;
const SNAPSHOT_WORKER_BUSY_MS: usize = 40;
const SNAPSHOT_FRAME_MS_P99: usize = 32;
const ACC_CPU_ONLY_CALLS: usize = 32;
const ZONE_PATH: usize = 0;
const ZONE_DEPTH: usize = 32;
const ZONE_GPU_MS: usize = 40;
const ZONE_CPU_MS: usize = 48;
const ZONE_CALLS: usize = 56;
const ACC_CPU_ONLY_MS: usize = 24;
const ZONE_CPU_ONLY: usize = 64;
const SNAPSHOT_ZONES: usize = 72;
const OPEN_Q_BEGIN: usize = 4;
const OPEN_GROUP: usize = 16;
const OPEN_CPU_ONLY: usize = 17;
const OPEN_T0: usize = 8;
const PAIR_SECOND_2: usize = 8;
const K_TIMESTAMP_QUERY: u32 = 1u32;
const INFO: u32 = 4u32;
const WARNING: u32 = 8u32;
const IM_GUI_COND_FIRST_USE_EVER: u32 = 4u32;

// FrameTimers::(anonymous namespace)::QueriesAvailable
pub(crate) fn frame_timers_anonymous_namespace_queries_available() -> bool {
    if ffi::use_vulkan() {
        ffi::vk_backend_timestamp_valid_bits() > 0
    } else {
        ffi::global_gl_version_3_3() || ffi::global_gl_arb_timer_query()
    }
}

// FrameTimers::(anonymous namespace)::NextQuery
pub(crate) unsafe extern "C" fn frame_timers_anonymous_namespace_next_query(s: Ptr) -> u32 {
    unsafe {
        if *s.add(FRAME_SLOT_USED).cast::<u64>()
            == view::elements::<4>(s.add(FRAME_SLOT_QUERIES)).len()
        {
            let had: u64 = view::elements::<4>(s.add(FRAME_SLOT_QUERIES)).len();
            ffi::vector_resize(
                s.add(FRAME_SLOT_QUERIES),
                if had == (0i32 as u64) {
                    256i32 as u64
                } else {
                    had.wrapping_mul(2i32 as u64)
                },
            );
            // (Overgrowth Online stage 5.0: the queries through Graphics, one at a time)
            {
                let mut i: u64 = had;
                while i < view::elements::<4>(s.add(FRAME_SLOT_QUERIES)).len() {
                    {
                        *(view::elements::<4>(s.add(FRAME_SLOT_QUERIES)).get(i)).cast::<u32>() =
                            ffi::graphics_create_query(ffi::graphics_instance(), K_TIMESTAMP_QUERY);
                    }
                    i = i.wrapping_add(1u64);
                }
            }
        }
        *(view::elements::<4>(s.add(FRAME_SLOT_QUERIES)).get({
            let place = s.add(FRAME_SLOT_USED);
            let previous = *place.cast::<u64>();
            *place.cast::<u64>() = (*place.cast::<u64>()).wrapping_add(1u64);
            previous
        }))
        .cast::<u32>()
    }
}

// FrameTimers::(anonymous namespace)::Collapse

// Digit runs become one '#': per-frame and per-object names add up
unsafe fn frame_timers_anonymous_namespace_collapse(output: Ptr, name: Ptr) -> Ptr {
    unsafe {
        let out_value_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let out_value = out_value_storage.create(|dst| {
            ffi::init_basic_string(dst);
        });
        let mut digits: bool = false;
        {
            let mut c: Ptr = name;
            while *c.cast::<i8>() != 0i8 {
                {
                    if crate::text::digit((*c.cast::<i8>() as u8) as i32) != 0i32 {
                        if !digits {
                            ffi::basic_string_add_assign(out_value, 35i8);
                        }
                        digits = true;
                    } else {
                        ffi::basic_string_add_assign(out_value, *c.cast::<i8>());
                        digits = false;
                    }
                }
                c = c.wrapping_offset(1i32 as isize);
            }
        }
        ffi::init_basic_string_2(output, out_value);
        output
    }
}

// FrameTimers::(anonymous namespace)::ParentZone
pub(crate) unsafe extern "C" fn frame_timers_anonymous_namespace_parent_zone() -> i32 {
    unsafe {
        {
            let it_storage = std::pin::pin!(Storage::<8>::new(None));
            let it = it_storage.create(|dst| {
                ffi::vector_rbegin(dst, ffi::global_stack());
            });
            while {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different(
                    it,
                    tmp.create(|dst| {
                        ffi::vector_rend(dst, ffi::global_stack());
                    }),
                )
            } {
                {
                    if *crate::view::iter::behind::<24>(it)
                        .add(OPEN_ZONE)
                        .cast::<i32>()
                        >= 0i32
                    {
                        return *crate::view::iter::behind::<24>(it)
                            .add(OPEN_ZONE)
                            .cast::<i32>();
                    }
                }
                crate::view::iter::back::<24>(it);
            }
        }
        1i32.wrapping_neg()
    }
}

// FrameTimers::(anonymous namespace)::ZoneId
pub(crate) unsafe extern "C" fn frame_timers_anonymous_namespace_zone_id(name: Ptr) -> i32 {
    unsafe {
        let parent: i32 = ffi::frame_timers_anonymous_namespace_parent_zone();
        let path_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let path = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            path_storage.create(|dst| {
                (if parent < 0i32 {
                    ffi::init_basic_string_3(dst, name)
                } else {
                    ffi::std_add_2(
                        dst,
                        tmp.create(|dst| {
                            ffi::std_add(
                                dst,
                                view::elements::<32>(ffi::global_zone_paths()).get(parent as u64),
                                c_text(c"/"),
                            );
                        }),
                        name,
                    )
                });
            })
        };
        let found_storage = std::pin::pin!(Storage::<8>::new(None));
        let found = found_storage.create(|dst| {
            ffi::unordered_map_find(dst, ffi::global_zone_ids(), path);
        });
        if {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_detail_different(
                found,
                tmp_2.create(|dst| {
                    ffi::unordered_map_end(dst, ffi::global_zone_ids());
                }),
            )
        } {
            return *ffi::node_iterator_get(found).add(PAIR_SECOND).cast::<i32>();
        }
        let id: i32 = view::elements::<32>(ffi::global_zone_paths()).len() as i32;
        *(ffi::unordered_map_at(ffi::global_zone_ids(), path)).cast::<i32>() = id;
        ffi::vector_push_back(ffi::global_zone_paths(), path);
        {
            let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<4>::new(None));
            ffi::vector_push_back_2(
                ffi::global_zone_depths(),
                if parent < 0i32 {
                    tmp_3.put(0i32)
                } else {
                    tmp_4.put(
                        (*(view::elements::<4>(ffi::global_zone_depths()).get(parent as u64))
                            .cast::<i32>())
                        .wrapping_add(1i32),
                    )
                },
            );
        }
        ffi::vector_emplace_back(ffi::global_acc());
        id
    }
}

// FrameTimers::(anonymous namespace)::Collect
pub(crate) unsafe extern "C" fn frame_timers_anonymous_namespace_collect(s: Ptr) {
    unsafe {
        if !(*s.add(FRAME_SLOT_PENDING).cast::<bool>()) {
            return;
        }
        *s.add(FRAME_SLOT_PENDING).cast::<bool>() = false;
        if view::elements::<24>(s.add(FRAME_SLOT_RECORDS)).is_empty() {
            return;
        }
        let graphics: Ptr = ffi::graphics_instance();
        if !(ffi::graphics_query_available(
            graphics,
            *((view::elements::<24>(s.add(FRAME_SLOT_RECORDS)).back()).add(RECORD_Q_END))
                .cast::<u32>(),
        )) {
            return;
        }
        {
            let range2: Ptr = s.add(FRAME_SLOT_RECORDS);
            let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2 = begin2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<24>(range2).first);
            });
            let end2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2 = end2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<24>(range2).last);
            });
            while view::cursor(begin2) != view::cursor(end2) {
                {
                    let r: Ptr = view::cursor(begin2);
                    {
                        let a: u64 = ffi::graphics_query_result(
                            graphics,
                            *r.add(RECORD_Q_BEGIN).cast::<u32>(),
                        );
                        let b: u64 = ffi::graphics_query_result(
                            graphics,
                            *r.add(RECORD_Q_END).cast::<u32>(),
                        );
                        let z: Ptr = view::elements::<40>(ffi::global_acc())
                            .get(*r.add(RECORD_ZONE).cast::<i32>() as u64);
                        {
                            let place = z.add(ACC_GPU_NS);
                            *place.cast::<f64>() = *place.cast::<f64>()
                                + (if b > a {
                                    b.wrapping_sub(a) as f64
                                } else {
                                    0.0f64
                                });
                        };
                        {
                            let place = z.add(ACC_CPU_MS);
                            *place.cast::<f64>() =
                                *place.cast::<f64>() + *r.add(RECORD_CPU_MS).cast::<f64>();
                        };
                        {
                            let place = z.add(ACC_CALLS);
                            *place.cast::<f64>() = *place.cast::<f64>() + 1.0f64;
                        };
                    }
                }
                view::advance_cursor(begin2, 24);
            }
        }
        {
            let place = ffi::global_window_frames();
            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
        };
    }
}

// FrameTimers::(anonymous namespace)::CloseWindow
unsafe fn frame_timers_anonymous_namespace_close_window(now: crate::wall::Time) {
    unsafe {
        let snap_storage = std::pin::pin!(Storage::<96>::new(Some(ffi::drop_snapshot)));
        let snap = snap_storage.create(|dst| {
            ffi::init_snapshot(dst);
        });
        *snap.add(SNAPSHOT_WINDOW_S).cast::<f64>() =
            (now - *ffi::global_window_start().cast()).seconds();
        *snap.add(SNAPSHOT_FRAMES).cast::<i32>() = *ffi::global_window_frames().cast::<i32>();
        *snap.add(SNAPSHOT_FRAME_MS).cast::<f64>() =
            if *ffi::global_wall_frames().cast::<i32>() > 0i32 {
                *ffi::global_frame_sum_ms().cast::<f64>()
                    / (*ffi::global_wall_frames().cast::<i32>() as f64)
            } else {
                0.0f64
            };
        *snap.add(SNAPSHOT_FRAME_MS_MAX).cast::<f64>() = *ffi::global_frame_max_ms().cast::<f64>();
        ffi::vector_assign(snap.add(SNAPSHOT_FRAME_LIST), ffi::global_frame_list());
        *snap.add(SNAPSHOT_WORKER_BUSY_MS).cast::<f64>() =
            if *ffi::global_wall_frames().cast::<i32>() > 0i32 {
                crate::job::busy_ms() / (*ffi::global_wall_frames().cast::<i32>() as f64)
            } else {
                0.0f64
            };
        if !(view::elements::<4>(ffi::global_frame_list()).is_empty()) {
            let sorted_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
            let sorted = sorted_storage.create(|dst| {
                ffi::init_vector(dst, ffi::global_frame_list());
            });
            let at: u64 = {
                crate::math::scalar::minimum::<u64>(
                    (view::elements::<4>(sorted).len()).wrapping_sub(1i32 as u64),
                    ((view::elements::<4>(sorted).len() as f64) * 0.99_f64) as u64,
                )
            };
            {
                let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_nth_element(
                    tmp_5.create(|dst| {
                        view::set_pointer(dst, view::elements::<4>(sorted).first);
                    }),
                    tmp_7.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::cursor(tmp_6.create(|dst| {
                                view::set_pointer(dst, view::elements::<4>(sorted).first);
                            }))
                            .wrapping_offset(((at as i64) as isize).wrapping_mul(4)),
                        );
                    }),
                    tmp_8.create(|dst| {
                        view::set_pointer(dst, view::elements::<4>(sorted).last);
                    }),
                );
            }
            *snap.add(SNAPSHOT_FRAME_MS_P99).cast::<f64>() =
                *(view::elements::<4>(sorted).get(at)).cast::<f32>() as f64;
        }
        let order_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
        let order = order_storage.create(|dst| {
            ffi::init_vector_2(dst);
        });
        {
            let mut i: i32 = 0i32;
            while i < (view::elements::<40>(ffi::global_acc()).len() as i32) {
                {
                    if (*((view::elements::<40>(ffi::global_acc()).get(i as u64)).add(ACC_CALLS))
                        .cast::<f64>()
                        > 0.0f64)
                        || (*((view::elements::<40>(ffi::global_acc()).get(i as u64))
                            .add(ACC_CPU_ONLY_CALLS))
                        .cast::<f64>()
                            > 0.0f64)
                    {
                        ffi::vector_push_back_3(order, (&raw mut i).cast::<u8>());
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        {
            let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_11 = std::pin::pin!(Storage::<1>::new(None));
            ffi::std_sort(
                tmp_9.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(order).first);
                }),
                tmp_10.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(order).last);
                }),
                tmp_11.create(|dst| {
                    {
                        zero_bytes(dst, 1);
                    };
                }),
            );
        }
        {
            let range2: Ptr = order;
            let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2 = begin2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range2).first);
            });
            let end2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2 = end2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range2).last);
            });
            while view::cursor(begin2) != view::cursor(end2) {
                {
                    let i_2: i32 = *view::cursor(begin2).cast::<i32>();
                    {
                        let z_storage = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_zone)));
                        let z = z_storage.create(|dst| {
                            ffi::init_zone(dst);
                        });
                        ffi::basic_string_assign(
                            z.add(ZONE_PATH),
                            view::elements::<32>(ffi::global_zone_paths()).get(i_2 as u64),
                        );
                        *z.add(ZONE_DEPTH).cast::<i32>() =
                            *(view::elements::<4>(ffi::global_zone_depths()).get(i_2 as u64))
                                .cast::<i32>();
                        *z.add(ZONE_GPU_MS).cast::<f64>() =
                            (*((view::elements::<40>(ffi::global_acc()).get(i_2 as u64))
                                .add(ACC_GPU_NS))
                            .cast::<f64>()
                                / 1.0E+6f64)
                                / (*ffi::global_window_frames().cast::<i32>() as f64);
                        *z.add(ZONE_CPU_MS).cast::<f64>() =
                            *((view::elements::<40>(ffi::global_acc()).get(i_2 as u64))
                                .add(ACC_CPU_MS))
                            .cast::<f64>()
                                / (*ffi::global_window_frames().cast::<i32>() as f64);
                        *z.add(ZONE_CALLS).cast::<f64>() =
                            *((view::elements::<40>(ffi::global_acc()).get(i_2 as u64))
                                .add(ACC_CALLS))
                            .cast::<f64>()
                                / (*ffi::global_window_frames().cast::<i32>() as f64);
                        if (*((view::elements::<40>(ffi::global_acc()).get(i_2 as u64))
                            .add(ACC_CPU_ONLY_CALLS))
                        .cast::<f64>()
                            > 0.0f64)
                            && (*ffi::global_cpu_frames().cast::<i32>() > 0i32)
                        {
                            {
                                let place = z.add(ZONE_CPU_MS);
                                *place.cast::<f64>() = *place.cast::<f64>()
                                    + (*((view::elements::<40>(ffi::global_acc())
                                        .get(i_2 as u64))
                                    .add(ACC_CPU_ONLY_MS))
                                    .cast::<f64>()
                                        / (*ffi::global_cpu_frames().cast::<i32>() as f64));
                            };
                            {
                                let place = z.add(ZONE_CALLS);
                                *place.cast::<f64>() = *place.cast::<f64>()
                                    + (*((view::elements::<40>(ffi::global_acc())
                                        .get(i_2 as u64))
                                    .add(ACC_CPU_ONLY_CALLS))
                                    .cast::<f64>()
                                        / (*ffi::global_cpu_frames().cast::<i32>() as f64));
                            };
                            *z.add(ZONE_CPU_ONLY).cast::<bool>() =
                                *((view::elements::<40>(ffi::global_acc()).get(i_2 as u64))
                                    .add(ACC_CALLS))
                                .cast::<f64>()
                                    == 0.0f64;
                        }
                        ffi::vector_push_back_4(snap.add(SNAPSHOT_ZONES), z);
                    }
                }
                view::advance_cursor(begin2, 4);
            }
        }
        ffi::snapshot_assign(ffi::global_last(), snap);
        {
            let range2_2: Ptr = ffi::global_acc();
            let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2_2 = begin2_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<40>(range2_2).first);
            });
            let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2_2 = end2_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<40>(range2_2).last);
            });
            while view::cursor(begin2_2) != view::cursor(end2_2) {
                {
                    let a: Ptr = view::cursor(begin2_2);
                    {
                        {
                            let tmp_12 = std::pin::pin!(Storage::<40>::new(None));
                            ffi::acc_assign(
                                a,
                                tmp_12.create(|dst| {
                                    ffi::init_acc(dst);
                                }),
                            );
                        }
                    }
                }
                view::advance_cursor(begin2_2, 40);
            }
        }
        *ffi::global_window_frames().cast::<i32>() = 0i32;
        *ffi::global_wall_frames().cast::<i32>() = 0i32;
        *ffi::global_cpu_frames().cast::<i32>() = 0i32;
        ffi::vector_clear(ffi::global_frame_list());
        *ffi::global_frame_sum_ms().cast::<f64>() = 0.0f64;
        *ffi::global_frame_max_ms().cast::<f64>() = 0.0f64;
        *ffi::global_window_start().cast() = now;
        // The log, every ten seconds: the frame and the zones near the top
        if ({
            let place = ffi::global_windows_since_log();
            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
            *place.cast::<i32>()
        } >= 10i32)
        {
            *ffi::global_windows_since_log().cast::<i32>() = 0i32;
            let line_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let line = {
                let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_14 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_17 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_18 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_19 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                line_storage.create(|dst| {
                    ffi::std_add_4(
                        dst,
                        tmp_19.create(|dst| {
                            ffi::std_add_5(
                                dst,
                                tmp_16.create(|dst| {
                                    ffi::std_add_4(
                                        dst,
                                        tmp_15.create(|dst| {
                                            ffi::std_add_3(
                                                dst,
                                                c_text(c"Frame timers: frame "),
                                                tmp_14.create(|dst| {
                                                    ffi::basic_string_substr(
                                                        dst,
                                                        tmp_13.create(|dst| {
                                                            ffi::std_to_string(
                                                                dst,
                                                                *snap
                                                                    .add(SNAPSHOT_FRAME_MS)
                                                                    .cast::<f64>(),
                                                            );
                                                        }),
                                                        0i32 as u64,
                                                        5i32 as u64,
                                                    );
                                                }),
                                            );
                                        }),
                                        c_text(c" ms (max "),
                                    );
                                }),
                                tmp_18.create(|dst| {
                                    ffi::basic_string_substr(
                                        dst,
                                        tmp_17.create(|dst| {
                                            ffi::std_to_string(
                                                dst,
                                                *snap.add(SNAPSHOT_FRAME_MS_MAX).cast::<f64>(),
                                            );
                                        }),
                                        0i32 as u64,
                                        5i32 as u64,
                                    );
                                }),
                            );
                        }),
                        c_text(c")"),
                    );
                })
            };
            {
                let range3: Ptr = snap.add(SNAPSHOT_ZONES);
                let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin3 = begin3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range3).first);
                });
                let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                let end3 = end3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range3).last);
                });
                while view::cursor(begin3) != view::cursor(end3) {
                    {
                        let z_2: Ptr = view::cursor(begin3);
                        {
                            if (*z_2.add(ZONE_DEPTH).cast::<i32>() <= 3i32)
                                && ((*z_2.add(ZONE_GPU_MS).cast::<f64>()
                                    + *z_2.add(ZONE_CPU_MS).cast::<f64>())
                                    >= 0.05_f64)
                            {
                                let leaf_storage = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let leaf = leaf_storage.create(|dst| {
                                    ffi::basic_string_substr_2(
                                        dst,
                                        z_2.add(ZONE_PATH),
                                        (ffi::basic_string_find_last_of(z_2.add(ZONE_PATH), 47i8))
                                            .wrapping_add(1i32 as u64),
                                    );
                                });
                                {
                                    let tmp_20 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_21 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_22 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_23 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_24 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_25 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_26 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_27 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_28 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::basic_string_add_assign_2(
                                        line,
                                        tmp_28.create(|dst| {
                                            ffi::std_add_5(
                                                dst,
                                                tmp_25.create(|dst| {
                                                    ffi::std_add_4(
                                                        dst,
                                                        tmp_24.create(|dst| {
                                                            ffi::std_add_5(
                                                                dst,
                                                                tmp_21.create(|dst| {
                                                                    ffi::std_add_4(
                                                                        dst,
                                                                        tmp_20.create(|dst| {
                                                                            ffi::std_add_6(
                                                                                dst,
                                                                                c_text(c" | "),
                                                                                leaf,
                                                                            );
                                                                        }),
                                                                        c_text(c" gpu "),
                                                                    );
                                                                }),
                                                                tmp_23.create(|dst| {
                                                                    ffi::basic_string_substr(
                                                                        dst,
                                                                        tmp_22.create(|dst| {
                                                                            ffi::std_to_string(
                                                                                dst,
                                                                                *z_2.add(
                                                                                    ZONE_GPU_MS,
                                                                                )
                                                                                .cast::<f64>(),
                                                                            );
                                                                        }),
                                                                        0i32 as u64,
                                                                        5i32 as u64,
                                                                    );
                                                                }),
                                                            );
                                                        }),
                                                        c_text(c" cpu "),
                                                    );
                                                }),
                                                tmp_27.create(|dst| {
                                                    ffi::basic_string_substr(
                                                        dst,
                                                        tmp_26.create(|dst| {
                                                            ffi::std_to_string(
                                                                dst,
                                                                *z_2.add(ZONE_CPU_MS).cast::<f64>(),
                                                            );
                                                        }),
                                                        0i32 as u64,
                                                        5i32 as u64,
                                                    );
                                                }),
                                            );
                                        }),
                                    );
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin3, 72);
                }
            }
            {
                crate::logging::Line::new(INFO, b"__", b"frame_timers.cpp", 253)
                    .text(line)
                    .newline();
            }
        }
    }
}
pub(crate) unsafe extern "C" fn frame_timers_anonymous_namespace_close_window_callback(
    _environment: Ptr,
    x: i32,
    y: i32,
) -> bool {
    unsafe {
        {
            ffi::std_less(
                view::elements::<32>(ffi::global_zone_paths()).get(x as u64),
                view::elements::<32>(ffi::global_zone_paths()).get(y as u64),
            )
        }
    }
}

static RENDER_THREAD: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
// FrameTimers::OnRenderThread
pub(crate) fn frame_timers_on_render_thread() -> bool {
    RENDER_THREAD.load(std::sync::atomic::Ordering::Acquire)
        == lichenthrope_storage::current_thread()
}

// FrameTimers::Init
pub(crate) unsafe extern "C" fn frame_timers_init() {
    unsafe {
        RENDER_THREAD.store(
            lichenthrope_storage::current_thread(),
            std::sync::atomic::Ordering::Release,
        );
        {
            *ffi::global_g_debug_groups().cast::<bool>() =
                crate::internal::config::lookup::boolean("gl_debug_groups")
                    && (ffi::use_vulkan() || (ffi::global_gl_khr_debug()));
        }
        {
            ffi::frame_timers_set_cpu_zones(crate::internal::config::lookup::boolean(
                "frame_timers_cpu",
            ));
        }
        {
            ffi::frame_timers_set_enabled(crate::internal::config::lookup::boolean("frame_timers"));
        }
    }
}

// FrameTimers::SetEnabled
pub(crate) unsafe extern "C" fn frame_timers_set_enabled(mut on: bool) {
    unsafe {
        if on && !ffi::frame_timers_anonymous_namespace_queries_available() {
            {
                crate::logging::Line::new(WARNING, b"__", b"frame_timers.cpp", 273)
                    .bytes(b"Frame timers: no timer queries (GL 3.3 / ARB_timer_query)")
                    .newline();
            }
            on = false;
        }
        if on && !(*ffi::global_g_on().cast::<bool>()) {
            *ffi::global_window_started().cast::<bool>() = false;
            *ffi::global_have_last_frame().cast::<bool>() = false;
            {
                let range2: Ptr = ffi::global_slots();
                let mut begin2: Ptr = range2;
                let end2: Ptr = range2.wrapping_offset((4i64 as isize) * 64);
                while begin2 != end2 {
                    {
                        let s: Ptr = begin2;
                        {
                            ffi::vector_clear_2(s.add(FRAME_SLOT_RECORDS));
                            *s.add(FRAME_SLOT_USED).cast::<u64>() = 0i32 as u64;
                            *s.add(FRAME_SLOT_PENDING).cast::<bool>() = false;
                        }
                    }
                    begin2 = begin2.wrapping_offset((1i32 as isize) * 64);
                }
            }
        }
        *ffi::global_g_on().cast::<bool>() = on;
        crate::job::set_measuring(on);
        CPU_ZONES.store(
            *ffi::global_g_on().cast::<bool>() && *ffi::global_g_cpu_zones().cast::<bool>(),
            std::sync::atomic::Ordering::Relaxed,
        );
        {
            crate::logging::Line::new(INFO, b"__", b"frame_timers.cpp", 287)
                .bytes(b"Frame timers ")
                .c_string(if on { c_text(c"on") } else { c_text(c"off") })
                .newline();
        }
    }
}

// FrameTimers::SetCpuZones
pub(crate) unsafe extern "C" fn frame_timers_set_cpu_zones(on: bool) {
    unsafe {
        *ffi::global_g_cpu_zones().cast::<bool>() = on;
        CPU_ZONES.store(
            *ffi::global_g_on().cast::<bool>() && *ffi::global_g_cpu_zones().cast::<bool>(),
            std::sync::atomic::Ordering::Relaxed,
        );
    }
}

// FrameTimers::BeginFrame
pub(crate) unsafe extern "C" fn frame_timers_begin_frame() {
    unsafe {
        if !(*ffi::global_g_on().cast::<bool>()) {
            return;
        }
        let now = crate::wall::now();
        if *ffi::global_have_last_frame().cast::<bool>() {
            let ms = (now - *ffi::global_last_frame().cast()).ms();
            {
                let place = ffi::global_frame_sum_ms();
                *place.cast::<f64>() = *place.cast::<f64>() + ms;
            };
            *ffi::global_frame_max_ms().cast::<f64>() = crate::math::scalar::maximum::<f64>(
                (ffi::global_frame_max_ms()).cast::<f64>().read(),
                ms,
            );
            {
                let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
                ffi::vector_push_back_5(ffi::global_frame_list(), tmp_2.put(ms as f32));
            }
            {
                let place = ffi::global_wall_frames();
                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
            };
        }
        *ffi::global_last_frame().cast() = now;
        *ffi::global_have_last_frame().cast::<bool>() = true;
        // The slot we reuse held the frame kFrames - 1 ago
        *ffi::global_slot().cast::<i32>() =
            ((*ffi::global_slot().cast::<i32>()).wrapping_add(1i32)).wrapping_rem(4i32);
        let s: Ptr = array_element::<64>(
            ffi::global_slots(),
            *ffi::global_slot().cast::<i32>() as isize,
        );
        ffi::frame_timers_anonymous_namespace_collect(s);
        ffi::vector_clear_2(s.add(FRAME_SLOT_RECORDS));
        *s.add(FRAME_SLOT_USED).cast::<u64>() = 0i32 as u64;
        *s.add(FRAME_SLOT_PENDING).cast::<bool>() = true;
        ffi::vector_clear_3(ffi::global_stack());
        if !(*ffi::global_window_started().cast::<bool>()) {
            *ffi::global_window_started().cast::<bool>() = true;
            *ffi::global_window_start().cast() = now;
        } else if (now - *ffi::global_window_start().cast()).seconds() >= 1.
            && *ffi::global_window_frames().cast::<i32>() > 0
        {
            frame_timers_anonymous_namespace_close_window(now);
        }
        {
            let place = ffi::global_cpu_frames();
            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
        };
    }
}

// FrameTimers::Begin
pub(crate) unsafe extern "C" fn frame_timers_begin(name: Ptr) {
    unsafe {
        let collapsed_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let collapsed = collapsed_storage.create(|dst| {
            frame_timers_anonymous_namespace_collapse(dst, name);
        });
        let o_storage = std::pin::pin!(Storage::<24>::new(None));
        let o = o_storage.create(|dst| {
            ffi::init_open(dst);
        });
        *o.add(OPEN_ZONE).cast::<i32>() = 1i32.wrapping_neg();
        *o.add(OPEN_Q_BEGIN).cast::<u32>() = 0i32 as u32;
        *o.add(OPEN_GROUP).cast::<bool>() = *ffi::global_g_debug_groups().cast::<bool>();
        *o.add(OPEN_CPU_ONLY).cast::<bool>() = false;
        if *o.add(OPEN_GROUP).cast::<bool>() {
            ffi::graphics_push_debug_group(
                ffi::graphics_instance(),
                view::characters(collapsed).first,
            );
        }
        if *ffi::global_g_on().cast::<bool>() {
            *o.add(OPEN_ZONE).cast::<i32>() =
                ffi::frame_timers_anonymous_namespace_zone_id(collapsed);
            *o.add(OPEN_Q_BEGIN).cast::<u32>() =
                ffi::frame_timers_anonymous_namespace_next_query(array_element::<64>(
                    ffi::global_slots(),
                    *ffi::global_slot().cast::<i32>() as isize,
                ));
            ffi::graphics_write_timestamp(
                ffi::graphics_instance(),
                *o.add(OPEN_Q_BEGIN).cast::<u32>(),
            );
            *o.add(OPEN_T0).cast() = crate::wall::now();
        }
        ffi::vector_push_back_6(ffi::global_stack(), o);
    }
}

// FrameTimers::End
pub(crate) unsafe extern "C" fn frame_timers_end() {
    unsafe {
        if view::elements::<24>(ffi::global_stack()).is_empty() {
            return;
        }
        let o_storage = std::pin::pin!(Storage::<24>::new(None));
        let o = o_storage.create(|dst| {
            copy_bytes(view::elements::<24>(ffi::global_stack()).back(), dst, 24);
        });
        ffi::vector_pop_back(ffi::global_stack());
        if (*o.add(OPEN_ZONE).cast::<i32>() >= 0i32) && *ffi::global_g_on().cast::<bool>() {
            let s: Ptr = array_element::<64>(
                ffi::global_slots(),
                *ffi::global_slot().cast::<i32>() as isize,
            );
            let q_end: u32 = ffi::frame_timers_anonymous_namespace_next_query(s);
            ffi::graphics_write_timestamp(ffi::graphics_instance(), q_end);
            {
                let tmp = std::pin::pin!(Storage::<24>::new(None));
                ffi::vector_push_back_7(
                    s.add(FRAME_SLOT_RECORDS),
                    tmp.create(|dst| {
                        {
                            zero_bytes(dst, 24);
                            *dst.add(RECORD_ZONE).cast::<i32>() = *o.add(OPEN_ZONE).cast::<i32>();
                            *dst.add(RECORD_Q_BEGIN).cast::<u32>() =
                                *o.add(OPEN_Q_BEGIN).cast::<u32>();
                            *dst.add(RECORD_Q_END).cast::<u32>() = q_end;
                            *dst.add(RECORD_CPU_MS).cast::<f64>() =
                                (*o.add(OPEN_T0).cast::<crate::wall::Time>()).elapsed().ms();
                        };
                    }),
                );
            }
        }
        if *o.add(OPEN_GROUP).cast::<bool>() {
            ffi::graphics_pop_debug_group(ffi::graphics_instance());
        }
    }
}

// FrameTimers::BeginCpu
pub(crate) unsafe extern "C" fn frame_timers_begin_cpu(key_value: Ptr, name: Ptr) -> i32 {
    unsafe {
        let parent: i32 = ffi::frame_timers_anonymous_namespace_parent_zone();
        let mut zone: i32 = 0i32;
        let mut k: u64 = 0u64;
        if key_value != NULL {
            k = (key_value as u64)
                ^ ((parent.wrapping_add(1i32) as u32) as u64).wrapping_shl(48i32 as u32);
        } else {
            // A formatted name, its digit runs collapsed in place, by its hash (FNV-1a)
            let collapsed_storage = std::pin::pin!(Storage::<192>::new(None));
            let collapsed = collapsed_storage.zeroed();
            let mut n: u64 = 0i32 as u64;
            let mut digits: bool = false;
            {
                let mut c: Ptr = name;
                while (*c.cast::<i8>() != 0i8) && (n.wrapping_add(1i32 as u64) < 192u64) {
                    {
                        if crate::text::digit((*c.cast::<i8>() as u8) as i32) != 0i32 {
                            if !digits {
                                *(array_element::<1>(collapsed, {
                                    let previous = n;
                                    n = n.wrapping_add(1u64);
                                    previous
                                }
                                    as isize))
                                .cast::<i8>() = 35i8;
                            }
                            digits = true;
                        } else {
                            *(array_element::<1>(collapsed, {
                                let previous = n;
                                n = n.wrapping_add(1u64);
                                previous
                            }
                                as isize))
                            .cast::<i8>() = *c.cast::<i8>();
                            digits = false;
                        }
                    }
                    c = c.wrapping_offset(1i32 as isize);
                }
            }
            *(array_element::<1>(collapsed, n as isize)).cast::<i8>() = 0i32 as i8;
            k = 14695981039346656037u64;
            {
                let mut i: u64 = 0i32 as u64;
                while i < n {
                    {
                        k = (k
                            ^ ((*(array_element::<1>(collapsed, i as isize)).cast::<i8>() as u8)
                                as u64))
                            .wrapping_mul(1099511628211u64);
                    }
                    i = i.wrapping_add(1u64);
                }
            }
            k = (k ^ ((parent.wrapping_add(1i32) as u32) as u64)).wrapping_mul(1099511628211u64);
        }
        let found_storage = std::pin::pin!(Storage::<8>::new(None));
        let found = found_storage.create(|dst| {
            ffi::unordered_map_find_2(dst, ffi::global_cpu_zone_keys(), (&raw mut k).cast::<u8>());
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_detail_different_2(
                found,
                tmp.create(|dst| {
                    ffi::unordered_map_end_2(dst, ffi::global_cpu_zone_keys());
                }),
            )
        } {
            zone = *ffi::node_iterator_get_2(found)
                .add(PAIR_SECOND_2)
                .cast::<i32>();
        } else {
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                zone = ffi::frame_timers_anonymous_namespace_zone_id(tmp_2.create(|dst| {
                    frame_timers_anonymous_namespace_collapse(dst, name);
                }));
            }
            *(ffi::unordered_map_at_2(ffi::global_cpu_zone_keys(), (&raw mut k).cast::<u8>()))
                .cast::<i32>() = zone;
        }
        let o_storage = std::pin::pin!(Storage::<24>::new(None));
        let o = o_storage.create(|dst| {
            ffi::init_open(dst);
        });
        *o.add(OPEN_ZONE).cast::<i32>() = zone;
        *o.add(OPEN_Q_BEGIN).cast::<u32>() = 0i32 as u32;
        *o.add(OPEN_GROUP).cast::<bool>() = false;
        *o.add(OPEN_CPU_ONLY).cast::<bool>() = true;
        *o.add(OPEN_T0).cast() = crate::wall::now();
        ffi::vector_push_back_6(ffi::global_stack(), o);
        view::elements::<24>(ffi::global_stack()).len() as i32
    }
}

// FrameTimers::EndCpu
pub(crate) unsafe extern "C" fn frame_timers_end_cpu(depth: i32) {
    unsafe {
        // (only the zone this one opened: a frame's start in between dropped it)
        if ((view::elements::<24>(ffi::global_stack()).len() as i32) != depth)
            || !(*((view::elements::<24>(ffi::global_stack()).back()).add(OPEN_CPU_ONLY))
                .cast::<bool>())
        {
            return;
        }
        let o_storage = std::pin::pin!(Storage::<24>::new(None));
        let o = o_storage.create(|dst| {
            copy_bytes(view::elements::<24>(ffi::global_stack()).back(), dst, 24);
        });
        ffi::vector_pop_back(ffi::global_stack());
        if *ffi::global_g_on().cast::<bool>() {
            let z: Ptr =
                view::elements::<40>(ffi::global_acc()).get(*o.add(OPEN_ZONE).cast::<i32>() as u64);
            *z.add(ACC_CPU_ONLY_MS).cast::<f64>() +=
                (*o.add(OPEN_T0).cast::<crate::wall::Time>()).elapsed().ms();
            {
                let place = z.add(ACC_CPU_ONLY_CALLS);
                *place.cast::<f64>() = *place.cast::<f64>() + 1.0f64;
            };
        }
    }
}

// FrameTimers::Last
pub(crate) unsafe extern "C" fn frame_timers_last(output: Ptr) -> Ptr {
    unsafe {
        ffi::init_snapshot_2(output, ffi::global_last());
        output
    }
}

// FrameTimers::DrawOverlay
pub(crate) unsafe extern "C" fn frame_timers_draw_overlay() {
    unsafe {
        if {
            !(*ffi::global_g_on().cast::<bool>())
                || !(crate::internal::config::lookup::boolean("frame_timers_overlay"))
        } {
            return;
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_gui_set_next_window_size(
                tmp_2.create(|dst| {
                    ffi::init_im_vec2(dst, 560.0f32, 420.0f32);
                }),
                IM_GUI_COND_FIRST_USE_EVER as i32,
            );
        }
        if ffi::im_gui_begin(c_text(c"Frame timers")) {
            crate::gui::dimgui::format::text(format!(
                "Frame {:.2} ms (max {:.2}), {} frames timed in {:.1} s",
                *ffi::global_last().add(SNAPSHOT_FRAME_MS).cast::<f64>(),
                *ffi::global_last().add(SNAPSHOT_FRAME_MS_MAX).cast::<f64>(),
                *ffi::global_last().add(SNAPSHOT_FRAMES).cast::<i32>(),
                *ffi::global_last().add(SNAPSHOT_WINDOW_S).cast::<f64>()
            ));
            ffi::im_gui_separator();
            ffi::im_gui_columns(4i32, c_text(c"frame_timers_columns"));
            crate::gui::dimgui::format::text("Zone");
            ffi::im_gui_next_column();
            crate::gui::dimgui::format::text("GPU ms");
            ffi::im_gui_next_column();
            crate::gui::dimgui::format::text("CPU ms");
            ffi::im_gui_next_column();
            crate::gui::dimgui::format::text("Calls");
            ffi::im_gui_next_column();
            {
                let range2: Ptr = ffi::global_last().add(SNAPSHOT_ZONES);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<72>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let z: Ptr = view::cursor(begin2);
                        {
                            let leaf_storage =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let leaf = leaf_storage.create(|dst| {
                                ffi::basic_string_substr_2(
                                    dst,
                                    z.add(ZONE_PATH),
                                    (ffi::basic_string_find_last_of(z.add(ZONE_PATH), 47i8))
                                        .wrapping_add(1i32 as u64),
                                );
                            });
                            crate::gui::dimgui::format::text(format!(
                                "{0:1$}{2}",
                                "",
                                ((*z.add(ZONE_DEPTH).cast::<i32>()).wrapping_mul(2i32))
                                    .clamp(0, 2048) as usize,
                                crate::gui::controls::string(view::characters(leaf).first)
                            ));
                            ffi::im_gui_next_column();
                            crate::gui::dimgui::format::text(format!(
                                "{:.3}",
                                *z.add(ZONE_GPU_MS).cast::<f64>()
                            ));
                            ffi::im_gui_next_column();
                            crate::gui::dimgui::format::text(format!(
                                "{:.3}",
                                *z.add(ZONE_CPU_MS).cast::<f64>()
                            ));
                            ffi::im_gui_next_column();
                            crate::gui::dimgui::format::text(format!(
                                "{:.1}",
                                *z.add(ZONE_CALLS).cast::<f64>()
                            ));
                            ffi::im_gui_next_column();
                        }
                    }
                    view::advance_cursor(begin2, 72);
                }
            }
            ffi::im_gui_columns_2(1i32);
        }
        ffi::im_gui_end();
    }
}

/// A GPU label must close on the same renderer thread, including on an
/// early return. There is no va_list and no native destructor for this guard.
#[must_use]
pub(crate) struct GpuZone {
    started: bool,
    render_thread: std::marker::PhantomData<*mut ()>,
}
impl Drop for GpuZone {
    fn drop(&mut self) {
        if self.started {
            unsafe {
                frame_timers_end();
            }
        }
    }
}

unsafe fn gpu_label(name: impl FnOnce() -> [u8; 192]) -> GpuZone {
    unsafe {
        let started = frame_timers_on_render_thread()
            && (*ffi::global_g_on().cast::<bool>() || *ffi::global_g_debug_groups().cast::<bool>());
        if started {
            frame_timers_begin(name().as_mut_ptr());
        }
        GpuZone {
            started,
            render_thread: std::marker::PhantomData,
        }
    }
}

pub(crate) unsafe fn gpu_zone(label: &'static std::ffi::CStr) -> GpuZone {
    unsafe { gpu_label(|| name_buffer(label.to_bytes())) }
}

pub(crate) unsafe fn gpu_draw(kind: Ptr, id: i32) -> GpuZone {
    unsafe { gpu_label(|| draw_label(std::ffi::CStr::from_ptr(kind.cast()).to_bytes(), id)) }
}

pub(crate) unsafe fn gpu_frame(frame: i32) -> GpuZone {
    use std::io::Write;
    unsafe {
        gpu_label(|| {
            let mut name = [0; 192];
            let _ = write!(&mut name[..191], "Draw frame {frame}");
            name
        })
    }
}

fn draw_label(kind: &[u8], id: i32) -> [u8; 192] {
    use std::io::Write;
    let mut name = name_buffer(kind);
    let _ = write!(&mut name[kind.len().min(191)..191], " {id} draw");
    name
}

// FrameTimerCpuZone::Open

// PROFILER_ZONE: a CPU-only zone (the game update), on the render thread while
// the timers and their CPU zones are on. A name without arguments is looked up by
// its address. Returns the stack depth (0: not timed)
crate::variadic::entry!(
    "_ZN17FrameTimerCpuZone4OpenEPKcz",
    frame_timer_cpu_zone_open,
    1
);
pub(crate) unsafe extern "C" fn frame_timer_cpu_zone_open(fmt: Ptr, variadic_args: Ptr) -> i32 {
    unsafe {
        if !ffi::frame_timers_on_render_thread() {
            return 0i32;
        }
        if ffi::strchr(fmt, 37i8 as i32) == NULL {
            return ffi::frame_timers_begin_cpu(fmt, fmt);
        }
        let name_storage = std::pin::pin!(Storage::<192>::new(None));
        let name = name_storage.zeroed();
        let args = variadic_args;

        ffi::vsnprintf(name, 192u64, fmt, args);

        ffi::frame_timers_begin_cpu(NULL, name)
    }
}

// FrameTimerEndCpuZone
pub(crate) unsafe extern "C" fn frame_timer_end_cpu_zone(depth: i32) {
    unsafe {
        ffi::frame_timers_end_cpu(depth);
    }
}

/// Close at the original depth even if profiling was toggled meanwhile.
#[must_use]
pub(crate) struct Zone(i32, std::marker::PhantomData<*const ()>);
impl Zone {
    fn new(depth: i32) -> Self {
        Self(depth, std::marker::PhantomData)
    }
}
#[inline]
fn cpu_capture() -> bool {
    // Asset and animation workers pass through these probes too. The render
    // thread owns the timing tree; the switch alone is shared and lock free.
    CPU_ZONES.load(std::sync::atomic::Ordering::Relaxed) && frame_timers_on_render_thread()
}
impl Drop for Zone {
    fn drop(&mut self) {
        if self.0 > 0 {
            unsafe { frame_timer_end_cpu_zone(self.0) }
        }
    }
}
#[inline]
pub(crate) fn zone(name: &'static std::ffi::CStr) -> Zone {
    unsafe {
        if !cpu_capture() {
            return Zone::new(0);
        }
        let key = c_text(name);
        Zone::new(frame_timers_begin_cpu(key, key))
    }
}

/// Generated asset names are byte strings, not necessarily UTF-8. Match
/// the fixed 192-byte buffer the timer used before the port.
fn name_buffer(raw: &[u8]) -> [u8; 192] {
    let mut out = [0u8; 192];
    let n = raw.len().min(191);
    out[..n].copy_from_slice(&raw[..n]);
    out
}

pub(crate) unsafe fn label_zone(label: Ptr) -> Zone {
    unsafe {
        if !cpu_capture() {
            return Zone::new(0);
        }
        let mut name = name_buffer(std::ffi::CStr::from_ptr(label.cast()).to_bytes());
        Zone::new(frame_timers_begin_cpu(NULL, name.as_mut_ptr()))
    }
}

pub(crate) unsafe fn draw_zone(object: impl FnOnce() -> (Ptr, i32)) -> Zone {
    unsafe {
        if !cpu_capture() {
            return Zone::new(0);
        }
        let (kind, id) = object();
        let s = std::ffi::CStr::from_ptr(kind.cast()).to_bytes();
        let mut name = draw_label(s, id);
        Zone::new(frame_timers_begin_cpu(NULL, name.as_mut_ptr()))
    }
}

// Frame counters are fixed-size. Timing samples and the tree of zone
// names must remain valid after the producer starts its next window.
pub(crate) unsafe fn snapshot_assign(dst: Ptr, src: Ptr) -> Ptr {
    if dst != src {
        unsafe {
            dst.copy_from_nonoverlapping(src, SNAPSHOT_FRAME_LIST);
            crate::view::element::Ops::plain(4)
                .assign(dst.add(SNAPSHOT_FRAME_LIST), src.add(SNAPSHOT_FRAME_LIST));
            crate::view::records::live::ZONES
                .assign(dst.add(SNAPSHOT_ZONES), src.add(SNAPSHOT_ZONES));
        }
    }
    dst
}
pub(crate) unsafe fn init_snapshot_2(dst: Ptr, src: Ptr) {
    unsafe {
        dst.copy_from_nonoverlapping(src, SNAPSHOT_FRAME_LIST);
        crate::view::element::Ops::plain(4)
            .init_copy(dst.add(SNAPSHOT_FRAME_LIST), src.add(SNAPSHOT_FRAME_LIST));
        crate::view::records::live::ZONES
            .init_copy(dst.add(SNAPSHOT_ZONES), src.add(SNAPSHOT_ZONES));
    }
}

#[unsafe(export_name = "_ZN11FrameTimers4g_onE")]
static mut G_ON: bool = false;

#[unsafe(export_name = "_ZN11FrameTimers11g_cpu_zonesE")]
static mut G_CPU_ZONES: bool = false;

#[unsafe(export_name = "_ZN11FrameTimers14g_debug_groupsE")]
static mut G_DEBUG_GROUPS: bool = false;

static CPU_ZONES: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
