// SPDX-License-Identifier: Apache-2.0
//! The original script file API exposes a single byte buffer across calls.
//! Retain the platform text-mode descriptor and mod path resolution. Keep
//! the cursor and allocation together so a reset cannot leave a stale index.
use super::*;
use crate::text::ScriptText as EngineText;
use std::sync::Mutex;

#[derive(Default)]
struct FileBuffer {
    bytes: Vec<u8>,
    cursor: usize,
}
impl FileBuffer {
    fn next_line(&mut self) -> &[u8] {
        let tail = &self.bytes[self.cursor..];
        if matches!(tail.first(), None | Some(0)) {
            return b"end";
        }
        // A CR and a following LF are separate delimiters in the engine.
        let len = tail
            .iter()
            .position(|&b| matches!(b, b'\r' | b'\n' | 0))
            .unwrap_or(tail.len());
        self.cursor += len + usize::from(len < tail.len());
        &tail[..len]
    }
    fn clear(&mut self) {
        self.bytes.clear();
        self.cursor = 0;
    }
}

static FILE: Mutex<FileBuffer> = Mutex::new(FileBuffer {
    bytes: Vec::new(),
    cursor: 0,
});

fn buffer() -> std::sync::MutexGuard<'static, FileBuffer> {
    FILE.lock().unwrap_or_else(|e| e.into_inner())
}

pub(super) unsafe extern "C" fn as_get_file_line(output: *mut EngineText) -> *mut EngineText {
    // The VM provides a fresh return slot. The engine string copies
    // these bytes before the next script can replace the file.
    unsafe { EngineText::create(output, buffer().next_line()) }
}
pub(super) extern "C" fn as_start_write_file() {
    buffer().clear();
}
pub(super) extern "C" fn as_add_file_string(s: &EngineText) {
    buffer().bytes.extend_from_slice(s.bytes());
}

// ASLoadFile
pub(super) unsafe extern "C" fn as_load_file(path: Ptr) -> bool {
    unsafe {
        let file_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_disk_file_descriptor)));
        let file = file_storage.create(|dst| {
            ffi::init_disk_file_descriptor(dst);
        });
        let abs_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let abs_path = abs_path_storage.zeroed();
        if 1i32.wrapping_neg()
            == ffi::find_file_path(
                view::characters(path).first,
                abs_path,
                2048i32,
                ((((K_MOD_PATHS as i32) | (K_DATA_PATHS as i32)) | (K_ABS_PATH as i32))
                    | (K_WRITE_DIR as i32))
                    | (K_MOD_WRITE_DIRS as i32),
            )
        {
            let k_buf_size: i32 = 512i32;
            let err_storage = std::pin::pin!(Storage::<512>::new(None));
            let err = err_storage.zeroed();
            ffi::format_string(
                err,
                k_buf_size,
                c_text(c"Could not find file: %s"),
                view::characters(path).first,
            );
            ffi::display_error_2(c_text(c"Error"), err);
            return false;
        }
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            !(ffi::disk_file_descriptor_open(
                file,
                tmp.create(|dst| {
                    ffi::init_basic_string_2(dst, abs_path);
                }),
                tmp_2.create(|dst| {
                    ffi::init_basic_string_2(dst, c_text(c"r"));
                }),
            ))
        } {
            let k_buf_size_2: i32 = 512i32;
            let err_2_storage = std::pin::pin!(Storage::<512>::new(None));
            let err_2 = err_2_storage.zeroed();
            ffi::format_string_2(
                err_2,
                k_buf_size_2,
                c_text(c"Could not open file: %s"),
                abs_path,
            );
            ffi::display_error_2(c_text(c"Error"), err_2);
            return false;
        }
        let size = ffi::disk_file_descriptor_get_size(file);
        let mut bytes = Vec::new();
        if size < 0 || bytes.try_reserve_exact(size as usize + 1).is_err() {
            ffi::disk_file_descriptor_close(file);
            return false;
        }
        bytes.resize(size as usize + 1, 0);
        let read = ffi::disk_file_descriptor_read_bytes_partial(file, bytes.as_mut_ptr(), size);
        ffi::disk_file_descriptor_close(file);
        if !(0..=size).contains(&read) {
            return false;
        }
        bytes.truncate(read as usize + 1);
        bytes[read as usize] = 0;
        *buffer() = FileBuffer { bytes, cursor: 0 };
        true
    }
}

// ASWriteFile
pub(super) unsafe extern "C" fn as_write_file(path: Ptr) -> bool {
    unsafe {
        let file_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_disk_file_descriptor)));
        let file = file_storage.create(|dst| {
            ffi::init_disk_file_descriptor(dst);
        });
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            !(ffi::disk_file_descriptor_open(
                file,
                path,
                tmp.create(|dst| {
                    ffi::init_basic_string_2(dst, c_text(c"w"));
                }),
            ))
        } {
            return false;
        }
        let written = {
            let contents = buffer();
            let bytes = &contents.bytes;
            bytes.is_empty()
                || i32::try_from(bytes.len()).is_ok_and(|len| {
                    ffi::disk_file_descriptor_write_bytes(file, bytes.as_ptr().cast_mut(), len)
                })
        };
        ffi::disk_file_descriptor_close(file) && written
    }
}

pub(super) unsafe extern "C" fn as_write_file_keep_backup(path: Ptr) -> bool {
    unsafe {
        ffi::create_backup(view::characters(path).first);
        as_write_file(path)
    }
}

pub(super) unsafe extern "C" fn as_write_file_to_write_dir(path: Ptr) -> bool {
    unsafe {
        let full_path_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let full_path = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            full_path_storage.create(|dst| {
                ffi::std_add_2(
                    dst,
                    tmp_3.create(|dst| {
                        ffi::std_add(
                            dst,
                            tmp_2.create(|dst| {
                                ffi::init_basic_string_2(
                                    dst,
                                    view::characters(tmp.create(|dst| {
                                        ffi::get_write_path(dst, ffi::global_core_game_mod_id());
                                    }))
                                    .first,
                                );
                            }),
                            c_text(c"/"),
                        );
                    }),
                    path,
                );
            })
        };
        ffi::create_parent_dirs(full_path);
        as_write_file(full_path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn script_file_cursor_is_bounded_even_if_the_buffer_is_reused_for_writing() {
        let mut file = FileBuffer::default();
        assert_eq!(file.next_line(), b"end");
        file.bytes.extend_from_slice(b"opaque\xff\r\nlast\0");
        assert_eq!(file.next_line(), b"opaque\xff");
        assert_eq!(file.next_line(), b"");
        assert_eq!(file.next_line(), b"last");
        for _ in 0..2 {
            assert_eq!(file.next_line(), b"end");
        }
        file.clear();
        file.bytes.extend_from_slice(b"x");
        assert_eq!(file.next_line(), b"x");
        assert_eq!(file.next_line(), b"end");
    }
}
