//! Objects/group from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: group.cpp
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
#[path = "bindings/group.rs"]
mod ffi;
use crate::{Ptr, Storage, array_element, c_text, copy_bytes, view};

const GROUP_CHILD_TRANSFORMS_NEED_UPDATE: usize = 672;
const GROUP_CHILD_MOVED: usize = 673;
const OBJECT_BOX: usize = 64;
const BOX_DIMS: usize = 12;
const OBJECT_SELECTED: usize = 352;
const GROUP_CHILDREN: usize = 648;
const CHILD_DIRECT_PTR: usize = 0;
const ENTITY_DESCRIPTION_CHILDREN: usize = 0;
const CHILD_REL_ROTATION: usize = 20;
const CHILD_REL_TRANSLATION: usize = 8;
const OBJECT_TRANSLATION: usize = 556;
const OBJECT_SCALE: usize = 544;
const CHILD_REL_SCALE: usize = 36;
const OBJECT_ENABLED: usize = 45;
const FINALIZE_LOADED_CONNECTIONS: u32 = 6u32;
const ERROR: u32 = 16u32;
const EDF_VERSION: u32 = 5u32;
const GROUP: u32 = 29u32;
const PREFAB: u32 = 43u32;
const SET_COLOR: u32 = 4u32;

// Group::Group
pub(crate) unsafe extern "C" fn initialize_group_group(this: Ptr) {
    unsafe {
        *this.add(GROUP_CHILD_TRANSFORMS_NEED_UPDATE).cast::<bool>() = false;
        *this.add(GROUP_CHILD_MOVED).cast::<bool>() = false;
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp.create(|dst| {
                (view::Components::<3>::splat(1.0f32)).store(dst);
            }))
            .store(this.add(OBJECT_BOX).add(BOX_DIMS));
        }
    }
}

// Group::Initialize
pub(crate) unsafe extern "C" fn group_initialize(_this: Ptr) -> bool {
    true
}

// Group::lineCheck
pub(crate) unsafe extern "C" fn group_line_check(
    this: Ptr,
    start: Ptr,
    end: Ptr,
    point: Ptr,
    normal: Ptr,
) -> i32 {
    unsafe {
        if *this.add(OBJECT_SELECTED).cast::<u32>() != 0u32 {
            return ffi::object_line_check_editor_cube(this, start, end, point, normal);
        }
        1i32.wrapping_neg()
    }
}

// Group::GetChildren
pub(crate) unsafe extern "C" fn group_get_children(this: Ptr, ret_children: Ptr) {
    unsafe {
        ffi::vector_resize(
            ret_children,
            view::elements::<48>(this.add(GROUP_CHILDREN)).len(),
        );
        {
            let mut i: i32 = 0i32;
            let len: i32 = view::elements::<48>(this.add(GROUP_CHILDREN)).len() as i32;
            while i < len {
                {
                    *(ffi::vector_at(ret_children, i as u64)).cast::<Ptr>() =
                        *((view::elements::<48>(this.add(GROUP_CHILDREN)).get(i as u64))
                            .add(CHILD_DIRECT_PTR))
                        .cast::<Ptr>();
                }
                i = i.wrapping_add(1i32);
            }
        }
    }
}

// Group::GetBottomUpCompleteChildren
pub(crate) unsafe extern "C" fn group_get_bottom_up_complete_children(
    this: Ptr,
    ret_children: Ptr,
) {
    unsafe {
        {
            let range1: Ptr = this.add(GROUP_CHILDREN);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let i: Ptr = view::cursor(begin1);
                    {
                        let mut obj: Ptr = *i.add(CHILD_DIRECT_PTR).cast::<Ptr>();
                        ffi::object_get_bottom_up_complete_children(obj, ret_children);
                        ffi::vector_push_back(ret_children, (&raw mut obj).cast::<u8>());
                    }
                }
                view::advance_cursor(begin1, 48);
            }
        }
    }
}

// Group::GetTopDownCompleteChildren
pub(crate) unsafe extern "C" fn group_get_top_down_complete_children(this: Ptr, ret_children: Ptr) {
    unsafe {
        {
            let range1: Ptr = this.add(GROUP_CHILDREN);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let i: Ptr = view::cursor(begin1);
                    {
                        let mut obj: Ptr = *i.add(CHILD_DIRECT_PTR).cast::<Ptr>();
                        ffi::vector_push_back(ret_children, (&raw mut obj).cast::<u8>());
                    }
                }
                view::advance_cursor(begin1, 48);
            }
        }
        {
            let range1_2: Ptr = this.add(GROUP_CHILDREN);
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1_2).first);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1_2).last);
            });
            while view::cursor(begin1_2) != view::cursor(end1_2) {
                {
                    let i_2: Ptr = view::cursor(begin1_2);
                    {
                        let obj_2: Ptr = *i_2.add(CHILD_DIRECT_PTR).cast::<Ptr>();
                        ffi::object_get_top_down_complete_children(obj_2, ret_children);
                    }
                }
                view::advance_cursor(begin1_2, 48);
            }
        }
    }
}

// Group::ChildLost
pub(crate) unsafe extern "C" fn group_child_lost(this: Ptr, obj: Ptr) {
    unsafe {
        {
            let mut i: i32 = 0i32;
            let len: i32 = view::elements::<48>(this.add(GROUP_CHILDREN)).len() as i32;
            'cycle_1: while i < len {
                {
                    if *((view::elements::<48>(this.add(GROUP_CHILDREN)).get(i as u64))
                        .add(CHILD_DIRECT_PTR))
                    .cast::<Ptr>()
                        == obj
                    {
                        *((view::elements::<48>(this.add(GROUP_CHILDREN)).get(i as u64))
                            .add(CHILD_DIRECT_PTR))
                        .cast::<Ptr>() = *((view::elements::<48>(this.add(GROUP_CHILDREN)).back())
                            .add(CHILD_DIRECT_PTR))
                        .cast::<Ptr>();
                        ffi::vector_resize_2(
                            this.add(GROUP_CHILDREN),
                            (view::elements::<48>(this.add(GROUP_CHILDREN)).len())
                                .wrapping_sub(1i32 as u64),
                        );
                        break 'cycle_1;
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        *this.add(GROUP_CHILD_MOVED).cast::<bool>() = true;
        crate::main::scenegraph::placements::changed();
    }
}

// Group::FinalizeLoadedConnections
pub(crate) unsafe extern "C" fn group_finalize_loaded_connections(this: Ptr) {
    unsafe {
        ffi::object_finalize_loaded_connections(this);
        {
            let range1: Ptr = this.add(GROUP_CHILDREN);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let i: Ptr = view::cursor(begin1);
                    {
                        ffi::object_receive_object_message(
                            *i.add(CHILD_DIRECT_PTR).cast::<Ptr>(),
                            FINALIZE_LOADED_CONNECTIONS,
                        );
                    }
                }
                view::advance_cursor(begin1, 48);
            }
        }
    }
}

// Group::SetFromDesc
pub(crate) unsafe extern "C" fn group_set_from_desc(this: Ptr, desc: Ptr) -> bool {
    unsafe {
        let ret: bool = ffi::object_set_from_desc(this, desc);
        if ret {
            {
                let range2: Ptr = desc.add(ENTITY_DESCRIPTION_CHILDREN);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<48>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<48>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let new_desc_storage =
                            std::pin::pin!(Storage::<48>::new(Some(ffi::drop_entity_description)));
                        let new_desc = new_desc_storage.create(|dst| {
                            ffi::init_entity_description(dst, view::cursor(begin2));
                        });
                        {
                            let obj: Ptr = ffi::create_object_from_desc(new_desc);
                            if !obj.is_null() {
                                ffi::object_set_parent(obj, this);
                                ffi::vector_resize_2(
                                    this.add(GROUP_CHILDREN),
                                    (view::elements::<48>(this.add(GROUP_CHILDREN)).len())
                                        .wrapping_add(1i32 as u64),
                                );
                                *((view::elements::<48>(this.add(GROUP_CHILDREN)).back())
                                    .add(CHILD_DIRECT_PTR))
                                .cast::<Ptr>() = obj;
                            } else {
                                {
                                    crate::logging::Line::new(ERROR, b"__", b"group.cpp", 114)
                                        .bytes(b"Failed constructing child to Group")
                                        .newline();
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin2, 48);
                }
            }
            let version_edf: Ptr = ffi::entity_description_get_field(desc, EDF_VERSION);
            if version_edf.is_null() {
                ffi::group_init_shape(this);
            }
            ffi::group_init_rel_mats(this);
        }
        ret
    }
}

// Group::GetDesc
pub(crate) unsafe extern "C" fn group_get_desc(this: Ptr, desc: Ptr) {
    unsafe {
        ffi::object_get_desc(this, desc);
        {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            ffi::entity_description_add_int(desc, EDF_VERSION, tmp.put(1i32));
        }
        {
            let range1: Ptr = this.add(GROUP_CHILDREN);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let i: Ptr = view::cursor(begin1);
                    {
                        let obj: Ptr = *i.add(CHILD_DIRECT_PTR).cast::<Ptr>();
                        if !obj.is_null() {
                            if obj == this {
                                ffi::fatal_error(
                                    c_text(c"Error"),
                                    c_text(c"Group %d: GetDesc() including copy of itself"),
                                    ffi::object_get_id(this),
                                );
                            }
                            ffi::vector_resize_3(
                                desc.add(ENTITY_DESCRIPTION_CHILDREN),
                                (view::elements::<48>(desc.add(ENTITY_DESCRIPTION_CHILDREN)).len())
                                    .wrapping_add(1i32 as u64),
                            );
                            ffi::object_get_desc_2(
                                obj,
                                view::elements::<48>(desc.add(ENTITY_DESCRIPTION_CHILDREN)).back(),
                            );
                        }
                    }
                }
                view::advance_cursor(begin1, 48);
            }
        }
    }
}

// Group::InitRelMats
pub(crate) unsafe extern "C" fn group_init_rel_mats(this: Ptr) {
    unsafe {
        {
            let range1: Ptr = this.add(GROUP_CHILDREN);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let i: Ptr = view::cursor(begin1);
                    {
                        let obj: Ptr = *i.add(CHILD_DIRECT_PTR).cast::<Ptr>();
                        if (!obj.is_null()
                            && (((ffi::object_get_type(obj) as i32) == (GROUP as i32))
                                || ((ffi::object_get_type(obj) as i32) == (PREFAB as i32))))
                            && !(ffi::object_selected(obj) != 0u32)
                        {
                            let child_group: Ptr = obj;
                            ffi::group_init_rel_mats(child_group);
                        }
                    }
                }
                view::advance_cursor(begin1, 48);
            }
        }
        // Get child transforms relative to group transform
        {
            let range1_2: Ptr = this.add(GROUP_CHILDREN);
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1_2).first);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1_2).last);
            });
            while view::cursor(begin1_2) != view::cursor(end1_2) {
                {
                    let i_2: Ptr = view::cursor(begin1_2);
                    {
                        let child: Ptr = i_2;
                        let obj_2: Ptr = *i_2.add(CHILD_DIRECT_PTR).cast::<Ptr>();
                        if !obj_2.is_null() {
                            {
                                let tmp = std::pin::pin!(Storage::<16>::new(None));
                                let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
                                ffi::quaternion_assign(
                                    child.add(CHILD_REL_ROTATION),
                                    tmp_2.create(|dst| {
                                        ffi::star(
                                            dst,
                                            tmp.create(|dst| {
                                                ffi::invert(dst, ffi::object_get_rotation(this));
                                            }),
                                            ffi::object_get_rotation(obj_2),
                                        );
                                    }),
                                );
                            }
                            {
                                let tmp_3 = std::pin::pin!(Storage::<16>::new(None));
                                let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
                                let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
                                let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
                                view::Components::<3>::load(tmp_6.create(|dst| {
                                    view::Components::<3>::load(tmp_5.create(|dst| {
                                        ffi::star_2(
                                            dst,
                                            tmp_3.create(|dst| {
                                                ffi::invert(dst, ffi::object_get_rotation(this));
                                            }),
                                            tmp_4.create(|dst| {
                                                view::Components::<3>::load(
                                                    ffi::object_get_translation(obj_2),
                                                )
                                                .sub(view::Components::<3>::load(
                                                    this.add(OBJECT_TRANSLATION),
                                                ))
                                                .store(dst);
                                            }),
                                        );
                                    }))
                                    .div(view::Components::<3>::load(this.add(OBJECT_SCALE)))
                                    .store(dst);
                                }))
                                .store(child.add(CHILD_REL_TRANSLATION));
                            }
                            {
                                let tmp_7 = std::pin::pin!(Storage::<12>::new(None));
                                let tmp_8 = std::pin::pin!(Storage::<12>::new(None));
                                view::Components::<3>::load(tmp_8.create(|dst| {
                                    ffi::star_2(
                                        dst,
                                        child.add(CHILD_REL_ROTATION),
                                        tmp_7.create(|dst| {
                                            view::Components::<3>::load(ffi::object_get_scale(
                                                obj_2,
                                            ))
                                            .div(view::Components::<3>::load(
                                                this.add(OBJECT_SCALE),
                                            ))
                                            .store(dst);
                                        }),
                                    );
                                }))
                                .store(child.add(CHILD_REL_SCALE));
                            }
                        }
                    }
                }
                view::advance_cursor(begin1_2, 48);
            }
        }
    }
}

// Group::InitShape
pub(crate) unsafe extern "C" fn group_init_shape(this: Ptr) {
    unsafe {
        if view::elements::<48>(this.add(GROUP_CHILDREN)).is_empty() {
            return;
        }
        {
            let range1: Ptr = this.add(GROUP_CHILDREN);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let i: Ptr = view::cursor(begin1);
                    {
                        let obj: Ptr = *i.add(CHILD_DIRECT_PTR).cast::<Ptr>();
                        if (!obj.is_null()
                            && (((ffi::object_get_type(obj) as i32) == (GROUP as i32))
                                || ((ffi::object_get_type(obj) as i32) == (PREFAB as i32))))
                            && !(ffi::object_selected(obj) != 0u32)
                        {
                            let child_group: Ptr = obj;
                            ffi::group_init_shape(child_group);
                        }
                    }
                }
                view::advance_cursor(begin1, 48);
            }
        }
        // Get bounding box points of children
        static mut max_points: i32 = 800i32;
        let mut num_points: i32 = 0i32;
        let points_storage = std::pin::pin!(Storage::<9600>::new(None));
        let points = points_storage.create(|dst| crate::math::values::clear::<2400>(dst));
        {
            let range1_2: Ptr = this.add(GROUP_CHILDREN);
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1_2).first);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1_2).last);
            });
            while view::cursor(begin1_2) != view::cursor(end1_2) {
                {
                    let i_2: Ptr = view::cursor(begin1_2);
                    {
                        if num_points <= max_points.wrapping_sub(8i32) {
                            let obj_2: Ptr = *i_2.add(CHILD_DIRECT_PTR).cast::<Ptr>();
                            if !obj_2.is_null() {
                                {
                                    let mut j: i32 = 0i32;
                                    while j < 8i32 {
                                        {
                                            {
                                                let tmp = std::pin::pin!(Storage::<12>::new(None));
                                                let tmp_2 =
                                                    std::pin::pin!(Storage::<12>::new(None));
                                                view::Components::<3>::load(tmp_2.create(|dst| {
                                                    ffi::mat4_star(
                                                        ffi::object_get_transform(obj_2),
                                                        tmp.create(|dst| {
                                                            ffi::box_get_point(
                                                                obj_2.add(OBJECT_BOX),
                                                                j,
                                                            )
                                                            .store(dst);
                                                        }),
                                                    )
                                                    .store(dst);
                                                }))
                                                .store(array_element::<12>(
                                                    points,
                                                    num_points.wrapping_add(j) as isize,
                                                ));
                                            }
                                        }
                                        j = j.wrapping_add(1i32);
                                    }
                                }
                                num_points = num_points.wrapping_add(8i32);
                            }
                        }
                    }
                }
                view::advance_cursor(begin1_2, 48);
            }
        }
        // Get axis-aligned bounds of child bbox points
        let min_storage = std::pin::pin!(Storage::<12>::new(None));
        let min = min_storage.create(|dst| {
            (view::Components::<3>::splat(3.402_823_5E38_f32)).store(dst);
        });
        let max_storage = std::pin::pin!(Storage::<12>::new(None));
        let max = max_storage.create(|dst| {
            (view::Components::<3>::splat(-3.402_823_5E38_f32)).store(dst);
        });
        {
            let mut i_3: i32 = 0i32;
            while i_3 < num_points {
                {
                    {
                        let mut j_2: i32 = 0i32;
                        while j_2 < 3i32 {
                            {
                                *(min.wrapping_offset((j_2 as isize).wrapping_mul(4)))
                                    .cast::<f32>() = crate::math::scalar::minimum::<f32>(
                                    (min.wrapping_offset((j_2 as isize).wrapping_mul(4)))
                                        .cast::<f32>()
                                        .read(),
                                    ((array_element::<12>(points, i_3 as isize))
                                        .wrapping_offset((j_2 as isize).wrapping_mul(4)))
                                    .cast::<f32>()
                                    .read(),
                                );
                                *(max.wrapping_offset((j_2 as isize).wrapping_mul(4)))
                                    .cast::<f32>() = crate::math::scalar::maximum::<f32>(
                                    (max.wrapping_offset((j_2 as isize).wrapping_mul(4)))
                                        .cast::<f32>()
                                        .read(),
                                    ((array_element::<12>(points, i_3 as isize))
                                        .wrapping_offset((j_2 as isize).wrapping_mul(4)))
                                    .cast::<f32>()
                                    .read(),
                                );
                            }
                            j_2 = j_2.wrapping_add(1i32);
                        }
                    }
                }
                i_3 = i_3.wrapping_add(1i32);
            }
        }
        // Set group shape to axis-aligned bbox
        {
            let tmp_3 = std::pin::pin!(Storage::<16>::new(None));
            ffi::object_set_rotation(
                this,
                tmp_3.create(|dst| {
                    ffi::init_quaternion(dst);
                }),
            );
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
            ffi::object_set_translation(
                this,
                tmp_5.create(|dst| {
                    ffi::star_3(
                        dst,
                        tmp_4.create(|dst| {
                            view::Components::<3>::load(min)
                                .add(view::Components::<3>::load(max))
                                .store(dst);
                        }),
                        0.5f32,
                    );
                }),
            );
        }
        let scale_storage = std::pin::pin!(Storage::<12>::new(None));
        let scale = scale_storage.create(|dst| {
            view::Components::<3>::load(max)
                .sub(view::Components::<3>::load(min))
                .store(dst);
        });
        // Inflate scale so nested groups are within each other instead of overlapping
        // (if InitShape() is called in order from child to parent)
        // Also avoids scale[i] == 0.0 which can cause divide-by-zero elsewhere
        static mut scale_inflate: f32 = 0.01_f32;
        {
            let mut i_4: i32 = 0i32;
            while i_4 < 3i32 {
                {
                    {
                        let place = scale.wrapping_offset((i_4 as isize).wrapping_mul(4));
                        *place.cast::<f32>() = *place.cast::<f32>()
                            + (scale_inflate
                                * (if *(scale.wrapping_offset((i_4 as isize).wrapping_mul(4)))
                                    .cast::<f32>()
                                    < 0.0f32
                                {
                                    -1.0f32
                                } else {
                                    1.0f32
                                }));
                    };
                }
                i_4 = i_4.wrapping_add(1i32);
            }
        }
        ffi::object_set_scale(this, scale);
    }
}

pub(crate) unsafe fn resolve_placement(this: Ptr) {
    unsafe {
        if *this.add(GROUP_CHILD_MOVED).cast::<bool>() {
            ffi::group_init_shape(this);
            ffi::group_init_rel_mats(this);
            *this.add(GROUP_CHILD_MOVED).cast::<bool>() = false;
        }
        if *this.add(GROUP_CHILD_TRANSFORMS_NEED_UPDATE).cast::<bool>() {
            ffi::group_propagate_transforms_down(this, false);
        }
    }
}

// Group::PreDrawFrame
pub(crate) unsafe extern "C" fn group_pre_draw_frame(this: Ptr, curr_game_time: f32) {
    unsafe {
        if *ffi::global_g_debug_runtime_disable_group_pre_draw_frame().cast::<bool>() {
            return;
        }
        if !crate::main::scenegraph::placements::controlled() {
            resolve_placement(this);
        }
        {
            let range1: Ptr = this.add(GROUP_CHILDREN);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let child: Ptr = view::cursor(begin1);
                    {
                        let obj: Ptr = *child.add(CHILD_DIRECT_PTR).cast::<Ptr>();
                        if !obj.is_null() {
                            ffi::object_pre_draw_frame(obj, curr_game_time);
                        }
                    }
                }
                view::advance_cursor(begin1, 48);
            }
        }
    }
}

// Group::SetTranslationRotationFast
pub(crate) unsafe extern "C" fn group_set_translation_rotation_fast(
    this: Ptr,
    trans: Ptr,
    rotation: Ptr,
) {
    unsafe {
        ffi::object_set_translation_rotation_fast(this, trans, rotation);
        ffi::group_propagate_transforms_down_fast(this, false);
    }
}

// Group::PropagateTransformsDownFast
pub(crate) unsafe extern "C" fn group_propagate_transforms_down_fast(this: Ptr, deep: bool) {
    unsafe {
        {
            let range1: Ptr = this.add(GROUP_CHILDREN);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let child: Ptr = view::cursor(begin1);
                    {
                        let obj: Ptr = *child.add(CHILD_DIRECT_PTR).cast::<Ptr>();
                        if !obj.is_null() {
                            {
                                let tmp = std::pin::pin!(Storage::<12>::new(None));
                                let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                                let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                                let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
                                ffi::object_set_translation_rotation_fast_2(
                                    obj,
                                    tmp_3.create(|dst| {
                                        view::Components::<3>::load(this.add(OBJECT_TRANSLATION))
                                            .add(view::Components::<3>::load(tmp_2.create(|dst| {
                                                ffi::star_2(
                                                    dst,
                                                    ffi::object_get_rotation(this),
                                                    tmp.create(|dst| {
                                                        view::Components::<3>::load(
                                                            this.add(OBJECT_SCALE),
                                                        )
                                                        .mul(view::Components::<3>::load(
                                                            child.add(CHILD_REL_TRANSLATION),
                                                        ))
                                                        .store(dst);
                                                    }),
                                                );
                                            })))
                                            .store(dst);
                                    }),
                                    tmp_4.create(|dst| {
                                        ffi::star(
                                            dst,
                                            ffi::object_get_rotation(this),
                                            child.add(CHILD_REL_ROTATION),
                                        );
                                    }),
                                );
                            }
                            if deep && ffi::object_is_group_derived(obj) {
                                let group: Ptr = obj;
                                ffi::group_propagate_transforms_down_fast(group, deep);
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 48);
            }
        }
    }
}

// Group::PropagateTransformsDown
pub(crate) unsafe extern "C" fn group_propagate_transforms_down(this: Ptr, deep: bool) {
    unsafe {
        {
            let range1: Ptr = this.add(GROUP_CHILDREN);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let child: Ptr = view::cursor(begin1);
                    {
                        let obj: Ptr = *child.add(CHILD_DIRECT_PTR).cast::<Ptr>();
                        if !obj.is_null() {
                            {
                                let tmp = std::pin::pin!(Storage::<16>::new(None));
                                let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                                let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                                ffi::object_set_scale(
                                    obj,
                                    tmp_3.create(|dst| {
                                        view::Components::<3>::load(tmp_2.create(|dst| {
                                            ffi::star_2(
                                                dst,
                                                tmp.create(|dst| {
                                                    ffi::invert(dst, child.add(CHILD_REL_ROTATION));
                                                }),
                                                child.add(CHILD_REL_SCALE),
                                            );
                                        }))
                                        .mul(view::Components::<3>::load(this.add(OBJECT_SCALE)))
                                        .store(dst);
                                    }),
                                );
                            }
                            {
                                let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
                                ffi::object_set_rotation(
                                    obj,
                                    tmp_4.create(|dst| {
                                        ffi::star(
                                            dst,
                                            ffi::object_get_rotation(this),
                                            child.add(CHILD_REL_ROTATION),
                                        );
                                    }),
                                );
                            }
                            {
                                let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
                                let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
                                let tmp_7 = std::pin::pin!(Storage::<12>::new(None));
                                ffi::object_set_translation(
                                    obj,
                                    tmp_7.create(|dst| {
                                        view::Components::<3>::load(this.add(OBJECT_TRANSLATION))
                                            .add(view::Components::<3>::load(tmp_6.create(|dst| {
                                                ffi::star_2(
                                                    dst,
                                                    ffi::object_get_rotation(this),
                                                    tmp_5.create(|dst| {
                                                        view::Components::<3>::load(
                                                            this.add(OBJECT_SCALE),
                                                        )
                                                        .mul(view::Components::<3>::load(
                                                            child.add(CHILD_REL_TRANSLATION),
                                                        ))
                                                        .store(dst);
                                                    }),
                                                );
                                            })))
                                            .store(dst);
                                    }),
                                );
                            }
                            if deep && ffi::object_is_group_derived(obj) {
                                let group: Ptr = obj;
                                ffi::group_propagate_transforms_down(group, deep);
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 48);
            }
        }
        *this.add(GROUP_CHILD_TRANSFORMS_NEED_UPDATE).cast::<bool>() = false;
        *this.add(GROUP_CHILD_MOVED).cast::<bool>() = false;
    }
}

// Group::PreDrawCamera
pub(crate) unsafe extern "C" fn group_pre_draw_camera(this: Ptr, curr_game_time: f32) {
    unsafe {
        if *ffi::global_g_debug_runtime_disable_group_pre_draw_camera().cast::<bool>() {
            return;
        }
        {
            let range1: Ptr = this.add(GROUP_CHILDREN);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let child: Ptr = view::cursor(begin1);
                    {
                        let obj: Ptr = *child.add(CHILD_DIRECT_PTR).cast::<Ptr>();
                        if !obj.is_null() {
                            ffi::object_pre_draw_camera(obj, curr_game_time);
                        }
                    }
                }
                view::advance_cursor(begin1, 48);
            }
        }
    }
}

// Group::Moved
pub(crate) unsafe extern "C" fn group_moved(this: Ptr, type_value: u32) {
    unsafe {
        ffi::object_moved(this, type_value);
        *this.add(GROUP_CHILD_TRANSFORMS_NEED_UPDATE).cast::<bool>() = true;
        crate::main::scenegraph::placements::changed();
    }
}

// Group::ChildMoved
pub(crate) unsafe extern "C" fn group_child_moved(this: Ptr, _type_value: u32) {
    unsafe {
        *this.add(GROUP_CHILD_MOVED).cast::<bool>() = true;
        crate::main::scenegraph::placements::changed();
    }
}

// Group::UpdateParentHierarchy
pub(crate) unsafe extern "C" fn group_update_parent_hierarchy(this: Ptr) {
    unsafe {
        {
            let range1: Ptr = this.add(GROUP_CHILDREN);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let i: Ptr = view::cursor(begin1);
                    {
                        ffi::object_update_parent_hierarchy(*i.add(CHILD_DIRECT_PTR).cast::<Ptr>());
                    }
                }
                view::advance_cursor(begin1, 48);
            }
        }
    }
}

// Group::GetDisplayName
pub(crate) unsafe extern "C" fn group_get_display_name(this: Ptr, buf: Ptr, buf_size: i32) {
    unsafe {
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            view::characters(tmp.create(|dst| {
                ffi::object_get_name(dst, this);
            }))
            .is_empty()
        } {
            ffi::format_string(
                buf,
                buf_size,
                c_text(c"%d, Group with %d children"),
                ffi::object_get_id(this),
                view::elements::<48>(this.add(GROUP_CHILDREN)).len(),
            );
        } else {
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::format_string_2(
                    buf,
                    buf_size,
                    c_text(c"%s, Group with %d children"),
                    view::characters(tmp_2.create(|dst| {
                        ffi::object_get_name(dst, this);
                    }))
                    .first,
                    view::elements::<48>(this.add(GROUP_CHILDREN)).len(),
                );
            }
        }
    }
}

// Group::SetEnabled
pub(crate) unsafe extern "C" fn group_set_enabled(this: Ptr, val: bool) {
    unsafe {
        *this.add(OBJECT_ENABLED).cast::<bool>() = val;
        {
            let range1: Ptr = this.add(GROUP_CHILDREN);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let child: Ptr = view::cursor(begin1);
                    {
                        let obj: Ptr = *child.add(CHILD_DIRECT_PTR).cast::<Ptr>();
                        if !obj.is_null() {
                            ffi::object_set_enabled(obj, val);
                        }
                    }
                }
                view::advance_cursor(begin1, 48);
            }
        }
    }
}

// Group::HandleTransformationOccured
pub(crate) unsafe extern "C" fn group_handle_transformation_occured(this: Ptr) {
    unsafe {
        {
            let range1: Ptr = this.add(GROUP_CHILDREN);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let child: Ptr = view::cursor(begin1);
                    {
                        let obj: Ptr = *child.add(CHILD_DIRECT_PTR).cast::<Ptr>();
                        if !obj.is_null() {
                            ffi::object_handle_transformation_occurred(obj);
                        }
                    }
                }
                view::advance_cursor(begin1, 48);
            }
        }
    }
}

// Group::ReceiveObjectMessageVAList
pub(crate) unsafe extern "C" fn group_receive_object_message_va_list(
    this: Ptr,
    type_value: u32,
    args: Ptr,
) {
    unsafe {
        'choice_1: {
            match type_value as i32 {
                key if key == (SET_COLOR as i32) => {
                    {
                        let temp_2_storage = std::pin::pin!(Storage::<12>::new(None));
                        let temp_2 = temp_2_storage.create(|dst| {
                            copy_bytes(ffi::next_vec3(args), dst, 12);
                        });
                        let cit_storage = std::pin::pin!(Storage::<8>::new(None));
                        let cit = cit_storage.create(|dst| {
                            view::set_pointer(
                                dst,
                                view::elements::<48>(this.add(GROUP_CHILDREN)).first,
                            );
                        });
                        while {
                            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                            view::cursor(cit)
                                != view::cursor(tmp_2.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::elements::<48>(this.add(GROUP_CHILDREN)).last,
                                    );
                                }))
                        } {
                            {
                                ffi::object_receive_object_message_2(
                                    *view::cursor(cit).add(CHILD_DIRECT_PTR).cast::<Ptr>(),
                                    SET_COLOR,
                                    temp_2,
                                );
                            }
                            {
                                let tmp = std::pin::pin!(Storage::<8>::new(None));
                                tmp.create(|dst| {
                                    ffi::normal_iterator_next(dst, cit, 0i32);
                                });
                            }
                        }
                        break 'choice_1;
                    }
                    ffi::object_receive_object_message_va_list(this, type_value, args);
                }
                _ => {
                    ffi::object_receive_object_message_va_list(this, type_value, args);
                }
            }
        }
    }
}

// Group::RemapReferences
pub(crate) unsafe extern "C" fn group_remap_references(this: Ptr, id_map: Ptr) {
    unsafe {
        {
            let range1: Ptr = this.add(GROUP_CHILDREN);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let i: Ptr = view::cursor(begin1);
                    {
                        {
                            let tmp = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map)));
                            ffi::object_remap_references(
                                *i.add(CHILD_DIRECT_PTR).cast::<Ptr>(),
                                tmp.create(|dst| {
                                    ffi::init_map(dst, id_map);
                                }),
                            );
                        }
                    }
                }
                view::advance_cursor(begin1, 48);
            }
        }
    }
}

// Group::GetSanity
pub(crate) unsafe extern "C" fn group_get_sanity(this: Ptr) -> crate::dispatch::values::Sanity {
    unsafe {
        let mut sanity_flags: u32 = 0i32 as u32;
        if view::elements::<48>(this.add(GROUP_CHILDREN)).len() == (0i32 as u64) {
            sanity_flags = sanity_flags | (4i32 as u32);
        }
        {
            let range1: Ptr = this.add(GROUP_CHILDREN);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let i: Ptr = view::cursor(begin1);
                    {
                        if !(*i.add(CHILD_DIRECT_PTR).cast::<Ptr>()).is_null() {
                        } else {
                            sanity_flags = sanity_flags | (1i32 as u32);
                        }
                    }
                }
                view::advance_cursor(begin1, 48);
            }
        }
        let all_children_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let all_children = all_children_storage.create(|dst| {
            ffi::init_vector(dst);
        });
        ffi::group_get_top_down_complete_children(this, all_children);
        {
            let mut i_2: u32 = 0i32 as u32;
            while (i_2 as u64) < view::elements::<8>(all_children).len() {
                {
                    let obj: Ptr =
                        *(view::elements::<8>(all_children).get(i_2 as u64)).cast::<Ptr>();
                    if !obj.is_null() {
                        if {
                            let tmp = std::pin::pin!(Storage::<12>::new(None));
                            (ffi::object_sanity_state_ok(tmp.create(|dst| {
                                ffi::object_get_sanity(dst, obj);
                            })) as i32)
                                == (false as i32)
                        } {
                            sanity_flags = sanity_flags | (2i32 as u32);
                        }
                        let connections_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
                        let connections = connections_storage.create(|dst| {
                            ffi::init_vector_2(dst);
                        });
                        ffi::object_get_connection_i_ds(obj, connections);
                        {
                            let range3: Ptr = connections;
                            let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin3 = begin3_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<4>(range3).first);
                            });
                            let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end3 = end3_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<4>(range3).last);
                            });
                            while view::cursor(begin3) != view::cursor(end3) {
                                {
                                    let connection: i32 = *view::cursor(begin3).cast::<i32>();
                                    {
                                        let mut internally_connected: bool = false;
                                        {
                                            let mut t: u32 = 0i32 as u32;
                                            while (t as u64)
                                                < view::elements::<8>(all_children).len()
                                            {
                                                {
                                                    if !(*(view::elements::<8>(all_children)
                                                        .get(i_2 as u64))
                                                    .cast::<Ptr>())
                                                    .is_null()
                                                        && (ffi::object_get_id(
                                                            *(view::elements::<8>(all_children)
                                                                .get(t as u64))
                                                            .cast::<Ptr>(),
                                                        ) == connection)
                                                    {
                                                        internally_connected = true;
                                                    }
                                                }
                                                t = t.wrapping_add(1u32);
                                            }
                                        }
                                        if (internally_connected as i32) == (false as i32) {
                                            // TODO: Specify what is externally connected
                                            sanity_flags = sanity_flags | (8i32 as u32);
                                        }
                                    }
                                }
                                view::advance_cursor(begin3, 4);
                            }
                        }
                    } else {
                        sanity_flags = sanity_flags | (1i32 as u32);
                    }
                }
                i_2 = i_2.wrapping_add(1u32);
            }
        }
        crate::dispatch::values::Sanity {
            entity_type: ffi::group_get_type(this),
            id: ffi::object_get_id(this),
            flags: sanity_flags,
        }
    }
}

pub(crate) unsafe fn enable_placement(object: Ptr, enabled: bool) {
    unsafe { ffi::object_set_enabled(object, enabled) }
}

pub(in crate::objects) mod lifetime;
