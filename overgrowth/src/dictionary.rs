//! AngelScript dictionary values, literal lists, reference ownership and
//! ordered traversal. Adapted from the AngelScript scriptdictionary add-on,
//! Copyright (c) 2003-2021 Andreas Jonsson. SPDX-License-Identifier: Zlib
//!
//! Each allocation has a pointer-sized tail owned by Rust. The native class
//! prefix stays intact for the VM calling convention and garbage collector.
//! Boxes keep references returned by opIndex stable as the tree splits.
use crate::host_abi::{Handle, Text};
use std::{
    collections::BTreeMap,
    mem::MaybeUninit,
    ops::Bound::{Excluded, Unbounded},
    ptr,
};

const OBJECT: i32 = 0x1c00_0000;
const HANDLE: i32 = 0x4000_0000;
const CONST: i32 = 0x2000_0000;
const INT: i32 = 5;
const DOUBLE: i32 = 11;
const BOOL: i32 = 1;
#[repr(C)]
pub(crate) struct Dictionary {
    _vptr: MaybeUninit<usize>,
    engine: Handle,
    _native: [MaybeUninit<u8>; 64],
    rows: *mut Rows,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub(crate) struct Value {
    data: u64,
    pub(crate) id: i32,
}
struct Row {
    key: MaybeUninit<Text>,
    value: Value,
}
type Rows = BTreeMap<Vec<u8>, Box<Row>>;
#[repr(C)]
#[derive(Copy, Clone)]
struct Cursor {
    row: *const Row,
    parent: *const Dictionary,
}

unsafe extern "C" {
    fn lich_dict_key_destroy(p: *mut Text);
    fn lich_dict_error();
    fn lich_dict_enum(engine: Handle, obj: Handle);
    pub(crate) fn lich_dict_create(engine: Handle, id: i32) -> Handle;
    pub(crate) fn lich_dict_release(engine: Handle, obj: Handle, id: i32);
    pub(crate) fn lich_dict_retain(engine: Handle, obj: Handle, id: i32);
    fn lich_dict_copy(engine: Handle, obj: Handle, id: i32) -> Handle;
    fn lich_dict_assign(engine: Handle, out: Handle, obj: Handle, id: i32);
    fn lich_dict_cast(engine: Handle, obj: Handle, id: i32, to: i32, out: Handle);
    fn lich_dict_width(engine: Handle, id: i32) -> i32;
    fn lich_dict_keys(engine: Handle, len: u32) -> Handle;
    fn lich_dict_key(array: Handle, index: u32) -> *mut Text;
}
fn size(id: i32) -> usize {
    match id {
        0 => 0,
        1 | 2 | 6 => 1,
        3 | 7 => 2,
        4 | 8 | 10 => 4,
        5 | 9 | 11 => 8,
        _ => 4,
    }
}
impl Value {
    pub(crate) fn storage(&mut self) -> Handle {
        if self.owned() {
            self.data as Handle
        } else {
            ptr::from_mut(&mut self.data).cast()
        }
    }
    pub(crate) fn init(&mut self, engine: Handle, id: i32, make: impl FnOnce() -> Handle) -> bool {
        self.release(engine);
        self.id = id;
        if self.owned() {
            self.data = make() as u64;
            if self.data == 0 {
                self.id = 0;
                return false;
            }
        }
        true
    }
    fn owned(&self) -> bool {
        self.id & OBJECT != 0 && self.id & HANDLE == 0
    }
    pub(crate) fn address(&self) -> Handle {
        if self.owned() {
            self.data as Handle
        } else {
            ptr::from_ref(&self.data).cast_mut().cast()
        }
    }
    fn release(&mut self, e: Handle) {
        let old = std::mem::take(self);
        if old.id & OBJECT != 0 && old.data != 0 {
            unsafe { lich_dict_release(e, old.data as Handle, old.id) }
        }
    }
    fn set(&mut self, e: Handle, from: Handle, id: i32) {
        // Take a new reference before dropping an old alias of the value.
        let mut data = 0u64;
        if id & HANDLE != 0 {
            let obj = unsafe { from.cast::<Handle>().read_unaligned() };
            if !obj.is_null() {
                unsafe { lich_dict_retain(e, obj, id) }
            }
            data = obj as u64;
        } else if id & OBJECT != 0 {
            if !from.is_null() {
                data = unsafe { lich_dict_copy(e, from, id) } as u64;
            }
        } else if id != 0 {
            unsafe {
                ptr::copy_nonoverlapping(
                    from.cast::<u8>(),
                    ptr::from_mut(&mut data).cast(),
                    size(id),
                )
            }
        }
        self.release(e);
        *self = Self { data, id };
    }
    fn get(&self, e: Handle, out: Handle, want: i32) -> bool {
        if want & HANDLE != 0 {
            if self.id & OBJECT == 0 || (self.id & CONST != 0 && want & CONST == 0) {
                return false;
            }
            unsafe { lich_dict_cast(e, self.data as Handle, self.id, want, out) }
            return true;
        }
        if want & OBJECT != 0 {
            if self.id & !(HANDLE | CONST) != want || self.data == 0 {
                return false;
            }
            unsafe { lich_dict_assign(e, out, self.data as Handle, want) }
            return true;
        }
        if self.id == want {
            if want != 0 {
                unsafe {
                    ptr::copy(
                        ptr::from_ref(&self.data).cast::<u8>(),
                        out.cast(),
                        size(want),
                    )
                }
            }
            return true;
        }
        let int = match self.id {
            INT => self.data as i64,
            DOUBLE => truncate(f64::from_bits(self.data)),
            BOOL => i64::from(self.data as u8 != 0),
            id if id > DOUBLE && id & OBJECT == 0 => i64::from(self.data as i32),
            _ => 0,
        };
        match want {
            DOUBLE => {
                unsafe { out.cast::<f64>().write_unaligned(int as f64) }
                true
            }
            INT => {
                unsafe { out.cast::<i64>().write_unaligned(int) }
                true
            }
            // The add-on writes these two conversions but reports false.
            BOOL => {
                let value = if self.id & HANDLE != 0 {
                    self.data != 0
                } else {
                    self.id & OBJECT != 0 || self.data != 0
                };
                unsafe { out.cast::<bool>().write_unaligned(value) }
                false
            }
            n if n > DOUBLE && self.id & OBJECT == 0 => {
                unsafe { out.cast::<i32>().write_unaligned(int as i32) }
                false
            }
            _ => false,
        }
    }
}
fn truncate(n: f64) -> i64 {
    // Match the reference's signed scalar conversion for NaN/overflow.
    if n.is_nan() || n >= 9223372036854775808.0 {
        i64::MIN
    } else {
        n as i64
    }
}
impl Row {
    fn new(bytes: &[u8]) -> Box<Row> {
        let mut row = Box::new(Row {
            key: MaybeUninit::uninit(),
            value: Value::default(),
        });
        unsafe {
            Text::create(row.key.as_mut_ptr(), bytes);
        }
        row
    }
    fn key(&self) -> &Text {
        unsafe { self.key.assume_init_ref() }
    }
}
impl Drop for Row {
    fn drop(&mut self) {
        unsafe { lich_dict_key_destroy(self.key.as_mut_ptr()) }
    }
}
impl Dictionary {
    pub(crate) fn entries(&mut self) -> Vec<(Vec<u8>, *mut Value)> {
        unsafe { &mut *self.rows }
            .iter_mut()
            .map(|(k, r)| (k.clone(), ptr::from_mut(&mut r.value)))
            .collect()
    }
    pub(crate) fn blank(&mut self, key: &[u8]) -> *mut Value {
        self.insert(key)
    }
    fn data(&self) -> &Rows {
        unsafe { &*self.rows }
    }
    fn insert(&mut self, key: &[u8]) -> &mut Value {
        let rows = unsafe { &mut *self.rows };
        let row = rows.entry(key.to_owned()).or_insert_with(|| Row::new(key));
        &mut row.value
    }
    fn set(&mut self, key: &[u8], src: Handle, id: i32) {
        let e = self.engine;
        self.insert(key).set(e, src, id);
    }
    fn get(&self, key: &[u8], dst: Handle, id: i32) -> bool {
        self.data()
            .get(key)
            .is_some_and(|r| r.value.get(self.engine, dst, id))
    }
    pub(crate) fn clear(&mut self) {
        let rows = std::mem::take(unsafe { &mut *self.rows });
        for mut row in rows.into_values() {
            row.value.release(self.engine);
        }
    }
    fn iter(&self, pair: Option<&Row>) -> Cursor {
        Cursor {
            row: pair.map_or(ptr::null(), ptr::from_ref),
            parent: self,
        }
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_dictionary_new(p: *mut Dictionary) {
    unsafe { ptr::addr_of_mut!((*p).rows).write(Box::into_raw(Box::<Rows>::default())) }
}
#[unsafe(no_mangle)]
extern "C" fn lich_dictionary_drop(d: &mut Dictionary) {
    d.clear();
    drop(unsafe { Box::from_raw(d.rows) });
}
fn int_literal(word: u64, id: i32) -> i64 {
    match id {
        2 => i64::from(word as i8),
        3 => i64::from(word as i16),
        4 => i64::from(word as i32),
        6 => i64::from(word as u8),
        7 => i64::from(word as u16),
        8 => i64::from(word as u32),
        _ => word as i64,
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn lich_dictionary_list(d: &mut Dictionary, mut buffer: *const u8) {
    // A compiled AngelScript list pattern. Each key starts on a 4-byte
    // boundary even when the string and the next value require 8 bytes.
    unsafe {
        let count = buffer.cast::<u32>().read_unaligned();
        buffer = buffer.add(4);
        for _ in 0..count {
            buffer = buffer.add(buffer.align_offset(4));
            let text = buffer.cast::<*const u8>().read_unaligned();
            let len = buffer.add(8).cast::<usize>().read_unaligned();
            let key = std::slice::from_raw_parts(text, len);
            buffer = buffer.add(size_of::<Text>());
            let id = buffer.cast::<i32>().read_unaligned();
            buffer = buffer.add(4);
            let span = if id & OBJECT != 0 {
                lich_dict_width(d.engine, id)
            } else if id == 0 {
                8
            } else {
                size(id) as i32
            };
            let mut data = buffer.cast_mut().cast();
            if span < 0 && id & HANDLE == 0 {
                data = buffer.cast::<Handle>().read_unaligned();
            }
            match id {
                2..=9 => {
                    let mut raw = 0u64;
                    ptr::copy_nonoverlapping(buffer, ptr::from_mut(&mut raw).cast(), size(id));
                    let mut number = int_literal(raw, id);
                    d.set(key, ptr::from_mut(&mut number).cast(), INT);
                }
                10 => {
                    let mut n = f64::from(buffer.cast::<f32>().read_unaligned());
                    d.set(key, ptr::from_mut(&mut n).cast(), DOUBLE);
                }
                _ => d.set(key, data, id),
            }
            buffer = buffer.add(span.unsigned_abs() as usize);
        }
    }
}

#[unsafe(export_name = "_ZN16CScriptDictValue9FreeValueEP15asIScriptEngine")]
extern "C" fn release(v: &mut Value, e: Handle) {
    v.release(e)
}
#[unsafe(export_name = "_ZN16CScriptDictValue3SetEP15asIScriptEnginePvi")]
extern "C" fn set_value(v: &mut Value, e: Handle, src: Handle, id: i32) {
    v.set(e, src, id)
}
#[unsafe(export_name = "_ZN16CScriptDictValue3SetEP15asIScriptEngineRS_")]
extern "C" fn copy_value(v: *mut Value, e: Handle, src: *const Value) {
    if v.cast_const() != src {
        let old = unsafe { *src };
        unsafe { (*v).set(e, old.address(), old.id) }
    }
}
#[unsafe(export_name = "_ZNK16CScriptDictValue3GetEP15asIScriptEnginePvi")]
extern "C" fn get_value(v: &Value, e: Handle, out: Handle, id: i32) -> bool {
    v.get(e, out, id)
}
#[unsafe(export_name = "_ZNK16CScriptDictValue9GetTypeIdEv")]
extern "C" fn value_id(v: &Value) -> i32 {
    v.id
}
#[unsafe(export_name = "_ZNK16CScriptDictValue17GetAddressOfValueEv")]
extern "C" fn address(v: &Value) -> Handle {
    v.address()
}

#[unsafe(export_name = "_ZN17CScriptDictionary14EnumReferencesEP15asIScriptEngine")]
extern "C" fn enumerate(d: &Dictionary, e: Handle) {
    for row in d.data().values() {
        if row.value.id & OBJECT != 0 {
            unsafe { lich_dict_enum(e, row.value.data as Handle) }
        }
    }
}
#[unsafe(export_name = "_ZN17CScriptDictionary20ReleaseAllReferencesEP15asIScriptEngine")]
extern "C" fn release_all(d: &mut Dictionary, _e: Handle) {
    d.clear()
}
#[unsafe(export_name = "_ZN17CScriptDictionaryaSERKS_")]
extern "C" fn assign(d: *mut Dictionary, from: *const Dictionary) -> *mut Dictionary {
    if d.cast_const() != from {
        unsafe {
            (*d).clear();
            for (key, src) in (*from).data() {
                (*d).set(key, src.value.address(), src.value.id)
            }
        }
    }
    d
}
#[unsafe(export_name = "_ZN17CScriptDictionaryixERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE")]
extern "C" fn index(d: &mut Dictionary, k: &Text) -> *mut Value {
    d.insert(k.bytes())
}
#[unsafe(export_name = "_ZNK17CScriptDictionaryixERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE")]
extern "C" fn lookup(d: &Dictionary, k: &Text) -> *const Value {
    if let Some(row) = d.data().get(k.bytes()) {
        return &row.value;
    }
    unsafe { lich_dict_error() }
    ptr::null()
}
#[unsafe(export_name = "_ZN17CScriptDictionary3SetERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEPvi")]
extern "C" fn set(d: &mut Dictionary, k: &Text, src: Handle, id: i32) {
    d.set(k.bytes(), src, id)
}
#[unsafe(export_name = "_ZNK17CScriptDictionary3GetERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEPvi")]
extern "C" fn get(d: &Dictionary, k: &Text, out: Handle, id: i32) -> bool {
    d.get(k.bytes(), out, id)
}
#[unsafe(export_name = "_ZNK17CScriptDictionary9GetTypeIdERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE")]
extern "C" fn type_id(d: &Dictionary, k: &Text) -> i32 {
    d.data().get(k.bytes()).map_or(-1, |r| r.value.id)
}
#[unsafe(export_name = "_ZNK17CScriptDictionary6ExistsERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE")]
extern "C" fn exists(d: &Dictionary, k: &Text) -> bool {
    d.data().contains_key(k.bytes())
}
#[unsafe(export_name = "_ZNK17CScriptDictionary7IsEmptyEv")]
extern "C" fn empty(d: &Dictionary) -> bool {
    d.data().is_empty()
}
#[unsafe(export_name = "_ZNK17CScriptDictionary7GetSizeEv")]
extern "C" fn len(d: &Dictionary) -> u32 {
    d.data().len() as u32
}
#[unsafe(export_name = "_ZN17CScriptDictionary6DeleteERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE")]
extern "C" fn delete(d: &mut Dictionary, k: &Text) -> bool {
    if let Some(mut row) = unsafe { &mut *d.rows }.remove(k.bytes()) {
        row.value.release(d.engine);
        true
    } else {
        false
    }
}
#[unsafe(export_name = "_ZN17CScriptDictionary9DeleteAllEv")]
extern "C" fn delete_all(d: &mut Dictionary) {
    d.clear()
}
#[unsafe(export_name = "_ZNK17CScriptDictionary7GetKeysEv")]
extern "C" fn keys(d: &Dictionary) -> Handle {
    let keys = unsafe { lich_dict_keys(d.engine, len(d)) };
    for (i, k) in d.data().keys().enumerate() {
        unsafe {
            (*lich_dict_key(keys, i as u32)).set(k);
        }
    }
    keys
}
#[unsafe(export_name = "_ZNK17CScriptDictionary5beginEv")]
extern "C" fn begin(d: &Dictionary) -> Cursor {
    d.iter(d.data().values().next().map(AsRef::as_ref))
}
#[unsafe(export_name = "_ZNK17CScriptDictionary3endEv")]
extern "C" fn end(d: &Dictionary) -> Cursor {
    d.iter(None)
}
#[unsafe(export_name = "_ZNK17CScriptDictionary4findERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE")]
extern "C" fn find(d: &Dictionary, k: &Text) -> Cursor {
    d.iter(d.data().get(k.bytes()).map(AsRef::as_ref))
}

impl Cursor {
    fn value(&self) -> &Value {
        unsafe { &(*self.row).value }
    }
    fn get(&self, out: Handle, id: i32) -> bool {
        self.value().get(unsafe { (*self.parent).engine }, out, id)
    }
}
#[unsafe(export_name = "_ZN17CScriptDictionary9CIteratorppEv")]
extern "C" fn next(c: &mut Cursor) {
    if c.row.is_null() {
        return;
    }
    let d = unsafe { &*c.parent };
    let now = unsafe { &*c.row }.key().bytes();
    let after = d.data().range::<[u8], _>((Excluded(now), Unbounded)).next();
    *c = d.iter(after.map(|(_, v)| v.as_ref()))
}
#[unsafe(export_name = "_ZN17CScriptDictionary9CIteratorppEi")]
extern "C" fn postfix(c: &mut Cursor, _n: i32) {
    next(c)
}
#[unsafe(export_name = "_ZN17CScriptDictionary9CIteratordeEv")]
extern "C" fn dereference(c: *mut Cursor) -> *mut Cursor {
    c
}
#[unsafe(export_name = "_ZNK17CScriptDictionary9CIteratoreqERKS0_")]
extern "C" fn equal(a: &Cursor, b: &Cursor) -> bool {
    a.row == b.row
}
#[unsafe(export_name = "_ZNK17CScriptDictionary9CIteratorneERKS0_")]
extern "C" fn different(a: &Cursor, b: &Cursor) -> bool {
    !equal(a, b)
}
#[unsafe(export_name = "_ZNK17CScriptDictionary9CIterator6GetKeyB5cxx11Ev")]
extern "C" fn key(c: &Cursor) -> *const Text {
    unsafe { &*c.row }.key()
}
#[unsafe(export_name = "_ZNK17CScriptDictionary9CIterator9GetTypeIdEv")]
extern "C" fn iter_id(c: &Cursor) -> i32 {
    c.value().id
}
#[unsafe(export_name = "_ZNK17CScriptDictionary9CIterator17GetAddressOfValueEv")]
extern "C" fn iter_ref(c: &Cursor) -> Handle {
    c.value().address()
}
#[unsafe(export_name = "_ZNK17CScriptDictionary9CIterator8GetValueEPvi")]
extern "C" fn iter_get(c: &Cursor, out: Handle, id: i32) -> bool {
    c.get(out, id)
}

#[unsafe(export_name = "_ZN16CScriptDictValue3SetEP15asIScriptEngineRKl")]
extern "C" fn set_int(v: &mut Value, e: Handle, src: Handle) {
    v.set(e, src, INT)
}
#[unsafe(export_name = "_ZNK16CScriptDictValue3GetEP15asIScriptEngineRl")]
extern "C" fn get_int(v: &Value, e: Handle, dst: Handle) -> bool {
    v.get(e, dst, INT)
}
#[unsafe(export_name = "_ZN17CScriptDictionary3SetERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEERKl")]
extern "C" fn put_int(d: &mut Dictionary, k: &Text, src: Handle) {
    d.set(k.bytes(), src, INT)
}
#[unsafe(export_name = "_ZNK17CScriptDictionary3GetERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEERl")]
extern "C" fn read_int(d: &Dictionary, k: &Text, dst: Handle) -> bool {
    d.get(k.bytes(), dst, INT)
}
#[unsafe(export_name = "_ZNK17CScriptDictionary9CIterator8GetValueERl")]
extern "C" fn iter_int(c: &Cursor, dst: Handle) -> bool {
    c.get(dst, INT)
}

#[unsafe(export_name = "_ZN16CScriptDictValue3SetEP15asIScriptEngineRKd")]
extern "C" fn set_double(v: &mut Value, e: Handle, src: Handle) {
    v.set(e, src, DOUBLE)
}
#[unsafe(export_name = "_ZNK16CScriptDictValue3GetEP15asIScriptEngineRd")]
extern "C" fn get_double(v: &Value, e: Handle, dst: Handle) -> bool {
    v.get(e, dst, DOUBLE)
}
#[unsafe(export_name = "_ZN17CScriptDictionary3SetERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEERKd")]
extern "C" fn put_double(d: &mut Dictionary, k: &Text, src: Handle) {
    d.set(k.bytes(), src, DOUBLE)
}
#[unsafe(export_name = "_ZNK17CScriptDictionary3GetERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEERd")]
extern "C" fn read_double(d: &Dictionary, k: &Text, dst: Handle) -> bool {
    d.get(k.bytes(), dst, DOUBLE)
}
#[unsafe(export_name = "_ZNK17CScriptDictionary9CIterator8GetValueERd")]
extern "C" fn iter_double(c: &Cursor, dst: Handle) -> bool {
    c.get(dst, DOUBLE)
}
