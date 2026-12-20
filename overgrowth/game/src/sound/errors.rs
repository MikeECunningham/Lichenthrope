//! Distinguish OpenAL source and context errors with the same numeric code.
//! Messages retained from Wolfire's Wrappers/openal.h.
use crate::{Ptr, c_text};

pub(crate) unsafe fn source(code: Ptr) -> Ptr {
    c_text(match unsafe { code.cast::<i32>().read() } {
        0 => c"There is not currently an error",
        0xa001 => c"A bad name (ID) was passed to an OpenAL function",
        0xa002 => c"An invalid enum value was passed to an OpenAL function",
        0xa003 => c"An invalid value was passed to an OpenAL function",
        0xa004 => c"The requested operation is not valid",
        0xa005 => c"The requested operation resulted in OpenAL running out of memory",
        _ => c"Unknown error",
    })
}
