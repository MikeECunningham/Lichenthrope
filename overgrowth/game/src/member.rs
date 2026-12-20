//! Rust calls through the vtable of a live SDK object. Slots are measured in
//! pointers from the address point. The build verifies every declaration
//! against the configured SDK, including the receiver subobject.
//!
//! Linux x86-64 uses the standard Itanium member pointer representation.
//! Each descriptor here must be for a virtual member. A base-qualified call
//! bypasses the table and must call the implementation directly.
use crate::Ptr;

#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Member {
    slot_plus_one: usize,
    adjustment: isize,
}

impl Member {
    #[cfg(not(lich_dispatch_fixture))]
    pub(crate) const fn at(slot: usize) -> Self {
        Self {
            slot_plus_one: slot * size_of::<Ptr>() + 1,
            adjustment: 0,
        }
    }

    /// The caller must pass a live instance of the declaring class (or the
    /// correct base subobject) and use the declared ABI for the result.
    #[inline]
    pub(crate) unsafe fn target(&self, object: Ptr) -> (Ptr, *const ()) {
        let offset = self.slot_plus_one.wrapping_sub(1);
        assert!(
            offset.is_multiple_of(size_of::<Ptr>()),
            "expected a virtual member"
        );
        unsafe {
            let this = object.offset(self.adjustment);
            let address_point = this.cast::<*const u8>().read();
            let method = address_point.add(offset).cast::<*const ()>().read();
            (this, method)
        }
    }
}

#[cfg(not(lich_dispatch_fixture))]
macro_rules! member {
    ($prefix:literal, $method:ident, $slot:literal) => {
        super::Member::at($slot)
    };
}

// The dispatch fixture substitutes synthetic classes with deliberately
// different base offsets to exercise secondary tables and adjustment thunks.
#[cfg(lich_dispatch_fixture)]
macro_rules! member {
    ($prefix:literal, $method:ident, $slot:literal) => {{
        unsafe extern "C" {
            #[link_name = concat!("lich_vmethod_", $prefix, "_", stringify!($method))]
            static METHOD: super::Member;
        }
        METHOD
    }};
}

// References lower to pointers. Trivial vector arguments are passed by
// value. Do not pass an owning value by address without arranging its
// copy construction and destruction. Neither exceptions nor a Rust borrow
// of the object may cross the callback.
macro_rules! dispatch {
    ($prefix:literal; $($method:ident [$slot:literal] ($($arg:ident: $ty:ty),*) $(-> $ret:ty)?;)*) => {$(
        #[inline]
        pub(crate) unsafe fn $method(object: crate::Ptr, $($arg: $ty),*) $(-> $ret)? {
            unsafe {
                let (this, entry) = member!($prefix, $method, $slot).target(object);
                let call: unsafe extern "C" fn(crate::Ptr, $($ty),*) $(-> $ret)? =
                    std::mem::transmute(entry);
                call(this, $($arg),*)
            }
        }
    )*};
}

#[cfg(test)]
mod tests {
    use super::*;

    #[repr(C)]
    struct Part {
        table: *const *const (),
        count: i32,
    }

    unsafe extern "C" fn increment(this: Ptr, amount: i32) -> i32 {
        unsafe {
            (*this.cast::<Part>()).count += amount;
            (*this.cast::<Part>()).count
        }
    }

    #[test]
    fn addresses_are_relative_to_the_adjusted_subobject() {
        let table = [std::ptr::null(), increment as *const ()];
        let mut owner = [
            Part {
                table: std::ptr::null(),
                count: 12,
            },
            Part {
                table: table.as_ptr(),
                count: 6,
            },
        ];
        let method = Member {
            slot_plus_one: size_of::<Ptr>() + 1,
            adjustment: size_of::<Part>() as isize,
        };
        unsafe {
            let (this, entry) = method.target(owner.as_mut_ptr().cast());
            let f: unsafe extern "C" fn(Ptr, i32) -> i32 = std::mem::transmute(entry);
            assert_eq!(f(this, 11), 17);
        }
        assert_eq!(owner[0].count, 12);
        assert_eq!(owner[1].count, 17);
    }
}
