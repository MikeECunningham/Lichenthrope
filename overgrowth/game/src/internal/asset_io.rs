// SPDX-License-Identifier: Apache-2.0
//! The last pointer-based file calls come from translated readers and the
//! script registration table. All actual I/O and formatting use byte slices.
use super::{error, file_ops};
use crate::{AssetPath, EngineText, Ptr, stream};
use std::ffi::{CStr, CString};

pub(crate) unsafe fn display(out: Ptr, path: Ptr) -> Ptr {
    // SAFETY: the caller owns the stream and path through this write.
    unsafe {
        let file = &*path.cast::<AssetPath>();
        stream::write_bytes(out, b"\"");
        stream::write_bytes(out, file.resolved());
        stream::write_bytes(
            out,
            if file.valid() {
                b"\" (valid)"
            } else {
                b"\" (invalid)"
            },
        );
        stream::end_line(out);
    }
    out
}
pub(crate) unsafe fn modified(name: Ptr) -> i64 {
    if name.is_null() {
        return -1;
    }
    file_ops::modified(unsafe { CStr::from_ptr(name.cast()) }.to_bytes()).unwrap_or(-1)
}
pub(crate) unsafe fn path_modified(p: Ptr) -> i64 {
    file_ops::modified(unsafe { &*p.cast::<AssetPath>() }.resolved()).unwrap_or(-1)
}
pub(crate) unsafe fn read(src: Ptr, dest: Ptr) {
    let name = unsafe { &*src.cast::<EngineText>() }.bytes();
    match file_ops::read(name) {
        Ok(bytes) => unsafe { &mut *dest.cast::<EngineText>() }.set(&bytes),
        Err(_) => {
            let message = CString::new(
                [
                    b"Could not open file txt \"".as_slice(),
                    file_ops::terminated(name),
                    b"\"",
                ]
                .concat(),
            )
            .unwrap();
            unsafe {
                error::report_fatal(crate::c_text(c"Error"), message.as_ptr().cast_mut().cast())
            }
        }
    }
}

// AngelScript returns a non-trivial string in the hidden first argument.
pub(crate) unsafe extern "C" fn float_text(out: Ptr, value: f32, width: i32) -> Ptr {
    let mut buf = [0; 64];
    let bytes = file_ops::float_text(&mut buf, value, width);
    unsafe { EngineText::create(out.cast(), bytes).cast() }
}
