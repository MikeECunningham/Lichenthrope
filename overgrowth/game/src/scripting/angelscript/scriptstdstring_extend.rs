//! Scripting/angelscript/scriptstdstring_extend from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: scriptstdstring_extend.cpp
//      Developer: Wolfire Games LLC
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
//
//   Copyright 2022 Wolfire Games LLC
//
//   Licensed under the Apache License, Version 2.0 (the "License");
//   you may not use this file except in compliance with the License.
//   You may obtain a copy of the License at
//
//       http://www.apache.org/licenses/LICENSE-2.0
//
//   Unless required by applicable law or agreed to in writing, software
//   distributed under the License is distributed on an "AS IS" BASIS,
//   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//   See the License for the specific language governing permissions and
//   limitations under the License.
//
//-----------------------------------------------------------------------------

#[rustfmt::skip]
#[path = "bindings/scriptstdstring_extend.rs"]
mod ffi;
use crate::scripting::angelscript::callable::HostCall;
use crate::{Ptr, Storage};

// AssignVec32StringGeneric
pub(crate) unsafe extern "C" fn assign_vec32_string_generic(gen_value: Ptr) {
    unsafe {
        let a: Ptr = ffi::as_i_script_generic_get_address_of_arg(gen_value, 0i32 as u32);
        let self_value: Ptr = ffi::as_i_script_generic_get_object(gen_value);
        let sstr_storage = std::pin::pin!(Storage::<392>::new(Some(ffi::drop_basic_stringstream)));
        let sstr = sstr_storage.create(|dst| {
            ffi::init_basic_stringstream(dst);
        });
        ffi::append(sstr.add(16), a);
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_assign(
                self_value,
                tmp.create(|dst| {
                    ffi::basic_stringstream_str(dst, sstr);
                }),
            );
        }
        ffi::as_i_script_generic_set_return_address(gen_value, self_value);
    }
}

// AddAssignVec32StringGeneric
pub(crate) unsafe extern "C" fn add_assign_vec32_string_generic(gen_value: Ptr) {
    unsafe {
        let a: Ptr = ffi::as_i_script_generic_get_address_of_arg(gen_value, 0i32 as u32);
        let self_value: Ptr = ffi::as_i_script_generic_get_object(gen_value);
        let sstr_storage = std::pin::pin!(Storage::<392>::new(Some(ffi::drop_basic_stringstream)));
        let sstr = sstr_storage.create(|dst| {
            ffi::init_basic_stringstream(dst);
        });
        ffi::append(sstr.add(16), a);
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_add_assign(
                self_value,
                tmp.create(|dst| {
                    ffi::basic_stringstream_str(dst, sstr);
                }),
            );
        }
        ffi::as_i_script_generic_set_return_address(gen_value, self_value);
    }
}

// AddString2Vec3Generic
pub(crate) unsafe extern "C" fn add_string2_vec3_generic(gen_value: Ptr) {
    unsafe {
        let a: Ptr = ffi::as_i_script_generic_get_object(gen_value);
        let b: Ptr = ffi::as_i_script_generic_get_address_of_arg(gen_value, 0i32 as u32);
        let sstr_storage = std::pin::pin!(Storage::<392>::new(Some(ffi::drop_basic_stringstream)));
        let sstr = sstr_storage.create(|dst| {
            ffi::init_basic_stringstream(dst);
        });
        ffi::append(ffi::std_append(sstr.add(16), a), b);
        let ret_val_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let ret_val = ret_val_storage.create(|dst| {
            ffi::basic_stringstream_str(dst, sstr);
        });
        ffi::as_i_script_generic_set_return_object(gen_value, ret_val);
    }
}

// AddVec32StringGeneric
pub(crate) unsafe extern "C" fn add_vec32_string_generic(gen_value: Ptr) {
    unsafe {
        let a: Ptr = ffi::as_i_script_generic_get_address_of_arg(gen_value, 0i32 as u32);
        let b: Ptr = ffi::as_i_script_generic_get_object(gen_value);
        let sstr_storage = std::pin::pin!(Storage::<392>::new(Some(ffi::drop_basic_stringstream)));
        let sstr = sstr_storage.create(|dst| {
            ffi::init_basic_stringstream(dst);
        });
        ffi::std_append(ffi::append(sstr.add(16), a), b);
        let ret_val_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let ret_val = ret_val_storage.create(|dst| {
            ffi::basic_stringstream_str(dst, sstr);
        });
        ffi::as_i_script_generic_set_return_object(gen_value, ret_val);
    }
}

// RegisterStdString_Extend
pub(crate) unsafe extern "C" fn register_std_string_extend(ctx: Ptr) {
    unsafe {
        HostCall::Generic(
            crate::scripting::angelscript::scriptstdstring_extend::assign_vec32_string_generic
                as *const (),
        )
        .method(
            ctx,
            c"string",
            c"string &opAssign(vec3)",
            Some(c"These 4 functions allow us to append vec3s to strings"),
        );
        HostCall::Generic(
            crate::scripting::angelscript::scriptstdstring_extend::add_assign_vec32_string_generic
                as *const (),
        )
        .method(ctx, c"string", c"string &opAddAssign(vec3)", None);
        HostCall::Generic(
            crate::scripting::angelscript::scriptstdstring_extend::add_string2_vec3_generic
                as *const (),
        )
        .method(ctx, c"string", c"string opAdd(vec3) const", None);
        HostCall::Generic(
            crate::scripting::angelscript::scriptstdstring_extend::add_vec32_string_generic
                as *const (),
        )
        .method(ctx, c"string", c"string opAdd_r(vec3) const", None);
    }
}
