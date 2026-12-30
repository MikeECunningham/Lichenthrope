//! Asset/Asset/lipsyncfile from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: lipsyncfile.cpp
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
#[path = "bindings/lipsyncfile.rs"]
mod ffi;
use crate::{Ptr, Storage, c_text, view};

const LIP_SYNC_FILE_SUB_ERROR: usize = 88;
const LIP_SYNC_SYSTEM_PHN2VIS: usize = 0;
const LIP_SYNC_KEY_TIME: usize = 24;
const LIP_SYNC_KEY_KEYS: usize = 0;
const PAIR_SECOND: usize = 32;
const KEY_WEIGHT_ID: usize = 0;
const KEY_WEIGHT_WEIGHT: usize = 4;
const LIP_SYNC_FILE_KEYS: usize = 56;
const LIP_SYNC_FILE_TIME_BOUND: usize = 80;
const ASSET_PATH: usize = 16;
const LIP_SYNC_FILE_READER_TIME: usize = 0;
const LIP_SYNC_FILE_READER_LS_REF: usize = 8;
const LIP_SYNC_FILE_READER_MARKER: usize = 24;
const LIP_SYNC_FILE_READER_VIS_WEIGHTS: usize = 32;
const LIP_SYNC_FILE_READER_MORPH_WEIGHTS: usize = 104;
const PAIR_SECOND_2: usize = 32;
const LIP_SYNC_FILE_READER_ID2MORPH: usize = 56;
const PAIR_FIRST: usize = 0;
const PAIR_SECOND_3: usize = 32;
const K_DATA_PATHS: u32 = 1u32;
const K_MOD_PATHS: u32 = 4u32;

// LipSyncFile::LipSyncFile
pub(crate) unsafe extern "C" fn initialize_lip_sync_file_lip_sync_file(
    this: Ptr,
    _owner: Ptr,
    _asset_id: u32,
) {
    unsafe {
        *this.add(LIP_SYNC_FILE_SUB_ERROR).cast::<i32>() = 0i32;
    }
}

// LipSyncFile::Load
pub(crate) unsafe extern "C" fn lip_sync_file_load(this: Ptr, path: Ptr, _load_flags: u32) -> i32 {
    unsafe {
        *this.add(LIP_SYNC_FILE_SUB_ERROR).cast::<i32>() = 0i32;
        let abs_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let abs_path = abs_path_storage.zeroed();
        if ffi::find_file_path(
            view::characters(path).first,
            abs_path,
            2048i32,
            (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
        ) != 0i32
        {
            return 2i32;
        }
        let file_storage = std::pin::pin!(Storage::<520>::new(Some(ffi::drop_basic_ifstream)));
        let file = file_storage.create(|dst| {
            ffi::init_basic_ifstream(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::my_ifstream_open(
                file,
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, abs_path);
                }),
            );
        }
        if ffi::basic_ios_fail(ffi::cast_basic_ios(file)) {
            return 3i32;
        }
        let phn2vis: Ptr = view::elements::<48>(
            (ffi::engine_get_lip_sync_system(ffi::engine_instance())).add(LIP_SYNC_SYSTEM_PHN2VIS),
        )
        .get(0i32 as u64);
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::init_rb_tree_const_iterator(dst);
        });
        let new_key_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_lip_sync_key)));
        let new_key = new_key_storage.create(|dst| {
            ffi::init_lip_sync_key(dst);
        });
        let line_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let line = line_storage.create(|dst| {
            ffi::init_basic_string_2(dst);
        });
        while !(ffi::basic_ios_eof(ffi::cast_basic_ios(file))) {
            // Extract lines with format:
            // phn_vis start_time end_time num_keys phoneme weight...
            ffi::std_read(file, line);
            if ffi::std_equal(line, c_text(c"phn_vis")) {
                ffi::basic_istream_read(file, new_key.add(LIP_SYNC_KEY_TIME));
                {
                    let place = new_key.add(LIP_SYNC_KEY_TIME);
                    *place.cast::<f32>() = *place.cast::<f32>() - 50.0f32;
                };
                {
                    let place = new_key.add(LIP_SYNC_KEY_TIME);
                    *place.cast::<f32>() = *place.cast::<f32>() / 970.0f32;
                };
                ffi::basic_istream_ignore(file, 256i32 as i64, 32i8 as i32);
                ffi::basic_istream_ignore(file, 256i32 as i64, 32i8 as i32);
                ffi::std_read(file, line);
                let num_keys: i32 = ffi::atoi(view::characters(line).first);
                ffi::vector_resize(new_key.add(LIP_SYNC_KEY_KEYS), num_keys as u64);
                {
                    let mut i: i32 = 0i32;
                    while i < num_keys {
                        {
                            ffi::std_read(file, line);
                            {
                                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                                ffi::rb_tree_const_iterator_assign(
                                    iter,
                                    tmp_2.create(|dst| {
                                        ffi::map_find(dst, phn2vis, line);
                                    }),
                                );
                            }
                            if {
                                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                                ffi::std_equal_2(
                                    iter,
                                    tmp_3.create(|dst| {
                                        ffi::map_end(dst, phn2vis);
                                    }),
                                )
                            } {
                                ffi::fatal_error(
                                    c_text(c"Error"),
                                    c_text(c"Could not find \x22%d\x22 in phn2id"),
                                    view::characters(line).first,
                                );
                            }
                            *((view::elements::<8>(new_key.add(LIP_SYNC_KEY_KEYS))
                                .get(i as u64))
                            .add(KEY_WEIGHT_ID))
                            .cast::<i32>() = *ffi::rb_tree_const_iterator_get(iter)
                                .add(PAIR_SECOND)
                                .cast::<i32>();
                            ffi::basic_istream_read(
                                file,
                                (view::elements::<8>(new_key.add(LIP_SYNC_KEY_KEYS)).get(i as u64))
                                    .add(KEY_WEIGHT_WEIGHT),
                            );
                        }
                        i = i.wrapping_add(1i32);
                    }
                }
                ffi::vector_push_back(this.add(LIP_SYNC_FILE_KEYS), new_key);
            } else {
                ffi::basic_istream_ignore(file, 256i32 as i64, 10i8 as i32);
            }
        }
        ffi::basic_ifstream_close(file);
        *this.add(LIP_SYNC_FILE_TIME_BOUND).cast::<f32>() =
            *((view::elements::<32>(this.add(LIP_SYNC_FILE_KEYS)).get(0i32 as u64))
                .add(LIP_SYNC_KEY_TIME))
            .cast::<f32>();
        *this
            .add(LIP_SYNC_FILE_TIME_BOUND)
            .wrapping_add(4)
            .cast::<f32>() = *((view::elements::<32>(this.add(LIP_SYNC_FILE_KEYS))
            .get(0i32 as u64))
        .add(LIP_SYNC_KEY_TIME))
        .cast::<f32>();
        {
            let mut i_2: u32 = 1i32 as u32;
            while (i_2 as u64) < view::elements::<32>(this.add(LIP_SYNC_FILE_KEYS)).len() {
                {
                    *this.add(LIP_SYNC_FILE_TIME_BOUND).cast::<f32>() = *(ffi::std_min(
                        this.add(LIP_SYNC_FILE_TIME_BOUND),
                        (view::elements::<32>(this.add(LIP_SYNC_FILE_KEYS)).get(i_2 as u64))
                            .add(LIP_SYNC_KEY_TIME),
                    ))
                    .cast::<f32>();
                    *this
                        .add(LIP_SYNC_FILE_TIME_BOUND)
                        .wrapping_add(4)
                        .cast::<f32>() = *(ffi::std_max(
                        this.add(LIP_SYNC_FILE_TIME_BOUND).wrapping_add(4),
                        (view::elements::<32>(this.add(LIP_SYNC_FILE_KEYS)).get(i_2 as u64))
                            .add(LIP_SYNC_KEY_TIME),
                    ))
                    .cast::<f32>();
                }
                i_2 = i_2.wrapping_add(1u32);
            }
        }
        ffi::basic_string_assign(this.add(ASSET_PATH), path);
        0i32
    }
}

// LipSyncFile::GetLoadErrorString
pub(crate) unsafe extern "C" fn lip_sync_file_get_load_error_string(_this: Ptr) -> Ptr {
    c_text(c"")
}

// LipSyncFile::Unload
pub(crate) unsafe extern "C" fn lip_sync_file_unload(_this: Ptr) {
    {}
}

// LipSyncFile::GetWeights
pub(crate) unsafe extern "C" fn lip_sync_file_get_weights(
    this: Ptr,
    time: f32,
    marker: Ptr,
    weights: Ptr,
) {
    unsafe {
        while *((view::elements::<32>(this.add(LIP_SYNC_FILE_KEYS))
            .get(*marker.cast::<i32>() as u64))
        .add(LIP_SYNC_KEY_TIME))
        .cast::<f32>()
            < time
        {
            {
                let place = marker;
                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
            };
        }
        ffi::vector_assign(
            weights,
            (view::elements::<32>(this.add(LIP_SYNC_FILE_KEYS)).get(*marker.cast::<i32>() as u64))
                .add(LIP_SYNC_KEY_KEYS),
        );
    }
}

// LipSyncFile::NewLoader
pub(crate) unsafe extern "C" fn lip_sync_file_new_loader(_this: Ptr) -> Ptr {
    unsafe { crate::asset::assetloaderbase::lipsyncfile() }
}

// LipSyncFileReader::Update
pub(crate) unsafe extern "C" fn lip_sync_file_reader_update(this: Ptr, timestep: f32) {
    unsafe {
        if !ffi::lip_sync_file_reader_valid(this) {
            return;
        }
        {
            let place = this.add(LIP_SYNC_FILE_READER_TIME);
            *place.cast::<f32>() = *place.cast::<f32>() + timestep;
        };
        if *this.add(LIP_SYNC_FILE_READER_TIME).cast::<f32>()
            > *(((ffi::asset_ref_get(this.add(LIP_SYNC_FILE_READER_LS_REF)))
                .add(LIP_SYNC_FILE_TIME_BOUND))
            .wrapping_add(4))
            .cast::<f32>()
        {
            ffi::asset_ref_clear(this.add(LIP_SYNC_FILE_READER_LS_REF));
        }
    }
}

// LipSyncFileReader::UpdateWeights
pub(crate) unsafe extern "C" fn lip_sync_file_reader_update_weights(this: Ptr) {
    unsafe {
        if !ffi::lip_sync_file_reader_valid(this) {
            return;
        }
        ffi::lip_sync_file_get_weights(
            ffi::asset_ref_get(this.add(LIP_SYNC_FILE_READER_LS_REF)),
            *this.add(LIP_SYNC_FILE_READER_TIME).cast::<f32>(),
            this.add(LIP_SYNC_FILE_READER_MARKER),
            this.add(LIP_SYNC_FILE_READER_VIS_WEIGHTS),
        );
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::init_rb_tree_iterator(dst);
        });
        {
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                ffi::rb_tree_iterator_assign(
                    iter,
                    tmp.create(|dst| {
                        ffi::map_begin(dst, this.add(LIP_SYNC_FILE_READER_MORPH_WEIGHTS));
                    }),
                );
            }
            while {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different(
                    iter,
                    tmp_2.create(|dst| {
                        ffi::map_end_2(dst, this.add(LIP_SYNC_FILE_READER_MORPH_WEIGHTS));
                    }),
                )
            } {
                {
                    *ffi::rb_tree_iterator_get(iter)
                        .add(PAIR_SECOND_2)
                        .cast::<f32>() = 0.0f32;
                }
                ffi::rb_tree_iterator_next(iter);
            }
        }
        {
            let range1: Ptr = this.add(LIP_SYNC_FILE_READER_VIS_WEIGHTS);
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
                    let vis_weight: Ptr = view::cursor(begin1);
                    {
                        {
                            let place = ffi::map_at_2(
                                this.add(LIP_SYNC_FILE_READER_MORPH_WEIGHTS),
                                ffi::map_at(
                                    this.add(LIP_SYNC_FILE_READER_ID2MORPH),
                                    vis_weight.add(KEY_WEIGHT_ID),
                                ),
                            );
                            *place.cast::<f32>() = *place.cast::<f32>()
                                + *vis_weight.add(KEY_WEIGHT_WEIGHT).cast::<f32>();
                        };
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
    }
}

// LipSyncFileReader::valid
pub(crate) unsafe extern "C" fn lip_sync_file_reader_valid(this: Ptr) -> bool {
    unsafe { ffi::asset_ref_valid(this.add(LIP_SYNC_FILE_READER_LS_REF)) }
}

// LipSyncFileReader::AttachTo
pub(crate) unsafe extern "C" fn lip_sync_file_reader_attach_to(this: Ptr, ls_ref: Ptr) {
    unsafe {
        ffi::asset_ref_assign(this.add(LIP_SYNC_FILE_READER_LS_REF), ls_ref);
        *this.add(LIP_SYNC_FILE_READER_TIME).cast::<f32>() =
            *((ffi::asset_ref_get(this.add(LIP_SYNC_FILE_READER_LS_REF)))
                .add(LIP_SYNC_FILE_TIME_BOUND))
            .cast::<f32>();
        *this.add(LIP_SYNC_FILE_READER_MARKER).cast::<i32>() = 0i32;
    }
}

// LipSyncFileReader::SetVisemeMorphs
pub(crate) unsafe extern "C" fn lip_sync_file_reader_set_viseme_morphs(this: Ptr, phn2morph: Ptr) {
    unsafe {
        let phn_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let phn = phn_storage.create(|dst| {
            ffi::init_basic_string_2(dst);
        });
        let morph_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let morph = morph_storage.create(|dst| {
            ffi::init_basic_string_2(dst);
        });
        let phn2vis_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map)));
        let phn2vis = phn2vis_storage.create(|dst| {
            ffi::init_map(
                dst,
                view::elements::<48>(
                    (ffi::engine_get_lip_sync_system(ffi::engine_instance()))
                        .add(LIP_SYNC_SYSTEM_PHN2VIS),
                )
                .get(0i32 as u64),
            );
        });
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::init_rb_tree_const_iterator_2(dst);
        });
        {
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                ffi::rb_tree_const_iterator_assign_2(
                    iter,
                    tmp.create(|dst| {
                        ffi::map_begin_2(dst, phn2morph);
                    }),
                );
            }
            while {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_2(
                    iter,
                    tmp_2.create(|dst| {
                        ffi::map_end_3(dst, phn2morph);
                    }),
                )
            } {
                {
                    ffi::basic_string_assign(
                        phn,
                        ffi::rb_tree_const_iterator_get_2(iter).add(PAIR_FIRST),
                    );
                    ffi::basic_string_assign(
                        morph,
                        ffi::rb_tree_const_iterator_get_2(iter).add(PAIR_SECOND_3),
                    );
                    let mut id: i32 = *ffi::map_at_3(phn2vis, phn).cast::<i32>();
                    ffi::basic_string_assign(
                        ffi::map_at(
                            this.add(LIP_SYNC_FILE_READER_ID2MORPH),
                            (&raw mut id).cast::<u8>(),
                        ),
                        morph,
                    );
                    *(ffi::map_at_2(this.add(LIP_SYNC_FILE_READER_MORPH_WEIGHTS), morph))
                        .cast::<f32>() = 0.0f32;
                }
                ffi::rb_tree_const_iterator_next(iter);
            }
        }
    }
}

// LipSyncFileReader::GetMorphWeights
pub(crate) unsafe extern "C" fn lip_sync_file_reader_get_morph_weights(this: Ptr) -> Ptr {
    unsafe { this.add(LIP_SYNC_FILE_READER_MORPH_WEIGHTS) }
}

crate::view::nodes::record!(KeyStorage,32,{keys:crate::view::nodes::Array<8>,time:crate::view::nodes::Int});
crate::asset::lifetime::asset!(
    "11LipSyncFile", crate::asset::assetbase::INFO, 96;
    crate::asset::assetbase::loaded, super::lip_sync_file_new_loader;
    members {
        56 => crate::view::nodes::Entries<super::KeyStorage>,
    }
    initialize super::initialize_lip_sync_file_lip_sync_file;
);
