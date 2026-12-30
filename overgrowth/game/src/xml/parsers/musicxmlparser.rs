//! XML/Parsers/musicxmlparser from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: musicxmlparser.cpp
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
#[path = "bindings/musicxmlparser.rs"]
mod ffi;
pub(crate) mod library;
use crate::{Ptr, Storage, c_text, copy_bytes, view};

const SEGMENT_NAME: usize = 0;
const SEGMENT_PATH: usize = 32;
const SONG_REF_NAME: usize = 0;
const SONG_NAME: usize = 0;
const SONG_START_SEGMENT: usize = 32;
const SONG_TYPE: usize = 64;
const SONG_FILE_PATH: usize = 96;
const SONG_SEGMENTS: usize = 352;
const SONG_SONGREFS: usize = 376;
const MUSIC_XML_PARSER_MUSIC: usize = 8;
const MUSIC_SONGS: usize = 0;
const ERROR: u32 = 16u32;

// MusicXMLParser::Segment::Segment
pub(crate) unsafe extern "C" fn initialize_segment_segment(this: Ptr) {
    unsafe {
        *this.add(SEGMENT_NAME).cast::<i8>() = 0i8;
        *this.add(SEGMENT_PATH).cast::<i8>() = 0i8;
    }
}

// MusicXMLParser::SongRef::SongRef
pub(crate) unsafe extern "C" fn initialize_song_ref_song_ref(this: Ptr) {
    unsafe {
        *this.add(SONG_REF_NAME).cast::<i8>() = 0i8;
    }
}

// MusicXMLParser::Song::Song
pub(crate) unsafe extern "C" fn initialize_song_song(this: Ptr) {
    unsafe {
        *this.add(SONG_NAME).cast::<i8>() = 0i8;
        *this.add(SONG_START_SEGMENT).cast::<i8>() = 0i8;
        *this.add(SONG_TYPE).cast::<i8>() = 0i8;
        *this.add(SONG_FILE_PATH).cast::<i8>() = 0i8;
        view::owners::vector(this.add(SONG_SEGMENTS));
        view::owners::vector(this.add(SONG_SONGREFS));
    }
}

// MusicXMLParser::Load
pub(crate) unsafe extern "C" fn music_xml_parser_load(this: Ptr, path: Ptr) -> u32 {
    unsafe {
        ffi::music_xml_parser_clear(this);
        let doc_storage = std::pin::pin!(Storage::<160>::new(Some(ffi::drop_ti_xml_document)));
        let doc = doc_storage.create(|dst| {
            ffi::init_ti_xml_document(dst, view::characters(path).first);
        });
        ffi::ti_xml_document_load_file(doc);
        let mut error: u32 = 0u32;
        let mut err: i32 = 0i32;
        if !ffi::ti_xml_document_error(doc) {
            let p_root: Ptr = ffi::ti_xml_document_root_element(doc);
            if !p_root.is_null() {
                let h_root_storage = std::pin::pin!(Storage::<8>::new(None));
                let h_root = h_root_storage.create(|dst| {
                    ffi::init_ti_xml_handle(dst, p_root);
                });
                let mut e_song: Ptr = {
                    let tmp = std::pin::pin!(Storage::<8>::new(None));
                    ffi::ti_xml_handle_element(tmp.create(|dst| {
                        ffi::ti_xml_handle_first_child(dst, h_root, c_text(c"Song"));
                    }))
                };
                while !e_song.is_null() {
                    let song_storage = std::pin::pin!(Storage::<400>::new(Some(ffi::drop_song)));
                    let song = song_storage.create(|dst| {
                        ffi::init_song(dst);
                    });
                    err = ffi::strscpy(
                        song.add(SONG_NAME),
                        ffi::ti_xml_element_attribute(e_song, c_text(c"name")),
                        32u64,
                    );
                    if err == 1i32 {
                        error = error | 8u32;
                    } else {
                        if err == 2i32 {
                            error = error | 16u32;
                        }
                    }
                    err = ffi::strscpy(
                        song.add(SONG_TYPE),
                        ffi::ti_xml_element_attribute(e_song, c_text(c"type")),
                        32u64,
                    );
                    if err == 1i32 {
                        error = error | 32u32;
                    } else {
                        if err == 2i32 {
                            error = error | 64u32;
                        }
                    }
                    if ffi::strmtch(song.add(SONG_TYPE), c_text(c"single")) {
                        err = ffi::strscpy(
                            song.add(SONG_FILE_PATH),
                            ffi::ti_xml_element_attribute(e_song, c_text(c"file_path")),
                            256u64,
                        );
                        if err == 1i32 {
                            error = error | 512u32;
                        } else {
                            if err == 2i32 {
                                error = error | 1024u32;
                            }
                        }
                    } else {
                        if ffi::strmtch(song.add(SONG_TYPE), c_text(c"segmented")) {
                            err = ffi::strscpy(
                                song.add(SONG_START_SEGMENT),
                                ffi::ti_xml_element_attribute(e_song, c_text(c"start_segment")),
                                32u64,
                            );
                            if err == 1i32 {
                                error = error | 2048u32;
                            } else {
                                if err == 2i32 {
                                    error = error | 4096u32;
                                }
                            }
                            let mut e_segment: Ptr =
                                ffi::ti_xml_node_first_child_element(e_song, c_text(c"Segment"));
                            while !e_segment.is_null() {
                                let segment_storage = std::pin::pin!(Storage::<288>::new(None));
                                let segment = segment_storage.create(|dst| {
                                    ffi::init_segment(dst);
                                });
                                err = ffi::strscpy(
                                    segment.add(SEGMENT_NAME),
                                    ffi::ti_xml_element_attribute(e_segment, c_text(c"name")),
                                    32u64,
                                );
                                if err == 1i32 {
                                    error = error | 8192u32;
                                } else {
                                    if err == 2i32 {
                                        error = error | 4096u32;
                                    }
                                }
                                err = ffi::strscpy(
                                    segment.add(SEGMENT_PATH),
                                    ffi::ti_xml_element_attribute(e_segment, c_text(c"path")),
                                    256u64,
                                );
                                if err == 1i32 {
                                    error = error | 32768u32;
                                } else {
                                    if err == 2i32 {
                                        error = error | 65536u32;
                                    }
                                }
                                if {
                                    let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                                    view::cursor(tmp_4.create(|dst| {
                                        ffi::std_find(
                                            dst,
                                            tmp_2.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::elements::<288>(song.add(SONG_SEGMENTS))
                                                        .first,
                                                );
                                            }),
                                            tmp_3.create(|dst| {
                                                view::set_pointer(
                                                    dst,
                                                    view::elements::<288>(song.add(SONG_SEGMENTS))
                                                        .last,
                                                );
                                            }),
                                            segment,
                                        );
                                    })) == view::cursor(tmp_5.create(|dst| {
                                        view::set_pointer(
                                            dst,
                                            view::elements::<288>(song.add(SONG_SEGMENTS)).last,
                                        );
                                    }))
                                } {
                                    ffi::vector_push_back(song.add(SONG_SEGMENTS), segment);
                                } else {
                                    {
                                        crate::logging::Line::new(
                                            ERROR,
                                            b"__",
                                            b"musicxmlparser.cpp",
                                            126,
                                        )
                                        .bytes(b"Segment ")
                                        .detail(crate::logging::music::segment, segment)
                                        .bytes(b" already has a copy in the song, skipping.")
                                        .newline();
                                    }
                                }
                                e_segment = ffi::ti_xml_node_next_sibling_element(
                                    e_segment,
                                    c_text(c"Segment"),
                                );
                            }
                            if view::elements::<288>(song.add(SONG_SEGMENTS)).len() == (0i32 as u64)
                            {
                                error = error | 256u32;
                            }
                        } else {
                            if ffi::strmtch(song.add(SONG_TYPE), c_text(c"layered")) {
                                let mut e_song_ref: Ptr = ffi::ti_xml_node_first_child_element(
                                    e_song,
                                    c_text(c"SongRef"),
                                );
                                while !e_song_ref.is_null() {
                                    let sr_storage = std::pin::pin!(Storage::<32>::new(None));
                                    let sr = sr_storage.create(|dst| {
                                        ffi::init_song_ref(dst);
                                    });
                                    err = ffi::strscpy(
                                        sr.add(SONG_REF_NAME),
                                        ffi::ti_xml_element_attribute(e_song_ref, c_text(c"name")),
                                        32u64,
                                    );
                                    if err == 1i32 {
                                        error = error | 262144u32;
                                    } else {
                                        if err == 2i32 {
                                            error = error | 524288u32;
                                        }
                                    }
                                    ffi::vector_push_back_2(song.add(SONG_SONGREFS), sr);
                                    e_song_ref = ffi::ti_xml_node_next_sibling_element(
                                        e_song_ref,
                                        c_text(c"SongRef"),
                                    );
                                }
                            } else {
                                error = error | 128u32;
                            }
                        }
                    }
                    if {
                        let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
                        view::cursor(tmp_9.create(|dst| {
                            ffi::std_find_2(
                                dst,
                                tmp_7.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::elements::<400>(
                                            this.add(MUSIC_XML_PARSER_MUSIC).add(MUSIC_SONGS),
                                        )
                                        .first,
                                    );
                                }),
                                tmp_8.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::elements::<400>(
                                            this.add(MUSIC_XML_PARSER_MUSIC).add(MUSIC_SONGS),
                                        )
                                        .last,
                                    );
                                }),
                                song,
                            );
                        })) == view::cursor(tmp_10.create(|dst| {
                            view::set_pointer(
                                dst,
                                view::elements::<400>(
                                    this.add(MUSIC_XML_PARSER_MUSIC).add(MUSIC_SONGS),
                                )
                                .last,
                            );
                        }))
                    } {
                        ffi::vector_push_back_3(
                            this.add(MUSIC_XML_PARSER_MUSIC).add(MUSIC_SONGS),
                            song,
                        );
                    } else {
                        {
                            crate::logging::Line::new(ERROR, b"__", b"musicxmlparser.cpp", 157)
                                .bytes(b"Song ")
                                .detail(crate::logging::music::song, song)
                                .bytes(b" already has matching instance in the song list structure, skipping.")
                                .newline();
                        }
                    }
                    e_song = ffi::ti_xml_node_next_sibling_element(e_song, c_text(c"Song"));
                }
                if view::elements::<400>(this.add(MUSIC_XML_PARSER_MUSIC).add(MUSIC_SONGS)).len()
                    == (0i32 as u64)
                {
                    error = error | 131072u32;
                }
            } else {
                error = error | 131072u32;
            }
        } else {
            error = error | 4u32;
            {
                crate::logging::Line::new(ERROR, b"__", b"musicxmlparser.cpp", 171)
                    .bytes(b"Unable to parse xml document:")
                    .text(path)
                    .bytes(b" ")
                    .c_string(ffi::ti_xml_document_error_desc(doc))
                    .newline();
            }
        }
        error
    }
}

// MusicXMLParser::Save
pub(crate) unsafe extern "C" fn music_xml_parser_save(_this: Ptr, _path: Ptr) -> bool {
    {
        crate::logging::Line::new(ERROR, b"__", b"musicxmlparser.cpp", 178)
            .bytes(b"No saving routine implemented for MusixXMLParser")
            .newline();
    }
    false
}

// MusicXMLParser::Clear
pub(crate) unsafe extern "C" fn music_xml_parser_clear(this: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_music)));
            ffi::music_assign(
                this.add(MUSIC_XML_PARSER_MUSIC),
                tmp.create(|dst| {
                    ffi::init_music(dst);
                }),
            );
        }
    }
}

// MusicXMLParser::Song::GetStartSegment
pub(crate) unsafe extern "C" fn song_get_start_segment(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let segit_storage = std::pin::pin!(Storage::<8>::new(None));
        let segit = segit_storage.create(|dst| {
            ffi::init_normal_iterator(dst);
        });
        {
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                ffi::normal_iterator_assign(
                    segit,
                    tmp.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<288>(this.add(SONG_SEGMENTS)).first,
                        );
                    }),
                );
            }
            while {
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                view::cursor(segit)
                    != view::cursor(tmp_3.create(|dst| {
                        view::set_pointer(dst, view::elements::<288>(this.add(SONG_SEGMENTS)).last);
                    }))
            } {
                {
                    if ffi::strmtch(
                        view::cursor(segit).add(SEGMENT_NAME),
                        this.add(SONG_START_SEGMENT),
                    ) {
                        copy_bytes(view::cursor(segit), output, 288);
                        return output;
                    }
                }
                {
                    let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                    tmp_2.create(|dst| {
                        ffi::normal_iterator_next(dst, segit, 0i32);
                    });
                }
            }
        }
        {
            crate::logging::Line::new(ERROR, b"__", b"musicxmlparser.cpp", 194)
                .bytes(b"Unable to find start segment with name ")
                .c_string(this.add(SONG_START_SEGMENT))
                .newline();
        }
        ffi::init_segment(output);
        output
    }
}

pub(crate) mod interface {
    use super::{
        music_xml_parser_clear as clear, music_xml_parser_load as load,
        music_xml_parser_save as save,
    };
    crate::class::derived_class!("14MusicXMLParser", crate::xml::parsers::base::INFO;load,save,clear);
    pub(crate) unsafe extern "C" fn create(p: crate::Ptr) {
        unsafe {
            p.write_bytes(0, 32);
            p.cast::<*const ()>().write(VIRTUALS);
        }
    }
}
