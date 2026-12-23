//! Entry points used by the game, including compiled script callbacks.
//! Copy the right hand side before mutating a cell. Both operands may
//! refer into the same object, as in root = root["data"].
use super::*;
use crate::{
    NULL, Ptr, text,
    view::{owners, vector::Ops},
};
use std::{ffi::CStr, ptr};

pub(super) unsafe fn c_string<'a>(s: Ptr) -> &'a [u8] {
    if s.is_null() {
        &[]
    } else {
        unsafe { CStr::from_ptr(s.cast()).to_bytes() }
    }
}

pub(super) unsafe fn string(out: Ptr, bytes: &[u8]) -> Ptr {
    unsafe {
        text::from_bytes(out, bytes.as_ptr().cast_mut(), bytes.len() as u64);
    }
    out
}

// AngelScript locals sit on a stack of four-byte words. A native Value
// needs eight-byte alignment, and the compiler can introduce an odd word
// before a temporary, even in an otherwise aligned call frame. Keep the
// inline layout for native storage, children and aligned VM slots. A
// misaligned slot owns an aligned allocation for its entire lifetime.
// These non-POD values are always constructed/copied/destroyed via the API.
unsafe fn construct(p: Ptr, value: Value) {
    let slot = p.cast::<Value>();
    if slot.is_aligned() {
        unsafe { slot.write(value) };
    } else {
        unsafe {
            p.cast::<*mut Value>()
                .write_unaligned(Box::into_raw(Box::new(value)))
        };
    }
}
unsafe fn storage(p: Ptr) -> *mut Value {
    let slot = p.cast::<Value>();
    if slot.is_aligned() {
        slot
    } else {
        unsafe { p.cast::<*mut Value>().read_unaligned() }
    }
}
pub(super) unsafe fn val<'a>(p: Ptr) -> &'a Value {
    unsafe { &*storage(p) }
}
pub(super) unsafe fn cell<'a>(p: Ptr) -> &'a mut Value {
    unsafe { &mut *storage(p) }
}
/// Take an owned snapshot of a constructed JSONValue argument before calling
/// into another VM. No borrow of the script's stack survives that call.
pub(crate) unsafe fn clone_slot(p: Ptr) -> Value {
    unsafe { val(p).clone() }
}
/// Replace an initialized JSONValue output parameter in either VM layout.
pub(crate) unsafe fn replace_slot(p: Ptr, value: Value) {
    unsafe { *cell(p) = value }
}

#[cfg(test)]
#[test]
fn script_arguments_can_begin_on_either_four_byte_word() {
    for at in [0, 4] {
        let mut words = [0u64; 4];
        unsafe {
            let p = words.as_mut_ptr().cast::<u8>().add(at);
            initialize(p);
            replace_slot(p, Value::array());
            let mut snapshot = clone_slot(p);
            snapshot.push(Value::integer(7));
            assert_eq!(val(p).size(), 0);
            replace_slot(p, snapshot);
            assert_eq!(clone_slot(p).size(), 1);
            destroy(p);
        }
    }
}
fn pointer(v: &Value) -> Ptr {
    ptr::from_ref(v).cast_mut().cast()
}

macro_rules! init {
    ($name:ident,$mangled:literal,$n:ident:$ty:ty,$data:expr) => {
        #[unsafe(export_name=$mangled)]
        pub(crate) unsafe extern "C" fn $name(p: Ptr, $n: $ty) {
            unsafe {
                construct(p, Value::new($data));
            }
        }
    };
}
init!(new_kind,"_ZN4Json5ValueC1ENS_9ValueTypeE",k:u32,Data::for_kind(k));
init!(from_int,"_ZN4Json5ValueC1Ei",n:i32,Int(n as i64));
init!(from_uint,"_ZN4Json5ValueC1Ej",n:u32,UInt(n as u64));
init!(from_long,"_ZN4Json5ValueC1Ex",n:i64,Int(n));
init!(from_ulong,"_ZN4Json5ValueC1Ey",n:u64,UInt(n));
init!(from_double,"_ZN4Json5ValueC1Ed",n:f64,Real(n));
init!(from_bool,"_ZN4Json5ValueC1Eb",n:bool,Bool(n));
init!(from_c,"_ZN4Json5ValueC1EPKc",n:Ptr,Data::string(c_string(n).to_vec()));
init!(from_text,"_ZN4Json5ValueC1ERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE",n:Ptr,Data::string(text::bytes(n).to_vec()));

pub(crate) unsafe extern "C" fn initialize(p: Ptr) {
    unsafe {
        new_kind(p, 0);
    }
}

#[unsafe(export_name = "_ZN4Json5ValueC1ERKS0_")]
pub(crate) unsafe extern "C" fn copy(p: Ptr, src: Ptr) {
    unsafe {
        construct(p, val(src).clone());
    }
}
#[unsafe(export_name = "_ZN4Json5ValueD1Ev")]
pub(crate) unsafe extern "C" fn destroy(p: Ptr) {
    unsafe {
        let value = storage(p);
        if p.cast::<Value>().is_aligned() {
            ptr::drop_in_place(value);
        } else {
            drop(Box::from_raw(value));
        }
    }
}
pub(crate) unsafe extern "C" fn assign(p: Ptr, src: Ptr) -> Ptr {
    unsafe {
        let rhs = val(src).clone();
        *cell(p) = rhs;
    }
    p
}

macro_rules! query {
    ($name:ident,$mangled:literal,$ty:ty,|$v:ident|$expr:expr) => {
        #[unsafe(export_name=$mangled)]
        pub(crate) unsafe extern "C" fn $name(p: Ptr) -> $ty {
            let $v = unsafe { val(p) };
            $expr
        }
    };
}
query!(kind, "_ZNK4Json5Value4typeEv", u32, |v| v.data.kind());
query!(size, "_ZNK4Json5Value4sizeEv", u32, |v| v.size());
query!(empty, "_ZNK4Json5Value5emptyEv", bool, |v| matches!(
    v.data,
    Null | Array(_) | Object(_)
) && v.size()
    == 0);
query!(is_null, "_ZNK4Json5Value6isNullEv", bool, |v| matches!(
    v.data, Null
));
query!(is_bool, "_ZNK4Json5Value6isBoolEv", bool, |v| matches!(
    v.data,
    Bool(_)
));
query!(is_string, "_ZNK4Json5Value8isStringEv", bool, |v| matches!(
    v.data,
    Text(_)
));
query!(is_array, "_ZNK4Json5Value7isArrayEv", bool, |v| matches!(
    v.data,
    Array(_)
));
query!(is_object, "_ZNK4Json5Value8isObjectEv", bool, |v| matches!(
    v.data,
    Object(_)
));
query!(is_int, "_ZNK4Json5Value5isIntEv", bool, |v| v.data.i32());
query!(is_uint, "_ZNK4Json5Value6isUIntEv", bool, |v| v.data.u32());
query!(is_long, "_ZNK4Json5Value7isInt64Ev", bool, |v| v.data.i64());
query!(is_ulong, "_ZNK4Json5Value8isUInt64Ev", bool, |v| v
    .data
    .u64());
query!(is_integral, "_ZNK4Json5Value10isIntegralEv", bool, |v| v
    .data
    .i64()
    || v.data.u64());
query!(is_double, "_ZNK4Json5Value8isDoubleEv", bool, |v| v
    .data
    .numeric());
query!(is_numeric, "_ZNK4Json5Value9isNumericEv", bool, |v| v
    .data
    .numeric());
query!(as_bool, "_ZNK4Json5Value6asBoolEv", bool, |v| v
    .data
    .double()
    != 0.0);
query!(as_int, "_ZNK4Json5Value5asIntEv", i32, |v| v.data.signed()
    as i32);
query!(
    as_uint,
    "_ZNK4Json5Value6asUIntEv",
    u32,
    |v| v.data.unsigned() as u32
);
query!(as_long, "_ZNK4Json5Value7asInt64Ev", i64, |v| v
    .data
    .signed());
query!(as_ulong, "_ZNK4Json5Value8asUInt64Ev", u64, |v| v
    .data
    .unsigned());
query!(as_float, "_ZNK4Json5Value7asFloatEv", f32, |v| v
    .data
    .float());
query!(as_double, "_ZNK4Json5Value8asDoubleEv", f64, |v| v
    .data
    .double());
query!(
    as_c,
    "_ZNK4Json5Value9asCStringEv",
    Ptr,
    |v| match &v.data {
        Text(Some(b)) => b.0.as_ptr().cast_mut(),
        _ => NULL,
    }
);

pub(crate) unsafe extern "C" fn convertible(p: Ptr, k: u32) -> bool {
    unsafe { val(p).data.convertible(k) }
}
unsafe extern "C" fn valid(p: Ptr, index: u32) -> bool {
    unsafe { index < val(p).size() }
}
pub(crate) unsafe extern "C" fn render(out: Ptr, p: Ptr) -> Ptr {
    unsafe { string(out, &val(p).data.string_value()) }
}
pub(crate) unsafe extern "C" fn as_text(out: Ptr, p: Ptr) {
    unsafe {
        render(out, p);
    }
}
pub(crate) unsafe extern "C" fn equal(p: Ptr, q: Ptr) -> bool {
    unsafe { val(p) == val(q) }
}
pub(crate) unsafe extern "C" fn unequal(p: Ptr, q: Ptr) -> bool {
    unsafe { val(p) != val(q) }
}

pub(crate) unsafe extern "C" fn clear(p: Ptr) {
    unsafe {
        match &mut cell(p).data {
            Array(a) => a.clear(),
            Object(o) => o.clear(),
            _ => {}
        }
    }
}
// The script API permits 64-bit indices. A value outside the engine
// array domain must never wrap to a small, valid size.
pub(crate) unsafe extern "C" fn script_resize(p: Ptr, n: u64) {
    if let Ok(n) = u32::try_from(n) {
        unsafe { resize(p, n) }
    }
}
pub(crate) unsafe extern "C" fn script_valid(p: Ptr, i: u64) -> bool {
    u32::try_from(i).is_ok_and(|n| unsafe { valid(p, n) })
}

unsafe extern "C" fn resize(p: Ptr, n: u32) {
    unsafe {
        cell(p).resize(n);
    }
}
pub(crate) unsafe extern "C" fn append(p: Ptr, other: Ptr) -> Ptr {
    unsafe {
        let value = val(other).clone();
        let root = cell(p);
        let slot = root.index(root.size());
        *slot = value;
        ptr::from_mut(slot).cast()
    }
}

pub(crate) unsafe extern "C" fn index(p: Ptr, i: i32) -> Ptr {
    unsafe { ptr::from_mut(cell(p).index(i as u32)).cast() }
}
pub(crate) unsafe extern "C" fn at_unsigned(p: Ptr, i: u32) -> Ptr {
    unsafe { pointer(val(p).at(i).unwrap_or(&MISSING)) }
}
pub(crate) unsafe extern "C" fn at(p: Ptr, i: i32) -> Ptr {
    unsafe { at_unsigned(p, i as u32) }
}

macro_rules! member {
    ($bytes:path, $mut:ident,$mut_symbol:literal, $read:ident,$read_symbol:literal,
    $exists:ident,$exists_symbol:literal, $get:ident,$get_symbol:literal) => {
        #[unsafe(export_name=$mut_symbol)]
        unsafe extern "C" fn $mut(p: Ptr, key: Ptr) -> Ptr {
            unsafe { ptr::from_mut(cell(p).member($bytes(key))).cast() }
        }
        #[unsafe(export_name=$read_symbol)]
        unsafe extern "C" fn $read(p: Ptr, key: Ptr) -> Ptr {
            unsafe { pointer(val(p).lookup($bytes(key)).unwrap_or(&MISSING)) }
        }
        #[unsafe(export_name=$exists_symbol)]
        unsafe extern "C" fn $exists(p: Ptr, key: Ptr) -> bool {
            unsafe { val(p).lookup($bytes(key)).is_some() }
        }
        #[unsafe(export_name=$get_symbol)]
        pub(crate) unsafe extern "C" fn $get(dst: Ptr, p: Ptr, key: Ptr, fallback: Ptr) {
            unsafe {
                construct(
                    dst,
                    val(p)
                        .lookup($bytes(key))
                        .unwrap_or_else(|| val(fallback))
                        .clone(),
                );
            }
        }
    };
}
member!(
    c_string,
    member_c,
    "_ZN4Json5ValueixEPKc",
    lookup_c,
    "_ZNK4Json5ValueixEPKc",
    exists_c,
    "_ZNK4Json5Value8isMemberEPKc",
    get_c,
    "_ZNK4Json5Value3getEPKcRKS0_"
);
member!(
    text::bytes,
    member_text,
    "_ZN4Json5ValueixERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE",
    lookup_text,
    "_ZNK4Json5ValueixERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE",
    exists_text,
    "_ZNK4Json5Value8isMemberERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE",
    get_text,
    "_ZNK4Json5Value3getERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEERKS0_"
);

pub(crate) unsafe extern "C" fn remove_c(dst: Ptr, p: Ptr, key: Ptr) {
    unsafe {
        construct(dst, cell(p).remove_key(c_string(key)).unwrap_or_default());
    }
}
unsafe fn extracted(out: Ptr, entry: Option<Value>) -> bool {
    if let Some(value) = entry {
        if !out.is_null() {
            unsafe {
                *cell(out) = value;
            }
        }
        true
    } else {
        false
    }
}
pub(crate) unsafe extern "C" fn remove_index(p: Ptr, i: u32, out: Ptr) -> bool {
    unsafe { extracted(out, cell(p).remove(i)) }
}
pub(crate) unsafe extern "C" fn remove_text(p: Ptr, key: Ptr, out: Ptr) -> bool {
    unsafe { extracted(out, cell(p).remove_key(text::bytes(key))) }
}

pub(crate) unsafe extern "C" fn names(dst: Ptr, p: Ptr) {
    let strings = Ops::owned(32, text::empty, text::destroy, text::copy, text::move_to);
    unsafe {
        owners::vector(dst);
        if let Object(o) = &val(p).data {
            strings.reserve(dst, o.len() as u64);
            for name in o.keys() {
                strings.construct(dst, |s| {
                    string(s, name);
                });
            }
        }
    }
}

// The old iterators fit in two words. Keep a cursor to the separately
// allocated child and locate the next live key when stepping. Insertions
// may rebalance the tree without invalidating unrelated cursors.
#[derive(Clone, Copy)]
#[repr(C)]
struct Cursor {
    owner: Ptr,
    entry: Ptr,
}
const _: () = assert!(size_of::<Cursor>() == 16);

fn first<K>(m: &Children<K>) -> Ptr {
    m.values().next().map_or(NULL, |b| pointer(&b.value))
}
unsafe fn successor<K: Ord>(m: &Children<K>, ptr: Ptr) -> Ptr {
    use std::ops::Bound::*;
    if ptr.is_null() {
        return NULL;
    }
    let key = unsafe { &(*ptr.cast::<Child<K>>()).key };
    m.range((Excluded(key), Unbounded))
        .next()
        .map_or(NULL, |(_, b)| pointer(&b.value))
}
pub(crate) unsafe extern "C" fn begin(out: Ptr, owner: Ptr) {
    unsafe {
        let entry = match &val(owner).data {
            Array(a) => first(a),
            Object(o) => first(o),
            _ => NULL,
        };
        out.cast::<Cursor>().write(Cursor { owner, entry });
    }
}
pub(crate) unsafe extern "C" fn end(out: Ptr, owner: Ptr) {
    unsafe {
        out.cast::<Cursor>().write(Cursor { owner, entry: NULL });
    }
}
pub(crate) unsafe extern "C" fn deref(p: Ptr) -> Ptr {
    unsafe { (*p.cast::<Cursor>()).entry }
}
pub(crate) unsafe extern "C" fn different(p: Ptr, q: Ptr) -> bool {
    unsafe { deref(p) != deref(q) }
}
pub(crate) unsafe extern "C" fn advance(p: Ptr) -> Ptr {
    unsafe {
        let c = &mut *p.cast::<Cursor>();
        c.entry = match &val(c.owner).data {
            Array(a) => successor(a, c.entry),
            Object(o) => successor(o, c.entry),
            _ => NULL,
        };
        p
    }
}

#[test]
fn script_values_survive_copy_and_assignment_on_odd_stack_words() {
    // The same script can put the source and destination at either word
    // parity. Child references and a wrapper's root share these entry points.
    for (a, b) in [(0, 4), (4, 0), (4, 4), (0, 0)] {
        let mut words = [0_u64; 8];
        unsafe {
            let raw = words.as_mut_ptr().cast::<u8>();
            let src = raw.add(a);
            let dst = raw.add(32 + b);
            initialize(src);
            reader::decode(br#"{"items":[3]}"#, cell(src), false).unwrap();
            copy(dst, src);
            let member = member_c(src, c"items".as_ptr().cast_mut().cast());
            assign(src, member);
            assert_eq!(as_int(at(src, 0)), 3);
            assert!(is_object(dst));
            assign(dst, src);
            destroy(src);
            assert_eq!(as_int(at(dst, 0)), 3);
            destroy(dst);
        }
    }
}
