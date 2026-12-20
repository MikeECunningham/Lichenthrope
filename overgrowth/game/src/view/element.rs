//! A single SDK value, shared by contiguous and linked collections.
//! Constructors, transfer and destruction policies are implemented in Rust.
use crate::Ptr;
pub(super) use lichenthrope_storage::allocate as new_bytes;
pub(super) use lichenthrope_storage::release as delete_bytes;
use std::ptr;

pub(super) type Unary = unsafe extern "C" fn(Ptr);
pub(super) type Binary = unsafe extern "C" fn(Ptr, Ptr);

#[repr(C)]
pub(crate) struct Ops {
    pub(super) stride: usize,
    // 0: move + destroy each source, 1: copy then destroy the old range,
    // 2: a move-only value that cannot use the no-throw relocation path.
    pub(super) relocation: usize,
    pub(super) init: Option<Unary>,
    pub(super) destroy: Option<Unary>,
    pub(super) copy: Option<Binary>,
    pub(super) take: Option<Binary>,
    pub(super) assign: Option<Binary>,
    pub(super) shift: Option<Binary>,
}

const _: () = {
    assert!(std::mem::size_of::<Ops>() == 64);
    assert!(std::mem::offset_of!(Ops, shift) == 56);
};

#[inline]
pub(crate) unsafe extern "C" fn delete_scalar<const BYTES: usize>(value: Ptr) {
    if !value.is_null() {
        unsafe { delete_bytes(value, BYTES) }
    }
}

impl Ops {
    // Non-copyable owner with a non-throwing move constructor. Used by
    // append-only vectors that can grow and reset but never clone.
    pub(crate) const fn transferred(
        stride: usize,
        init: Unary,
        destroy: Unary,
        take: Binary,
    ) -> Self {
        Self {
            init: Some(init),
            destroy: Some(destroy),
            take: Some(take),
            ..Self::plain(stride)
        }
    }

    // An owned, no-throw movable value. Use only for building, appending,
    // copying and freeing vectors. No insert/erase assignment operations.
    pub(crate) const fn owned(
        stride: usize,
        init: unsafe extern "C" fn(Ptr),
        destroy: unsafe extern "C" fn(Ptr),
        copy: unsafe extern "C" fn(Ptr, Ptr),
        take: unsafe extern "C" fn(Ptr, Ptr),
    ) -> Self {
        Self {
            init: Some(init),
            destroy: Some(destroy),
            copy: Some(copy),
            take: Some(take),
            ..Self::plain(stride)
        }
    }

    // A copyable value without a no-throw move (for example a script
    // descriptor with a Json::Value). Copy first, then retire the old range.
    pub(crate) const fn copying(
        stride: usize,
        init: unsafe extern "C" fn(Ptr),
        destroy: unsafe extern "C" fn(Ptr),
        copy: unsafe extern "C" fn(Ptr, Ptr),
    ) -> Self {
        Self {
            relocation: 1,
            ..Self::owned(stride, init, destroy, copy, copy)
        }
    }

    /// A plain record with a non-zero default and no resource ownership.
    pub(crate) const fn initialized(stride: usize, init: unsafe extern "C" fn(Ptr)) -> Self {
        Self {
            init: Some(init),
            ..Self::plain(stride)
        }
    }

    /// Scalar and pointer arrays with zero-initialization, no user-defined
    /// copy/move operation and no destructor.
    pub(crate) const fn plain(stride: usize) -> Self {
        assert!(stride > 0);
        Self {
            stride,
            relocation: 0,
            init: None,
            destroy: None,
            copy: None,
            take: None,
            assign: None,
            shift: None,
        }
    }

    pub(crate) const fn assignments(mut self, copy: Binary, take: Binary) -> Self {
        self.assign = Some(copy);
        self.shift = Some(take);
        self
    }

    pub(crate) const fn element_size(&self) -> usize {
        self.stride
    }

    pub(super) unsafe fn discard(&self, begin: Ptr, end: Ptr) {
        unsafe {
            if let Some(drop) = self.destroy {
                assert!(
                    end.addr() >= begin.addr()
                        && (end.addr() - begin.addr()).is_multiple_of(self.stride),
                    "collection length does not match its element type"
                );
                let mut p = begin;
                while p != end {
                    let item = p;
                    p = p.add(self.stride);
                    drop(item);
                }
            }
        }
    }

    /// A trivial construction or assignment copies raw representations.
    /// Shift may overlap the source. For nontrivial values, erase and
    /// forward assignment visit destinations from low to high addresses.
    pub(super) unsafe fn transfer(&self, dst: Ptr, src: Ptr, bytes: usize, op: Option<Binary>) {
        if bytes == 0 {
            return;
        }
        unsafe {
            if let Some(operation) = op {
                for at in (0..bytes).step_by(self.stride) {
                    operation(dst.add(at), src.add(at));
                }
            } else {
                ptr::copy(src, dst, bytes);
            }
        }
    }

    pub(super) unsafe fn fill(&self, dst: Ptr, bytes: usize, value: Ptr) {
        unsafe {
            if bytes == 0 {
                return;
            }
            if value.is_null() && self.init.is_none() {
                dst.write_bytes(0, bytes);
                return;
            }
            for at in (0..bytes).step_by(self.stride) {
                let out = dst.add(at);
                if value.is_null() {
                    self.init.unwrap()(out);
                } else {
                    self.transfer(out, value, self.stride, self.copy);
                }
            }
        }
    }
}

#[cfg(test)]
mod stride_tests {
    use super::*;

    #[test]
    fn scene_handles_and_renderer_records_are_distinct() {
        assert_eq!(crate::asset::assetref::TEXTURES.stride, 16);
        assert_eq!(crate::view::records::assets::TEXTURE_RECORDS.stride, 184);
    }

    #[test]
    #[should_panic(expected = "collection length does not match its element type")]
    fn reject_wrong_element_before_calling_the_first_destructor() {
        unsafe extern "C" fn never(_: Ptr) {
            unreachable!()
        }
        let mut data = [0u8; 48];
        let mut records = Ops::plain(184);
        records.destroy = Some(never);
        unsafe { records.discard(data.as_mut_ptr(), data.as_mut_ptr().add(data.len())) };
    }
}
