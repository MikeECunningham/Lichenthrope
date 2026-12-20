//! The SDK shares three maps with lobby scripts, saved sessions and
//! ruleset variants. The compiler checks each node size. Only the keys
//! and the two strings in a selected variant have nontrivial lifetimes.
use super::*;
use crate::view::tree::{self, lookup::Key, mutation::Ops};

unsafe extern "C" fn mode(dst: Ptr, src: Ptr, _: Ptr) {
    unsafe {
        text::copy(dst, src);
        view::owners::tree(dst.add(PAIR_SECOND));
    }
}
unsafe extern "C" fn drop_mode(dst: Ptr) {
    unsafe {
        SETTINGS.free(dst.add(PAIR_SECOND));
        text::destroy(dst);
    }
}
unsafe extern "C" fn setting(dst: Ptr, src: Ptr, _: Ptr) {
    unsafe {
        text::copy(dst, src);
        dst.add(PAIR_SECOND_2).cast::<i32>().write(0);
    }
}
unsafe extern "C" fn variant(dst: Ptr, src: Ptr, _: Ptr) {
    unsafe {
        text::copy(dst, src);
        let row = dst.add(PAIR_SECOND_3);
        for field in [SELECTED_VARIANT_NAME, SELECTED_VARIANT_DESCRIPTION] {
            text::from_bytes(row.add(field), b"".as_ptr().cast_mut(), 0);
        }
    }
}
unsafe extern "C" fn drop_variant(dst: Ptr) {
    unsafe {
        let row = dst.add(PAIR_SECOND_3);
        text::destroy(row.add(SELECTED_VARIANT_DESCRIPTION));
        text::destroy(row.add(SELECTED_VARIANT_NAME));
        text::destroy(dst);
    }
}

const MODES: Ops = Ops::owned(112, PAIR_SECOND, mode, drop_mode);
const SETTINGS: Ops = Ops::owned(72, PAIR_SECOND_2, setting, text::destroy);
const VARIANTS: Ops = Ops::owned(128, PAIR_SECOND_3, variant, drop_variant);

pub(super) unsafe fn read(owner: Ptr, mode: &[u8], key: &[u8]) -> Option<i32> {
    unsafe {
        let group = Key::text_pair(owner.add(ONLINE_MODE_SETTINGS), mode)?.add(PAIR_SECOND);
        let entry = Key::text_pair(group, key)?;
        Some(entry.add(PAIR_SECOND_2).cast::<i32>().read())
    }
}

pub(super) unsafe fn write(
    owner: Ptr,
    mode: &[u8],
    name: &[u8],
    value: i32,
    remove: Option<&[u8]>,
) {
    unsafe {
        let group = with_text(mode, |id| {
            MODES.access(Key::Text, owner.add(ONLINE_MODE_SETTINGS), id)
        });
        if let Some(key) = remove {
            with_text(key, |id| SETTINGS.remove(Key::Text, group, id));
        }
        with_text(name, |id| {
            SETTINGS
                .access(Key::Text, group, id)
                .cast::<i32>()
                .write(value)
        });
    }
}

pub(super) unsafe fn select(owner: Ptr, mode: &[u8], name: &[u8], description: &[u8]) {
    unsafe {
        let row = with_text(mode, |id| {
            VARIANTS.access(Key::Text, owner.add(ONLINE_LOBBY_VARIANTS), id)
        });
        for (offset, value) in [
            (SELECTED_VARIANT_NAME, name),
            (SELECTED_VARIANT_DESCRIPTION, description),
        ] {
            text::assign_n(
                row.add(offset),
                value.as_ptr().cast_mut(),
                value.len() as u64,
            );
        }
    }
}

pub(super) unsafe fn snapshot(owner: Ptr) -> Value {
    let mut modes = Value::object();
    unsafe {
        tree::visit(owner.add(ONLINE_MODE_SETTINGS), |mode| {
            let name = text::bytes(mode.add(PAIR_FIRST));
            tree::visit(mode.add(PAIR_SECOND), |setting| {
                let key = text::bytes(setting.add(PAIR_FIRST_2));
                let value = setting.add(PAIR_SECOND_2).cast::<i32>().read();
                if catalog::find(key).is_some_and(|rule| rule.valid(value, name)) {
                    *modes.member(name).member(key) = Value::integer(value);
                }
            });
        });
        tree::visit(owner.add(ONLINE_LOBBY_VARIANTS), |entry| {
            let variant = entry.add(PAIR_SECOND_3);
            let name = text::bytes(variant.add(SELECTED_VARIANT_NAME));
            if name.is_empty() {
                return;
            }
            let mode = modes.member(text::bytes(entry.add(PAIR_FIRST_3)));
            *mode.member(b"@variant") = Value::string(name);
            let desc = text::bytes(variant.add(SELECTED_VARIANT_DESCRIPTION));
            if !desc.is_empty() {
                *mode.member(b"@description") = Value::string(desc);
            }
        });
    }
    modes
}

struct Group<'a> {
    mode: &'a [u8],
    settings: Vec<(&'a [u8], i32)>,
    variant: Option<(&'a [u8], &'a [u8])>,
}

// Deserialize against the current providers, including choices for
// inactive modes. Do not clear anything until every mode is acceptable.
fn validate<'a>(
    modes: &'a Value,
    mut allowed: impl FnMut(&[u8], &[u8], i32) -> bool,
) -> Option<Vec<Group<'a>>> {
    if !modes.is_object() || modes.size() > 128 {
        return None;
    }
    let mut result = Vec::new();
    for (mode, prefs) in modes.entries() {
        if mode.is_empty() || mode.len() > 256 || !prefs.is_object() || prefs.size() > 1024 {
            return None;
        }
        let mut settings = Vec::new();
        let mut variant = None;
        for (key, field) in prefs.entries() {
            match key {
                b"@variant" => {
                    let name = field.bytes().filter(|s| s.len() <= 64)?;
                    let description = match prefs.lookup(b"@description") {
                        None => &[][..],
                        Some(desc) => desc.bytes().filter(|s| s.len() <= 512 && !s.contains(&0))?,
                    };
                    variant = Some((name, description));
                }
                b"@description" => {
                    prefs.lookup(b"@variant")?;
                }
                _ => {
                    let value = field.int()?;
                    if !allowed(mode, key, value) {
                        return None;
                    }
                    settings.push((key, value));
                }
            }
        }
        result.push(Group {
            mode,
            settings,
            variant,
        });
    }
    Some(result)
}

pub(super) unsafe fn receive(owner: Ptr, modes: &Value, validate_only: bool) -> bool {
    unsafe {
        let Some(groups) = validate(modes, |mode, key, value| {
            catalog::find(key).is_some_and(|rule| {
                (!key.starts_with(b"pvp.") || rule.modes == mode) && rule.valid(value, mode)
            })
        }) else {
            return false;
        };
        if !validate_only {
            MODES.clear(owner.add(ONLINE_MODE_SETTINGS));
            VARIANTS.clear(owner.add(ONLINE_LOBBY_VARIANTS));
            for group in groups {
                for (key, value) in group.settings {
                    write(owner, group.mode, key, value, None);
                }
                if let Some((name, description)) = group.variant {
                    select(owner, group.mode, name, description);
                }
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn require_valid_keys_and_associated_variant_metadata() {
        let mut root = Value::object();
        let allowed =
            |mode: &[u8], key: &[u8], value: i32| mode == SURVIVAL && key == b"seed" && value >= 0;
        *root.member(SURVIVAL).member(b"seed") = Value::integer(101);
        *root.member(SURVIVAL).member(b"@description") = Value::string(b"slow waves");
        assert!(validate(&root, allowed).is_none());
        *root.member(SURVIVAL).member(b"@variant") = Value::string(b"River");
        let batch = validate(&root, allowed).unwrap();
        assert_eq!(batch[0].variant, Some((&b"River"[..], &b"slow waves"[..])));
        assert_eq!(batch[0].settings, [(&b"seed"[..], 101)]);
        *root.member(SURVIVAL).member(b"@description") = Value::string(b"bad\0value");
        assert!(validate(&root, allowed).is_none());
        *root.member(SURVIVAL).member(b"@description") = Value::string(&[b'a'; 512]);
        *root.member(b"other").member(b"seed") = Value::integer(101);
        assert!(validate(&root, allowed).is_none());
    }

    #[test]
    fn replacing_long_keys_and_recycled_variants_leaves_no_stale_values() {
        let mut online = [0usize; 800];
        let owner = online.as_mut_ptr().cast::<u8>();
        let long = b"og-online-deathmatch.ffa";
        unsafe {
            view::owners::tree(owner.add(ONLINE_MODE_SETTINGS));
            view::owners::tree(owner.add(ONLINE_LOBBY_VARIANTS));
            write(owner, b"deathmatch", long, 1, None);
            write(owner, b"survival", b"seed", 7, None);
            assert_eq!(read(owner, b"deathmatch", long), Some(1));
            write(owner, b"deathmatch", b"teams", 0, Some(long));
            assert_eq!(read(owner, b"deathmatch", long), None);
            assert_eq!(read(owner, b"deathmatch", b"teams"), Some(0));
            assert_eq!(read(owner, b"survival", b"seed"), Some(7));
            select(
                owner,
                b"survival",
                b"Custom",
                b"old rules from a previous lobby",
            );
            select(owner, b"survival", b"Final wave", b"");
            let record = Key::text_pair(owner.add(ONLINE_LOBBY_VARIANTS), b"survival").unwrap();
            let variant = record.add(PAIR_SECOND_3);
            assert_eq!(
                text::bytes(variant.add(SELECTED_VARIANT_NAME)),
                b"Final wave"
            );
            assert_eq!(text::bytes(variant.add(SELECTED_VARIANT_DESCRIPTION)), b"");
            MODES.clear(owner.add(ONLINE_MODE_SETTINGS));
            VARIANTS.clear(owner.add(ONLINE_LOBBY_VARIANTS));
            assert_eq!(read(owner, b"survival", b"seed"), None);
        }
    }
}
