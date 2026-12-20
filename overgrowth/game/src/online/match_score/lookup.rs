//! Reading a missing score is not a gameplay change. The HUD, ranking
//! comparator and serializers all need the same immutable zero fallback.
use crate::{Ptr, view::tree::lookup::Key};

static ZERO: [i32; 5] = [0; 5];

unsafe fn read(order: Key, rows: Ptr, key: Ptr) -> *const u8 {
    unsafe {
        match order.pair(rows, key) {
            Some(row) => row.add(4),
            None => ZERO.as_ptr().cast(),
        }
    }
}

pub(super) unsafe fn int(rows: Ptr, key: Ptr) -> *const u8 {
    unsafe { read(Key::Signed, rows, key) }
}
pub(super) unsafe fn uint(rows: Ptr, key: Ptr) -> *const u8 {
    unsafe { read(Key::Unsigned, rows, key) }
}
pub(super) use uint as stats;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Storage,
        online::checkpoint::{Format, Map, Unsigned, Words},
        parameters::{Archive as _, Tape},
        view::tree,
    };
    type Scores = Map<Unsigned, Words<5>>;
    unsafe extern "C" fn free(p: Ptr) {
        unsafe { Scores::release(p) }
    }
    #[test]
    fn rendering_an_unranked_player_never_inserts_a_row() {
        let mut tape = Tape::default();
        for value in [2, 12, 1, 2, 3, 4, 5, u32::MAX, 6, 7, 8, 9, 10] {
            tape.word(value).unwrap();
        }
        let owner = std::pin::pin!(Storage::<48>::new(Some(free)));
        unsafe {
            let p = owner.create(|p| Scores::init(p));
            Scores::visit(p, &mut Tape::from(&tape.bytes)).unwrap();
            let read = |mut key: u32| stats(p, (&raw mut key).cast()).cast::<[i32; 5]>().read();
            assert_eq!(read(5), [0; 5]);
            assert_eq!(read(12), [1, 2, 3, 4, 5]);
            assert_eq!(read(u32::MAX), [6, 7, 8, 9, 10]);
            assert_eq!(tree::size(p), 2);
        }
    }
}
