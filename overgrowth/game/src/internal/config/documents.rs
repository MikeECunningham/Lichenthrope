//! File and stream inputs share the same parser. Save only persistent
//! values and leave the runtime override table intact across a write.
use super::*;
use lichenthrope_storage::OsStrExt;
use std::{ffi::OsStr, path::Path};

pub(super) unsafe fn path<'a>(name: Ptr) -> &'a Path {
    Path::new(OsStr::from_bytes(unsafe { text::bytes(name) }))
}

pub(super) unsafe fn row(
    this: Ptr,
    parser: &mut rules::Parser,
    bytes: &[u8],
    fill: bool,
    shadow: bool,
) {
    unsafe {
        let primary = this.add(CONFIG_MAP);
        let target = if shadow {
            this.add(CONFIG_SHADOW_MAP)
        } else {
            primary
        };
        let Some((key, value, order)) = parser.decode(bytes, |key| {
            fill && with_text(key, |name| ffi::map_count(primary, name) != 0)
        }) else {
            return;
        };
        with_text(key, |name| {
            let entry = ffi::map_at(target, name);
            text::assign_n(
                entry.add(CONFIG_VAL_DATA),
                value.as_ptr().cast_mut(),
                value.len() as u64,
            );
            entry.add(CONFIG_VAL_ORDER).cast::<i32>().write(order);
        });
    }
}

pub(super) unsafe fn apply(this: Ptr, data: &[u8], fill: bool, shadow: bool) {
    let mut parser = rules::Parser::default();
    for line in data.split(|&b| b == b'\n') {
        unsafe { row(this, &mut parser, line, fill, shadow) }
    }
}

pub(super) unsafe fn encoded(this: Ptr) -> Vec<u8> {
    unsafe {
        let map = this.add(CONFIG_MAP);
        let mut rows = Vec::with_capacity(view::tree::size(map) as usize);
        view::tree::visit(map, |entry| {
            let data = entry.add(PAIR_SECOND);
            rows.push(rules::Line {
                key: text::bytes(entry.add(PAIR_FIRST)),
                value: text::bytes(variant::raw(data.add(CONFIG_VAL_DATA))),
                order: *data.add(CONFIG_VAL_ORDER).cast::<i32>(),
            })
        });

        rules::encode(&rows)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shadow_overrides_do_not_reach_the_saved_file() {
        let mut config = [0u64; 21];
        let ptr = config.as_mut_ptr().cast::<u8>();
        unsafe {
            initialize_config_config(ptr);
            apply(
                ptr,
                b"profile: first\r\nhud: off // ignored\n",
                false,
                false,
            );
            apply(
                ptr,
                b"profile: default\nhud: default\nspare: \xff",
                true,
                false,
            );
            apply(ptr, b"hud: on\nsession: hidden", false, true);
            assert_eq!(text::bytes(lookup::get(ptr, b"hud")), b"on");
            assert_eq!(text::bytes(lookup::get(ptr, b"session")), b"hidden");
            assert_eq!(encoded(ptr), b"profile: first\nhud: off\nspare: \xff\n");
            snapshot::destroy(ptr);
        }
    }
}
