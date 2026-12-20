// ABI storage, native library calls and class dispatch for XML/Parsers/musicxmlparser.
// Game logic lives in ../src/xml/parsers/musicxmlparser.rs.
#include "support.h"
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
#include "musicxmlparser.h"

#include <Utility/commonregex.h>
#include <Utility/strings.h>

#include <XML/xml_helper.h>
#include <Logging/logdata.h>

#include <tinyxml.h>

#include <algorithm>




namespace { namespace check_SEGMENT_NAME { using lc_type=MusicXMLParser::Segment; static_assert(__builtin_offsetof(lc_type, name)==0, "Check SEGMENT_NAME offset"); } }
namespace { namespace check_SEGMENT_PATH { using lc_type=MusicXMLParser::Segment; static_assert(__builtin_offsetof(lc_type, path)==32, "Check SEGMENT_PATH offset"); } }
namespace { namespace check_SONG_REF_NAME { using lc_type=MusicXMLParser::SongRef; static_assert(__builtin_offsetof(lc_type, name)==0, "Check SONG_REF_NAME offset"); } }
namespace { namespace check_SONG_NAME { using lc_type=MusicXMLParser::Song; static_assert(__builtin_offsetof(lc_type, name)==0, "Check SONG_NAME offset"); } }
namespace { namespace check_SONG_START_SEGMENT { using lc_type=MusicXMLParser::Song; static_assert(__builtin_offsetof(lc_type, start_segment)==32, "Check SONG_START_SEGMENT offset"); } }
namespace { namespace check_SONG_TYPE { using lc_type=MusicXMLParser::Song; static_assert(__builtin_offsetof(lc_type, type)==64, "Check SONG_TYPE offset"); } }
namespace { namespace check_SONG_FILE_PATH { using lc_type=MusicXMLParser::Song; static_assert(__builtin_offsetof(lc_type, file_path)==96, "Check SONG_FILE_PATH offset"); } }
namespace { namespace check_SONG_SEGMENTS { using lc_type=MusicXMLParser::Song; static_assert(__builtin_offsetof(lc_type, segments)==352, "Check SONG_SEGMENTS offset"); } }
namespace { namespace check_SONG_SONGREFS { using lc_type=MusicXMLParser::Song; static_assert(__builtin_offsetof(lc_type, songrefs)==376, "Check SONG_SONGREFS offset"); } }
namespace { namespace check_MUSIC_XML_PARSER_MUSIC { using lc_type=MusicXMLParser; static_assert(__builtin_offsetof(lc_type, music)==8, "Check MUSIC_XML_PARSER_MUSIC offset"); } }
namespace { namespace check_MUSIC_SONGS { using lc_type=MusicXMLParser::Music; static_assert(__builtin_offsetof(lc_type, songs)==0, "Check MUSIC_SONGS offset"); } }
static_assert(
    sizeof(MusicXMLParser::Song)==400 &&
    __builtin_offsetof(MusicXMLParser::Song,segments)==352 &&
    std::is_trivially_destructible<decltype(MusicXMLParser::Song::segments)::value_type>::value &&
    sizeof(decltype(MusicXMLParser::Song::segments))==24 &&
    alignof(decltype(MusicXMLParser::Song::segments)::value_type)<=alignof(long double) &&
    __builtin_offsetof(MusicXMLParser::Song,songrefs)==376 &&
    std::is_trivially_destructible<decltype(MusicXMLParser::Song::songrefs)::value_type>::value &&
    sizeof(decltype(MusicXMLParser::Song::songrefs))==24 &&
    alignof(decltype(MusicXMLParser::Song::songrefs)::value_type)<=alignof(long double), "Check MusicXMLParser::Song destruction");

// Native value semantics used by view/vector.rs.
static_assert(offsetof(MusicXMLParser::Segment,name)==0,"music name");
static_assert(offsetof(MusicXMLParser::Song,name)==0,"music name");

static_assert(sizeof(MusicXMLParser::Music) == 24, "Rust construction layout");

static_assert(sizeof(MusicXMLParser)==32 && sizeof(MusicXMLParser::Music)==24 && sizeof(MusicXMLParser::Song)==400 &&
    sizeof(MusicXMLParser::SongRef)==32 && sizeof(MusicXMLParser::Segment)==288, "Soundtrack structure sizes");

static_assert(sizeof(MusicXMLParser)==32,"parser storage");
