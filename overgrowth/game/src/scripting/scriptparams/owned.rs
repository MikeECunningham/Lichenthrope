//! Live editor parameters and their owned string-keyed collections.
//! Based on Overdone Scripting/scriptparams.h, Copyright 2022 Wolfire Games LLC.
//! SPDX-License-Identifier: Apache-2.0
use super::*;
use crate::{
    text,
    view::tree::{lookup::Key, mutation::Ops},
};

pub(super) const NUMBER: usize = 80;
const SIZE: usize = 88;
const VALUE: usize = PAIR_SECOND;

pub(crate) unsafe extern "C" fn init(p: Ptr) {
    unsafe {
        p.add(EDITOR_TYPE).cast::<u32>().write(0);
        text::empty(p.add(EDITOR_DETAILS));
        p.add(SCRIPT_PARAM_TYPE).cast::<u32>().write(OTHER);
        text::empty(p.add(SCRIPT_PARAM_STR_VAL));
        p.add(NUMBER).cast::<u32>().write(0);
    }
}

pub(crate) unsafe extern "C" fn destroy(p: Ptr) {
    unsafe {
        text::destroy(p.add(SCRIPT_PARAM_STR_VAL));
        text::destroy(p.add(EDITOR_DETAILS));
    }
}

enum Action {
    Copy,
    Move,
    Assign,
}

// The four bytes after the string hold either a signed integer or a
// float. Do not reinterpret an integer as a numeric float conversion,
// or copy any of the alignment holes surrounding the strings.
unsafe fn transfer(dst: Ptr, src: Ptr, action: Action) {
    unsafe {
        for offset in [EDITOR_TYPE, SCRIPT_PARAM_TYPE, NUMBER] {
            dst.add(offset)
                .cast::<u32>()
                .write(src.add(offset).cast::<u32>().read());
        }
        for offset in [EDITOR_DETAILS, SCRIPT_PARAM_STR_VAL] {
            let (out, value) = (dst.add(offset), src.add(offset));
            match action {
                Action::Copy => text::copy(out, value),
                Action::Move => text::move_to(out, value),
                Action::Assign => {
                    text::assign(out, value);
                }
            }
        }
    }
}

pub(crate) unsafe extern "C" fn copy(out: Ptr, input: Ptr) {
    unsafe { transfer(out, input, Action::Copy) }
}

pub(crate) unsafe extern "C" fn assign(out: Ptr, input: Ptr) -> Ptr {
    if out != input {
        unsafe { transfer(out, input, Action::Assign) }
    }
    out
}

pub(crate) unsafe extern "C" fn editor(p: Ptr) -> Ptr {
    unsafe { p.add(SCRIPT_PARAM_EDITOR) }
}
pub(crate) unsafe extern "C" fn details(p: Ptr) -> Ptr {
    unsafe { p.add(EDITOR_DETAILS) }
}

macro_rules! check {
    ($name:ident,$tag:ident) => {
        pub(crate) unsafe extern "C" fn $name(p: Ptr) -> bool {
            unsafe { p.add(SCRIPT_PARAM_TYPE).cast::<u32>().read() == $tag }
        }
    };
}
check!(is_string, STRING);
check!(is_float, FLOAT);
check!(is_int, INT);
check!(is_json, JSON);

pub(crate) unsafe extern "C" fn insert_parameter(owner: Ptr, key: Ptr, value: Ptr) {
    // The by-value input is moved even for an existing key. That case
    // updates the payload over the socket but keeps the editor metadata.
    unsafe {
        let temp = std::pin::pin!(Storage::<SIZE>::new(Some(destroy)));
        let arg = temp.create(|p| transfer(p, value, Action::Move));
        script_params_insert_script_param(owner, key, arg);
    }
}

pub(crate) unsafe extern "C" fn pair(out: Ptr, key: Ptr, val: Ptr) {
    unsafe {
        text::copy(out, key);
        copy(out.add(VALUE), val);
    }
}

pub(crate) unsafe extern "C" fn drop_pair(p: Ptr) {
    unsafe {
        destroy(p.add(VALUE));
        text::destroy(p);
    }
}

pub(crate) unsafe extern "C" fn different(a: Ptr, b: Ptr) -> bool {
    unsafe { text::different(a, b) || !script_param_equal(a.add(VALUE), b.add(VALUE)) }
}

unsafe extern "C" fn new_entry(out: Ptr, key: Ptr, _: Ptr) {
    unsafe {
        text::copy(out, key);
        init(out.add(VALUE));
    }
}
unsafe extern "C" fn take_entry(out: Ptr, key: Ptr, _: Ptr) {
    unsafe {
        text::move_to(out, key);
        init(out.add(VALUE));
    }
}
#[cfg(test)]
unsafe extern "C" fn move_pair(out: Ptr, src: Ptr, _: Ptr) {
    unsafe {
        text::move_to(out, src);
        transfer(out.add(VALUE), src.add(VALUE), Action::Move);
    }
}
unsafe extern "C" fn copy_pair(out: Ptr, src: Ptr, _: Ptr) {
    unsafe { pair(out, src, src.add(VALUE)) }
}

const NODE_SIZE: usize = 32 + VALUE + SIZE;
pub(super) const AT: Ops = Ops::owned(NODE_SIZE, VALUE, new_entry, drop_pair);
const TAKE: Ops = Ops::owned(NODE_SIZE, VALUE, take_entry, drop_pair);
#[cfg(test)]
const INSERT: Ops = Ops::owned(NODE_SIZE, VALUE, move_pair, drop_pair);
const MAP: Ops = Ops::owned(NODE_SIZE, VALUE, copy_pair, drop_pair);

pub(crate) unsafe extern "C" fn init_params(p: Ptr) {
    unsafe {
        p.add(SCRIPT_PARAMS_OBJ_ID).cast::<u32>().write(u32::MAX);
        crate::view::owners::tree(p.add(SCRIPT_PARAMS_PARAMETER_MAP));
    }
}
pub(crate) unsafe extern "C" fn drop_params(p: Ptr) {
    unsafe { MAP.free(p.add(SCRIPT_PARAMS_PARAMETER_MAP)) }
}
pub(crate) unsafe extern "C" fn index(tree: Ptr, key: Ptr) -> Ptr {
    unsafe { AT.access(Key::Text, tree, key) }
}
pub(crate) unsafe extern "C" fn take(tree: Ptr, key: Ptr) -> Ptr {
    unsafe { TAKE.access(Key::Text, tree, key) }
}
#[cfg(test)]
pub(crate) unsafe extern "C" fn insert(out: Ptr, tree: Ptr, value: Ptr) {
    unsafe { INSERT.insert(Key::Text, out, tree, value, std::ptr::null_mut(), true) }
}
pub(crate) unsafe extern "C" fn erase(out: Ptr, tree: Ptr, it: Ptr) {
    unsafe { MAP.erase(out, tree, it) }
}
pub(crate) unsafe extern "C" fn remove(tree: Ptr, key: Ptr) -> u64 {
    unsafe { MAP.remove(Key::Text, tree, key) }
}
pub(crate) unsafe extern "C" fn clear(tree: Ptr) {
    unsafe { MAP.clear(tree) }
}
pub(crate) unsafe extern "C" fn free(tree: Ptr) {
    unsafe { MAP.free(tree) }
}
pub(crate) unsafe extern "C" fn copy_init(out: Ptr, src: Ptr) {
    unsafe { MAP.copy_init(out, src) }
}
pub(crate) unsafe extern "C" fn copy_assign(out: Ptr, src: Ptr) -> Ptr {
    unsafe { MAP.copy_assign(out, src) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::tree;

    #[test]
    fn counted_keys_and_repeated_defaults_keep_the_original_typed_value() {
        unsafe {
            let params = std::pin::pin!(Storage::<56>::new(Some(drop_params)));
            let root = params.create(|p| init_params(p));
            let key = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
            let name = b"my\0long script parameter";
            let key =
                key.create(|p| text::from_bytes(p, name.as_ptr().cast_mut(), name.len() as u64));
            assert!(!script_params_has_param(root, key));
            assert!(!script_params_is_param_int(root, key));
            script_params_as_add_int(root, key, 17);
            script_params_as_add_int(root, key, 0);
            script_params_as_add_float(root, key, -2.5);
            assert!(script_params_has_param(root, key));
            assert!(script_params_is_param_int(root, key));
            assert!(!script_params_is_param_float(root, key));
            assert_eq!(script_params_as_get_float(root, key), 17.0);
            assert!(parameter(root, b"my").is_none());
            let short = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
            let short = short.create(|p| text::from_c(p, c_text(c"my")));
            script_params_as_add_float(root, short, -2.5);
            assert_eq!(script_params_as_get_int(root, short), -2);
            assert_eq!(script_params_as_get_int(root, key), 17);
            assert_eq!(tree::size(root.add(SCRIPT_PARAMS_PARAMETER_MAP)), 2);
        }
    }

    #[test]
    fn parsed_return_owns_nested_json_after_the_parameter_is_removed() {
        unsafe {
            let params = std::pin::pin!(Storage::<56>::new(Some(drop_params)));
            let root = params.create(|p| init_params(p));
            let key = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
            let key = key.create(|p| text::from_c(p, c_text(c"options")));
            let data = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
            let json = cr#"{"rows":[42,"a string longer than inline storage"]}"#;
            let data = data.create(|p| text::from_c(p, c_text(json)));
            script_params_as_add_json_from_string(root, key, data);
            assert!(script_params_is_param_json(root, key));
            assert!(!script_params_is_param_string(root, key));
            let result =
                std::pin::pin!(Storage::<24>::new(Some(crate::json::jsoncpp::api::destroy)));
            let result = result.create(|out| {
                script_params_as_get_json(out, root, key);
            });
            script_params_as_remove(root, key);
            assert!(!script_params_has_param(root, key));
            let encoded = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
            let encoded = encoded.create(|out| {
                ffi::simple_json_wrapper_write_string(out, result, false);
            });
            assert_eq!(text::bytes(encoded).trim_ascii(), json.to_bytes());
        }
    }

    #[test]
    fn remote_edits_preserve_existing_editor_and_copies_own_their_text() {
        unsafe {
            let params = std::pin::pin!(Storage::<56>::new(Some(drop_params)));
            let root = params.create(|p| init_params(p));
            let map = root.add(SCRIPT_PARAMS_PARAMETER_MAP);
            assert_eq!(root.cast::<u32>().read(), u32::MAX);
            let key = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
            let key = key.create(|p| text::from_c(p, c_text(c"camera.facing.sensitivity")));
            let editor = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
            let editor = editor.create(|p| text::from_c(p, c_text(c"min:0,max:1000,step:0.125")));
            let data = std::pin::pin!(Storage::<SIZE>::new(Some(destroy)));
            let data = data.create(|p| init(p));
            script_param_set_float(data, -0.);
            editor_set_display_slider(data, editor);
            insert_parameter(root, key, data);
            let field = index(map, key);
            assert!(is_float(field));
            assert_eq!(field.add(NUMBER).cast::<u32>().read(), (-0.0f32).to_bits());
            assert_eq!(field.cast::<u32>().read(), DISPLAY_SLIDER);
            assert!(text::bytes(details(data)).is_empty());
            assert!(text::equal(details(field), editor));

            let backup = std::pin::pin!(Storage::<48>::new(Some(free)));
            let other = backup.create(|p| copy_init(p, map));
            script_param_set_string(data, key);
            insert_parameter(root, key, data);
            assert!(is_string(field));
            assert!(text::equal(field.add(SCRIPT_PARAM_STR_VAL), key));
            assert_eq!(field.cast::<u32>().read(), DISPLAY_SLIDER);
            assert!(text::equal(details(field), editor));
            assert!(is_float(index(other, key)));
            assert_eq!(tree::size(map), 1);
            for value in [i32::MIN, -1, 0, i32::MAX] {
                script_param_set_int(data, value);
                insert_parameter(root, key, data);
                assert!(is_int(field));
                assert_eq!(field.add(NUMBER).cast::<i32>().read(), value);
                copy_assign(other, map);
                assert_eq!(index(other, key).add(NUMBER).cast::<i32>().read(), value);
            }
            assert_eq!(remove(map, key), 1);
            assert_eq!(remove(map, key), 0);
            assert!(text::equal(details(index(other, key)), editor));
        }
    }

    #[test]
    fn moved_keys_are_consumed_only_on_miss_and_duplicates_do_not_replace() {
        unsafe {
            let owner = std::pin::pin!(Storage::<56>::new(Some(drop_params)));
            let root = owner.create(|p| init_params(p));
            let map = root.add(SCRIPT_PARAMS_PARAMETER_MAP);
            let key = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
            let key = key.create(|p| text::from_c(p, c_text(c"sky")));
            let first = take(map, key);
            assert!(text::bytes(key).is_empty());
            text::destroy(key);
            text::from_c(key, c_text(c"sky"));
            assert_eq!(take(map, key), first);
            assert_eq!(text::bytes(key), b"sky");
            let item = std::pin::pin!(Storage::<120>::new(Some(drop_pair)));
            let item = item.create(|p| pair(p, key, first));
            script_param_set_float(item.add(VALUE), 11.5);
            let mut result = [0usize; 2];
            insert(result.as_mut_ptr().cast(), map, item);
            assert_eq!(tree::size(map), 1);
            assert!(text::bytes(item).is_empty());
            assert!(!is_float(first));
            assert_eq!(first.add(SCRIPT_PARAM_TYPE).cast::<u32>().read(), OTHER);
        }
    }
}
