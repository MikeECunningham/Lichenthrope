//! Song definitions use fixed-size, NUL-terminated names, not std::string.
//! Loaded segments and layer references must outlive the temporary parser.
use super::*;
use crate::{
    text,
    view::{element::Ops, owners, release, tree::mutation::Ops as Map},
};

pub(crate) const SEGMENTS: Ops = Ops::initialized(288, initialize_segment_segment);
pub(crate) const REFERENCES: Ops = Ops::initialized(32, initialize_song_ref_song_ref);
pub(crate) const SONGS: Ops = Ops::owned(
    400,
    initialize_song_song,
    release::song,
    copy_song,
    take_song,
)
.assignments(assign_song, shift_song);
pub(crate) const LIBRARY: Map = Map::owned(88, 32, album, drop_album);

unsafe extern "C" fn album(dst: Ptr, key: Ptr, _: Ptr) {
    unsafe {
        text::move_to(dst, key);
        owners::vector(dst.add(32))
    }
}
unsafe extern "C" fn drop_album(dst: Ptr) {
    unsafe {
        destroy(dst.add(32));
        text::destroy(dst)
    }
}
pub(crate) unsafe extern "C" fn copy_song(dst: Ptr, src: Ptr) {
    unsafe {
        dst.copy_from_nonoverlapping(src, SONG_SEGMENTS);
        SEGMENTS.init_copy(dst.add(SONG_SEGMENTS), src.add(SONG_SEGMENTS));
        REFERENCES.init_copy(dst.add(SONG_SONGREFS), src.add(SONG_SONGREFS));
    }
}
unsafe extern "C" fn take_song(dst: Ptr, src: Ptr) {
    unsafe {
        dst.copy_from_nonoverlapping(src, SONG_SEGMENTS);
        owners::take(dst.add(SONG_SEGMENTS), src.add(SONG_SEGMENTS));
        owners::take(dst.add(SONG_SONGREFS), src.add(SONG_SONGREFS));
    }
}
unsafe extern "C" fn assign_song(dst: Ptr, src: Ptr) {
    if dst != src {
        unsafe {
            dst.copy_from_nonoverlapping(src, SONG_SEGMENTS);
            SEGMENTS.assign(dst.add(SONG_SEGMENTS), src.add(SONG_SEGMENTS));
            REFERENCES.assign(dst.add(SONG_SONGREFS), src.add(SONG_SONGREFS));
        }
    }
}
unsafe extern "C" fn shift_song(dst: Ptr, src: Ptr) {
    if dst != src {
        unsafe {
            dst.copy_from_nonoverlapping(src, SONG_SEGMENTS);
            SEGMENTS.assign_move(dst.add(SONG_SEGMENTS), src.add(SONG_SEGMENTS));
            REFERENCES.assign_move(dst.add(SONG_SONGREFS), src.add(SONG_SONGREFS));
        }
    }
}

pub(crate) unsafe extern "C" fn destroy(dst: Ptr) {
    unsafe { SONGS.free(dst.add(MUSIC_SONGS)) }
}
pub(crate) unsafe extern "C" fn destroy_parser(dst: Ptr) {
    unsafe { destroy(dst.add(MUSIC_XML_PARSER_MUSIC)) }
}
pub(crate) unsafe extern "C" fn assign(dst: Ptr, src: Ptr) -> Ptr {
    unsafe {
        SONGS.assign(dst.add(MUSIC_SONGS), src.add(MUSIC_SONGS));
    }
    dst
}
pub(crate) unsafe extern "C" fn transfer(dst: Ptr, src: Ptr) -> Ptr {
    unsafe {
        SONGS.assign_move(dst.add(MUSIC_SONGS), src.add(MUSIC_SONGS));
    }
    dst
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn soundtrack_copy_survives_releasing_the_parser() {
        let (mut p, mut s) = ([0usize; 3], [0usize; 3]);
        let (p, s) = (p.as_mut_ptr().cast(), s.as_mut_ptr().cast());
        unsafe {
            SONGS.resize(p, 3);
            let a = SONGS.at(p, 0);
            SEGMENTS.resize(a.add(SONG_SEGMENTS), 3);
            REFERENCES.resize(a.add(SONG_SONGREFS), 2);
            *SEGMENTS.at(a.add(SONG_SEGMENTS), 1).add(SEGMENT_PATH) = b'/';
            *REFERENCES.at(a.add(SONG_SONGREFS), 1) = b'x';
            SONGS.resize(s, 2);
            assign(s, p);
            destroy(p);
            SONGS.resize(s, 100);
            let b = SONGS.at(s, 0);
            assert_eq!(
                *SEGMENTS.at(b.add(SONG_SEGMENTS), 1).add(SEGMENT_PATH),
                b'/'
            );
            assert_eq!(*REFERENCES.at(b.add(SONG_SONGREFS), 1), b'x');
            destroy(s);
        }
    }
}
