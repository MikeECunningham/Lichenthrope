use super::*;
use crate::{
    Storage,
    parameters::{Archive as _, Tape},
};

impl Archive for Tape {
    unsafe fn region(&mut self, p: Ptr, len: usize) -> Result<()> {
        // Empty mapped values in a set have no bytes on the tape.
        if len != 0 {
            unsafe {
                if self.reading() {
                    p.copy_from_nonoverlapping(self.take(len)?.as_ptr(), len);
                } else {
                    self.bytes
                        .extend_from_slice(std::slice::from_raw_parts(p, len));
                }
            }
        }
        Ok(())
    }
    fn flag(&mut self, input: bool) -> Result<bool> {
        let mut v = u8::from(input);
        unsafe { self.region(&raw mut v, 1)? };
        match v {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err("invalid flag"),
        }
    }
}

unsafe extern "C" fn dispose<T: Format>(p: Ptr) {
    unsafe { T::release(p) }
}

fn roundtrip<T: Format>(valid: Tape, canonical: Tape, invalid: &[Tape]) {
    assert!(T::SIZE <= 80);
    unsafe {
        let guard = std::pin::pin!(Storage::<80>::new(Some(dispose::<T>)));
        let p = guard.create(|p| T::init(p));
        let verify = || {
            let mut saved = Tape::default();
            T::visit(p, &mut saved).unwrap();
            assert_eq!(saved.bytes, canonical.bytes);
        };
        T::visit(p, &mut Tape::from(&valid.bytes)).unwrap();
        verify();
        for bytes in invalid {
            assert!(T::visit(p, &mut Tape::from(&bytes.bytes)).is_err());
            verify();
        }
        for end in 0..valid.bytes.len() {
            assert!(T::visit(p, &mut Tape::from(&valid.bytes[..end])).is_err());
            verify();
        }
        T::visit(p, &mut Tape::from(&canonical.bytes)).unwrap();
        verify();
        T::visit(p, &mut Tape::from(&[0; 4])).unwrap();
        let mut empty = Tape::default();
        T::visit(p, &mut empty).unwrap();
        assert_eq!(empty.bytes, [0; 4]);
    }
}

#[test]
fn compound_keys_and_owned_lists_replace_atomically() {
    fn rows(ids: &[(u32, &[u8])]) -> Tape {
        let mut a = Tape::default();
        a.word(ids.len() as u32).unwrap();
        for &(number, name) in ids {
            a.word(number).unwrap();
            a.string(name).unwrap();
            a.word(3).unwrap();
            a.string(b"\0a\0").unwrap();
            a.string(b"heap string \xff with embedded \0 bytes")
                .unwrap();
            a.string(name).unwrap();
        }
        a
    }
    let x = (0, b"story\0map" as &[u8]);
    let y = (0, b"story\0map with a very long name" as &[u8]);
    let z = (u32::MAX, b"" as &[u8]);
    let mut too_many = rows(&[z]);
    too_many.bytes[12..16].copy_from_slice(&u32::MAX.to_le_bytes());
    roundtrip::<Map<NumberName, List<Name>>>(
        rows(&[z, y, x]),
        rows(&[x, y, z]),
        &[rows(&[y, x, y]), too_many],
    );
}

#[test]
fn signed_index_and_nested_set_follow_game_comparators() {
    fn rows(ids: &[(i32, &[&[u8]])]) -> Tape {
        let mut a = Tape::default();
        a.word(ids.len() as u32).unwrap();
        for &(id, keys) in ids {
            a.word(id as u32).unwrap();
            a.word(keys.len() as u32).unwrap();
            for key in keys {
                a.string(key).unwrap();
            }
        }
        a
    }
    let x = b"\x01" as &[u8];
    let y = b"\xffthis name is longer than inline storage";
    roundtrip::<Map<Word, Map<Name, Words<0>>>>(
        rows(&[(1, &[y, x]), (-2, &[])]),
        rows(&[(-2, &[]), (1, &[x, y])]),
        &[rows(&[(1, &[y, y])]), rows(&[(-1, &[]), (-1, &[x])])],
    );
}

#[test]
fn record_skips_padding_and_rejects_invalid_flags() {
    record!(Row(16, 8) {0 => Flag, 8 => Wide});
    fn tape(flag: u8) -> Tape {
        let mut a = Tape::default();
        a.word(1).unwrap();
        a.word(123).unwrap();
        a.bytes.push(flag);
        a.bytes.extend_from_slice(&u64::MAX.to_le_bytes());
        a
    }
    roundtrip::<Map<Unsigned, Row>>(tape(1), tape(1), &[tape(2)]);
}

#[test]
fn id_sets_in_scene_reject_out_of_order_keys() {
    fn ids(keys: &[i32]) -> Tape {
        let mut a = Tape::default();
        a.word(keys.len() as u32).unwrap();
        for &key in keys {
            a.word(key as u32).unwrap();
        }
        a
    }
    let valid = [-3, -1, 0, 1, 2, 3, 42];
    roundtrip::<Map<Word, Words<0>, true>>(
        ids(&valid),
        ids(&valid),
        &[ids(&[0, 2, 1]), ids(&[-1, -1]), ids(&[5, -1])],
    );
}

#[test]
fn pending_callbacks_survive_a_truncated_multiblock_deque() {
    fn events(n: u32) -> Tape {
        let mut tape = Tape::default();
        tape.word(n).unwrap();
        for i in 0..n {
            tape.word(i).unwrap();
            tape.string(if i % 2 == 0 {
                b"left"
            } else {
                b"sound\0pending script callback"
            })
            .unwrap();
        }
        tape
    }
    let mut bad = Tape::default();
    bad.word(u32::MAX).unwrap();
    roundtrip::<EventQueue>(events(27), events(27), &[bad]);
}
