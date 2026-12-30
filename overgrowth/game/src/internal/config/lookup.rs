//! Read Config without constructing a temporary SDK string or retaining a
//! reference across engine callbacks. An override wins even when its value
//! is empty. A missing key behaves like the original empty StringVariant.
//! SAFETY: the caller owns the main-thread settings or holds the existing
//! synchronization for all accesses to these two maps.
use super::{CONFIG_MAP, CONFIG_SHADOW_MAP, CONFIG_VAL_DATA, PAIR_SECOND, ffi, variant::number};
use crate::{OnceValue, Ptr, globals, text, view::tree::lookup::Key};

#[inline]
pub(super) unsafe fn find(config: Ptr, key: &[u8]) -> Option<Ptr> {
    unsafe {
        Key::text_pair(config.add(CONFIG_SHADOW_MAP), key)
            .or_else(|| Key::text_pair(config.add(CONFIG_MAP), key))
            .map(|pair| pair.add(PAIR_SECOND + CONFIG_VAL_DATA))
    }
}

/// The SDK operator returns a const reference. Give missing keys one
/// shared, stable address. No read of an absent key inserts it into Config.
pub(super) unsafe fn get(config: Ptr, key: &[u8]) -> Ptr {
    static EMPTY: OnceValue<32> = OnceValue::new(Some(ffi::drop_string_variant));
    unsafe { find(config, key).unwrap_or_else(|| EMPTY.get(|dst| ffi::init_string_variant(dst))) }
}

pub(crate) unsafe fn global_value(key: &str) -> Ptr {
    unsafe { get(globals::global_config(), key.as_bytes()) }
}

/// Consume a setting on the owning thread. The callback only borrows its
/// bytes for the duration of the read and must not mutate the configuration.
#[inline]
pub(crate) unsafe fn read_setting<T>(key: &[u8], read: impl FnOnce(&[u8]) -> T) -> Option<T> {
    // SAFETY: the caller keeps the active configuration stable. The lookup
    // selects the same override, including empty overrides, as Config::HasKey.
    unsafe {
        let value = find(globals::global_config(), key)?;
        Some(read(text::bytes(value)))
    }
}

#[inline]
unsafe fn scalar<T>(key: &str, parse: impl FnOnce(&[u8]) -> T) -> T {
    unsafe {
        match find(globals::global_config(), key.as_bytes()) {
            Some(value) => parse(text::bytes(value)),
            None => parse(&[]),
        }
    }
}

/// Read one simulation setting from the mounted config, preserving the
/// numeric variant parser and the timeline's two boolean spellings.
///
/// # Safety
/// The main thread must own the active config for this read.
pub unsafe fn rule_number(key: &str) -> f32 {
    unsafe {
        scalar(key, |value| match value {
            b"true" => 1.,
            b"false" => 0.,
            _ => number::float(value),
        })
    }
}

pub(crate) unsafe fn integer(key: &str) -> i32 {
    unsafe { scalar(key, number::integer) }
}

pub(crate) unsafe fn boolean(key: &str) -> bool {
    unsafe { integer(key) == 1 }
}

pub(crate) unsafe fn float(key: &str) -> f32 {
    unsafe { scalar(key, number::float) }
}

pub(crate) unsafe fn double(key: &str) -> f64 {
    unsafe { scalar(key, number::double) }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Single-node maps with exactly the SDK header, key and value offsets.
    // Only the counted prefix is accessed by the borrowed read path.
    #[derive(Default)]
    #[repr(C)]
    struct Table {
        unused: [usize; 2],
        root: Ptr,
        tail: [usize; 3],
    }

    #[repr(C)]
    struct Node {
        links: [usize; 4],
        key: *const u8,
        name_len: usize,
        local: [usize; 2],
        data: *const u8,
        data_len: usize,
        rest: [usize; 3],
    }

    impl Node {
        fn containing(key: &'static [u8], data: &'static [u8]) -> Self {
            Self {
                links: [0; 4],
                key: key.as_ptr(),
                name_len: key.len(),
                local: [0; 2],
                data: data.as_ptr(),
                data_len: data.len(),
                rest: [0; 3],
            }
        }
    }

    #[test]
    fn empty_override_shadows_a_present_value_without_inserting_missing_keys() {
        let name = b"setting with a long \0 counted key";
        let mut saved = Node::containing(name, b"1");
        let mut runtime = Node::containing(name, b"");
        let mut tables = [Table::default(), Table::default()];
        tables[0].root = (&raw mut saved).cast();
        let cfg = tables.as_mut_ptr().cast();
        unsafe {
            assert!(find(cfg, b"setting with a long ").is_none());
            assert!(find(cfg, b"z").is_none());
            assert_eq!(text::bytes(find(cfg, name).unwrap()), b"1");
            tables[1].root = (&raw mut runtime).cast();
            assert!(text::bytes(find(cfg, name).unwrap()).is_empty());
            tables[1].root = std::ptr::null_mut();
            assert_eq!(text::bytes(find(cfg, name).unwrap()), b"1");
        }
        assert!(tables[1].root.is_null());
        assert_eq!(tables[0].root, (&raw mut saved).cast());
    }
}
