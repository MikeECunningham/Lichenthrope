// ABI storage, native library calls and class dispatch for Compat/fileio.
// Game logic lives in ../src/compat/fileio.rs.
#include "support.h"

//-----------------------------------------------------------------------------
//           Name: fileio.cpp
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
#include "fileio.h"

#include <Internal/filesystem.h>
#include <Internal/casecorrectpath.h>

#ifdef _WIN32
#define NOMINMAX
#include <windows.h>
#endif

using std::fstream;
using std::ifstream;
using std::ios_base;
using std::ofstream;
using std::string;
using std::wstring;

#ifdef _WIN32
wstring UTF16fromUTF8(const string& path_utf8) {
    int size = MultiByteToWideChar(CP_UTF8, 0, path_utf8.c_str(), -1, NULL, 0);
    wstring path_utf16;
    path_utf16.resize(size);
    MultiByteToWideChar(CP_UTF8, 0, path_utf8.c_str(), -1, &path_utf16[0], size);
    return path_utf16;
}

string UTF8fromUTF16(const wstring& path_utf16) {
    int size = WideCharToMultiByte(CP_UTF8, 0, path_utf16.c_str(), -1, NULL, 0, NULL, NULL);
    string output;
    output.resize(size);
    WideCharToMultiByte(CP_UTF8, 0, path_utf16.c_str(), -1, &output[0], size, NULL, NULL);
    return output;
}
#endif
