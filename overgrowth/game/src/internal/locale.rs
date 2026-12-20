//! Internal/locale from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: locale.cpp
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
#[path = "bindings/locale.rs"]
mod ffi;
use crate::scripting::angelscript::callable::HostCall;
use crate::{NULL, Ptr, Storage, c_text, view};

const LEVEL_LOCALIZATION_DATA_NAME: usize = 0;
const LEVEL_LOCALIZATION_DATA_LOADING_TIP: usize = 32;
const PAIR_SECOND: usize = 32;
const PAIR_SECOND_2: usize = 32;
const PAIR_FIRST: usize = 0;
const PAIR_SECOND_3: usize = 32;

// ClearLocale
pub(crate) unsafe extern "C" fn clear_locale() {
    unsafe {
        ffi::map_clear(ffi::global_localized_levels());
        ffi::map_clear_2(ffi::global_locales());
    }
}

// AddLocale
pub(crate) unsafe extern "C" fn add_locale(shortcode: Ptr, name: Ptr, local_name: Ptr) {
    unsafe {
        if !local_name.is_null() && (ffi::strlen(local_name) > (0i32 as u64)) {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_6 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
                let tmp_7 = std::pin::pin!(Storage::<16>::new(None));
                tmp_7.create(|dst| {
                    ffi::map_insert(
                        dst,
                        ffi::global_locales(),
                        tmp_6.create(|dst| {
                            ffi::init_pair(
                                dst,
                                tmp.create(|dst| {
                                    ffi::init_basic_string(dst, shortcode);
                                }),
                                tmp_5.create(|dst| {
                                    ffi::std_add_2(
                                        dst,
                                        tmp_3.create(|dst| {
                                            ffi::std_add(
                                                dst,
                                                tmp_2.create(|dst| {
                                                    ffi::init_basic_string(dst, name);
                                                }),
                                                c_text(c"/"),
                                            );
                                        }),
                                        tmp_4.create(|dst| {
                                            ffi::init_basic_string(dst, local_name);
                                        }),
                                    );
                                }),
                            );
                        }),
                    );
                });
            }
        } else {
            {
                let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_10 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
                let tmp_11 = std::pin::pin!(Storage::<16>::new(None));
                tmp_11.create(|dst| {
                    ffi::map_insert(
                        dst,
                        ffi::global_locales(),
                        tmp_10.create(|dst| {
                            ffi::init_pair(
                                dst,
                                tmp_8.create(|dst| {
                                    ffi::init_basic_string(dst, shortcode);
                                }),
                                tmp_9.create(|dst| {
                                    ffi::init_basic_string(dst, name);
                                }),
                            );
                        }),
                    );
                });
            }
        }
    }
}

// AddLevelName
pub(crate) unsafe extern "C" fn add_level_name(shortcode: Ptr, level: Ptr, name: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_assign(
                (ffi::map_at_2(
                    ffi::map_at(
                        ffi::global_localized_levels(),
                        tmp.create(|dst| {
                            ffi::init_basic_string(dst, shortcode);
                        }),
                    ),
                    tmp_2.create(|dst| {
                        ffi::init_basic_string(dst, level);
                    }),
                ))
                .add(LEVEL_LOCALIZATION_DATA_NAME),
                name,
            );
        }
    }
}

// AddLevelTip
pub(crate) unsafe extern "C" fn add_level_tip(shortcode: Ptr, level: Ptr, tip: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_assign(
                (ffi::map_at_2(
                    ffi::map_at(
                        ffi::global_localized_levels(),
                        tmp.create(|dst| {
                            ffi::init_basic_string(dst, shortcode);
                        }),
                    ),
                    tmp_2.create(|dst| {
                        ffi::init_basic_string(dst, level);
                    }),
                ))
                .add(LEVEL_LOCALIZATION_DATA_LOADING_TIP),
                tip,
            );
        }
    }
}

// GetLevelTip
pub(crate) unsafe extern "C" fn get_level_tip(shortcode: Ptr, level: Ptr) -> Ptr {
    unsafe {
        let loc_it_storage = std::pin::pin!(Storage::<8>::new(None));
        let loc_it = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            loc_it_storage.create(|dst| {
                ffi::map_find(
                    dst,
                    ffi::global_localized_levels(),
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, shortcode);
                    }),
                );
            })
        };
        if {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different(
                loc_it,
                tmp_2.create(|dst| {
                    ffi::map_end(dst, ffi::global_localized_levels());
                }),
            )
        } {
            let it_storage = std::pin::pin!(Storage::<8>::new(None));
            let it = {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                it_storage.create(|dst| {
                    ffi::map_find_2(
                        dst,
                        ffi::rb_tree_iterator_get(loc_it).add(PAIR_SECOND),
                        tmp_3.create(|dst| {
                            ffi::init_basic_string(dst, level);
                        }),
                    );
                })
            };
            if {
                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_2(
                    it,
                    tmp_4.create(|dst| {
                        ffi::map_end_2(dst, ffi::rb_tree_iterator_get(loc_it).add(PAIR_SECOND));
                    }),
                )
            } {
                return view::characters(
                    ffi::rb_tree_iterator_get_2(it)
                        .add(PAIR_SECOND_2)
                        .add(LEVEL_LOCALIZATION_DATA_LOADING_TIP),
                )
                .first;
            }
        }
        NULL
    }
}

// ASGetLocaleShortcodes
pub(crate) unsafe extern "C" fn as_get_locale_shortcodes() -> Ptr {
    unsafe {
        let ctx: Ptr = ffi::as_get_active_context();
        let engine: Ptr = ffi::as_i_script_context_get_engine(ctx);
        let array_type: Ptr = ffi::as_i_script_engine_get_type_info_by_id(
            engine,
            ffi::as_i_script_engine_get_type_id_by_decl(engine, c_text(c"array<string>")),
        );
        let array: Ptr = ffi::c_script_array_create(array_type, 0i32 as u32);
        ffi::c_script_array_reserve(array, ffi::map_size(ffi::global_locales()) as u32);
        {
            let range1: Ptr = ffi::global_locales();
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::map_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::map_end_3(dst, range1);
            });
            while ffi::std_different_3(begin1, end1) {
                {
                    let locale: Ptr = ffi::rb_tree_iterator_star(begin1);
                    {
                        let str_value_storage =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let str_value = str_value_storage.create(|dst| {
                            ffi::init_basic_string_2(dst, locale.add(PAIR_FIRST));
                        });
                        ffi::c_script_array_insert_last(array, str_value);
                    }
                }
                ffi::rb_tree_iterator_next(begin1);
            }
        }
        array
    }
}

// ASGetLocaleNames
pub(crate) unsafe extern "C" fn as_get_locale_names() -> Ptr {
    unsafe {
        let ctx: Ptr = ffi::as_get_active_context();
        let engine: Ptr = ffi::as_i_script_context_get_engine(ctx);
        let array_type: Ptr = ffi::as_i_script_engine_get_type_info_by_id(
            engine,
            ffi::as_i_script_engine_get_type_id_by_decl(engine, c_text(c"array<string>")),
        );
        let array: Ptr = ffi::c_script_array_create(array_type, 0i32 as u32);
        ffi::c_script_array_reserve(array, ffi::map_size(ffi::global_locales()) as u32);
        {
            let range1: Ptr = ffi::global_locales();
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::map_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::map_end_3(dst, range1);
            });
            while ffi::std_different_3(begin1, end1) {
                {
                    let locale: Ptr = ffi::rb_tree_iterator_star(begin1);
                    {
                        let str_value_storage =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let str_value = str_value_storage.create(|dst| {
                            ffi::init_basic_string_2(dst, locale.add(PAIR_SECOND_3));
                        });
                        ffi::c_script_array_insert_last(array, str_value);
                    }
                }
                ffi::rb_tree_iterator_next(begin1);
            }
        }
        array
    }
}

// ASGetLevelName
pub(crate) unsafe extern "C" fn as_get_level_name(output: Ptr, shortcode: Ptr, path: Ptr) -> Ptr {
    unsafe {
        let loc_it_storage = std::pin::pin!(Storage::<8>::new(None));
        let loc_it = loc_it_storage.create(|dst| {
            ffi::map_find(dst, ffi::global_localized_levels(), shortcode);
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different(
                loc_it,
                tmp.create(|dst| {
                    ffi::map_end(dst, ffi::global_localized_levels());
                }),
            )
        } {
            let it_storage = std::pin::pin!(Storage::<8>::new(None));
            let it = {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                it_storage.create(|dst| {
                    ffi::map_find_2(
                        dst,
                        ffi::rb_tree_iterator_get(loc_it).add(PAIR_SECOND),
                        tmp_2.create(|dst| {
                            ffi::std_add_3(dst, c_text(c"Data/Levels/"), path);
                        }),
                    );
                })
            };
            if {
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_2(
                    it,
                    tmp_3.create(|dst| {
                        ffi::map_end_2(dst, ffi::rb_tree_iterator_get(loc_it).add(PAIR_SECOND));
                    }),
                )
            } {
                ffi::init_basic_string_2(
                    output,
                    ffi::rb_tree_iterator_get_2(it)
                        .add(PAIR_SECOND_2)
                        .add(LEVEL_LOCALIZATION_DATA_NAME),
                );
                return output;
            }
        }
        ffi::init_basic_string(output, c_text(c""));
        output
    }
}

// AttachLocale
pub(crate) unsafe extern "C" fn attach_locale(context: Ptr) {
    unsafe {
        HostCall::Cdecl(crate::internal::locale::as_get_locale_shortcodes as *const ()).function(
            context,
            c"array<string>@ GetLocaleShortcodes()",
            None,
        );
        HostCall::Cdecl(crate::internal::locale::as_get_locale_names as *const ()).function(
            context,
            c"array<string>@ GetLocaleNames()",
            None,
        );
        HostCall::Cdecl(self::as_get_level_name as *const ()).function(
            context,
            c"string GetLocalizedLevelName(const string &in locale_shortcode, const string &in path)",
            None,
        );
    }
}
