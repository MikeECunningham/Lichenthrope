//! Game-facing JSON model, ported from the JsonCpp amalgamation in
//! Overdone (Baptiste Lepilleur and contributors, public domain / MIT).
//! The original API exposes stable addresses of child values, distinguishes
//! missing members from explicit nulls and iterates only occupied array slots.
//! Keep objects ordered by key bytes, including non-UTF8 data and NULs.
use std::{collections::BTreeMap, sync::Arc};

#[path = "json_api.rs"]
pub(crate) mod api;
#[path = "json_reader.rs"]
pub(crate) mod reader;
#[path = "json_writer.rs"]
pub(crate) mod writer;

type Key = Arc<[u8]>;
type Children<K> = BTreeMap<K, Box<Child<K>>>;
type Notes = [Vec<u8>; 3];

#[derive(Clone)]
#[repr(C)]
struct Child<K> {
    // Iterator addresses point to the value, even for a mutable traversal.
    value: Value,
    key: K,
}
impl<K> Child<K> {
    fn new(key: K) -> Box<Self> {
        Box::new(Self {
            value: Value::default(),
            key,
        })
    }
}

#[derive(Clone, Default)]
#[repr(C)]
pub(crate) struct Value {
    data: Data,
    notes: Option<Box<Notes>>,
}

// Only the size and alignment of the opaque cell are shared with the host.
// All access, including constructors, cloning and destruction, is through
// Rust methods. A default-constructed empty string has no C pointer.
#[derive(Clone, Default)]
#[repr(C, u8)]
enum Data {
    #[default]
    Null,
    Int(i64),
    UInt(u64),
    Real(f64),
    Text(Option<Box<Bytes>>),
    Bool(bool),
    Array(Box<Children<u32>>),
    Object(Box<Children<Key>>),
}

#[derive(Clone)]
struct Bytes(Vec<u8>);

use Data::*;
static MISSING: Value = Value {
    data: Null,
    notes: None,
};

const _: () = {
    assert!(size_of::<Value>() == 24 && align_of::<Value>() == 8);
    assert!(std::mem::offset_of!(Child::<u32>, value) == 0);
    assert!(std::mem::offset_of!(Child::<Key>, value) == 0);
};

impl Data {
    fn string(mut bytes: Vec<u8>) -> Self {
        bytes.push(0);
        Text(Some(Box::new(Bytes(bytes))))
    }
    fn kind(&self) -> u32 {
        match self {
            Null => 0,
            Int(_) => 1,
            UInt(_) => 2,
            Real(_) => 3,
            Text(_) => 4,
            Bool(_) => 5,
            Array(_) => 6,
            Object(_) => 7,
        }
    }
    fn for_kind(tag: u32) -> Self {
        match tag {
            1 => Int(0),
            2 => UInt(0),
            3 => Real(0.0),
            4 => Text(None),
            5 => Bool(false),
            6 => Array(Box::default()),
            7 => Object(Box::default()),
            _ => Null,
        }
    }
    fn text(&self) -> &[u8] {
        match self {
            Text(Some(b)) => &b.0[..b.0.len() - 1],
            _ => &[],
        }
    }
    fn string_value(&self) -> Vec<u8> {
        match self {
            Text(_) => self.text().to_vec(),
            Int(n) => n.to_string().into_bytes(),
            UInt(n) => n.to_string().into_bytes(),
            Real(n) => writer::decimal(*n),
            Bool(n) => n.to_string().into_bytes(),
            _ => Vec::new(),
        }
    }
    fn numeric(&self) -> bool {
        matches!(self, Int(_) | UInt(_) | Real(_))
    }
    fn signed(&self) -> i64 {
        match *self {
            Int(i) => i,
            UInt(u) => u as i64,
            Real(x) => x as i64,
            Bool(b) => i64::from(b),
            _ => 0,
        }
    }
    fn unsigned(&self) -> u64 {
        match *self {
            UInt(u) => u,
            Int(i) => i as u64,
            Real(x) => x as u64,
            Bool(b) => u64::from(b),
            _ => 0,
        }
    }
    fn double(&self) -> f64 {
        match *self {
            Real(x) => x,
            Int(i) => i as f64,
            UInt(u) => u as f64,
            Bool(b) => f64::from(b),
            _ => 0.0,
        }
    }
    fn float(&self) -> f32 {
        match *self {
            Real(x) => x as f32,
            Int(i) => i as f32,
            UInt(u) => u as f32,
            Bool(b) => f32::from(b),
            _ => 0.0,
        }
    }
    fn fits(&self, low: i128, high: i128) -> bool {
        match *self {
            Int(i) => (low..=high).contains(&(i as i128)),
            UInt(u) => (low..=high).contains(&(u as i128)),
            Real(x) => x >= low as f64 && x < (high + 1) as f64 && x.trunc() == x,
            _ => false,
        }
    }
    fn i32(&self) -> bool {
        self.fits(i32::MIN as i128, i32::MAX as i128)
    }
    fn u32(&self) -> bool {
        self.fits(0, u32::MAX as i128)
    }
    fn i64(&self) -> bool {
        self.fits(i64::MIN as i128, i64::MAX as i128)
    }
    fn u64(&self) -> bool {
        self.fits(0, u64::MAX as i128)
    }
    fn convertible(&self, k: u32) -> bool {
        if matches!(self, Null) {
            return k <= 7;
        }
        match k {
            0 => match self {
                Text(_) => self.text().is_empty(),
                Array(a) => a.is_empty(),
                Object(o) => o.is_empty(),
                _ => self.double() == 0.0,
            },
            1 => {
                matches!(self, Bool(_))
                    || self.i32()
                    || matches!(self,Real(n) if (i32::MIN as f64..=i32::MAX as f64).contains(n))
            }
            2 => {
                matches!(self, Bool(_))
                    || self.u32()
                    || matches!(self,Real(n) if (0.0..=u32::MAX as f64).contains(n))
            }
            3 | 5 => self.numeric() || matches!(self, Bool(_)),
            4 => !matches!(self, Array(_) | Object(_)),
            6 | 7 => self.kind() == k,
            _ => false,
        }
    }
}

impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        // Source locations and comments never participate in gameplay comparisons.
        fn same<K: Ord>(a: &Children<K>, b: &Children<K>) -> bool {
            a.len() == b.len()
                && a.iter()
                    .zip(b)
                    .all(|((k, x), (l, y))| k == l && x.value == y.value)
        }
        match (&self.data, &other.data) {
            (Null, Null) => true,
            (Int(x), Int(y)) => x == y,
            (UInt(x), UInt(y)) => x == y,
            (Real(x), Real(y)) => x == y,
            (Bool(x), Bool(y)) => x == y,
            (Text(None), Text(None)) => true,
            (Text(Some(_)), Text(Some(_))) => self.data.text() == other.data.text(),
            (Array(x), Array(y)) => same(x, y),
            (Object(x), Object(y)) => same(x, y),
            _ => false,
        }
    }
}

#[cfg(test)]
#[test]
fn profile_public_state_preserves_engine_number_kinds_and_nested_fields() {
    let state = serde_json::json!({
        "guest":false, "name":"café", "players":{"255":{"name":"ranger","chosen":null}},
        "values":[-1, 0, i64::MIN, i32::MAX, i32::MAX as u64+1, u64::MAX, 0.25],
        "items":[[],{},true]
    });
    let mut via_wire = Value::default();
    reader::decode(state.to_string().as_bytes(), &mut via_wire, false).unwrap();
    let projected = Value::from_serde(&state);
    assert!(projected == via_wire);
    assert_eq!(projected.to_serde(), Some(state));
}

#[cfg(test)]
#[test]
fn catalog_projection_matches_the_serialized_form() {
    let mut data = Value::object();
    *data.member(b"unsigned") = Value::unsigned(u64::MAX);
    *data.member(b"negative") = Value::integer(-501);
    *data.member(b"real") = Value::real(-0.215);
    *data.member(b"flag") = Value::boolean(false);
    *data.member(b"sparse").index(3) = Value::string("café\n🦊".as_bytes());
    let reference = serde_json::from_slice(&writer::encode(&data, false)).unwrap();
    assert_eq!(data.to_serde(), Some(reference));
    assert!(Value::string(&[255]).to_serde().is_none());
    let mut sparse = Value::array();
    *sparse.index(u32::MAX - 1) = Value::integer(10);
    assert!(sparse.to_serde().is_none());
}

// Project the game's JSON records into profile and lobby data without
// printing the whole catalog to a byte string, reparsing it, or handing
// temporary buffers across a callback. Keep the old wire format's rules
// for missing array entries, UTF-8, exact integers and real numbers.
impl Value {
    /// In-memory equivalent of the compact writer followed by the game
    /// parser. Small positive integers use the signed kind, including zero.
    pub(crate) fn from_serde(value: &serde_json::Value) -> Self {
        use serde_json::Value as J;
        match value {
            J::Null => Self::default(),
            J::Bool(b) => Self::boolean(*b),
            J::String(s) => Self::string(s.as_bytes()),
            J::Number(n) => {
                if let Some(v) = n.as_u64().filter(|v| *v > i32::MAX as u64) {
                    Self::unsigned(v)
                } else if let Some(v) = n.as_i64() {
                    Self::new(Int(v))
                } else {
                    Self::real(n.as_f64().expect("finite JSON number"))
                }
            }
            J::Array(items) => {
                let mut v = Self::array();
                for item in items {
                    v.push(Self::from_serde(item));
                }
                v
            }
            J::Object(items) => {
                let mut v = Self::object();
                for (key, item) in items {
                    *v.member(key.as_bytes()) = Self::from_serde(item);
                }
                v
            }
        }
    }

    pub(crate) fn to_serde(&self) -> Option<serde_json::Value> {
        self.project(128)
    }

    fn project(&self, depth: u8) -> Option<serde_json::Value> {
        use serde_json::Value as J;
        if depth == 0 {
            return None;
        }
        Some(match &self.data {
            Null => J::Null,
            Bool(v) => J::Bool(*v),
            Int(v) => J::from(*v),
            UInt(v) => J::from(*v),
            Real(v) => serde_json::from_slice(&writer::decimal(*v)).ok()?,
            Text(None) => return None,
            Text(Some(_)) => J::String(std::str::from_utf8(self.data.text()).ok()?.to_owned()),
            Object(items) => {
                let mut members = serde_json::Map::new();
                for (key, child) in items.iter() {
                    members.insert(
                        std::str::from_utf8(key).ok()?.to_owned(),
                        child.value.project(depth - 1)?,
                    );
                }
                J::Object(members)
            }
            Array(items) => {
                let mut list = Vec::with_capacity(items.len());
                for (&index, child) in items.iter() {
                    // A catalog can be sparse. A single erroneous index must
                    // not cause a multi-gigabyte allocation.
                    if index as usize > list.len() + 1_048_576 {
                        return None;
                    }
                    list.resize(index as usize, J::Null);
                    list.push(child.value.project(depth - 1)?);
                }
                J::Array(list)
            }
        })
    }
}

impl Value {
    fn new(data: Data) -> Self {
        Self { data, notes: None }
    }
    pub(crate) fn array() -> Self {
        Self::new(Data::for_kind(6))
    }
    pub(crate) fn object() -> Self {
        Self::new(Data::for_kind(7))
    }
    pub(crate) fn is_object(&self) -> bool {
        matches!(self.data, Object(_))
    }
    pub(crate) fn string(bytes: &[u8]) -> Self {
        Self::new(Data::string(bytes.to_vec()))
    }
    pub(crate) fn integer(value: i32) -> Self {
        Self::new(Int(value.into()))
    }
    pub(crate) fn unsigned(value: u64) -> Self {
        Self::new(UInt(value))
    }
    pub(crate) fn real(value: f64) -> Self {
        Self::new(Real(value))
    }
    pub(crate) fn boolean(value: bool) -> Self {
        Self::new(Bool(value))
    }
    // Checked readers for game documents. Preserve JsonCpp's integral
    // double rule and its distinction between missing, null and false.
    pub(crate) fn null(&self) -> bool {
        matches!(self.data, Null)
    }
    pub(crate) fn bytes(&self) -> Option<&[u8]> {
        matches!(self.data, Text(_)).then(|| self.data.text())
    }
    pub(crate) fn boolean_value(&self) -> Option<bool> {
        if let Bool(b) = self.data {
            Some(b)
        } else {
            None
        }
    }
    pub(crate) fn number(&self) -> Option<f64> {
        self.data.numeric().then(|| self.data.double())
    }
    pub(crate) fn int(&self) -> Option<i32> {
        self.data
            .fits(i32::MIN.into(), i32::MAX.into())
            .then(|| self.data.signed() as i32)
    }
    pub(crate) fn uint(&self) -> Option<u32> {
        self.data
            .fits(0, u32::MAX.into())
            .then(|| self.data.unsigned() as u32)
    }
    pub(crate) fn uint64(&self) -> Option<u64> {
        self.data
            .fits(0, u64::MAX.into())
            .then(|| self.data.unsigned())
    }
    pub(crate) fn elements(&self) -> Option<impl ExactSizeIterator<Item = &Self>> {
        let Array(items) = &self.data else {
            return None;
        };
        Some(items.values().map(|entry| &entry.value))
    }
    pub(crate) fn elements_mut(&mut self) -> Option<impl ExactSizeIterator<Item = &mut Self>> {
        let Array(items) = &mut self.data else {
            return None;
        };
        Some(items.values_mut().map(|entry| &mut entry.value))
    }
    pub(crate) fn push(&mut self, item: Self) {
        *self.index(self.size()) = item;
    }
    pub(crate) fn field(&self, key: &[u8]) -> &Self {
        self.lookup(key).unwrap_or(&MISSING)
    }
    pub(crate) fn entries(&self) -> impl Iterator<Item = (&[u8], &Self)> {
        let items = if let Object(o) = &self.data {
            Some(o.iter())
        } else {
            None
        };
        items
            .into_iter()
            .flatten()
            .map(|(k, c)| (k.as_ref(), &c.value))
    }
    pub(crate) fn entries_mut(&mut self) -> impl Iterator<Item = (&[u8], &mut Self)> {
        let items = if let Object(o) = &mut self.data {
            Some(o.iter_mut())
        } else {
            None
        };
        items
            .into_iter()
            .flatten()
            .map(|(k, c)| (k.as_ref(), &mut c.value))
    }
    pub(crate) fn size(&self) -> u32 {
        match &self.data {
            Array(a) => a.last_key_value().map_or(0, |(n, _)| n.wrapping_add(1)),
            Object(o) => o.len() as u32,
            _ => 0,
        }
    }
    pub(crate) fn at(&self, index: u32) -> Option<&Self> {
        if let Array(a) = &self.data {
            a.get(&index).map(|v| &v.value)
        } else {
            None
        }
    }
    pub(crate) fn field_bytes(&self, key: &[u8]) -> &[u8] {
        self.lookup(key).map(|v| v.data.text()).unwrap_or_default()
    }
    pub(crate) fn field_bool(&self, key: &[u8]) -> bool {
        self.lookup(key).is_some_and(|v| match v.data {
            Bool(b) => b,
            Int(i) => i != 0,
            UInt(i) => i != 0,
            Real(f) => f != 0.,
            _ => false,
        })
    }
    pub(crate) fn field_int(&self, key: &[u8]) -> i32 {
        self.lookup(key).map_or(0, |v| v.data.signed() as i32)
    }
    pub(crate) fn lookup(&self, key: &[u8]) -> Option<&Self> {
        if let Object(o) = &self.data {
            o.get(key).map(|v| &v.value)
        } else {
            None
        }
    }
    fn index(&mut self, index: u32) -> &mut Self {
        if !matches!(self.data, Array(_)) {
            *self = Self::new(Array(Box::default()));
        }
        let Array(a) = &mut self.data else {
            unreachable!()
        };
        &mut a.entry(index).or_insert_with(|| Child::new(index)).value
    }
    pub(crate) fn member(&mut self, key: &[u8]) -> &mut Self {
        if !matches!(self.data, Object(_)) {
            *self = Self::new(Object(Box::default()));
        }
        let Object(o) = &mut self.data else {
            unreachable!()
        };
        if !o.contains_key(key) {
            let key = Key::from(key);
            o.insert(key.clone(), Child::new(key));
        }
        &mut o.get_mut(key).unwrap().value
    }
    fn resize(&mut self, n: u32) {
        if matches!(self.data, Null) {
            *self = Self::new(Array(Box::default()));
        }
        let old = self.size();
        if let Array(a) = &mut self.data {
            if n > old {
                a.insert(n - 1, Child::new(n - 1));
            } else if n < old {
                a.split_off(&n);
            }
        }
    }
    fn remove(&mut self, i: u32) -> Option<Self> {
        let end = self.size();
        if i >= end {
            return None;
        }
        let Array(a) = &mut self.data else {
            return None;
        };
        let entry = a.get_mut(&i)?;
        let removed = std::mem::take(&mut entry.value);
        // Shifting in place preserves pointers into earlier elements. The
        // legacy non-const indexer materializes missing entries on the way.
        for next in i + 1..end {
            let value =
                std::mem::take(&mut a.entry(next).or_insert_with(|| Child::new(next)).value);
            a.get_mut(&(next - 1)).unwrap().value = value;
        }
        a.remove(&(end - 1));
        Some(removed)
    }
    pub(crate) fn remove_key(&mut self, key: &[u8]) -> Option<Self> {
        let Object(o) = &mut self.data else {
            return None;
        };
        o.remove(key).map(|v| v.value)
    }
    fn note(&mut self, placement: usize, bytes: &[u8]) {
        let text = bytes.strip_suffix(b"\n").unwrap_or(bytes);
        self.notes.get_or_insert_with(Box::default)[placement] = text.to_vec();
    }
    fn comment(&self, placement: usize) -> &[u8] {
        self.notes
            .as_ref()
            .map_or(&[], |notes| notes[placement].as_slice())
    }
}
