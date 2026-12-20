//! Altered from AngelScript 2.32 as_datatype.cpp and as_scriptfunction.cpp.
//! Copyright (c) 2003–2017 Andreas Jonsson. See LICENSE.
//!
//! Keep memory size, script stack words and native register class separate.
//! In particular a value object occupies one pointer on the VM stack while
//! the native call can pass several words from the pointed-to object.
use super::{Ptr, sdk::*};

unsafe extern "C" {
    // The language crate owns the qualifier representation for all types.
    fn lich_as_qualifiers(ty: Ptr) -> u32;
}

#[derive(Clone, Copy)]
pub(super) struct Type {
    pub token: u32,
    pub info: Ptr,
    pub reference: bool,
    pub handle: bool,
    pub flags: u32,
    pub size: u32,
}

impl Type {
    pub unsafe fn read(ty: Ptr) -> Self {
        unsafe {
            let token: u32 = field(ty, TOKEN);
            let info: Ptr = field(ty, INFO);
            let qualifiers = lich_as_qualifiers(ty);
            let (flags, size) = if info.is_null() {
                let size = match token {
                    VOID => 0,
                    BOOL | I8 | U8 => 1,
                    I16 | U16 => 2,
                    DOUBLE | I64 | U64 | UNKNOWN => 8,
                    _ => 4,
                };
                (0, size)
            } else {
                (field(info, FLAGS), field(info, SIZE))
            };
            Self {
                token,
                info,
                flags,
                size,
                reference: qualifiers & 1 != 0,
                handle: qualifiers & 2 != 0,
            }
        }
    }
    pub unsafe fn result(f: Ptr) -> Self {
        unsafe { Self::read(f.add(RESULT)) }
    }
    pub fn stack_words(self) -> u32 {
        let words = if self.reference || (!self.info.is_null() && self.flags & ENUM == 0) {
            2
        } else {
            self.size.div_ceil(4)
        };
        words + u32::from(self.token == ANY)
    }
    pub fn stack_result(self) -> bool {
        !self.reference && self.flags & VALUE != 0
    }
    pub fn object_or_function(self) -> bool {
        self.flags & (VALUE | REF | LIST | FUNCDEF) != 0
            || (self.info.is_null() && self.token == UNKNOWN && self.handle)
    }
    pub fn object_result(self) -> bool {
        !self.reference && self.object_or_function()
    }
    pub fn narrow_width(self) -> u32 {
        match (self.reference, self.token) {
            (false, BOOL | I8 | U8) => 1,
            (false, I16 | U16) => 2,
            _ => 0,
        }
    }
}

pub(super) unsafe fn lich_as_args(f: Ptr) -> i32 {
    unsafe {
        let (types, count) = array(f, PARAMETERS);
        (0..count)
            .map(|i| Type::read(types.add(i as usize * TYPE_BYTES)).stack_words() as i32)
            .sum()
    }
}

pub(super) unsafe fn lich_as_stack_result(f: Ptr) -> bool {
    unsafe { Type::result(f).stack_result() }
}
pub(super) unsafe fn lich_as_result_type(f: Ptr) -> Ptr {
    unsafe { field(f, RESULT + INFO) }
}
pub(super) unsafe fn lich_as_result_size(f: Ptr) -> i32 {
    unsafe { Type::result(f).size.div_ceil(4) as i32 }
}
