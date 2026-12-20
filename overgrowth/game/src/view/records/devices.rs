//! Lobby pad assignments outlive a character. A disconnected pad retains
//! its own settings map while its player slot is free to change profiles.
use crate::{
    Ptr, text,
    view::{records::saved::STRINGS, tree::mutation::move_init},
};

const SETTINGS: usize = 32;

pub(crate) unsafe fn move_profile(dst: Ptr, src: Ptr) {
    unsafe {
        text::move_to(dst, src);
        move_init(dst.add(SETTINGS), src.add(SETTINGS));
    }
}

pub(crate) unsafe extern "C" fn drop_profile(p: Ptr) {
    unsafe {
        STRINGS.free(p.add(SETTINGS));
        text::destroy(p);
    }
}

pub(crate) unsafe fn copy_profile(dst: Ptr, src: Ptr) -> Ptr {
    if dst != src {
        unsafe {
            text::assign(dst, src);
            STRINGS.copy_assign(dst.add(SETTINGS), src.add(SETTINGS));
        }
    }
    dst
}

pub(crate) unsafe fn join_device(dst: Ptr, src: Ptr) -> Ptr {
    if dst != src {
        unsafe {
            text::replace(dst, src);
            // JoinedDevice has an identity string and one local player index.
            dst.add(32)
                .cast::<i32>()
                .write(src.add(32).cast::<i32>().read());
        }
    }
    dst
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::{
        initial,
        owners::tree,
        tree::{
            lookup::{Key, bytes},
            mutation::Ops,
        },
    };
    #[test]
    fn controller_queue_is_consumed_once_and_can_receive_new_presses() {
        unsafe extern "C" fn write(dst: Ptr, src: Ptr, _: Ptr) {
            unsafe {
                dst.cast::<i32>().write(src.cast::<i32>().read());
            }
        }
        let mut raw = [[0usize; 6]; 3];
        let [source, first, second] = raw.each_mut().map(|v| v.as_mut_ptr().cast());
        let set = Ops::trivial(40, 0, write);
        unsafe {
            tree(source);
            let press = |mut n: i32| {
                set.access(Key::Signed, source, (&raw mut n).cast());
            };
            press(3);
            press(3);
            press(7);
            move_init(first, source);
            move_init(second, source);
            press(42);
            let has = |p, mut n: i32| Key::Signed.pair(p, (&raw mut n).cast()).is_some();
            assert!(has(first, 3) && has(first, 7) && !has(first, 42));
            assert!(!has(second, 3) && !has(second, 7) && !has(second, 42));
            assert!(has(source, 42) && !has(source, 3));
            assert_eq!(first.add(40).cast::<usize>().read(), 2);
            for p in [source, first, second] {
                set.free(p);
            }
        }
    }
    #[test]
    fn disconnected_profile_copy_owns_its_settings_after_a_move() {
        let mut raw = [[0usize; 10]; 3];
        let [source, other, target] = raw.each_mut().map(|v| v.as_mut_ptr().cast::<u8>());
        let mut entry = [0usize; 8];
        let key = entry.as_mut_ptr().cast::<u8>();
        unsafe {
            initial::device_profile(source);
            initial::device_profile(other);
            text::empty(key);
            text::empty(key.add(32));
            text::assign_c(key, c"combat/controller".as_ptr().cast_mut().cast());
            text::assign_c(
                key.add(32),
                c"long, non-inline character setting"
                    .as_ptr()
                    .cast_mut()
                    .cast(),
            );
            STRINGS.access(Key::Text, source.add(SETTINGS), key);
            copy_profile(other, source);
            move_profile(target, other);
            drop_profile(source);
            drop_profile(other);
            let item = Key::Text.pair(target.add(SETTINGS), key).unwrap();
            assert_eq!(bytes(item.add(32)), bytes(key.add(32)));
            assert_ne!(
                item.add(32).cast::<Ptr>().read(),
                key.add(32).cast::<Ptr>().read()
            );
            drop_profile(target);
            text::destroy(key.add(32));
            text::destroy(key);
        }
    }
}
