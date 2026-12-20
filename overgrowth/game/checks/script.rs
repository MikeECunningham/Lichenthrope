//! Exercise the client's interface and the default argument adapters with a real VM.
#![allow(dead_code)]
use std::ffi::CStr;
type Ptr = *mut u8;
const NULL: Ptr = std::ptr::null_mut();
#[path = "../src/view/components.rs"]
mod components;
mod view {
    pub(crate) use crate::components::Components;
}
#[macro_use]
#[path = "../src/member.rs"]
mod member;
use member::Member;
#[path = "../src/dispatch/script.rs"]
mod script;

fn text(s: &CStr) -> Ptr {
    s.as_ptr().cast_mut().cast()
}

#[unsafe(no_mangle)]
unsafe extern "C" fn run_script(
    engine: Ptr,
    func: Ptr,
    hook: Ptr,
    count: Ptr,
    stream: Ptr,
    name: Ptr,
    source: Ptr,
) -> u32 {
    use script::*;
    unsafe {
        assert!(
            engine_register_global_function_default(engine, text(c"uint rotate(uint)"), func, 0)
                >= 0
        );
        let code = engine_get_module(engine, name, 2);
        let len = CStr::from_ptr(source.cast()).to_bytes().len();
        assert_eq!(
            module_add_script_section_default(code, text(c"logic"), source, len as u64),
            0
        );
        assert_eq!(module_build(code), 0);
        assert_eq!(module_save_byte_code_default(code, stream), 0);
        module_discard(code);
        let code = engine_get_module(engine, name, 2);
        assert_eq!(module_load_byte_code_default(code, stream), 0);
        assert_eq!(module_get_global_var_count(code), 1);
        let mut global = NULL;
        let mut kind = 0i32;
        assert_eq!(
            module_get_global_var_default(
                code,
                0,
                (&raw mut global).cast(),
                NULL,
                (&raw mut kind).cast()
            ),
            0
        );
        assert_eq!(CStr::from_ptr(global.cast()), c"x");
        assert_eq!(engine_get_size_of_primitive_type(engine, kind), 4);
        let tick = module_get_function_by_decl(code, text(c"uint tick(uint)"));
        assert!(!tick.is_null());
        assert_eq!(
            CStr::from_ptr(function_get_declaration_default(tick).cast()),
            c"uint tick(uint)"
        );
        let ctx = engine_create_context(engine);
        assert_eq!(context_set_user_data(ctx, count, 0), NULL);
        assert_eq!(context_get_user_data_default(ctx), count);
        assert_eq!(context_set_line_callback(ctx, hook, count, 0), 0);
        let mut state = 0;
        for i in 0..8192 {
            assert_eq!(context_prepare(ctx, tick), 0);
            assert_eq!(context_set_arg_d_word(ctx, 0, i), 0);
            assert_eq!(context_execute(ctx), 0);
            state ^= context_get_return_d_word(ctx);
            if i == 4095 {
                context_clear_line_callback(ctx);
            }
        }
        assert_eq!(context_release(ctx), 0);
        state
    }
}
