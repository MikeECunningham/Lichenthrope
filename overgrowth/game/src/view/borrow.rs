//! Non-owning reads of SDK handles and fixed ranges. The returned pointer
//! is valid only as long as the holder, element and enclosing object survive.
//! Never hold it across a script callback or use it to transfer ownership.
use crate::Ptr;

/// GNU shared_ptr begins with the stored pointer. The same holds for
/// unique_ptr with an empty deleter and for the original initializer_list.
#[inline]
pub(crate) unsafe extern "C" fn first(holder: Ptr) -> Ptr {
    unsafe { super::cursor(holder) }
}

/// A nonempty function-pointer deleter occupies the first word of unique_ptr.
/// ReferenceCounter also stores the value pointer in the second word.
#[inline]
pub(crate) unsafe extern "C" fn second(holder: Ptr) -> Ptr {
    unsafe { first(holder.add(size_of::<Ptr>())) }
}

#[inline]
pub(crate) unsafe extern "C" fn present(holder: Ptr) -> bool {
    unsafe { !first(holder).is_null() }
}

#[inline]
pub(crate) unsafe extern "C" fn with_deleter(holder: Ptr) -> bool {
    unsafe { !second(holder).is_null() }
}

#[inline]
pub(crate) unsafe extern "C" fn start(array: Ptr) -> Ptr {
    array
}

#[inline]
pub(crate) unsafe extern "C" fn end<const BYTES: usize>(array: Ptr) -> Ptr {
    array.wrapping_add(BYTES)
}

#[inline]
pub(crate) unsafe extern "C" fn list_end<const STRIDE: usize>(list: Ptr) -> Ptr {
    unsafe {
        let count = list.add(size_of::<Ptr>()).cast::<usize>().read();
        first(list).wrapping_add(count * STRIDE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_reference_count_and_deleter_never_determine_validity() {
        let mut value = 7i32;
        let p = std::ptr::from_mut(&mut value).cast::<u8>();
        let mut pair = [p, crate::NULL];
        let holder = pair.as_mut_ptr().cast();
        unsafe {
            assert!(present(holder));
            assert!(!with_deleter(holder));
            assert_eq!(first(holder), p);
            assert_eq!(second(holder), crate::NULL);
            pair.swap(0, 1);
            let holder = pair.as_mut_ptr().cast();
            assert!(with_deleter(holder));
            assert!(!present(holder));
            assert_eq!(second(holder), p);
        }
    }

    #[test]
    fn list_extent_uses_elements_and_accepts_empty_storage() {
        #[repr(C)]
        struct List {
            ptr: Ptr,
            len: usize,
        }
        let mut data = [0u32; 7];
        let begin = data.as_mut_ptr().cast();
        let mut list = List {
            ptr: begin,
            len: data.len(),
        };
        unsafe {
            assert_eq!(
                list_end::<4>(std::ptr::from_mut(&mut list).cast()),
                end::<28>(begin)
            );
            list = List {
                ptr: crate::NULL,
                len: 0,
            };
            assert!(list_end::<4>(std::ptr::from_mut(&mut list).cast()).is_null());
        }
    }
}
