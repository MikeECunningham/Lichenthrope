//! Compat/processpool from Overdone. Modified and translated to Rust.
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

#[rustfmt::skip]
#[path = "bindings/processpool.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, array_element, c_text, view, zero_bytes};

const PROCESS_POOL_PROCESSES: usize = 32;
const PROCESS_POOL_WORKER_PATH: usize = 0;
const PROCESS_POOL_TASKS: usize = 56;
const PROCESS_POOL_IDLE_EVENT_MUTEX: usize = 176;
const PROCESS_POOL_IDLE_EVENT_BOOL: usize = 264;
const PROCESS_POOL_IDLE_EVENT_COND: usize = 216;
const PROCESS_POOL_MUTEX: usize = 136;
const PROCESS_HANDLE_IDLE: usize = 0;
const PROCESS_HANDLE_OS_PROCESS: usize = 4;
const PROCESS_HANDLE_PARENT_PROCESS_POOL: usize = 16;
const OS_PROCESS_READ_PIPE: usize = 0;
const OS_PROCESS_PROCESS_INFO: usize = 8;
const OS_PROCESS_WRITE_PIPE: usize = 4;
const ERROR: u32 = 16u32;
const NO_TASK_IN_QUEUE: i32 = -2i32;
const NO_IDLE_PROCESS: i32 = -1i32;
const SUCCESS: i32 = 0i32;
const INFO: u32 = 4u32;

// (anonymous namespace)::ErrorExit
pub(crate) unsafe extern "C" fn anonymous_namespace_error_exit(msg: Ptr) {
    unsafe {
        {
            crate::logging::Line::new(ERROR, b"__", b"processpool.cpp", 59)
                .text(msg)
                .newline();
        }
        ffi::exit(1i32);
    }
}

// ProcessPool::Resize
pub(crate) unsafe extern "C" fn process_pool_resize(this: Ptr, size: i32) {
    unsafe {
        let old_size: i32 = view::elements::<8>(this.add(PROCESS_POOL_PROCESSES)).len() as i32;
        {
            let mut i: i32 = size;
            while i < old_size {
                {
                    ffi::delete_process_handle(
                        *(view::elements::<8>(this.add(PROCESS_POOL_PROCESSES)).get(i as u64))
                            .cast::<Ptr>(),
                    );
                }
                i = i.wrapping_add(1i32);
            }
        }
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::vector_resize(this.add(PROCESS_POOL_PROCESSES), size as u64, tmp.put(NULL));
        }
        {
            let mut i_2: i32 = old_size;
            while i_2 < size {
                {
                    *(view::elements::<8>(this.add(PROCESS_POOL_PROCESSES)).get(i_2 as u64))
                        .cast::<Ptr>() =
                        ffi::new_process_handle(this.add(PROCESS_POOL_WORKER_PATH), this);
                }
                i_2 = i_2.wrapping_add(1i32);
            }
        }
    }
}

// ProcessPool::GetIdleProcessIndex
pub(crate) unsafe extern "C" fn process_pool_get_idle_process_index(this: Ptr) -> i32 {
    unsafe {
        let num_processes: i32 = view::elements::<8>(this.add(PROCESS_POOL_PROCESSES)).len() as i32;
        {
            let mut i: i32 = 0i32;
            while i < num_processes {
                {
                    if ffi::process_handle_idle(
                        *(view::elements::<8>(this.add(PROCESS_POOL_PROCESSES)).get(i as u64))
                            .cast::<Ptr>(),
                    ) {
                        return i;
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        1i32.wrapping_neg()
    }
}

// ProcessPool::ProcessFirstTaskInQueue
pub(crate) unsafe extern "C" fn process_pool_process_first_task_in_queue(this: Ptr) -> i32 {
    unsafe {
        if ffi::queue_empty(this.add(PROCESS_POOL_TASKS)) {
            let num_processes: i32 =
                view::elements::<8>(this.add(PROCESS_POOL_PROCESSES)).len() as i32;
            let mut num_idle: i32 = 0i32;
            {
                let mut i: i32 = 0i32;
                while i < num_processes {
                    {
                        if ffi::process_handle_idle(
                            *(view::elements::<8>(this.add(PROCESS_POOL_PROCESSES)).get(i as u64))
                                .cast::<Ptr>(),
                        ) {
                            num_idle = num_idle.wrapping_add(1i32);
                        }
                    }
                    i = i.wrapping_add(1i32);
                }
            }
            if num_idle == num_processes {
                if ffi::pthread_mutex_lock(this.add(PROCESS_POOL_IDLE_EVENT_MUTEX)) != 0i32 {
                    {
                        let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::anonymous_namespace_error_exit(tmp.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"Error locking mutex"));
                        }));
                    }
                }
                *this.add(PROCESS_POOL_IDLE_EVENT_BOOL).cast::<bool>() = true;
                if ffi::pthread_cond_signal(this.add(PROCESS_POOL_IDLE_EVENT_COND)) != 0i32 {
                    {
                        let tmp_2 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::anonymous_namespace_error_exit(tmp_2.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"Error signalling condition"));
                        }));
                    }
                }
                if ffi::pthread_mutex_unlock(this.add(PROCESS_POOL_IDLE_EVENT_MUTEX)) != 0i32 {
                    {
                        let tmp_3 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::anonymous_namespace_error_exit(tmp_3.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"Error unlocking mutex"));
                        }));
                    }
                }
            }
            return NO_TASK_IN_QUEUE;
        } else {
            if ffi::pthread_mutex_lock(this.add(PROCESS_POOL_IDLE_EVENT_MUTEX)) != 0i32 {
                {
                    let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::anonymous_namespace_error_exit(tmp_4.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Error locking mutex"));
                    }));
                }
            }
            *this.add(PROCESS_POOL_IDLE_EVENT_BOOL).cast::<bool>() = false;
            if ffi::pthread_mutex_unlock(this.add(PROCESS_POOL_IDLE_EVENT_MUTEX)) != 0i32 {
                {
                    let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::anonymous_namespace_error_exit(tmp_5.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Error unlocking mutex"));
                    }));
                }
            }
        }
        let idle_process: i32 = ffi::process_pool_get_idle_process_index(this);
        if idle_process == 1i32.wrapping_neg() {
            return NO_IDLE_PROCESS;
        }
        ffi::process_handle_process(
            *(view::elements::<8>(this.add(PROCESS_POOL_PROCESSES)).get(idle_process as u64))
                .cast::<Ptr>(),
            ffi::queue_front(this.add(PROCESS_POOL_TASKS)),
        );
        ffi::queue_pop(this.add(PROCESS_POOL_TASKS));
        SUCCESS
    }
}

// ProcessPool::ProcessPool
pub(crate) unsafe fn initialize_process_pool_process_pool(this: Ptr, worker_path: Ptr, size: i32) {
    unsafe {
        ffi::init_basic_string_2(this.add(PROCESS_POOL_WORKER_PATH), worker_path);
        ffi::init_vector(this.add(PROCESS_POOL_PROCESSES));
        ffi::init_queue(this.add(PROCESS_POOL_TASKS));
        zero_bytes(this.add(PROCESS_POOL_MUTEX), 40);
        zero_bytes(this.add(PROCESS_POOL_IDLE_EVENT_MUTEX), 40);
        zero_bytes(this.add(PROCESS_POOL_IDLE_EVENT_COND), 48);
        ffi::pthread_mutex_init(this.add(PROCESS_POOL_MUTEX), NULL);
        ffi::pthread_mutex_init(this.add(PROCESS_POOL_IDLE_EVENT_MUTEX), NULL);
        ffi::pthread_cond_init(this.add(PROCESS_POOL_IDLE_EVENT_COND), NULL);
        *this.add(PROCESS_POOL_IDLE_EVENT_BOOL).cast::<bool>() = true;
        ffi::process_pool_resize(this, size);
    }
}

// ProcessPool::~ProcessPool
#[unsafe(export_name = "_ZN11ProcessPoolD1Ev")]
pub(crate) unsafe extern "C" fn destroy_process_pool_process_pool(this: Ptr) {
    unsafe {
        ffi::process_pool_resize(this, 0i32);
        ffi::pthread_mutex_destroy(this.add(PROCESS_POOL_MUTEX));
        ffi::pthread_mutex_destroy(this.add(PROCESS_POOL_IDLE_EVENT_MUTEX));
        ffi::pthread_cond_destroy(this.add(PROCESS_POOL_IDLE_EVENT_COND));
        // Workers have all joined. Abandoned jobs own strings in the queue.
        ffi::drop_queue(this.add(PROCESS_POOL_TASKS));
        crate::view::owners::free(this.add(PROCESS_POOL_PROCESSES));
        crate::text::destroy(this.add(PROCESS_POOL_WORKER_PATH));
    }
}

// ProcessPool::Schedule
pub(crate) unsafe extern "C" fn process_pool_schedule(this: Ptr, task: Ptr) {
    unsafe {
        if ffi::pthread_mutex_lock(this.add(PROCESS_POOL_MUTEX)) != 0i32 {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::anonymous_namespace_error_exit(tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Error locking mutex"));
                }));
            }
        }
        ffi::queue_push(this.add(PROCESS_POOL_TASKS), task);
        ffi::process_pool_process_first_task_in_queue(this);
        if ffi::pthread_mutex_unlock(this.add(PROCESS_POOL_MUTEX)) != 0i32 {
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::anonymous_namespace_error_exit(tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Error releasing mutex"));
                }));
            }
        }
    }
}

// ProcessHandle::ProcessHandle
pub(crate) unsafe fn initialize_process_handle_process_handle(
    this: Ptr,
    worker_path: Ptr,
    parent_process_pool: Ptr,
) {
    unsafe {
        *this.add(PROCESS_HANDLE_IDLE).cast::<bool>() = true;
        ffi::init_os_process(this.add(PROCESS_HANDLE_OS_PROCESS), worker_path);
        *this.add(PROCESS_HANDLE_PARENT_PROCESS_POOL).cast::<Ptr>() = parent_process_pool;
    }
}

// ProcessHandle::ProcessMessageFromChild
pub(crate) unsafe extern "C" fn process_handle_process_message_from_child(
    _this: Ptr,
    msg: Ptr,
) -> bool {
    unsafe {
        let divider: u64 = (ffi::basic_string_find(msg, c_text(c": ")) as i32) as u64;
        if divider == 18446744073709551615u64 {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::anonymous_namespace_error_exit(tmp.create(|dst| {
                    ffi::std_add(dst, c_text(c"No divider in message from child: "), msg);
                }));
            }
        }
        let type_value_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let type_value = type_value_storage.create(|dst| {
            ffi::basic_string_substr(dst, msg, 0i32 as u64, divider);
        });
        let body_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let body = body_storage.create(|dst| {
            ffi::basic_string_substr(
                dst,
                msg,
                divider.wrapping_add(2i32 as u64),
                view::characters(msg)
                    .len()
                    .wrapping_sub(divider.wrapping_add(2i32 as u64)),
            );
        });
        if ffi::std_equal(type_value, c_text(c"PRINT")) {
            ffi::basic_ostream_append(
                ffi::std_append(ffi::global_cout(), body),
                ffi::pointer_std_endl(),
            );
        }
        if ffi::std_equal(type_value, c_text(c"STATE")) {
            if ffi::std_equal(body, c_text(c"IDLE")) {
                ffi::basic_ostream_append(
                    ffi::std_append_2(ffi::global_cout(), c_text(c"Task complete!")),
                    ffi::pointer_std_endl(),
                );
                return true;
            }
        }
        false
    }
}

// ProcessHandle::ProcessInBackground
pub(crate) unsafe extern "C" fn process_handle_process_in_background(this: Ptr) {
    unsafe {
        while {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            !(ffi::process_handle_process_message_from_child(
                this,
                tmp.create(|dst| {
                    ffi::os_process_wait_for_child_message(
                        dst,
                        this.add(PROCESS_HANDLE_OS_PROCESS),
                    );
                }),
            ))
        } {}
        *this.add(PROCESS_HANDLE_IDLE).cast::<bool>() = true;
        ffi::process_pool_notify_task_complete(
            *this.add(PROCESS_HANDLE_PARENT_PROCESS_POOL).cast::<Ptr>(),
        );
    }
}

// (anonymous namespace)::ThreadFunc
pub(crate) unsafe extern "C" fn anonymous_namespace_thread_func(process_handle_ptr: Ptr) -> Ptr {
    unsafe {
        ffi::process_handle_process_in_background(process_handle_ptr);
        NULL
    }
}

// ProcessHandle::Process
pub(crate) unsafe extern "C" fn process_handle_process(this: Ptr, task: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::os_process_send_message_to_child(
                this.add(PROCESS_HANDLE_OS_PROCESS),
                tmp.create(|dst| {
                    ffi::std_add(dst, c_text(c"TASK: "), task);
                }),
            );
        }
        *this.add(PROCESS_HANDLE_IDLE).cast::<bool>() = false;
        let mut thread: u64 = 0u64;
        ffi::pthread_create(
            (&raw mut thread).cast::<u8>(),
            NULL,
            crate::compat::processpool::anonymous_namespace_thread_func as *const () as Ptr,
            this,
        );
    }
}

// (anonymous namespace)::ReadMessageFromPipe
pub(crate) unsafe extern "C" fn anonymous_namespace_read_message_from_pipe(
    pipe_handle: i32,
    msg: Ptr,
) {
    unsafe {
        let mut bytes_read: i32 = 0i32;
        let buf_storage = std::pin::pin!(Storage::<1>::new(None));
        let buf = buf_storage.zeroed();
        let message: Ptr = msg;
        ffi::basic_string_clear(message);
        let mut continue_reading: bool = true;
        while continue_reading {
            bytes_read = ffi::read(pipe_handle, buf, 1i32 as u64) as i32;
            if bytes_read <= 0i32 {
                ffi::exit(1i32);
            }
            if (*buf.cast::<i8>() as i32) == (0i8 as i32) {
                continue_reading = false;
            } else {
                ffi::basic_string_add_assign(message, *buf.cast::<i8>());
            }
        }
    }
}

// WriteMessageToPipe
pub(crate) unsafe extern "C" fn write_message_to_pipe(pipe_handle: i32, msg: Ptr) {
    unsafe {
        let msg_length: i32 = view::characters(msg).len() as i32;
        let mut total_sent: i32 = 0i32;
        let mut bytes_written: i32 = 0i32;
        while total_sent < msg_length {
            bytes_written = ffi::write(
                pipe_handle,
                view::characters(msg).get(0i32 as u64),
                (view::characters(msg).len() as i32) as u64,
            ) as i32;
            if bytes_written < 0i32 {
                ffi::exit(1i32);
            }
            total_sent = total_sent.wrapping_add(bytes_written);
        }
        let end_str_storage = std::pin::pin!(Storage::<1>::new(None));
        let end_str = end_str_storage.create(|dst| {
            {
                zero_bytes(dst, 1);
                *dst.add(0).cast::<i8>() = 0i8;
            };
        });
        bytes_written = ffi::write(pipe_handle, end_str, 1i32 as u64) as i32;
        if bytes_written != 1i32 {
            ffi::exit(1i32);
        }
    }
}

// OSProcess::WaitForChildMessage
pub(crate) unsafe extern "C" fn os_process_wait_for_child_message(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let msg_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let msg = msg_storage.create(|dst| {
            ffi::init_basic_string_3(dst);
        });
        ffi::anonymous_namespace_read_message_from_pipe(
            *this.add(OS_PROCESS_READ_PIPE).cast::<i32>(),
            msg,
        );
        ffi::init_basic_string_4(output, msg);
        output
    }
}

// OSProcess::OSProcess
pub(crate) unsafe extern "C" fn initialize_os_process_os_process(this: Ptr, worker_path: Ptr) {
    unsafe {
        {
            crate::logging::Line::new(INFO, b"__", b"processpool.cpp", 422)
                .bytes(b"Creating OS Process")
                .newline();
        }
        let pipe_in_storage = std::pin::pin!(Storage::<8>::new(None));
        let pipe_in = pipe_in_storage.zeroed();
        let pipe_out_storage = std::pin::pin!(Storage::<8>::new(None));
        let pipe_out = pipe_out_storage.zeroed();
        if ffi::pipe(pipe_in) == 1i32.wrapping_neg() {
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::anonymous_namespace_error_exit(tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Error creating first pipe"));
                }));
            }
        }
        if ffi::pipe(pipe_out) == 1i32.wrapping_neg() {
            {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::anonymous_namespace_error_exit(tmp_3.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Error creating second pipe"));
                }));
            }
        }
        let path_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let path = path_storage.create(|dst| {
            ffi::init_basic_string_3(dst);
        });
        let buf_storage = std::pin::pin!(Storage::<1024>::new(None));
        let buf = buf_storage.zeroed();
        let len: i64 = ffi::readlink(
            c_text(c"/proc/self/exe"),
            buf,
            1024u64.wrapping_sub(1i32 as u64),
        );
        if len != (1i32.wrapping_neg() as i64) {
            *(array_element::<1>(buf, len as isize)).cast::<i8>() = 0i8;
            ffi::basic_string_assign(path, buf);
        } else {
            {
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::anonymous_namespace_error_exit(tmp_4.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Could not get application path"));
                }));
            }
        }
        let last_slash: u64 = ffi::basic_string_rfind(path, 47i8);
        if last_slash == 18446744073709551615u64 {
            ffi::basic_string_clear(path);
        } else {
            {
                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_assign_2(
                    path,
                    tmp_5.create(|dst| {
                        ffi::basic_string_substr(
                            dst,
                            path,
                            0i32 as u64,
                            last_slash.wrapping_add(1i32 as u64),
                        );
                    }),
                );
            }
        }
        ffi::basic_string_add_assign_2(path, worker_path);
        let pid: i32 = ffi::fork();
        if pid == 0i32 {
            if ffi::dup2(*pipe_in.cast::<i32>(), 0i32) == 1i32.wrapping_neg() {
                {
                    let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::anonymous_namespace_error_exit(tmp_6.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Error assigning child STDIN pipe"));
                    }));
                }
            }
            if ffi::dup2(*pipe_out.wrapping_add(4).cast::<i32>(), 1i32) == 1i32.wrapping_neg() {
                {
                    let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::anonymous_namespace_error_exit(tmp_7.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Error assigning child STDOUT pipe"));
                    }));
                }
            }
            if ffi::dup2(*pipe_out.wrapping_add(4).cast::<i32>(), 2i32) == 1i32.wrapping_neg() {
                {
                    let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::anonymous_namespace_error_exit(tmp_8.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Error assigning child STDERR pipe"));
                    }));
                }
            }
            if ffi::close(*pipe_in.cast::<i32>()) == 1i32.wrapping_neg() {
                {
                    let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::anonymous_namespace_error_exit(tmp_9.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Error closing pipe a"));
                    }));
                }
            }
            if ffi::close(*pipe_in.wrapping_add(4).cast::<i32>()) == 1i32.wrapping_neg() {
                {
                    let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::anonymous_namespace_error_exit(tmp_10.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Error closing pipe b"));
                    }));
                }
            }
            if ffi::close(*pipe_out.cast::<i32>()) == 1i32.wrapping_neg() {
                {
                    let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::anonymous_namespace_error_exit(tmp_11.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Error closing pipe c"));
                    }));
                }
            }
            if ffi::close(*pipe_out.wrapping_add(4).cast::<i32>()) == 1i32.wrapping_neg() {
                {
                    let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::anonymous_namespace_error_exit(tmp_12.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Error closing pipe d"));
                    }));
                }
            }
            let args_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
            let args = args_storage.create(|dst| {
                ffi::init_vector_2(dst);
            });
            {
                let tmp_13 = std::pin::pin!(Storage::<8>::new(None));
                ffi::vector_push_back(args, tmp_13.put(view::characters(path).first));
            }
            let mut worker = c_text(c"ProcessPool::IAmAWorkerProcess");
            ffi::vector_push_back(args, (&raw mut worker).cast());
            {
                let tmp_14 = std::pin::pin!(Storage::<8>::new(None));
                ffi::vector_push_back(args, tmp_14.put(NULL));
            }
            if ffi::execv(
                view::characters(path).first,
                view::elements::<8>(args).get(0i32 as u64),
            ) == 1i32.wrapping_neg()
            {
                {
                    let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::anonymous_namespace_error_exit(tmp_15.create(|dst| {
                        ffi::std_add(dst, c_text(c"Could not exec: "), path);
                    }));
                }
            }
        } else {
            if pid == 1i32.wrapping_neg() {
                {
                    let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::anonymous_namespace_error_exit(tmp_16.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Problem with fork()"));
                    }));
                }
            }
        }
        if ffi::close(*pipe_in.cast::<i32>()) == 1i32.wrapping_neg() {
            {
                let tmp_17 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::anonymous_namespace_error_exit(tmp_17.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Error closing pipe e"));
                }));
            }
        }
        if ffi::close(*pipe_out.wrapping_add(4).cast::<i32>()) == 1i32.wrapping_neg() {
            {
                let tmp_18 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::anonymous_namespace_error_exit(tmp_18.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Error closing pipe f"));
                }));
            }
        }
        *this.add(OS_PROCESS_PROCESS_INFO).cast::<i32>() = pid;
        *this.add(OS_PROCESS_READ_PIPE).cast::<i32>() = *pipe_out.cast::<i32>();
        *this.add(OS_PROCESS_WRITE_PIPE).cast::<i32>() = *pipe_in.wrapping_add(4).cast::<i32>();
        if {
            let tmp_19 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::std_different(
                tmp_19.create(|dst| {
                    ffi::os_process_wait_for_child_message(dst, this);
                }),
                c_text(c"ACK_INIT: Child process reporting for duty"),
            )
        } {
            {
                let tmp_20 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::anonymous_namespace_error_exit(tmp_20.create(|dst| {
                    ffi::init_basic_string(
                        dst,
                        c_text(c"Invalid initial acknowledgement from child process"),
                    );
                }));
            }
        }
    }
}

// OSProcess::~OSProcess
pub(crate) unsafe extern "C" fn destroy_os_process_os_process(this: Ptr) {
    unsafe {
        ffi::kill(*this.add(OS_PROCESS_PROCESS_INFO).cast::<i32>(), 9i32);
        if ffi::close(*this.add(OS_PROCESS_READ_PIPE).cast::<i32>()) == 1i32.wrapping_neg() {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::anonymous_namespace_error_exit(tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Error closing pipe e"));
                }));
            }
        }
        if ffi::close(*this.add(OS_PROCESS_WRITE_PIPE).cast::<i32>()) == 1i32.wrapping_neg() {
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::anonymous_namespace_error_exit(tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Error closing pipe f"));
                }));
            }
        }
    }
}

// OSProcess::SendMessageToChild
pub(crate) unsafe extern "C" fn os_process_send_message_to_child(this: Ptr, msg: Ptr) {
    unsafe {
        ffi::write_message_to_pipe(*this.add(OS_PROCESS_WRITE_PIPE).cast::<i32>(), msg);
    }
}

// (anonymous namespace)::SendMessageToParent

// (anonymous namespace)::WaitForParentMessage

// (anonymous namespace)::ChildProcessMessage

// ProcessPool::NotifyTaskComplete
pub(crate) unsafe extern "C" fn process_pool_notify_task_complete(this: Ptr) {
    unsafe {
        if ffi::pthread_mutex_lock(this.add(PROCESS_POOL_MUTEX)) != 0i32 {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::anonymous_namespace_error_exit(tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Error locking mutex"));
                }));
            }
        }
        ffi::process_pool_process_first_task_in_queue(this);
        if ffi::pthread_mutex_unlock(this.add(PROCESS_POOL_MUTEX)) != 0i32 {
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::anonymous_namespace_error_exit(tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Error releasing mutex"));
                }));
            }
        }
    }
}

// ProcessPool::WaitForTasksToComplete
pub(crate) unsafe extern "C" fn process_pool_wait_for_tasks_to_complete(this: Ptr) {
    unsafe {
        if ffi::pthread_mutex_lock(this.add(PROCESS_POOL_IDLE_EVENT_MUTEX)) != 0i32 {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::anonymous_namespace_error_exit(tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Error locking mutex"));
                }));
            }
        }
        if !(*this.add(PROCESS_POOL_IDLE_EVENT_BOOL).cast::<bool>()) {
            ffi::pthread_cond_wait(
                this.add(PROCESS_POOL_IDLE_EVENT_COND),
                this.add(PROCESS_POOL_IDLE_EVENT_MUTEX),
            );
        }
        if ffi::pthread_mutex_unlock(this.add(PROCESS_POOL_IDLE_EVENT_MUTEX)) != 0i32 {
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::anonymous_namespace_error_exit(tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Error locking mutex"));
                }));
            }
        }
    }
}

// ProcessPool::ClearQueuedTasks
pub(crate) unsafe extern "C" fn process_pool_clear_queued_tasks(this: Ptr) {
    unsafe {
        let empty_storage = std::pin::pin!(Storage::<80>::new(Some(ffi::drop_queue)));
        let empty = empty_storage.create(|dst| {
            ffi::init_queue(dst);
        });
        ffi::std_swap(this.add(PROCESS_POOL_TASKS), empty);
    }
}

// ProcessPool::NumProcesses
pub(crate) unsafe extern "C" fn process_pool_num_processes(this: Ptr) -> i32 {
    unsafe { view::elements::<8>(this.add(PROCESS_POOL_PROCESSES)).len() as i32 }
}
