//! Restore both the value and the editor metadata on a remote edit.
//! Setters select an editor of their own. Install the sender's override last.
//! Copyright 2022 Wolfire Games LLC. Apache-2.0.
use super::*;

unsafe fn insert(params: Ptr, key: Ptr, editor: i32, details: Ptr, set: impl FnOnce(Ptr)) {
    unsafe {
        let owner = std::pin::pin!(Storage::<88>::new(Some(ffi::drop_script_param)));
        let param = owner.create(|p| ffi::init_script_param_2(p));
        set(param);
        let field = param.add(SCRIPT_PARAM_EDITOR);
        editor_set_details(field, details);
        field.add(EDITOR_TYPE).cast::<i32>().write(editor);
        // The socket update never observes the temporary again, so we can
        // pass it directly as the by-value argument.
        script_params_insert_script_param(params, key, param);
    }
}
pub(crate) unsafe fn lich_param_string(
    params: Ptr,
    key: Ptr,
    text: Ptr,
    editor: i32,
    details: Ptr,
) {
    unsafe {
        insert(params, key, editor, details, |p| {
            script_param_set_string(p, text)
        })
    }
}
pub(crate) unsafe fn lich_param_number(
    params: Ptr,
    key: Ptr,
    number: i32,
    real: f32,
    is_real: bool,
    editor: i32,
    details: Ptr,
) {
    unsafe {
        insert(params, key, editor, details, |p| {
            if is_real {
                script_param_set_float(p, real)
            } else {
                script_param_set_int(p, number)
            }
        })
    }
}
