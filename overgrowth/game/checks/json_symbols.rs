//! The C++ comparison driver invokes the stock Json::Value interface.
//! Keep these aliases out of the game. The real client links the Rust
//! functions by type and needs neither these names nor this calling layer.
use crate::{Ptr, jsoncpp::api};

macro_rules! methods {
    ($qualifier:literal; $($suffix:literal => $method:ident($($arg:ident: $ty:ty),*) $(-> $ret:ty)?;)+) => {$(
        #[unsafe(export_name = concat!("_ZN", $qualifier, "4Json5Value", $suffix))]
        unsafe extern "C" fn $method($($arg: $ty),*) $(-> $ret)? {
            unsafe { api::$method($($arg),*) }
        }
    )+};
}

methods!("";
    "C1ENS_9ValueTypeE" => new_kind(p: Ptr, kind: u32);
    "C1Ei" => from_int(p: Ptr, x: i32);
    "C1Ej" => from_uint(p: Ptr, x: u32);
    "C1Ex" => from_long(p: Ptr, x: i64);
    "C1Ey" => from_ulong(p: Ptr, x: u64);
    "C1Ed" => from_double(p: Ptr, x: f64);
    "C1Eb" => from_bool(p: Ptr, x: bool);
    "C1EPKc" => from_c(p: Ptr, x: Ptr);
    "C1ERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE" => from_text(p: Ptr, x: Ptr);
    "C1ERKS0_" => copy(p: Ptr, src: Ptr);
    "D1Ev" => destroy(p: Ptr);
    "aSERKS0_" => assign(p: Ptr, src: Ptr) -> Ptr;
    "ixEPKc" => member_c(p: Ptr, key: Ptr) -> Ptr;
    "ixERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE" => member_text(p: Ptr, key: Ptr) -> Ptr;
    "ixEi" => index(p: Ptr, i: i32) -> Ptr;
    "5clearEv" => clear(p: Ptr);
    "6appendERKS0_" => append(p: Ptr, other: Ptr) -> Ptr;
    "11removeIndexEjPS0_" => remove_index(p: Ptr, index: u32, out: Ptr) -> bool;
    "12removeMemberEPKc" => remove_c(out: Ptr, p: Ptr, key: Ptr);
    "12removeMemberERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEPS0_" => remove_text(p: Ptr, key: Ptr, out: Ptr) -> bool;
);

methods!("K";
    "4sizeEv" => size(p: Ptr) -> u32;
    "4typeEv" => kind(p: Ptr) -> u32;
    "5emptyEv" => empty(p: Ptr) -> bool;
    "5asIntEv" => as_int(p: Ptr) -> i32;
    "6asBoolEv" => as_bool(p: Ptr) -> bool;
    "6asUIntEv" => as_uint(p: Ptr) -> u32;
    "7asFloatEv" => as_float(p: Ptr) -> f32;
    "7asInt64Ev" => as_long(p: Ptr) -> i64;
    "8asDoubleEv" => as_double(p: Ptr) -> f64;
    "8asUInt64Ev" => as_ulong(p: Ptr) -> u64;
    "8asStringB5cxx11Ev" => render(out: Ptr, p: Ptr) -> Ptr;
    "5isIntEv" => is_int(p: Ptr) -> bool;
    "6isBoolEv" => is_bool(p: Ptr) -> bool;
    "6isNullEv" => is_null(p: Ptr) -> bool;
    "6isUIntEv" => is_uint(p: Ptr) -> bool;
    "7isArrayEv" => is_array(p: Ptr) -> bool;
    "7isInt64Ev" => is_long(p: Ptr) -> bool;
    "8isDoubleEv" => is_double(p: Ptr) -> bool;
    "8isObjectEv" => is_object(p: Ptr) -> bool;
    "8isStringEv" => is_string(p: Ptr) -> bool;
    "8isUInt64Ev" => is_ulong(p: Ptr) -> bool;
    "9isNumericEv" => is_numeric(p: Ptr) -> bool;
    "10isIntegralEv" => is_integral(p: Ptr) -> bool;
    "15isConvertibleToENS_9ValueTypeE" => convertible(p: Ptr, kind: u32) -> bool;
    "eqERKS0_" => equal(p: Ptr, q: Ptr) -> bool;
    "neERKS0_" => unequal(p: Ptr, q: Ptr) -> bool;
    "ixEj" => at_unsigned(p: Ptr, i: u32) -> Ptr;
    "ixERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE" => lookup_text(p: Ptr, key: Ptr) -> Ptr;
    "8isMemberEPKc" => exists_c(p: Ptr, key: Ptr) -> bool;
    "8isMemberERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE" => exists_text(p: Ptr, key: Ptr) -> bool;
    "3getEPKcRKS0_" => get_c(out: Ptr, p: Ptr, key: Ptr, fallback: Ptr);
    "3getERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEERKS0_" => get_text(out: Ptr, p: Ptr, key: Ptr, fallback: Ptr);
    "14getMemberNamesB5cxx11Ev" => names(out: Ptr, p: Ptr);
);

#[unsafe(export_name = "_ZN4Json5ValueixEj")]
unsafe extern "C" fn subscript(p: Ptr, index: u32) -> Ptr {
    unsafe { api::index(p, index as i32) }
}
#[unsafe(export_name = "_ZN4Json5Value6resizeEj")]
unsafe extern "C" fn resize(p: Ptr, size: u32) {
    unsafe { api::script_resize(p, size.into()) }
}
#[unsafe(export_name = "_ZNK4Json5Value12isValidIndexEj")]
unsafe extern "C" fn valid(p: Ptr, index: u32) -> bool {
    unsafe { api::script_valid(p, index.into()) }
}
