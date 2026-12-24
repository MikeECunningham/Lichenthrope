//! Level and object script parameters. Restore a complete replacement map
//! before publishing it. Neither scene IDs nor iterator addresses belong in
//! the contents. A script can keep the ScriptParams handle across a restore.
use super::{
    CUSTOM_WINDOW_LAUNCHER, EDITOR_DETAILS, EDITOR_TYPE, OTHER, PAIR_SECOND, SCRIPT_PARAM_EDITOR,
    SCRIPT_PARAM_STR_VAL, SCRIPT_PARAM_TYPE, SCRIPT_PARAMS_PARAMETER_MAP,
};
use crate::{
    NULL, Ptr, Storage, text,
    view::{
        owners,
        tree::{self, lookup::Key},
    },
};

type Result<T> = std::result::Result<T, &'static str>;

pub trait Archive {
    fn reading(&self) -> bool;
    fn word(&mut self, input: u32) -> Result<u32>;
    fn string(&mut self, input: &[u8]) -> Result<&[u8]>;
}

// The int and float accessors share storage. Their value is initialized even
// in the string case and equality reads both fields after type changes.
use super::owned::{AT as TABLE, NUMBER};

unsafe extern "C" fn drop_table(owner: Ptr) {
    unsafe { TABLE.free(owner) }
}

unsafe fn entry(a: &mut impl Archive, p: Ptr) -> Result<()> {
    unsafe {
        let loading = a.reading();
        let editor = p.add(SCRIPT_PARAM_EDITOR);
        let editor_kind = editor.add(EDITOR_TYPE).cast::<u32>();
        let details = editor.add(EDITOR_DETAILS);
        let content = p.add(SCRIPT_PARAM_STR_VAL);
        let kind = p.add(SCRIPT_PARAM_TYPE).cast::<u32>();
        let number = p.add(NUMBER).cast::<u32>();
        let control = a.word(editor_kind.read())?;
        if control > CUSTOM_WINDOW_LAUNCHER {
            return Err("invalid parameter editor");
        }
        let config = a.string(text::bytes(details))?;
        if loading {
            text::assign_n(details, config.as_ptr().cast_mut(), config.len() as u64);
        }
        let ty = a.word(kind.read())?;
        if ty > OTHER {
            return Err("invalid script parameter type");
        }
        let bits = a.word(number.read())?;
        let value = a.string(text::bytes(content))?;
        if loading {
            editor_kind.write(control);
            kind.write(ty);
            number.write(bits);
            text::assign_n(content, value.as_ptr().cast_mut(), value.len() as u64);
        }
        Ok(())
    }
}

/// # Safety
/// `params` points to a live ScriptParams in a scene at a tick boundary.
/// Archive methods must not modify the scene. Restoring requires exclusive
/// access to the map, including references to its individual elements.
pub unsafe fn transfer(params: *mut std::ffi::c_void, a: &mut impl Archive) -> Result<()> {
    unsafe {
        let map = params.cast::<u8>().add(SCRIPT_PARAMS_PARAMETER_MAP);
        let len = u32::try_from(tree::size(map)).map_err(|_| "parameter map overflow")?;
        let n = a.word(len)?;
        if n > 1 << 20 {
            return Err("too many script parameters");
        }
        if !a.reading() {
            let mut cursor = NULL;
            let it = (&raw mut cursor).cast();
            tree::begin(it, map);
            for _ in 0..len {
                let pair = tree::value(it);
                a.string(text::bytes(pair))?;
                entry(a, pair.add(PAIR_SECOND))?;
                tree::next(it);
            }
            return Ok(());
        }
        let owner = std::pin::pin!(Storage::<48>::new(Some(drop_table)));
        let table = owner.create(|p| owners::tree(p));
        for i in 0..n {
            let key = a.string(&[])?;
            let name = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
            let k = name.create(|p| text::from_bytes(p, key.as_ptr().cast_mut(), key.len() as u64));
            let value = TABLE.access(Key::Text, table, k);
            if tree::size(table) != u64::from(i) + 1 {
                return Err("duplicate script parameter");
            }
            entry(a, value)?;
        }
        TABLE.move_assign(map, table);
        Ok(())
    }
}

pub(crate) unsafe fn empty(params: Ptr) -> bool {
    unsafe { tree::size(params.add(SCRIPT_PARAMS_PARAMETER_MAP)) == 0 }
}
/// Read a flag without adding a missing parameter or converting its type.
/// A present but invalid value always opts out.
pub(crate) unsafe fn replay_flag(params: Ptr, key: &[u8]) -> Option<bool> {
    unsafe {
        let entry = Key::text_pair(params.add(SCRIPT_PARAMS_PARAMETER_MAP), key)?;
        let value = entry.add(PAIR_SECOND);
        Some(
            value.add(SCRIPT_PARAM_TYPE).cast::<u32>().read() == super::INT
                && value.add(NUMBER).cast::<i32>().read() == 1,
        )
    }
}
pub(crate) unsafe fn clear(params: Ptr) {
    unsafe { TABLE.clear(params.add(SCRIPT_PARAMS_PARAMETER_MAP)) }
}

#[cfg(test)]
pub(crate) use tests::Tape;

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    pub(crate) struct Tape {
        pub(crate) bytes: Vec<u8>,
        cursor: Option<usize>,
    }
    impl Tape {
        pub(crate) fn from(bytes: &[u8]) -> Self {
            Self {
                bytes: bytes.to_vec(),
                cursor: Some(0),
            }
        }
        pub(crate) fn take(&mut self, len: usize) -> Result<&[u8]> {
            let start = self.cursor.unwrap();
            self.cursor = Some(start + len);
            self.bytes.get(start..start + len).ok_or("short tape")
        }
        fn push(&mut self, id: &[u8], n: u32) {
            self.string(id).unwrap();
            self.word(2).unwrap();
            self.string(b"nontrivial editor settings").unwrap();
            self.word(2).unwrap();
            self.word(n).unwrap();
            self.string(b"former\0value \xff large enough for the heap")
                .unwrap();
        }
    }
    impl Archive for Tape {
        fn reading(&self) -> bool {
            self.cursor.is_some()
        }
        fn word(&mut self, input: u32) -> Result<u32> {
            if self.reading() {
                Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
            } else {
                self.bytes.extend_from_slice(&input.to_le_bytes());
                Ok(input)
            }
        }
        fn string(&mut self, input: &[u8]) -> Result<&[u8]> {
            let len = self.word(input.len() as u32)? as usize;
            if self.reading() {
                self.take(len)
            } else {
                self.bytes.extend_from_slice(input);
                Ok(&[])
            }
        }
    }
    unsafe extern "C" fn dispose(p: Ptr) {
        unsafe { drop_table(p.add(SCRIPT_PARAMS_PARAMETER_MAP)) }
    }

    #[test]
    fn replay_declarations_require_an_explicit_integer_one_and_never_edit_the_map() {
        let mut original = Tape::default();
        original.word(3).unwrap();
        original.push(b"Replay Static", 1);
        original.push(b"Replay Static Scenery", 0);
        original.push(b"other", 2);
        unsafe {
            let owner = std::pin::pin!(Storage::<56>::new(Some(dispose)));
            let obj = owner.create(|ptr| owners::tree(ptr.add(SCRIPT_PARAMS_PARAMETER_MAP)));
            transfer(obj.cast(), &mut Tape::from(&original.bytes)).unwrap();
            assert_eq!(replay_flag(obj, b"Replay Static"), Some(true));
            assert_eq!(replay_flag(obj, b"Replay Static Scenery"), Some(false));
            assert_eq!(replay_flag(obj, b"other"), Some(false));
            assert_eq!(replay_flag(obj, b"unknown"), None);
            let mut saved = Tape::default();
            transfer(obj.cast(), &mut saved).unwrap();
            assert_eq!(saved.bytes, original.bytes);
        }
    }

    #[test]
    fn parameter_restore_preserves_owners_and_rejects_partial_publication() {
        let mut original = Tape::default();
        original.word(2).unwrap();
        original.push(b"first", 0xf0001234);
        original.push(b"last parameter with a long name", 13);
        let mut duplicate = Tape::default();
        duplicate.word(2).unwrap();
        duplicate.push(b"collision", 7);
        duplicate.push(b"collision", 9);
        unsafe {
            let owner = std::pin::pin!(Storage::<56>::new(Some(dispose)));
            let obj = owner.create(|ptr| {
                ptr.cast::<i32>().write(495);
                owners::tree(ptr.add(SCRIPT_PARAMS_PARAMETER_MAP));
            });
            transfer(obj.cast(), &mut Tape::from(&original.bytes)).unwrap();
            assert_eq!(obj.cast::<i32>().read(), 495);
            assert!(!empty(obj));
            assert_eq!(
                transfer(obj.cast(), &mut Tape::from(&duplicate.bytes)),
                Err("duplicate script parameter")
            );
            for size in 0..original.bytes.len() {
                let short = &original.bytes[..size];
                assert!(transfer(obj.cast(), &mut Tape::from(short)).is_err());
            }
            let mut saved = Tape::default();
            transfer(obj.cast(), &mut saved).unwrap();
            assert_eq!(saved.bytes, original.bytes);
            transfer(obj.cast(), &mut Tape::from(&[0; 4])).unwrap();
            assert!(empty(obj));
        }
    }
}
