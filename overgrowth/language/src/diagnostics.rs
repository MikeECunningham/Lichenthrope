//! VM diagnostics and host registration errors, adapted from AngelScript
//! 2.32. See ../LICENSE. Keep the allocator, byte strings and scoped
//! temporaries used by the compiler, including across a reentrant callback.
use crate::{
    NULL, Ptr, Storage, as_datatype, as_scriptengine, as_scriptfunction, as_string, as_typeinfo,
    c_text, dispatch::*,
};

unsafe fn send(engine: Ptr, kind: u32, text: Ptr) {
    unsafe {
        c_script_engine_write_message(engine, c_text(c""), 0, 0, kind, as_string::address(text));
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_as_prepare_failure(engine: Ptr, function: Ptr, code: i32) -> i32 {
    unsafe {
        let mut storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
        let message = storage.create(|dst| as_string::init(dst));
        let decl = if function.is_null() {
            c_text(c"null")
        } else {
            i_script_function_get_declaration_args(function, true, true, false)
        };
        as_string::format_names_number(
            message,
            c_text(c"Failed in call to function '%s' with '%s' (Code: %d)"),
            c_text(c"Prepare"),
            decl,
            code,
        );
        send(engine, 0, message);
        code
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_as_unprepared(engine: Ptr) {
    unsafe {
        let mut storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
        let message = storage.create(|dst| as_string::init(dst));
        as_string::format_name_number(
            message,
            c_text(c"Failed in call to function '%s' (Code: %d)"),
            c_text(c"Execute"),
            -4,
        );
        send(engine, 0, message);
    }
}

unsafe fn type_name(info: Ptr) -> Ptr {
    unsafe { as_string::address(info.add(as_typeinfo::AS_C_TYPE_INFO_NAME)) }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_as_resurrection(info: Ptr) {
    unsafe {
        let mut storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
        let message = storage.create(|dst| as_string::init(dst));
        as_string::format_name(
            message,
            c_text(
                c"The script object of type '%s' is being resurrected illegally during destruction",
            ),
            type_name(info),
        );
        send(
            info.add(as_typeinfo::AS_C_TYPE_INFO_ENGINE)
                .cast::<Ptr>()
                .read(),
            0,
            message,
        );
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_as_registration_error(function: Ptr, desc: Ptr, engine: Ptr, cause: i32) {
    unsafe {
        {
            let mut storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
            let decl = storage.create(|dst| {
                as_scriptfunction::as_c_script_function_get_declaration_str(
                    dst, function, true, false, false,
                );
            });
            send(engine, 2, decl);
        }
        let mut storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
        let message = storage.create(|dst| as_string::init(dst));
        if cause == 1 {
            let mut name_storage = std::pin::pin!(Storage::<24>::new(Some(as_string::destroy)));
            let scope = function
                .add(as_scriptfunction::AS_C_SCRIPT_FUNCTION_NAME_SPACE)
                .cast::<Ptr>()
                .read();
            let name = name_storage.create(|dst| as_datatype::format_local(dst, desc, scope));
            as_string::format_name(message, c_text(c"Don't support returning type '%s' by value from application in native calling convention on this platform"), as_string::address(name));
        } else {
            let text = match cause {
                0 => c"Can't return type '%s' by value unless the application type is informed in the registration",
                2 => c"Can't pass type '%s' by value unless the application type is informed in the registration",
                _ => c"Don't support passing type '%s' by value to application in native calling convention on this platform",
            };
            as_string::format_name(message, c_text(text), type_name(as_datatype::info(desc)));
        }
        send(engine, 0, message);
        as_scriptengine::as_c_script_engine_config_error(engine, -17, NULL, NULL, NULL);
    }
}
