//! Original ABI classes backed by the shipping Rust operations.
#![allow(dead_code, unused_imports, unused_macros)]

type Ptr = *mut u8;
const NULL: Ptr = std::ptr::null_mut();
#[path = "../src/view/iter.rs"]
mod iter;
#[path = "../src/view/tree.rs"]
mod tree;
unsafe fn cursor(it: Ptr) -> Ptr {
    unsafe { it.cast::<Ptr>().read() }
}
#[path = "../src/view/deque.rs"]
mod deque;
#[path = "../src/view/element.rs"]
mod element;
#[path = "../src/view/owners.rs"]
mod owners;
unsafe fn set_pointer(p: Ptr, v: Ptr) {
    unsafe {
        p.cast::<Ptr>().write(v);
    }
}
#[path = "../src/scripting/angelscript/arguments.rs"]
mod arguments;
#[path = "../src/view/list.rs"]
mod list;
#[path = "../src/view/scan.rs"]
mod scan;
#[path = "../src/view/vector.rs"]
mod vector;

extern crate self as view;
#[path = "../src/view/components.rs"]
mod components;
use components::Components;
#[path = "../src/online/player_state.rs"]
mod player_state;
#[path = "../src/storage.rs"]
mod storage;
use storage::Storage;
#[path = "../src/online/binding_table.rs"]
mod binding_table;
#[path = "../src/text.rs"]
mod text;
#[path = "../src/graphics/vertex_layout.rs"]
mod vertex_layout;

// stream_vec3 is unreachable in this fixture.
fn c_text(value: &std::ffi::CStr) -> Ptr {
    value.as_ptr().cast_mut().cast()
}
mod sdk {
    use super::Ptr;
    pub fn basic_ostream_append_v3(_: Ptr, _: f32) -> Ptr {
        unreachable!()
    }
    pub fn std_append(_: Ptr, _: Ptr) -> Ptr {
        unreachable!()
    }
}

#[unsafe(no_mangle)]
extern "C" fn method(index: usize) -> Ptr {
    use player_state::*;
    use vertex_layout as gl;
    [
        init as *const (),
        copy as *const (),
        take as *const (),
        assign as *const (),
        replace as *const (),
        destroy as *const (),
        free as *const (),
        push as *const (),
        emplace as *const (),
        gl::init_attribute as *const (),
        gl::init_vao as *const (),
        gl::push_attribute as *const (),
        gl::push_vao as *const (),
        gl::destroy as *const (),
        arguments::init as *const (),
        arguments::clear as *const (),
        arguments::destroy as *const (),
        arguments::integer as *const (),
        arguments::unsigned as *const (),
        arguments::boolean as *const (),
        arguments::float as *const (),
        arguments::object as *const (),
        arguments::address as *const (),
        arguments::string as *const (),
        arguments::size as *const (),
        arguments::at as *const (),
    ][index]
        .cast_mut()
        .cast()
}

#[path = "../src/contacts.rs"]
mod contacts;
#[unsafe(no_mangle)]
unsafe extern "C" fn check_contacts(map: Ptr, words: *const u32, len: usize, load: bool) -> bool {
    unsafe {
        let mut input = std::slice::from_raw_parts(words, len).iter();
        let result = contacts::transfer(map.cast(), load, |word| {
            let expected = *input.next().ok_or("truncated test stream")?;
            if !load && word != expected {
                return Err("save differs from reference");
            }
            Ok(expected)
        });
        result.is_ok() && input.next().is_none()
    }
}

#[path = "../src/view/records/entity.rs"]
mod records;

#[unsafe(no_mangle)]
unsafe extern "C" fn editor_op(op: u32, out: Ptr, value: Ptr, n: u64) {
    use records::{ENTITY, FIELD};
    unsafe {
        match op {
            0 => records::init(out),
            1 => records::release(out),
            2 => records::copy(out, value),
            3 => {
                records::assign(out, value);
            }
            4 => {
                records::shift(out, value);
            }
            5 => ENTITY.push(out, value),
            6 => ENTITY.resize(out, n),
            7 => FIELD.resize(out.add(24), n),
            8 => {
                let mut it = std::ptr::null_mut::<u8>();
                ENTITY.erase(
                    (&raw mut it).cast(),
                    out,
                    (&raw const value).cast_mut().cast(),
                );
            }
            _ => unreachable!(),
        }
    }
}
