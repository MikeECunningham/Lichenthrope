// ABI storage, native library calls and class dispatch for Internal/dialogues.
// Game logic lives in ../src/internal/dialogues.rs.
#include "support.h"

//-----------------------------------------------------------------------------
//           Name: dialogues.cpp
//      Developer: Wolfire Games LLC
//    Description: This is a simple wrapper for displaying save/load dialogue boxes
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
#include "dialogues.h"

#include <Internal/filesystem.h>
#include <Internal/snprintf.h>

#include <Logging/logdata.h>
#include <UserInput/input.h>
#include <Compat/compat.h>
#include <Wrappers/linux_gtk.h>

#ifdef __APPLE__
#include <Compat/Mac/os_file_dialogs_mac.h>
#endif

#include <SDL.h>

#ifdef _WIN32
#define NOMINMAX
#include <windows.h>
#include <direct.h>
#include <CommDlg.h>
#include <strsafe.h>
#endif

using namespace Dialog;

#ifdef _WIN32
static DialogErr SetUpWindowsFilterString(wchar_t* buffer, int buffer_size, int BUFFER_SIZE, const wchar_t* extension) {
    size_t cur_len = 0;

    // Build description string, e.g.: "(*.tga; *.jpg; *.dds)\0*.tga;*.jpg;*.dds"
    if (StringCbPrintfW(&buffer[cur_len], BUFFER_SIZE - (cur_len + 1), L"(") != S_OK)
        return INTERNAL_BUFFER_TOO_SMALL;
    cur_len += wcslen(&buffer[cur_len]);

    for (size_t offset = 0; offset < buffer_size;) {
        if (offset > 0) {
            if (StringCbPrintfW(&buffer[cur_len], BUFFER_SIZE - (cur_len + 1), L"; ") != S_OK)
                return INTERNAL_BUFFER_TOO_SMALL;
            cur_len += wcslen(&buffer[cur_len]);
        }

        if (StringCbPrintfW(&buffer[cur_len], BUFFER_SIZE - (cur_len + 1), L"*.%s", &extension[offset]) != S_OK)
            return INTERNAL_BUFFER_TOO_SMALL;
        cur_len += wcslen(&buffer[cur_len]);

        offset += wcslen(&extension[offset]) + 1;
    }

    if (StringCbPrintfW(&buffer[cur_len], BUFFER_SIZE - (cur_len + 1), L")") != S_OK)
        return INTERNAL_BUFFER_TOO_SMALL;
    cur_len += wcslen(&buffer[cur_len]) + 1;

    for (size_t offset = 0; offset < buffer_size;) {
        if (offset > 0) {
            if (StringCbPrintfW(&buffer[cur_len], BUFFER_SIZE - (cur_len + 1), L";") != S_OK)
                return INTERNAL_BUFFER_TOO_SMALL;
            cur_len += wcslen(&buffer[cur_len]);
        }

        if (StringCbPrintfW(&buffer[cur_len], BUFFER_SIZE - (cur_len + 1), L"*.%s", &extension[offset]) != S_OK)
            return INTERNAL_BUFFER_TOO_SMALL;
        cur_len += wcslen(&buffer[cur_len]);

        offset += wcslen(&extension[offset]) + 1;
    }

    // Separate filter from wildcard option with null
    cur_len += 1;

    // Add wildcard option description: "All Files (*.*)\0*.*"
    if (StringCbPrintfW(&buffer[cur_len], BUFFER_SIZE - (cur_len + 1), L"All Files (*.*)") != S_OK)
        return INTERNAL_BUFFER_TOO_SMALL;
    cur_len += wcslen(&buffer[cur_len]) + 1;

    if (StringCbPrintfW(&buffer[cur_len], BUFFER_SIZE - (cur_len + 1), L"*.*") != S_OK)
        return INTERNAL_BUFFER_TOO_SMALL;
    cur_len += wcslen(&buffer[cur_len]) + 1;

    // Add final double-null to end the list
    buffer[cur_len] = '\0';

    return NO_ERR;
}

static DialogErr FormatFullPath(wchar_t* buffer, int BUFFER_SIZE, const wchar_t* initial_dir) {
    if (!_wgetcwd(buffer, BUFFER_SIZE)) {
        return GET_CWD_FAILED;
    }
    if ((int)(wcslen(buffer) + 1 + wcslen(initial_dir)) >= BUFFER_SIZE) {
        return INTERNAL_BUFFER_TOO_SMALL;
    }
    wcscat(buffer, L"\\");
    wcscat(buffer, initial_dir);
    // Convert / to \ for Windows
    for (int i = 0; i < BUFFER_SIZE; i++) {
        if (buffer[i] == '\0') {
            break;
        } else if (buffer[i] == '/') {
            buffer[i] = '\\';
        }
    }
    return NO_ERR;
}
#endif
