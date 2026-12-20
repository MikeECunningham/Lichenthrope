// ABI storage, native library calls and class dispatch for Compat/processpool.
// Game logic lives in ../src/compat/processpool.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: processpool.cpp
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
#include "processpool.h"

#include "Logging/logdata.h"

#include <iostream>
#include <sstream>
#include <cstring>
#include <cstdlib>
#include <vector>
#include <queue>

#ifndef _WIN32
#include <pthread.h>
#endif

using std::cout;
using std::endl;
using std::queue;
using std::string;
using std::swap;
using std::vector;
using std::wstring;

namespace {
#ifdef _WIN32
const char *kWorkerProcessString = "ProcessPool::IAmAWorkerProcess";
#endif
#ifdef _WIN32
const char *kChildInitString = "ACK_INIT: Child process reporting for duty";
#endif
}  // namespace

namespace {
#ifdef _WIN32
void ErrorExit(const string &msg) {
    MessageBox(NULL, msg.c_str(), TEXT("Error"), MB_OK);
    ExitProcess(1);
}
#else
#endif
}  // namespace


namespace {
#ifdef _WIN32
DWORD WINAPI ThreadFunc(LPVOID process_handle_ptr) {
    ((ProcessHandle *)process_handle_ptr)->ProcessInBackground();
    return 0;
}
#else
#endif
}  // namespace

namespace {
const int kPathBufferSize = 1024;
const int kPipeBufSize = 256;
#ifdef _WIN32
wstring WStrFromCStr(const char *cstr) {
    int cstr_len = (int)strlen(cstr);
    wstring wstr;
    wstr.resize(cstr_len);
    for (int i = 0; i < cstr_len; ++i) {
        wstr[i] = cstr[i];
    }
    return wstr;
}
#endif

#ifdef _WIN32
void ReadMessageFromPipe(const HANDLE &pipe_handle, string *msg) {
    DWORD dwRead;
    CHAR chBuf[kPipeBufSize];
    BOOL bSuccess = FALSE;
    string &message = *msg;
    message.clear();

    int offset = 0;
    bool continue_reading = true;
    while (continue_reading) {
        if (!ReadFile(pipe_handle, chBuf, 1, &dwRead, NULL)) {
            ExitProcess(1);  // Other process was probably killed
        }
        if (chBuf[0] == '\0') {
            continue_reading = false;
        } else {
            message += chBuf[0];
        }
    }
}
#else
#endif
}  // namespace

#ifdef _WIN32
void WriteMessageToPipe(const HANDLE &pipe_handle, const string &msg) {
    int msg_length = (int)msg.length();
    int total_sent = 0;
    DWORD num_written;
    while (total_sent < msg_length) {
        if (!WriteFile(pipe_handle, &msg[0], (DWORD)msg.length(), &num_written, NULL)) {
            ExitProcess(1);  // Other process was probably killed
        }
        total_sent += num_written;
    }
    CHAR end_str[] = {'\0'};
    if (!WriteFile(pipe_handle, end_str, 1, &num_written, NULL) || num_written != 1) {
        ExitProcess(1);  // Other process was probably killed
    }
}
#else
void WriteMessageToPipe(int pipe_handle, const string &msg);
#endif

#ifdef _WIN32
OSProcess::OSProcess(const string &worker_path) {
    LOGI << "Creating OS Process" << endl;
    wchar_t path_utf16_buf[kPathBufferSize];
    GetModuleFileNameW(NULL, path_utf16_buf, kPathBufferSize);
    int last_slash_pos = -1;
    for (int i = 0; i < kPathBufferSize; ++i) {
        if (path_utf16_buf[i] == '\\') {
            path_utf16_buf[i] = '/';
            last_slash_pos = i;
        } else if (path_utf16_buf[i] == '\0') {
            break;
        }
    }

    if (!MultiByteToWideChar(CP_UTF8, 0, worker_path.c_str(), -1, &path_utf16_buf[last_slash_pos + 1], kPathBufferSize - (last_slash_pos + 1))) {
        ErrorExit("Error converting worker path utf8 string to utf16: " + worker_path);
    }

    // This uses UTF16 for the first arg and UTF8 for subsequent args
    wstring param;
    param.reserve(kPathBufferSize);
    param += '\"';
    param += path_utf16_buf;
    param += '\"';
    param += L" ";
    param += WStrFromCStr(kWorkerProcessString);

    STARTUPINFOW startup_info;
    memset(&startup_info, 0, sizeof(startup_info));
    memset(&process_info_, 0, sizeof(process_info_));
    startup_info.cb = sizeof(startup_info);
    startup_info.dwFlags |= STARTF_USESTDHANDLES;

    SECURITY_ATTRIBUTES inheritable;
    inheritable.nLength = sizeof(SECURITY_ATTRIBUTES);
    inheritable.bInheritHandle = TRUE;
    inheritable.lpSecurityDescriptor = NULL;

    // Create pipes for communication with child
    if (!CreatePipe(&read_pipe_, &startup_info.hStdOutput, &inheritable, 0)) {
        ErrorExit("Error creating first child process pipe");
    }
    if (!CreatePipe(&startup_info.hStdInput, &write_pipe_, &inheritable, 0)) {
        ErrorExit("Error creating second child process pipe");
    }
    startup_info.hStdError = GetStdHandle(STD_OUTPUT_HANDLE);

    // Set parent end of pipes to not be inheritable
    if (!SetHandleInformation(read_pipe_, HANDLE_FLAG_INHERIT, 0)) {
        ErrorExit("Error setting inherit properties of first child process pipe");
    }
    if (!SetHandleInformation(write_pipe_, HANDLE_FLAG_INHERIT, 0)) {
        ErrorExit("Error setting inherit properties of second child process pipe");
    }

    if (!CreateProcessW(path_utf16_buf,
                        &param[0],
                        NULL, NULL, true,
                        NORMAL_PRIORITY_CLASS,
                        NULL, NULL, &startup_info,
                        &process_info_)) {
        ErrorExit("Could not open process: " + worker_path);
    }

    if (WaitForChildMessage() != kChildInitString) {
        ErrorExit("Invalid initial acknowledgement from child process");
    }
}

OSProcess::~OSProcess() {
    CloseHandle(process_info_.hThread);
    TerminateProcess(process_info_.hProcess, 0);
    CloseHandle(process_info_.hProcess);
    CloseHandle(read_pipe_);
    CloseHandle(write_pipe_);
}
#else
#ifdef __APPLE__
#include <mach-o/dyld.h>
#endif

#include <signal.h>
#endif

namespace {

}  // namespace

namespace { namespace check_PROCESS_POOL_PROCESSES { using lc_type=ProcessPool; static_assert(__builtin_offsetof(lc_type, processes_)==32, "Check PROCESS_POOL_PROCESSES offset"); } }
namespace { namespace check_PROCESS_POOL_WORKER_PATH { using lc_type=ProcessPool; static_assert(__builtin_offsetof(lc_type, worker_path_)==0, "Check PROCESS_POOL_WORKER_PATH offset"); } }
namespace { namespace check_PROCESS_POOL_TASKS { using lc_type=ProcessPool; static_assert(__builtin_offsetof(lc_type, tasks_)==56, "Check PROCESS_POOL_TASKS offset"); } }
namespace { namespace check_PROCESS_POOL_IDLE_EVENT_MUTEX { using lc_type=ProcessPool; static_assert(__builtin_offsetof(lc_type, idle_event_mutex_)==176, "Check PROCESS_POOL_IDLE_EVENT_MUTEX offset"); } }
namespace { namespace check_PROCESS_POOL_IDLE_EVENT_BOOL { using lc_type=ProcessPool; static_assert(__builtin_offsetof(lc_type, idle_event_bool_)==264, "Check PROCESS_POOL_IDLE_EVENT_BOOL offset"); } }
namespace { namespace check_PROCESS_POOL_IDLE_EVENT_COND { using lc_type=ProcessPool; static_assert(__builtin_offsetof(lc_type, idle_event_cond_)==216, "Check PROCESS_POOL_IDLE_EVENT_COND offset"); } }
namespace { namespace check_PROCESS_POOL_MUTEX { using lc_type=ProcessPool; static_assert(__builtin_offsetof(lc_type, mutex_)==136, "Check PROCESS_POOL_MUTEX offset"); } }
namespace { namespace check_PROCESS_HANDLE_IDLE { using lc_type=ProcessHandle; static_assert(__builtin_offsetof(lc_type, idle_)==0, "Check PROCESS_HANDLE_IDLE offset"); } }
namespace { namespace check_PROCESS_HANDLE_OS_PROCESS { using lc_type=ProcessHandle; static_assert(__builtin_offsetof(lc_type, os_process_)==4, "Check PROCESS_HANDLE_OS_PROCESS offset"); } }
namespace { namespace check_PROCESS_HANDLE_PARENT_PROCESS_POOL { using lc_type=ProcessHandle; static_assert(__builtin_offsetof(lc_type, parent_process_pool_)==16, "Check PROCESS_HANDLE_PARENT_PROCESS_POOL offset"); } }
namespace { namespace check_OS_PROCESS_READ_PIPE { using lc_type=OSProcess; static_assert(__builtin_offsetof(lc_type, read_pipe_)==0, "Check OS_PROCESS_READ_PIPE offset"); } }
namespace { namespace check_OS_PROCESS_PROCESS_INFO { using lc_type=OSProcess; static_assert(__builtin_offsetof(lc_type, process_info_)==8, "Check OS_PROCESS_PROCESS_INFO offset"); } }
namespace { namespace check_OS_PROCESS_WRITE_PIPE { using lc_type=OSProcess; static_assert(__builtin_offsetof(lc_type, write_pipe_)==4, "Check OS_PROCESS_WRITE_PIPE offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const std::string, int (*)(int, const char **)>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND offset"); } }
static_assert(sizeof(ProcessHandle)==24 && __builtin_offsetof(ProcessHandle,os_process_)==4, "Check process_handle delete");
static_assert(sizeof(ProcessHandle)==24 && alignof(ProcessHandle)<=alignof(long double), "Check ProcessHandle allocation");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<char *>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::vector<ProcessHandle *>) == 24, "container ABI");
static_assert(sizeof(std::vector<char *>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(ProcessHandle *) == 8, "Element size for ProcessHandle *");
static_assert(sizeof(char *) == 8, "Element size for char *");

static_assert(sizeof(std::string)==32, "Rust element width");

static_assert(__builtin_offsetof(ProcessHandle, idle_) == 0 && sizeof(((ProcessHandle*)nullptr)->idle_) == 1, "Check PROCESS_HANDLE_IDLE view");
