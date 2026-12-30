//! Asset/Asset/material from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: material.cpp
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
#[path = "bindings/material.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, c_text, view};

const MATERIAL_BASE_REF: usize = 200;
const MATERIAL_EVENT_MAX_DISTANCE: usize = 0;
const MATERIAL_EVENT_SOUNDGROUP: usize = 8;
const MATERIAL_EVENT_ATTACHED: usize = 40;
const MATERIAL_EVENT_MAP: usize = 56;
const MATERIAL_DECAL_COLOR_PATH: usize = 0;
const MATERIAL_DECAL_NORMAL_PATH: usize = 32;
const MATERIAL_DECAL_SHADER: usize = 64;
const MATERIAL_DECAL_MAP: usize = 104;
const MATERIAL_PARTICLE_PARTICLE_PATH: usize = 0;
const MATERIAL_PARTICLE_MAP: usize = 152;
const MATERIAL_HARDNESS: usize = 216;
const MATERIAL_FRICTION: usize = 220;
const MATERIAL_SHARP_PENETRATION: usize = 224;
const ASSET_PATH: usize = 16;
const PAIR_SECOND: usize = 32;
const PAIR_SECOND_2: usize = 32;
const PAIR_SECOND_3: usize = 32;
const SHADERS_SHADER_DIR_PATH: usize = 56;
const PAIR_SECOND_4: usize = 32;
const TIXML_SUCCESS: u32 = 0u32;
const VERTEX: u32 = 0u32;
const FRAGMENT: u32 = 1u32;

// Material::Load
pub(crate) unsafe extern "C" fn material_load(this: Ptr, path: Ptr, _load_flags: u32) -> i32 {
    unsafe {
        if ffi::std_different(path, c_text(c"Data/Materials/base.xml")) {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_2 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                ffi::asset_ref_assign(
                    this.add(MATERIAL_BASE_REF),
                    tmp_2.create(|dst| {
                        ffi::asset_manager_load_sync(
                            dst,
                            ffi::engine_get_asset_manager(ffi::engine_instance()),
                            tmp.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"Data/Materials/base.xml"));
                            }),
                        );
                    }),
                );
            }
        }
        let doc_storage = std::pin::pin!(Storage::<160>::new(Some(ffi::drop_ti_xml_document)));
        let doc = doc_storage.create(|dst| {
            ffi::init_ti_xml_document(dst);
        });
        {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            if !ffi::load_xml_retryable(
                doc,
                path,
                tmp_3.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Material"));
                }),
            ) {
                return 2; // kLoadErrorMissingFile
            }
        }
        let h_doc_storage = std::pin::pin!(Storage::<8>::new(None));
        let h_doc = h_doc_storage.create(|dst| {
            ffi::init_ti_xml_handle(dst, doc);
        });
        let h_root_storage = std::pin::pin!(Storage::<8>::new(None));
        let h_root = h_root_storage.create(|dst| {
            ffi::ti_xml_handle_first_child_element(dst, h_doc);
        });
        let root = ffi::ti_xml_handle_to_element(h_root);
        if root.is_null() {
            return 6; // kLoadErrorCouldNotOpenXML
        }
        let mut events = ffi::ti_xml_node_first_child(root, c_text(c"events"));
        if !events.is_null() {
            events = ffi::ti_xml_node_to_element(events);
        }
        while !events.is_null() {
            let mod_cstr: Ptr = ffi::ti_xml_element_attribute(events, c_text(c"mod"));
            let mod_value_storage =
                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let mod_value = mod_value_storage.create(|dst| {
                ffi::init_basic_string_2(dst);
            });
            if !mod_cstr.is_null() {
                ffi::basic_string_assign(mod_value, mod_cstr);
            }
            let mut event: Ptr = ffi::ti_xml_node_first_child_element(events);
            while !event.is_null() {
                {
                    let me_storage =
                        std::pin::pin!(Storage::<48>::new(Some(ffi::drop_material_event)));
                    let me = me_storage.create(|dst| {
                        ffi::init_material_event(dst);
                    });
                    *me.add(MATERIAL_EVENT_MAX_DISTANCE).cast::<f32>() = 0.0f32;
                    if ffi::ti_xml_element_query_float_attribute(
                        event,
                        c_text(c"max_distance"),
                        me.add(MATERIAL_EVENT_MAX_DISTANCE),
                    ) != (TIXML_SUCCESS as i32)
                    {
                        if ffi::asset_ref_valid(this.add(MATERIAL_BASE_REF)) {
                            {
                                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                *me.add(MATERIAL_EVENT_MAX_DISTANCE).cast::<f32>() =
                                    *((ffi::material_get_event(
                                        ffi::asset_ref_get(this.add(MATERIAL_BASE_REF)),
                                        tmp_4.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                ffi::ti_xml_node_value(event),
                                            );
                                        }),
                                    ))
                                    .add(MATERIAL_EVENT_MAX_DISTANCE))
                                    .cast::<f32>();
                            }
                        }
                    }
                    let sg_cstr: Ptr = ffi::ti_xml_element_attribute(event, c_text(c"soundgroup"));
                    if !sg_cstr.is_null() {
                        ffi::basic_string_assign(me.add(MATERIAL_EVENT_SOUNDGROUP), sg_cstr);
                    }
                    let c_str: Ptr = ffi::ti_xml_element_attribute(event, c_text(c"attached"));
                    let attached_string_storage =
                        std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let attached_string = attached_string_storage.create(|dst| {
                        ffi::init_basic_string_2(dst);
                    });
                    if !c_str.is_null() {
                        ffi::basic_string_assign(attached_string, c_str);
                    }
                    *me.add(MATERIAL_EVENT_ATTACHED).cast::<bool>() =
                        ffi::std_equal(attached_string, c_text(c"true"));
                    {
                        let tmp_5 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::material_event_assign(
                            ffi::map_at_2(
                                ffi::map_at(this.add(MATERIAL_EVENT_MAP), mod_value),
                                tmp_5.create(|dst| {
                                    ffi::init_basic_string(dst, ffi::ti_xml_node_value(event));
                                }),
                            ),
                            me,
                        );
                    }
                }
                event = ffi::ti_xml_node_next_sibling_element(event);
            }
            let next: Ptr = ffi::ti_xml_node_iterate_children(
                ffi::ti_xml_handle_to_element(h_root),
                c_text(c"events"),
                events,
            );
            if !next.is_null() {
                events = ffi::ti_xml_node_to_element(next);
            } else {
                events = NULL;
            }
        }
        let decals_handle_storage = std::pin::pin!(Storage::<8>::new(None));
        let decals_handle = decals_handle_storage.create(|dst| {
            ffi::init_ti_xml_handle(
                dst,
                ffi::ti_xml_node_first_child(
                    ffi::ti_xml_handle_to_element(h_root),
                    c_text(c"decals"),
                ),
            );
        });
        let decals: Ptr = ffi::ti_xml_handle_to_element(decals_handle);
        if !decals.is_null() {
            let mut decal: Ptr = ffi::ti_xml_node_first_child_element(decals);
            while !decal.is_null() {
                {
                    let md_storage =
                        std::pin::pin!(Storage::<96>::new(Some(ffi::drop_material_decal)));
                    let md = md_storage.create(|dst| {
                        ffi::init_material_decal(dst);
                    });
                    ffi::basic_string_assign(
                        md.add(MATERIAL_DECAL_COLOR_PATH),
                        ffi::ti_xml_element_attribute(decal, c_text(c"color")),
                    );
                    ffi::basic_string_assign(
                        md.add(MATERIAL_DECAL_NORMAL_PATH),
                        ffi::ti_xml_element_attribute(decal, c_text(c"normal")),
                    );
                    ffi::basic_string_assign(
                        md.add(MATERIAL_DECAL_SHADER),
                        ffi::ti_xml_element_attribute(decal, c_text(c"shader")),
                    );
                    {
                        let tmp_6 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::material_decal_assign(
                            ffi::map_at_3(
                                this.add(MATERIAL_DECAL_MAP),
                                tmp_6.create(|dst| {
                                    ffi::init_basic_string(dst, ffi::ti_xml_node_value(decal));
                                }),
                            ),
                            md,
                        );
                    }
                }
                decal = ffi::ti_xml_node_next_sibling_element(decal);
            }
        }
        let particles_handle_storage = std::pin::pin!(Storage::<8>::new(None));
        let particles_handle = particles_handle_storage.create(|dst| {
            ffi::init_ti_xml_handle(
                dst,
                ffi::ti_xml_node_first_child(
                    ffi::ti_xml_handle_to_element(h_root),
                    c_text(c"particles"),
                ),
            );
        });
        let particles: Ptr = ffi::ti_xml_handle_to_element(particles_handle);
        if !particles.is_null() {
            let mut particle: Ptr = ffi::ti_xml_node_first_child_element(particles);
            while !particle.is_null() {
                {
                    let mp_storage =
                        std::pin::pin!(Storage::<32>::new(Some(ffi::drop_material_particle)));
                    let mp = mp_storage.create(|dst| {
                        ffi::init_material_particle(dst);
                    });
                    ffi::basic_string_assign(
                        mp.add(MATERIAL_PARTICLE_PARTICLE_PATH),
                        ffi::ti_xml_element_attribute(particle, c_text(c"path")),
                    );
                    {
                        let tmp_7 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::material_particle_assign(
                            ffi::map_at_4(
                                this.add(MATERIAL_PARTICLE_MAP),
                                tmp_7.create(|dst| {
                                    ffi::init_basic_string(dst, ffi::ti_xml_node_value(particle));
                                }),
                            ),
                            mp,
                        );
                    }
                }
                particle = ffi::ti_xml_node_next_sibling_element(particle);
            }
        }
        *this.add(MATERIAL_HARDNESS).cast::<f32>() = 1.0f32;
        *this.add(MATERIAL_FRICTION).cast::<f32>() = 1.0f32;
        *this.add(MATERIAL_SHARP_PENETRATION).cast::<f32>() = 0.0f32;
        let physics_handle_storage = std::pin::pin!(Storage::<8>::new(None));
        let physics_handle = physics_handle_storage.create(|dst| {
            ffi::init_ti_xml_handle(
                dst,
                ffi::ti_xml_node_first_child(
                    ffi::ti_xml_handle_to_element(h_root),
                    c_text(c"physics"),
                ),
            );
        });
        let physics_el: Ptr = ffi::ti_xml_handle_to_element(physics_handle);
        if !physics_el.is_null() {
            ffi::ti_xml_element_query_float_attribute(
                physics_el,
                c_text(c"hardness"),
                this.add(MATERIAL_HARDNESS),
            );
            ffi::ti_xml_element_query_float_attribute(
                physics_el,
                c_text(c"friction"),
                this.add(MATERIAL_FRICTION),
            );
            ffi::ti_xml_element_query_float_attribute(
                physics_el,
                c_text(c"sharp_penetration"),
                this.add(MATERIAL_SHARP_PENETRATION),
            );
        }
        0i32
    }
}

// Material::GetLoadErrorString
pub(crate) unsafe extern "C" fn material_get_load_error_string(_this: Ptr) -> Ptr {
    c_text(c"")
}

// Material::Unload
pub(crate) unsafe extern "C" fn material_unload(_this: Ptr) {
    {}
}

// Material::GetHardness
pub(crate) unsafe extern "C" fn material_get_hardness(this: Ptr) -> f32 {
    unsafe { *this.add(MATERIAL_HARDNESS).cast::<f32>() }
}

// Material::Reload
pub(crate) unsafe extern "C" fn material_reload(this: Ptr) {
    unsafe {
        ffi::material_load(this, this.add(ASSET_PATH), 0i32 as u32);
    }
}

// Material::ReportLoad
pub(crate) unsafe extern "C" fn material_report_load(_this: Ptr) {
    {}
}

// Material::HandleEvent
pub(crate) unsafe extern "C" fn material_handle_event(_this: Ptr, _the_event: Ptr, _pos: Ptr) {
    {}
}

// Material::GetEvent
pub(crate) unsafe extern "C" fn material_get_event(
    this: Ptr,
    the_event: Ptr,
    mod_value: Ptr,
) -> Ptr {
    unsafe {
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_2(
                tmp.create(|dst| {
                    ffi::map_find(
                        dst,
                        ffi::map_at(this.add(MATERIAL_EVENT_MAP), mod_value),
                        the_event,
                    );
                }),
                tmp_2.create(|dst| {
                    ffi::map_end(dst, ffi::map_at(this.add(MATERIAL_EVENT_MAP), mod_value));
                }),
            )
        } {
            ffi::map_at_5(
                ffi::map_at(this.add(MATERIAL_EVENT_MAP), mod_value),
                the_event,
            )
        } else {
            {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::map_at_5(
                    ffi::map_at_6(
                        this.add(MATERIAL_EVENT_MAP),
                        tmp_3.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c""));
                        }),
                    ),
                    the_event,
                )
            }
        }
    }
}

// Material::GetEvent
pub(crate) unsafe extern "C" fn material_get_event_2(this: Ptr, the_event: Ptr) -> Ptr {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::map_at_5(
                ffi::map_at_6(
                    this.add(MATERIAL_EVENT_MAP),
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c""));
                    }),
                ),
                the_event,
            )
        }
    }
}

// Material::GetDecal
pub(crate) unsafe extern "C" fn material_get_decal(this: Ptr, type_value: Ptr) -> Ptr {
    unsafe { ffi::map_at_7(this.add(MATERIAL_DECAL_MAP), type_value) }
}

// Material::GetParticle
pub(crate) unsafe extern "C" fn material_get_particle(this: Ptr, type_value: Ptr) -> Ptr {
    unsafe { ffi::map_at_8(this.add(MATERIAL_PARTICLE_MAP), type_value) }
}

// Material::GetFriction
pub(crate) unsafe extern "C" fn material_get_friction(this: Ptr) -> f32 {
    unsafe { *this.add(MATERIAL_FRICTION).cast::<f32>() }
}

// Material::GetSharpPenetration
pub(crate) unsafe extern "C" fn material_get_sharp_penetration(this: Ptr) -> f32 {
    unsafe { *this.add(MATERIAL_SHARP_PENETRATION).cast::<f32>() }
}

// Material::ReturnPaths
pub(crate) unsafe extern "C" fn material_return_paths(this: Ptr, path_set: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            tmp_2.create(|dst| {
                ffi::set_insert(
                    dst,
                    path_set,
                    tmp.create(|dst| {
                        ffi::std_add(dst, c_text(c"material "), this.add(ASSET_PATH));
                    }),
                );
            });
        }
        {
            let iter_storage = std::pin::pin!(Storage::<8>::new(None));
            let iter = {
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                iter_storage.create(|dst| {
                    ffi::init_rb_tree_const_iterator(
                        dst,
                        tmp_3.create(|dst| {
                            ffi::map_begin(dst, this.add(MATERIAL_EVENT_MAP));
                        }),
                    );
                })
            };
            while {
                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_3(
                    iter,
                    tmp_5.create(|dst| {
                        ffi::init_rb_tree_const_iterator(
                            dst,
                            tmp_4.create(|dst| {
                                ffi::map_end_2(dst, this.add(MATERIAL_EVENT_MAP));
                            }),
                        );
                    }),
                )
            } {
                {
                    let inner_map: Ptr = ffi::rb_tree_const_iterator_get(iter).add(PAIR_SECOND);
                    {
                        let range2: Ptr = inner_map;
                        let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                        let begin2 = begin2_storage.create(|dst| {
                            ffi::map_begin_2(dst, range2);
                        });
                        let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                        let end2 = end2_storage.create(|dst| {
                            ffi::map_end_3(dst, range2);
                        });
                        while ffi::std_different_4(begin2, end2) {
                            {
                                let pair: Ptr = ffi::rb_tree_const_iterator_star(begin2);
                                {
                                    let me: Ptr = pair.add(PAIR_SECOND_2);
                                    if !(view::characters(me.add(MATERIAL_EVENT_SOUNDGROUP))
                                        .is_empty())
                                    {
                                        {
                                            let tmp_6 = std::pin::pin!(Storage::<16>::new(Some(
                                                ffi::drop_asset_ref_2
                                            )));
                                            ffi::sound_group_info_return_paths(
                                                ffi::asset_ref_get_2(tmp_6.create(|dst| {
                                                    ffi::asset_manager_load_sync_2(
                                                        dst,
                                                        ffi::engine_get_asset_manager(
                                                            ffi::engine_instance(),
                                                        ),
                                                        me.add(MATERIAL_EVENT_SOUNDGROUP),
                                                    );
                                                })),
                                                path_set,
                                            );
                                        }
                                    }
                                }
                            }
                            ffi::rb_tree_const_iterator_next_2(begin2);
                        }
                    }
                }
                ffi::rb_tree_const_iterator_next(iter);
            }
        }
        {
            let iter_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let iter_2 = {
                let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                iter_2_storage.create(|dst| {
                    ffi::init_rb_tree_const_iterator_2(
                        dst,
                        tmp_7.create(|dst| {
                            ffi::map_begin_3(dst, this.add(MATERIAL_DECAL_MAP));
                        }),
                    );
                })
            };
            while {
                let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_5(
                    iter_2,
                    tmp_9.create(|dst| {
                        ffi::init_rb_tree_const_iterator_2(
                            dst,
                            tmp_8.create(|dst| {
                                ffi::map_end_4(dst, this.add(MATERIAL_DECAL_MAP));
                            }),
                        );
                    }),
                )
            } {
                {
                    let md: Ptr = ffi::rb_tree_const_iterator_get_2(iter_2).add(PAIR_SECOND_3);
                    {
                        let tmp_10 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_11 = std::pin::pin!(Storage::<16>::new(None));
                        tmp_11.create(|dst| {
                            ffi::set_insert(
                                dst,
                                path_set,
                                tmp_10.create(|dst| {
                                    ffi::std_add(
                                        dst,
                                        c_text(c"texture "),
                                        md.add(MATERIAL_DECAL_COLOR_PATH),
                                    );
                                }),
                            );
                        });
                    }
                    {
                        let tmp_12 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_13 = std::pin::pin!(Storage::<16>::new(None));
                        tmp_13.create(|dst| {
                            ffi::set_insert(
                                dst,
                                path_set,
                                tmp_12.create(|dst| {
                                    ffi::std_add(
                                        dst,
                                        c_text(c"texture "),
                                        md.add(MATERIAL_DECAL_NORMAL_PATH),
                                    );
                                }),
                            );
                        });
                    }
                    {
                        let tmp_14 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_15 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_16 = std::pin::pin!(Storage::<16>::new(None));
                        tmp_16.create(|dst| {
                            ffi::set_insert(
                                dst,
                                path_set,
                                tmp_15.create(|dst| {
                                    ffi::std_add_2(
                                        dst,
                                        c_text(c"shader "),
                                        tmp_14.create(|dst| {
                                            ffi::get_shader_path(
                                                dst,
                                                md.add(MATERIAL_DECAL_SHADER),
                                                ffi::shaders_instance()
                                                    .add(SHADERS_SHADER_DIR_PATH),
                                                VERTEX,
                                            );
                                        }),
                                    );
                                }),
                            );
                        });
                    }
                    {
                        let tmp_17 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_18 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_19 = std::pin::pin!(Storage::<16>::new(None));
                        tmp_19.create(|dst| {
                            ffi::set_insert(
                                dst,
                                path_set,
                                tmp_18.create(|dst| {
                                    ffi::std_add_2(
                                        dst,
                                        c_text(c"shader "),
                                        tmp_17.create(|dst| {
                                            ffi::get_shader_path(
                                                dst,
                                                md.add(MATERIAL_DECAL_SHADER),
                                                ffi::shaders_instance()
                                                    .add(SHADERS_SHADER_DIR_PATH),
                                                FRAGMENT,
                                            );
                                        }),
                                    );
                                }),
                            );
                        });
                    }
                }
                ffi::rb_tree_const_iterator_next_3(iter_2);
            }
        }
        {
            let iter_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let iter_3 = {
                let tmp_20 = std::pin::pin!(Storage::<8>::new(None));
                iter_3_storage.create(|dst| {
                    ffi::init_rb_tree_const_iterator_3(
                        dst,
                        tmp_20.create(|dst| {
                            ffi::map_begin_4(dst, this.add(MATERIAL_PARTICLE_MAP));
                        }),
                    );
                })
            };
            while {
                let tmp_21 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_22 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_6(
                    iter_3,
                    tmp_22.create(|dst| {
                        ffi::init_rb_tree_const_iterator_3(
                            dst,
                            tmp_21.create(|dst| {
                                ffi::map_end_5(dst, this.add(MATERIAL_PARTICLE_MAP));
                            }),
                        );
                    }),
                )
            } {
                {
                    let mp: Ptr = ffi::rb_tree_const_iterator_get_3(iter_3).add(PAIR_SECOND_4);
                    if !(view::characters(mp.add(MATERIAL_PARTICLE_PARTICLE_PATH)).is_empty()) {
                        {
                            let tmp_23 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_24 = std::pin::pin!(Storage::<16>::new(None));
                            tmp_24.create(|dst| {
                                ffi::set_insert(
                                    dst,
                                    path_set,
                                    tmp_23.create(|dst| {
                                        ffi::std_add(
                                            dst,
                                            c_text(c"particle "),
                                            mp.add(MATERIAL_PARTICLE_PARTICLE_PATH),
                                        );
                                    }),
                                );
                            });
                        }
                    }
                }
                ffi::rb_tree_const_iterator_next_4(iter_3);
            }
        }
    }
}

// Material::NewLoader
pub(crate) unsafe extern "C" fn material_new_loader(_this: Ptr) -> Ptr {
    unsafe { crate::asset::assetloaderbase::material() }
}

crate::view::nodes::record!(EventStorage,48,{distance:crate::view::nodes::Int,group:crate::view::nodes::Text,attached:crate::view::nodes::Byte});
crate::view::nodes::record!(DecalStorage,96,{color:crate::view::nodes::Text,normal:crate::view::nodes::Text,shader:crate::view::nodes::Text});

crate::asset::lifetime::asset!(
    "8Material", crate::asset::assetinfobase::INFO, 232;
    super::material_report_load, super::material_new_loader, crate::asset::assetbase::loaded, crate::asset::assetbase::loaded, super::material_return_paths;
    members {
        56 => crate::view::nodes::Ordered<crate::view::nodes::Text,crate::view::nodes::Ordered<crate::view::nodes::Text,super::EventStorage>>,
        104 => crate::view::nodes::Ordered<crate::view::nodes::Text,super::DecalStorage>,
        152 => crate::view::nodes::Ordered<crate::view::nodes::Text,crate::view::nodes::Text>,
        200 => crate::asset::assetref::Material,
    }
);
