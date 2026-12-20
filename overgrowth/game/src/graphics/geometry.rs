//! Graphics/geometry from Overdone. Modified and translated to Rust.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

#[rustfmt::skip]
#[path = "bindings/geometry.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, array_element, c_text, view, zero_bytes};

// circleTable
pub(crate) unsafe extern "C" fn circle_table(sint: Ptr, cost: Ptr, n: i32) {
    unsafe {
        let mut i: i32 = 0i32;
        let size: i32 = i32::wrapping_abs(n);
        let angle: f64 = (2_f64 * std::f64::consts::PI) / (n as f64);
        *sint.cast::<Ptr>() = ffi::calloc(8u64, size.wrapping_add(1i32) as u64);
        *cost.cast::<Ptr>() = ffi::calloc(8u64, size.wrapping_add(1i32) as u64);
        if (*sint.cast::<Ptr>()).is_null() || (*cost.cast::<Ptr>()).is_null() {
            ffi::og_free(*sint.cast::<Ptr>());
            *sint.cast::<Ptr>() = NULL;
            ffi::og_free(*cost.cast::<Ptr>());
            *cost.cast::<Ptr>() = NULL;
            ffi::fatal_error(
                c_text(c"Error"),
                c_text(c"Failed to allocate memory in circleTable"),
            );
        }
        {
            i = 0i32;
            while i < size {
                {
                    *(array_element::<8>(*sint.cast::<Ptr>(), i as isize)).cast::<f64>() =
                        ffi::sin(angle * (i as f64));
                    *(array_element::<8>(*cost.cast::<Ptr>(), i as isize)).cast::<f64>() =
                        ffi::cos(angle * (i as f64));
                }
                i = i.wrapping_add(1i32);
            }
        }
        *(array_element::<8>(*sint.cast::<Ptr>(), size as isize)).cast::<f64>() =
            *(*sint.cast::<Ptr>()).cast::<f64>();
        *(array_element::<8>(*cost.cast::<Ptr>(), size as isize)).cast::<f64>() =
            *(*cost.cast::<Ptr>()).cast::<f64>();
    }
}

// GetWireCylinderVertArray
pub(crate) unsafe extern "C" fn get_wire_cylinder_vert_array(slices: i32, data: Ptr) {
    unsafe {
        // x right, y up, z forward
        let rotation_step: f32 = (2.0f32 * std::f32::consts::PI) / (slices as f32);
        let radius: f32 = 0.5f32;
        let halfheight: f32 = 0.5f32;
        let center_top_storage = std::pin::pin!(Storage::<12>::new(None));
        let center_top = center_top_storage.create(|dst| {
            (view::Components::<3>([(0i32 as f32), halfheight, (0i32 as f32)])).store(dst);
        });
        let center_bottom_storage = std::pin::pin!(Storage::<12>::new(None));
        let center_bottom = center_bottom_storage.create(|dst| {
            (view::Components::<3>([(0i32 as f32), -halfheight, (0i32 as f32)])).store(dst);
        });
        ffi::vector_reserve(data, slices.wrapping_mul(2i32).wrapping_mul(10i32) as u64);
        {
            let mut i: i32 = 0i32;
            while i < slices {
                {
                    let rotation1: f32 = (i as f32) * rotation_step;
                    let rotation2: f32 = (i.wrapping_add(1i32) as f32) * rotation_step;
                    let offset1_storage = std::pin::pin!(Storage::<12>::new(None));
                    let offset1 = offset1_storage.create(|dst| {
                        (view::Components::<3>([
                            (radius * (ffi::std_cos(rotation1) - ffi::std_sin(rotation1))),
                            0.0f32,
                            (radius * (ffi::std_sin(rotation1) + ffi::std_cos(rotation1))),
                        ]))
                        .store(dst);
                    });
                    let point_top1_storage = std::pin::pin!(Storage::<12>::new(None));
                    let point_top1 = point_top1_storage.create(|dst| {
                        view::Components::<3>::load(offset1)
                            .add(view::Components::<3>::load(center_top))
                            .store(dst);
                    });
                    let point_bottom1_storage = std::pin::pin!(Storage::<12>::new(None));
                    let point_bottom1 = point_bottom1_storage.create(|dst| {
                        view::Components::<3>::load(offset1)
                            .add(view::Components::<3>::load(center_bottom))
                            .store(dst);
                    });
                    let offset2_storage = std::pin::pin!(Storage::<12>::new(None));
                    let offset2 = offset2_storage.create(|dst| {
                        (view::Components::<3>([
                            (radius * (ffi::std_cos(rotation2) - ffi::std_sin(rotation2))),
                            0.0f32,
                            (radius * (ffi::std_sin(rotation2) + ffi::std_cos(rotation2))),
                        ]))
                        .store(dst);
                    });
                    let point_top2_storage = std::pin::pin!(Storage::<12>::new(None));
                    let point_top2 = point_top2_storage.create(|dst| {
                        view::Components::<3>::load(offset2)
                            .add(view::Components::<3>::load(center_top))
                            .store(dst);
                    });
                    let point_bottom2_storage = std::pin::pin!(Storage::<12>::new(None));
                    let point_bottom2 = point_bottom2_storage.create(|dst| {
                        view::Components::<3>::load(offset2)
                            .add(view::Components::<3>::load(center_bottom))
                            .store(dst);
                    });
                    ffi::vector_push_back(data, center_top);
                    ffi::vector_push_back(data, point_top1);
                    ffi::vector_push_back(data, point_top1);
                    ffi::vector_push_back(data, point_top2);
                    ffi::vector_push_back(data, point_top1);
                    ffi::vector_push_back(data, point_bottom1);
                    ffi::vector_push_back(data, point_bottom1);
                    ffi::vector_push_back(data, point_bottom2);
                    ffi::vector_push_back(data, point_bottom1);
                    ffi::vector_push_back(data, center_bottom);
                }
                i = i.wrapping_add(1i32);
            }
        }
    }
}

// GetWireBoxVertArray
pub(crate) unsafe extern "C" fn get_wire_box_vert_array(data: Ptr) {
    unsafe {
        let corners_storage = std::pin::pin!(Storage::<96>::new(None));
        let corners = corners_storage.create(|dst| {
            {
                zero_bytes(dst, 96);
                (view::Components::<3>([0.5f32, 0.5f32, 0.5f32])).store(dst.add(0));
                (view::Components::<3>([0.5f32, 0.5f32, -0.5f32])).store(dst.add(12));
                (view::Components::<3>([-0.5f32, 0.5f32, -0.5f32])).store(dst.add(24));
                (view::Components::<3>([-0.5f32, 0.5f32, 0.5f32])).store(dst.add(36));
                (view::Components::<3>([0.5f32, -0.5f32, 0.5f32])).store(dst.add(48));
                (view::Components::<3>([0.5f32, -0.5f32, -0.5f32])).store(dst.add(60));
                (view::Components::<3>([-0.5f32, -0.5f32, -0.5f32])).store(dst.add(72));
                (view::Components::<3>([-0.5f32, -0.5f32, 0.5f32])).store(dst.add(84));
            };
        });
        // We start with spinning around the top and the bottom.
        {
            let mut i: i32 = 1i32;
            while i <= 4i32 {
                {
                    let prev_index: i32 = i.wrapping_sub(1i32);
                    let cur_index: i32 = i.wrapping_rem(4i32);
                    ffi::vector_push_back(data, array_element::<12>(corners, prev_index as isize));
                    ffi::vector_push_back(data, array_element::<12>(corners, cur_index as isize));
                }
                i = i.wrapping_add(1i32);
            }
        }
        {
            let mut i_2: i32 = 1i32;
            while i_2 <= 4i32 {
                {
                    let prev_index_2: i32 = 4i32.wrapping_add(i_2).wrapping_sub(1i32);
                    let cur_index_2: i32 = 4i32.wrapping_add(i_2.wrapping_rem(4i32));
                    ffi::vector_push_back(
                        data,
                        array_element::<12>(corners, prev_index_2 as isize),
                    );
                    ffi::vector_push_back(data, array_element::<12>(corners, cur_index_2 as isize));
                }
                i_2 = i_2.wrapping_add(1i32);
            }
        }
        // Then we match each bottom point with the one right above.
        {
            let mut i_3: i32 = 0i32;
            while i_3 < 4i32 {
                {
                    ffi::vector_push_back(data, array_element::<12>(corners, i_3 as isize));
                    ffi::vector_push_back(
                        data,
                        array_element::<12>(corners, i_3.wrapping_add(4i32) as isize),
                    );
                }
                i_3 = i_3.wrapping_add(1i32);
            }
        }
    }
}

// GetWireSphereVertArray

// Get interleaved vert array (3 verts) for GL_LINES
pub(crate) unsafe extern "C" fn get_wire_sphere_vert_array(
    radius: f64,
    slices: i32,
    stacks: i32,
    data: Ptr,
) {
    unsafe {
        let mut r: f64 = 0.0f64;
        let mut x: f64 = 0.0f64;
        let mut y: f64 = 0.0f64;
        let mut z: f64 = 0.0f64;
        let mut sint1: Ptr = NULL;
        let mut cost1: Ptr = NULL;
        let mut sint2: Ptr = NULL;
        let mut cost2: Ptr = NULL;
        ffi::circle_table(
            (&raw mut sint1).cast::<u8>(),
            (&raw mut cost1).cast::<u8>(),
            slices.wrapping_neg(),
        );
        ffi::circle_table(
            (&raw mut sint2).cast::<u8>(),
            (&raw mut cost2).cast::<u8>(),
            stacks.wrapping_mul(2i32),
        );
        {
            let mut i: i32 = 1i32;
            while i < stacks {
                {
                    z = *(array_element::<8>(cost2, i as isize)).cast::<f64>();
                    r = *(array_element::<8>(sint2, i as isize)).cast::<f64>();
                    {
                        let mut j: i32 = 0i32;
                        while j <= slices {
                            {
                                x = *(array_element::<8>(cost1, j as isize)).cast::<f64>();
                                y = *(array_element::<8>(sint1, j as isize)).cast::<f64>();
                                {
                                    let tmp = std::pin::pin!(Storage::<4>::new(None));
                                    ffi::vector_push_back_2(
                                        data,
                                        tmp.put(((x * r) * radius) as f32),
                                    );
                                }
                                {
                                    let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
                                    ffi::vector_push_back_2(
                                        data,
                                        tmp_2.put(((y * r) * radius) as f32),
                                    );
                                }
                                {
                                    let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
                                    ffi::vector_push_back_2(data, tmp_3.put((z * radius) as f32));
                                }
                                if (j != 0i32) && (j != slices) {
                                    {
                                        let tmp_4 = std::pin::pin!(Storage::<4>::new(None));
                                        ffi::vector_push_back_2(
                                            data,
                                            tmp_4.put(((x * r) * radius) as f32),
                                        );
                                    }
                                    {
                                        let tmp_5 = std::pin::pin!(Storage::<4>::new(None));
                                        ffi::vector_push_back_2(
                                            data,
                                            tmp_5.put(((y * r) * radius) as f32),
                                        );
                                    }
                                    {
                                        let tmp_6 = std::pin::pin!(Storage::<4>::new(None));
                                        ffi::vector_push_back_2(
                                            data,
                                            tmp_6.put((z * radius) as f32),
                                        );
                                    }
                                }
                            }
                            j = j.wrapping_add(1i32);
                        }
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        {
            let mut i_2: i32 = 0i32;
            while i_2 < slices {
                {
                    {
                        let mut j_2: i32 = 0i32;
                        while j_2 <= stacks {
                            {
                                x = *(array_element::<8>(cost1, i_2 as isize)).cast::<f64>()
                                    * *(array_element::<8>(sint2, j_2 as isize)).cast::<f64>();
                                y = *(array_element::<8>(sint1, i_2 as isize)).cast::<f64>()
                                    * *(array_element::<8>(sint2, j_2 as isize)).cast::<f64>();
                                z = *(array_element::<8>(cost2, j_2 as isize)).cast::<f64>();
                                {
                                    let tmp_7 = std::pin::pin!(Storage::<4>::new(None));
                                    ffi::vector_push_back_2(data, tmp_7.put((x * radius) as f32));
                                }
                                {
                                    let tmp_8 = std::pin::pin!(Storage::<4>::new(None));
                                    ffi::vector_push_back_2(data, tmp_8.put((y * radius) as f32));
                                }
                                {
                                    let tmp_9 = std::pin::pin!(Storage::<4>::new(None));
                                    ffi::vector_push_back_2(data, tmp_9.put((z * radius) as f32));
                                }
                                if (j_2 != 0i32) && (j_2 != stacks) {
                                    {
                                        let tmp_10 = std::pin::pin!(Storage::<4>::new(None));
                                        ffi::vector_push_back_2(
                                            data,
                                            tmp_10.put((x * radius) as f32),
                                        );
                                    }
                                    {
                                        let tmp_11 = std::pin::pin!(Storage::<4>::new(None));
                                        ffi::vector_push_back_2(
                                            data,
                                            tmp_11.put((y * radius) as f32),
                                        );
                                    }
                                    {
                                        let tmp_12 = std::pin::pin!(Storage::<4>::new(None));
                                        ffi::vector_push_back_2(
                                            data,
                                            tmp_12.put((z * radius) as f32),
                                        );
                                    }
                                }
                            }
                            j_2 = j_2.wrapping_add(1i32);
                        }
                    }
                }
                i_2 = i_2.wrapping_add(1i32);
            }
        }
        ffi::og_free(sint1);
        ffi::og_free(cost1);
        ffi::og_free(sint2);
        ffi::og_free(cost2);
    }
}
