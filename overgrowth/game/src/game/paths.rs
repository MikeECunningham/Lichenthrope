//! Game/paths from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: paths.cpp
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
#[path = "bindings/paths.rs"]
mod ffi;
use crate::scripting::angelscript::callable::HostCall;
use crate::{Ptr, Storage, c_text, copy_bytes, view};

const AI_PATHS_POINTS: usize = 0;
const PAIR_SECOND: usize = 4;
const AI_PATHS_CONNECTIONS: usize = 48;
const PATH_CONNECTION_POINT_IDS: usize = 0;
const PAIR_FIRST: usize = 0;
const DELETE_ON_DRAW: u32 = 0u32;
const AS_OBJ_REF: u32 = 1u32;
const AS_OBJ_NOHANDLE: u32 = 16u32;
const AS_CALL_THISCALL: u32 = 3u32;

// AIPaths::Draw
pub(crate) unsafe extern "C" fn ai_paths_draw(this: Ptr) {
    unsafe {
        {
            let iter_storage = std::pin::pin!(Storage::<8>::new(None));
            let iter = {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                iter_storage.create(|dst| {
                    ffi::init_rb_tree_const_iterator(
                        dst,
                        tmp.create(|dst| {
                            ffi::map_begin(dst, this.add(AI_PATHS_POINTS));
                        }),
                    );
                })
            };
            while {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different(
                    iter,
                    tmp_3.create(|dst| {
                        ffi::init_rb_tree_const_iterator(
                            dst,
                            tmp_2.create(|dst| {
                                ffi::map_end(dst, this.add(AI_PATHS_POINTS));
                            }),
                        );
                    }),
                )
            } {
                {
                    let point: Ptr = ffi::rb_tree_const_iterator_get(iter).add(PAIR_SECOND);
                    {
                        let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
                        ffi::debug_draw_add_wire_sphere(
                            ffi::debug_draw_instance(),
                            point,
                            0.5f32,
                            tmp_4.create(|dst| {
                                (view::Components::<4>([0.0f32, 0.5f32, 0.5f32, 0.5f32]))
                                    .store(dst);
                            }),
                            DELETE_ON_DRAW,
                        );
                    }
                }
                ffi::rb_tree_const_iterator_next(iter);
            }
        }
        {
            let range1: Ptr = this.add(AI_PATHS_CONNECTIONS);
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
                    let connection: Ptr = view::cursor(begin1);
                    {
                        {
                            let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_7 = std::pin::pin!(Storage::<16>::new(None));
                            ffi::debug_draw_add_line(
                                ffi::debug_draw_instance(),
                                tmp_5.create(|dst| {
                                    ffi::ai_paths_get_point_position(
                                        this,
                                        *connection.add(PATH_CONNECTION_POINT_IDS).cast::<i32>(),
                                    )
                                    .store(dst);
                                }),
                                tmp_6.create(|dst| {
                                    ffi::ai_paths_get_point_position(
                                        this,
                                        *connection
                                            .add(PATH_CONNECTION_POINT_IDS)
                                            .wrapping_add(4)
                                            .cast::<i32>(),
                                    )
                                    .store(dst);
                                }),
                                tmp_7.create(|dst| {
                                    (view::Components::<4>([0.0f32, 0.5f32, 0.5f32, 0.5f32]))
                                        .store(dst);
                                }),
                                DELETE_ON_DRAW,
                            );
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
    }
}

// AIPaths::GetNearestPoint
pub(crate) unsafe extern "C" fn ai_paths_get_nearest_point(this: Ptr, pos: Ptr) -> i32 {
    unsafe {
        let mut closest_distance: f32 = 0.0f32;
        let mut distance: f32 = 0.0f32;
        let mut closest_point: i32 = 1i32.wrapping_neg();
        {
            let iter_storage = std::pin::pin!(Storage::<8>::new(None));
            let iter = {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                iter_storage.create(|dst| {
                    ffi::init_rb_tree_const_iterator(
                        dst,
                        tmp.create(|dst| {
                            ffi::map_begin(dst, this.add(AI_PATHS_POINTS));
                        }),
                    );
                })
            };
            while {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different(
                    iter,
                    tmp_3.create(|dst| {
                        ffi::init_rb_tree_const_iterator(
                            dst,
                            tmp_2.create(|dst| {
                                ffi::map_end(dst, this.add(AI_PATHS_POINTS));
                            }),
                        );
                    }),
                )
            } {
                {
                    let point: Ptr = ffi::rb_tree_const_iterator_get(iter).add(PAIR_SECOND);
                    let id: i32 = *ffi::rb_tree_const_iterator_get(iter)
                        .add(PAIR_FIRST)
                        .cast::<i32>();
                    distance = view::Components::<3>::load(pos)
                        .sub(view::Components::<3>::load(point))
                        .length_squared();
                    if (closest_point == 1i32.wrapping_neg()) || (distance < closest_distance) {
                        closest_point = id;
                        closest_distance = distance;
                    }
                }
                ffi::rb_tree_const_iterator_next(iter);
            }
        }
        closest_point
    }
}

// AIPaths::GetPointPosition
pub(crate) unsafe extern "C" fn ai_paths_get_point_position(
    this: Ptr,
    mut point_id: i32,
) -> crate::view::Components<3> {
    unsafe {
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            iter_storage.create(|dst| {
                ffi::init_rb_tree_const_iterator(
                    dst,
                    tmp.create(|dst| {
                        ffi::map_find(
                            dst,
                            this.add(AI_PATHS_POINTS),
                            (&raw mut point_id).cast::<u8>(),
                        );
                    }),
                );
            })
        };
        if {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different(
                iter,
                tmp_3.create(|dst| {
                    ffi::init_rb_tree_const_iterator(
                        dst,
                        tmp_2.create(|dst| {
                            ffi::map_end(dst, this.add(AI_PATHS_POINTS));
                        }),
                    );
                }),
            )
        } {
            crate::view::Components::<3>::load(
                ffi::rb_tree_const_iterator_get(iter).add(PAIR_SECOND),
            )
        } else {
            let oss_storage =
                std::pin::pin!(Storage::<376>::new(Some(ffi::drop_basic_ostringstream)));
            let oss = oss_storage.create(|dst| {
                ffi::init_basic_ostringstream(dst);
            });
            ffi::basic_ostream_append(
                ffi::std_append(oss, c_text(c"Could not find waypoint ")),
                point_id,
            );
            {
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::display_error(
                    c_text(c"Error"),
                    view::characters(tmp_4.create(|dst| {
                        ffi::basic_ostringstream_str(dst, oss);
                    }))
                    .first,
                );
            }
            view::Components::<3>::splat(0.0f32)
        }
    }
}

// AIPaths::GetConnectedPoint
pub(crate) unsafe extern "C" fn ai_paths_get_connected_point(this: Ptr, point_id: i32) -> i32 {
    unsafe {
        {
            let range1: Ptr = this.add(AI_PATHS_CONNECTIONS);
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
                    let connection: Ptr = view::cursor(begin1);
                    {
                        if *connection.add(PATH_CONNECTION_POINT_IDS).cast::<i32>() == point_id {
                            return *connection
                                .add(PATH_CONNECTION_POINT_IDS)
                                .wrapping_add(4)
                                .cast::<i32>();
                        }
                        if *connection
                            .add(PATH_CONNECTION_POINT_IDS)
                            .wrapping_add(4)
                            .cast::<i32>()
                            == point_id
                        {
                            return *connection.add(PATH_CONNECTION_POINT_IDS).cast::<i32>();
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        1i32.wrapping_neg()
    }
}

// AIPaths::GetOtherConnectedPoint
pub(crate) unsafe extern "C" fn ai_paths_get_other_connected_point(
    this: Ptr,
    point_id: i32,
    other_id: i32,
) -> i32 {
    unsafe {
        {
            let range1: Ptr = this.add(AI_PATHS_CONNECTIONS);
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
                    let connection: Ptr = view::cursor(begin1);
                    {
                        if (*connection.add(PATH_CONNECTION_POINT_IDS).cast::<i32>() == point_id)
                            && (*connection
                                .add(PATH_CONNECTION_POINT_IDS)
                                .wrapping_add(4)
                                .cast::<i32>()
                                != other_id)
                        {
                            return *connection
                                .add(PATH_CONNECTION_POINT_IDS)
                                .wrapping_add(4)
                                .cast::<i32>();
                        }
                        if (*connection
                            .add(PATH_CONNECTION_POINT_IDS)
                            .wrapping_add(4)
                            .cast::<i32>()
                            == point_id)
                            && (*connection.add(PATH_CONNECTION_POINT_IDS).cast::<i32>()
                                != other_id)
                        {
                            return *connection.add(PATH_CONNECTION_POINT_IDS).cast::<i32>();
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        1i32.wrapping_neg()
    }
}

// AIPaths::AddPoint
pub(crate) unsafe extern "C" fn ai_paths_add_point(this: Ptr, mut id: i32, pos: Ptr) {
    unsafe {
        view::Components::<3>::load(pos).store(ffi::map_at(
            this.add(AI_PATHS_POINTS),
            (&raw mut id).cast::<u8>(),
        ));
    }
}

// AIPaths::AddConnection
pub(crate) unsafe extern "C" fn ai_paths_add_connection(this: Ptr, a: i32, b: i32) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::vector_push_back(
                this.add(AI_PATHS_CONNECTIONS),
                tmp.create(|dst| {
                    ffi::init_path_connection(dst, a, b);
                }),
            );
        }
    }
}

// AIPaths::RemovePoint
pub(crate) unsafe extern "C" fn ai_paths_remove_point(this: Ptr, mut id: i32) {
    unsafe {
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::map_find(dst, this.add(AI_PATHS_POINTS), (&raw mut id).cast::<u8>());
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_2(
                iter,
                tmp.create(|dst| {
                    ffi::map_end(dst, this.add(AI_PATHS_POINTS));
                }),
            )
        } {
            {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                tmp_3.create(|dst| {
                    ffi::map_erase(
                        dst,
                        this.add(AI_PATHS_POINTS),
                        tmp_2.create(|dst| {
                            copy_bytes(iter, dst, 8);
                        }),
                    );
                });
            }
        }
        {
            let iter_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let iter_2 = iter_2_storage.create(|dst| {
                view::set_pointer(
                    dst,
                    view::elements::<8>(this.add(AI_PATHS_CONNECTIONS)).first,
                );
            });
            while {
                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                view::cursor(iter_2)
                    != view::cursor(tmp_4.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<8>(this.add(AI_PATHS_CONNECTIONS)).last,
                        );
                    }))
            } {
                let connection: Ptr = view::cursor(iter_2);
                if (*connection.add(PATH_CONNECTION_POINT_IDS).cast::<i32>() == id)
                    || (*connection
                        .add(PATH_CONNECTION_POINT_IDS)
                        .wrapping_add(4)
                        .cast::<i32>()
                        == id)
                {
                    {
                        let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::normal_iterator_assign(
                            iter_2,
                            tmp_6.create(|dst| {
                                ffi::vector_erase(
                                    dst,
                                    this.add(AI_PATHS_CONNECTIONS),
                                    tmp_5.create(|dst| {
                                        ffi::init_normal_iterator(dst, iter_2);
                                    }),
                                );
                            }),
                        );
                    }
                } else {
                    view::advance_cursor(iter_2, 8);
                }
            }
        }
    }
}

// AIPaths::RemoveConnection
pub(crate) unsafe extern "C" fn ai_paths_remove_connection(this: Ptr, a: i32, b: i32) {
    unsafe {
        {
            let iter_storage = std::pin::pin!(Storage::<8>::new(None));
            let iter = iter_storage.create(|dst| {
                view::set_pointer(
                    dst,
                    view::elements::<8>(this.add(AI_PATHS_CONNECTIONS)).first,
                );
            });
            while {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                view::cursor(iter)
                    != view::cursor(tmp.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<8>(this.add(AI_PATHS_CONNECTIONS)).last,
                        );
                    }))
            } {
                let connection: Ptr = view::cursor(iter);
                if (*connection.add(PATH_CONNECTION_POINT_IDS).cast::<i32>() == a)
                    && (*connection
                        .add(PATH_CONNECTION_POINT_IDS)
                        .wrapping_add(4)
                        .cast::<i32>()
                        == b)
                {
                    {
                        let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::normal_iterator_assign(
                            iter,
                            tmp_3.create(|dst| {
                                ffi::vector_erase(
                                    dst,
                                    this.add(AI_PATHS_CONNECTIONS),
                                    tmp_2.create(|dst| {
                                        ffi::init_normal_iterator(dst, iter);
                                    }),
                                );
                            }),
                        );
                    }
                } else {
                    view::advance_cursor(iter, 8);
                }
            }
        }
    }
}

// AIPaths::SetPoint
pub(crate) unsafe extern "C" fn ai_paths_set_point(this: Ptr, mut id: i32, pos: Ptr) {
    unsafe {
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::map_find(dst, this.add(AI_PATHS_POINTS), (&raw mut id).cast::<u8>());
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_2(
                iter,
                tmp.create(|dst| {
                    ffi::map_end(dst, this.add(AI_PATHS_POINTS));
                }),
            )
        } {
            view::Components::<3>::load(pos)
                .store(ffi::rb_tree_iterator_get(iter).add(PAIR_SECOND));
        }
    }
}

// PathScriptReader::AttachToScript
pub(crate) unsafe extern "C" fn path_script_reader_attach_to_script(
    this: Ptr,
    as_context: Ptr,
    as_name: Ptr,
) {
    unsafe {
        ffi::as_context_register_object_type(
            as_context,
            c_text(c"PathScriptReader"),
            0i32,
            ((AS_OBJ_REF as i32) | (AS_OBJ_NOHANDLE as i32)) as u32,
        );
        HostCall::Method(crate::game::paths::path_script_reader_get_nearest_point as *const ())
            .method(
                as_context,
                c"PathScriptReader",
                c"int GetNearestPoint(vec3)",
                None,
            );
        HostCall::Method(crate::game::paths::path_script_reader_get_point_position as *const ())
            .method(
                as_context,
                c"PathScriptReader",
                c"vec3 GetPointPosition(int point_id)",
                None,
            );
        HostCall::Method(crate::game::paths::path_script_reader_get_connected_point as *const ())
            .method(
                as_context,
                c"PathScriptReader",
                c"int GetConnectedPoint(int point_id)",
                None,
            );
        HostCall::Method(
            crate::game::paths::path_script_reader_get_other_connected_point as *const (),
        )
        .method(
            as_context,
            c"PathScriptReader",
            c"int GetOtherConnectedPoint(int point_id, int other_id)",
            None,
        );
        ffi::as_context_docs_close_brace(as_context);
        {
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::as_context_register_global_property(
                as_context,
                view::characters(tmp_5.create(|dst| {
                    ffi::std_add(dst, c_text(c"PathScriptReader "), as_name);
                }))
                .first,
                this,
            );
        }
    }
}

// PathScriptReader::GetNearestPoint
pub(crate) unsafe extern "C" fn path_script_reader_get_nearest_point(
    _this: Ptr,
    mut pos: crate::view::Components<3>,
) -> i32 {
    let pos = (&raw mut pos).cast::<u8>();
    unsafe { ffi::ai_paths_get_nearest_point(ffi::ai_paths_instance(), pos) }
}

// PathScriptReader::GetPointPosition
pub(crate) unsafe extern "C" fn path_script_reader_get_point_position(
    _this: Ptr,
    point_id: i32,
) -> crate::view::Components<3> {
    unsafe { ffi::ai_paths_get_point_position(ffi::ai_paths_instance(), point_id) }
}

// PathScriptReader::GetConnectedPoint
pub(crate) unsafe extern "C" fn path_script_reader_get_connected_point(
    _this: Ptr,
    point_id: i32,
) -> i32 {
    unsafe { ffi::ai_paths_get_connected_point(ffi::ai_paths_instance(), point_id) }
}

// PathScriptReader::GetOtherConnectedPoint
pub(crate) unsafe extern "C" fn path_script_reader_get_other_connected_point(
    _this: Ptr,
    point_id: i32,
    other_id: i32,
) -> i32 {
    unsafe { ffi::ai_paths_get_other_connected_point(ffi::ai_paths_instance(), point_id, other_id) }
}

unsafe extern "C" fn point(pair: Ptr, key: Ptr, _: Ptr) {
    unsafe {
        pair.cast::<i32>().write(key.cast::<i32>().read());
        pair.add(4).write_bytes(0, 12);
    }
}
pub(crate) const POINTS: view::tree::mutation::Ops =
    view::tree::mutation::Ops::trivial(48, 4, point);
pub(crate) unsafe extern "C" fn instance() -> Ptr {
    unsafe extern "C" fn release(owner: Ptr) {
        unsafe {
            view::owners::free(owner.add(AI_PATHS_CONNECTIONS));
            POINTS.free(owner.add(AI_PATHS_POINTS));
        }
    }
    static OWNER: crate::OnceValue<72> = crate::OnceValue::new(Some(release));
    unsafe { OWNER.get(|p| view::owners::tree(p.add(AI_PATHS_POINTS))) }
}
