//! Both language tables index level names and loading tips by path.
//! A mod also owns the two names of each language. The active locale
//! table stores just the path map and consumes its temporary keys.
use super::*;
use crate::{
    text,
    view::{initial, owners, tree::mutation::Ops as Map},
};
const VALUE: usize = 32;
const TIP: usize = 64;
const COPIES: Map = Map::owned(128, VALUE, copy_level, drop_level);
pub(crate) const MOD_PATHS: Map = Map::owned(128, VALUE, add_path::<false>, drop_level);
pub(crate) const ACTIVE_PATHS: Map = Map::owned(128, VALUE, add_path::<true>, drop_level);
pub(crate) const LANGUAGES: Map = Map::owned(176, VALUE, add_language, drop_language);
pub(crate) const ACTIVE: Map = Map::owned(112, VALUE, add_locale, drop_locale);
pub(crate) const STRINGS: Map = Map::owned(96, VALUE, move_strings, drop_strings);

unsafe extern "C" fn move_strings(dst: Ptr, pair: Ptr, _: Ptr) {
    unsafe {
        text::move_to(dst, pair);
        text::move_to(dst.add(VALUE), pair.add(VALUE));
    }
}
unsafe extern "C" fn drop_strings(dst: Ptr) {
    unsafe {
        text::destroy(dst.add(VALUE));
        text::destroy(dst);
    }
}
unsafe extern "C" fn add_path<const CONSUME: bool>(dst: Ptr, key: Ptr, _: Ptr) {
    unsafe {
        if CONSUME {
            text::move_to(dst, key);
        } else {
            text::copy(dst, key);
        }
        text::empty(dst.add(VALUE));
        text::empty(dst.add(TIP));
    }
}
unsafe extern "C" fn copy_level(dst: Ptr, entry: Ptr, _: Ptr) {
    unsafe {
        for at in [0, VALUE, TIP] {
            text::copy(dst.add(at), entry.add(at));
        }
    }
}
unsafe extern "C" fn drop_level(entry: Ptr) {
    unsafe {
        for at in [TIP, VALUE, 0] {
            text::destroy(entry.add(at));
        }
    }
}
unsafe extern "C" fn add_language(dst: Ptr, key: Ptr, _: Ptr) {
    unsafe {
        text::copy(dst, key);
        initial::language_data(dst.add(VALUE));
    }
}
unsafe extern "C" fn drop_language(entry: Ptr) {
    unsafe {
        destroy(entry.add(VALUE));
        text::destroy(entry);
    }
}
unsafe extern "C" fn add_locale(dst: Ptr, key: Ptr, _: Ptr) {
    unsafe {
        text::move_to(dst, key);
        owners::tree(dst.add(VALUE));
    }
}
unsafe extern "C" fn drop_locale(entry: Ptr) {
    unsafe {
        ACTIVE_PATHS.free(entry.add(VALUE));
        text::destroy(entry);
    }
}
pub(crate) unsafe extern "C" fn destroy(lang: Ptr) {
    unsafe {
        MOD_PATHS.free(lang.add(LANGUAGE_DATA_PER_LEVEL_DATA));
        text::destroy(lang.add(LANGUAGE_DATA_LOCAL_LANGUAGE));
        text::destroy(lang.add(LANGUAGE_DATA_LANGUAGE));
    }
}
pub(crate) unsafe fn assign(dst: Ptr, src: Ptr) -> Ptr {
    if dst != src {
        unsafe {
            for at in [LANGUAGE_DATA_LANGUAGE, LANGUAGE_DATA_LOCAL_LANGUAGE] {
                text::assign(dst.add(at), src.add(at));
            }
            COPIES.copy_assign(
                dst.add(LANGUAGE_DATA_PER_LEVEL_DATA),
                src.add(LANGUAGE_DATA_PER_LEVEL_DATA),
            );
        }
    }
    dst
}

pub(crate) unsafe extern "C" fn drop_locales(tree: Ptr) {
    unsafe {
        STRINGS.free(tree);
    }
}

pub(crate) unsafe extern "C" fn drop_localized_levels(tree: Ptr) {
    unsafe {
        ACTIVE.free(tree);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::tree::lookup::Key;
    #[test]
    fn runtime_consumes_paths_while_the_mod_retains_its_key_and_copies_the_tip() {
        let mut lang = [0usize; 14];
        let mut tables = [[0usize; 6]; 2];
        let [mods, active] = tables.each_mut().map(|x| x.as_mut_ptr().cast::<u8>());
        let lang = lang.as_mut_ptr().cast::<u8>();
        let mut tmp = [0usize; 4];
        let key = tmp.as_mut_ptr().cast::<u8>();
        unsafe {
            owners::tree(mods);
            owners::tree(active);
            text::empty(key);
            text::assign_c(key, c"en".as_ptr().cast_mut().cast());
            let data = LANGUAGES.access(Key::Text, mods, key);
            assert_eq!(text::bytes(key), b"en");
            let locale = ACTIVE.access(Key::Text, active, key);
            assert!(text::bytes(key).is_empty());
            initial::language_data(lang);
            let path = c"Data/Levels/test path.xml";
            text::assign_c(key, path.as_ptr().cast_mut().cast());
            let level = MOD_PATHS.access(Key::Text, lang.add(LANGUAGE_DATA_PER_LEVEL_DATA), key);
            text::assign_c(
                level.add(32),
                c"jump at the last moment".as_ptr().cast_mut().cast(),
            );
            assign(data, lang);
            destroy(lang);
            let src = Key::Text
                .pair(data.add(LANGUAGE_DATA_PER_LEVEL_DATA), key)
                .unwrap()
                .add(VALUE);
            let dst = ACTIVE_PATHS.access(Key::Text, locale, key);
            text::assign(dst.add(32), src.add(32));
            assert!(text::bytes(key).is_empty());
            LANGUAGES.free(mods);
            let row = Key::text_pair(locale, path.to_bytes()).unwrap();
            assert_eq!(text::bytes(row.add(TIP)), b"jump at the last moment");
            ACTIVE.free(active);
            text::destroy(key);
        }
    }
}
