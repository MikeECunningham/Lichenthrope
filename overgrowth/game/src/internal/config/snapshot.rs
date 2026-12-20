//! Settings snapshots taken by the controls, lobby and script menus. A
//! snapshot includes runtime overrides, the save order and the timestamp
//! of the source file. Only one owns each key, value and resolution list.
use super::*;
use crate::{
    text,
    view::{records::WIDE, tree::mutation::Ops as Map},
};

const VALUE: usize = 32;
pub(crate) const ENTRIES: Map = Map::owned(104, VALUE, copy_entry, drop_entry);
pub(crate) const INSERT: Map = Map::owned(104, VALUE, add_entry, drop_entry);

unsafe extern "C" fn copy_entry(dst: Ptr, entry: Ptr, _: Ptr) {
    unsafe {
        text::copy(dst, entry);
        text::copy(dst.add(VALUE), entry.add(VALUE));
        dst.add(VALUE + CONFIG_VAL_ORDER)
            .copy_from_nonoverlapping(entry.add(VALUE + CONFIG_VAL_ORDER), 4);
    }
}
unsafe extern "C" fn add_entry(dst: Ptr, key: Ptr, _: Ptr) {
    unsafe {
        text::move_to(dst, key);
        text::empty(dst.add(VALUE));
        dst.add(VALUE + CONFIG_VAL_ORDER).cast::<i32>().write(0);
    }
}
unsafe extern "C" fn drop_entry(entry: Ptr) {
    unsafe {
        text::destroy(entry.add(VALUE));
        text::destroy(entry);
    }
}

pub(crate) unsafe fn set_value(dst: Ptr, src: Ptr) -> Ptr {
    if dst != src {
        unsafe {
            text::assign(dst, src);
            dst.add(CONFIG_VAL_ORDER)
                .copy_from_nonoverlapping(src.add(CONFIG_VAL_ORDER), 4);
        }
    }
    dst
}

pub(crate) unsafe fn primary_path(dst: Ptr, cfg: Ptr) {
    unsafe { text::copy(dst, cfg.add(CONFIG_PRIMARY_PATH)) }
}

pub(crate) unsafe fn copy(dst: Ptr, src: Ptr) {
    unsafe {
        for at in [CONFIG_MAP, CONFIG_SHADOW_MAP] {
            ENTRIES.copy_init(dst.add(at), src.add(at));
        }
        dst.add(CONFIG_HAS_CHANGED_SINCE_SAVE)
            .write(src.add(CONFIG_HAS_CHANGED_SINCE_SAVE).read());
        primary_path(dst.add(CONFIG_PRIMARY_PATH), src);
        dst.add(CONFIG_DATE_MODIFIED)
            .copy_from_nonoverlapping(src.add(CONFIG_DATE_MODIFIED), 8);
        WIDE.init_copy(
            dst.add(CONFIG_COMMON_RESOLUTIONS),
            src.add(CONFIG_COMMON_RESOLUTIONS),
        );
    }
}
pub(crate) unsafe extern "C" fn destroy(cfg: Ptr) {
    unsafe {
        WIDE.free(cfg.add(CONFIG_COMMON_RESOLUTIONS));
        text::destroy(cfg.add(CONFIG_PRIMARY_PATH));
        ENTRIES.free(cfg.add(CONFIG_SHADOW_MAP));
        ENTRIES.free(cfg.add(CONFIG_MAP));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::tree::lookup::Key;

    #[test]
    fn snapshot_outlives_runtime_override_and_source() {
        let mut data = [[0usize; 21]; 2];
        let [original, snapshot] = data.each_mut().map(|x| x.as_mut_ptr().cast::<u8>());
        let mut raw = [0usize; 4];
        let key = raw.as_mut_ptr().cast::<u8>();
        unsafe {
            initialize_config_config(original);
            text::assign_c(
                original.add(CONFIG_PRIMARY_PATH),
                c"configs/players/selected.txt".as_ptr().cast_mut().cast(),
            );
            assert_eq!(original.add(CONFIG_DATE_MODIFIED).cast::<i64>().read(), 0);
            original
                .add(CONFIG_DATE_MODIFIED)
                .cast::<i64>()
                .write(1900000000);
            text::empty(key);
            for (at, value) in [
                (CONFIG_MAP, c"file setting"),
                (CONFIG_SHADOW_MAP, c"temporary override"),
            ] {
                text::assign_c(key, c"graphics/hud/player".as_ptr().cast_mut().cast());
                let entry = INSERT.access(Key::Text, original.add(at), key);
                text::assign_c(entry, value.as_ptr().cast_mut().cast());
                entry.add(CONFIG_VAL_ORDER).cast::<i32>().write(312);
            }
            text::destroy(key);
            copy(snapshot, original);
            destroy(original);
            let k = b"graphics/hud/player";
            let runtime = lookup::find(snapshot, k).unwrap();
            assert_eq!(text::bytes(runtime), b"temporary override");
            assert_eq!(runtime.add(CONFIG_VAL_ORDER).cast::<i32>().read(), 312);
            ENTRIES.clear(snapshot.add(CONFIG_SHADOW_MAP));
            assert_eq!(
                text::bytes(lookup::find(snapshot, k).unwrap()),
                b"file setting"
            );
            assert_eq!(
                text::bytes(snapshot.add(CONFIG_PRIMARY_PATH)),
                b"configs/players/selected.txt"
            );
            assert_eq!(
                snapshot.add(CONFIG_DATE_MODIFIED).cast::<i64>().read(),
                1900000000
            );
            let list = snapshot.add(CONFIG_COMMON_RESOLUTIONS);
            assert_eq!(
                view::elements::<8>(list).first.cast::<[i32; 2]>().read(),
                [1920, 1080]
            );
            destroy(snapshot);
        }
    }
}
