//! Campaign saves and the isolated in-memory copy used by Honour mode.
//! The SDK keeps level names, three ordered maps and a digest per level.
//! Keep the digest byte-for-byte, including when a script has yet to save
//! its changes. A structural copy also preserves map colors and ordering.
use super::{Ops, TEXT};
use crate::{
    Ptr, text,
    view::{
        initial,
        tree::mutation::{Ops as Map, move_init},
    },
};

const DATA: usize = 96;
const LISTS: usize = 144;
const NUMBERS: usize = 192;
const MD5: usize = 240;

unsafe extern "C" fn strings(dst: Ptr, entry: Ptr, _: Ptr) {
    unsafe {
        text::copy(dst, entry);
        text::copy(dst.add(32), entry.add(32));
    }
}
unsafe extern "C" fn drop_strings(entry: Ptr) {
    unsafe {
        text::destroy(entry.add(32));
        text::destroy(entry);
    }
}
unsafe extern "C" fn arrays(dst: Ptr, entry: Ptr, _: Ptr) {
    unsafe {
        text::copy(dst, entry);
        TEXT.init_copy(dst.add(32), entry.add(32));
    }
}
unsafe extern "C" fn add_array(dst: Ptr, key: Ptr, _: Ptr) {
    unsafe {
        text::copy(dst, key);
        dst.add(32).write_bytes(0, 24);
    }
}
unsafe extern "C" fn drop_array(entry: Ptr) {
    unsafe {
        TEXT.free(entry.add(32));
        text::destroy(entry);
    }
}
unsafe extern "C" fn number(dst: Ptr, entry: Ptr, _: Ptr) {
    unsafe {
        text::copy(dst, entry);
        dst.add(32).copy_from_nonoverlapping(entry.add(32), 4);
    }
}

// The node header takes 32 bytes. Access constructs a default value after
// its key, whereas a structural copy receives a complete entry.
pub(super) const STRINGS: Map = Map::owned(96, 32, strings, drop_strings);
const ARRAYS: Map = Map::owned(88, 32, arrays, drop_array);
pub(crate) const ARRAY_ACCESS: Map = Map::owned(88, 32, add_array, drop_array);
pub(crate) const INTEGERS: Map = Map::owned(72, 32, number, text::destroy);

pub(crate) unsafe extern "C" fn release(level: Ptr) {
    unsafe {
        INTEGERS.free(level.add(NUMBERS));
        ARRAYS.free(level.add(LISTS));
        STRINGS.free(level.add(DATA));
        for offset in [64, 32, 0] {
            text::destroy(level.add(offset));
        }
    }
}

unsafe extern "C" fn copy(dst: Ptr, src: Ptr) {
    unsafe {
        for offset in [0, 32, 64] {
            text::copy(dst.add(offset), src.add(offset));
        }
        STRINGS.copy_init(dst.add(DATA), src.add(DATA));
        ARRAYS.copy_init(dst.add(LISTS), src.add(LISTS));
        INTEGERS.copy_init(dst.add(NUMBERS), src.add(NUMBERS));
        dst.add(MD5).copy_from_nonoverlapping(src.add(MD5), 16);
    }
}
unsafe extern "C" fn assign(dst: Ptr, src: Ptr) {
    if dst == src {
        return;
    }
    unsafe {
        for offset in [0, 32, 64] {
            text::assign(dst.add(offset), src.add(offset));
        }
        STRINGS.copy_assign(dst.add(DATA), src.add(DATA));
        ARRAYS.copy_assign(dst.add(LISTS), src.add(LISTS));
        INTEGERS.copy_assign(dst.add(NUMBERS), src.add(NUMBERS));
        dst.add(MD5).copy_from_nonoverlapping(src.add(MD5), 16);
    }
}
unsafe extern "C" fn relocate(dst: Ptr, src: Ptr) {
    unsafe {
        for offset in [0, 32, 64] {
            text::move_to(dst.add(offset), src.add(offset));
        }
        for offset in [DATA, LISTS, NUMBERS] {
            move_init(dst.add(offset), src.add(offset));
        }
        dst.add(MD5).copy_from_nonoverlapping(src.add(MD5), 16);
    }
}
pub(crate) const LEVELS: Ops = Ops {
    assign: Some(assign),
    ..Ops::owned(256, initial::saved_level, release, copy, relocate)
};

pub(crate) unsafe fn init_file(dst: Ptr) {
    unsafe {
        dst.write_bytes(0, 64);
        text::empty(dst.add(24));
    }
}

#[unsafe(export_name = "lich_game_savefile_script_save_file_assign")]
pub(crate) unsafe extern "C" fn assign_file(dst: Ptr, src: Ptr) -> Ptr {
    if dst != src {
        unsafe {
            LEVELS.assign(dst, src);
            text::assign(dst.add(24), src.add(24));
            // The loaded version is a uint16 followed by the queued-write bit.
            dst.add(56).copy_from_nonoverlapping(src.add(56), 3);
        }
    }
    dst
}

/// Preserve the on-disk campaign state while playing in Honour mode.
/// The snapshot must also keep a queued write, even if the active game
/// mutates its own save records before returning to the lobby.
pub(crate) unsafe fn backup(src: Ptr) -> Ptr {
    unsafe {
        let dst = crate::view::allocations::new_scalar::<64>();
        LEVELS.init_copy(dst, src);
        text::copy(dst.add(24), src.add(24));
        dst.add(56).copy_from_nonoverlapping(src.add(56), 3);
        dst
    }
}
pub(crate) unsafe fn restore(dst: Ptr, src: Ptr) -> Ptr {
    if dst != src {
        unsafe {
            LEVELS.assign_move(dst, src);
            text::replace(dst.add(24), src.add(24));
            dst.add(56).copy_from_nonoverlapping(src.add(56), 3);
        }
    }
    dst
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::allocations;
    #[test]
    fn honour_restores_prior_file_and_queued_write_after_live_data_was_cleared() {
        let mut file = [0u64; 8];
        let p = file.as_mut_ptr().cast::<u8>();
        let path = c"/disposable/long/path/for/this/test";
        unsafe {
            init_file(p);
            LEVELS.resize(p, 3);
            text::assign_c(
                LEVELS.at(p, 1),
                c"saved before entering the game".as_ptr().cast_mut().cast(),
            );
            text::assign_c(p.add(24), path.as_ptr().cast_mut().cast());
            p.add(56).cast::<u16>().write(17);
            p.add(58).write(1);
            let copy = backup(p);
            LEVELS.resize(p, 0);
            text::assign_c(p.add(24), c"other".as_ptr().cast_mut().cast());
            p.add(56).write_bytes(0, 3);
            restore(p, copy);
            allocations::save::delete(copy);
            assert_eq!(
                text::bytes(LEVELS.at(p, 1)),
                b"saved before entering the game"
            );
            assert_eq!(text::bytes(p.add(24)), path.to_bytes());
            assert_eq!(p.add(56).cast::<u16>().read(), 17);
            assert_eq!(p.add(58).read(), 1);
            allocations::destroy_save(p);
        }
    }
}
