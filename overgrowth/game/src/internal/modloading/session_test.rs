//! An optional independent TinyXML + Overdone reference lives in
//! game/checks/session_contract.py. The normal crate tests use no SDK.
use super::*;
use std::ffi::CString;
#[test]
fn ownership_stops_at_the_provider_boundary() {
    assert!(owns(b"m", b"m.category.value"));
    for key in [
        b"m".as_slice(),
        b"m.",
        b"more.setting",
        b"progression_price",
    ] {
        assert!(!owns(b"m", key));
    }
    assert!(owns(b"og-online-progression", b"progression_live"));
    assert!(!owns(b"og-online-progression", b"progression_live.field"));
    assert!(!supports(b"ctf", b"og-online-scaling"));
    assert!(supports(b"ctf", b"og-online-ctf"));
    assert!(token(b"a-z.19_0", 8));
    assert!(!token(b"a-z.19_0", 7));
    for m in [
        b"pvp".as_slice(),
        b"arena",
        b"survival",
        b"ctf",
        b"blade",
        b"vip",
    ] {
        assert!(mode(m));
    }
    assert!(!mode(b""));
    assert!(!mode(b"vip "));
}
#[test]
fn finite_rules_require_complete_values_in_range() {
    for (word, expected) in [
        (c"100000", 100000.),
        (c"1e-2", 0.01),
        (c" 0x1p3", 8.),
        (c"-0", -0.),
    ] {
        assert_eq!(rule(word).unwrap().to_bits(), f64::to_bits(expected));
    }
    for word in [
        c"", c"0 ", c"0x", c"-1", c"100001", c"NaN", c"inf", c"1e999",
    ] {
        assert_eq!(rule(word), None);
    }
}

type Read = unsafe extern "C" fn(Ptr, u32, *const std::ffi::c_char) -> Ptr;
#[derive(Clone, Copy)]
struct Cursor<'a>(Ptr, &'a Read);
impl<'a> Element<'a> for Cursor<'a> {
    fn attribute(self, k: &'static CStr) -> Option<&'a CStr> {
        let p = unsafe { (self.1)(self.0, 0, k.as_ptr()) };
        (!p.is_null()).then(|| unsafe { CStr::from_ptr(p.cast()) })
    }
    fn text(self) -> &'a [u8] {
        let p = unsafe { (self.1)(self.0, 1, c"".as_ptr()) };
        if p.is_null() {
            &[]
        } else {
            unsafe { CStr::from_ptr(p.cast()).to_bytes() }
        }
    }
    fn first(self, k: &'static CStr) -> Option<Self> {
        let p = unsafe { (self.1)(self.0, 2, k.as_ptr()) };
        (!p.is_null()).then_some(Self(p, self.1))
    }
    fn next(self, k: &'static CStr) -> Option<Self> {
        let p = unsafe { (self.1)(self.0, 3, k.as_ptr()) };
        (!p.is_null()).then_some(Self(p, self.1))
    }
}

#[test]
fn reference_contracts() {
    let Some(root) = std::env::var_os("LICH_CONTRACT_REFERENCE") else {
        return;
    };
    let root = std::path::Path::new(&root);
    type Start = unsafe extern "C" fn(*const u8, *const u8, *const u8, *mut Ptr) -> i32;
    type Equal = unsafe extern "C" fn(Ptr) -> bool;
    let mut valid = 0;
    let mut rejected = 0;
    // The comparison library and corpus are built together by the local
    // reference test. Retain its document for the duration of each read.
    unsafe {
        let oracle = libloading::Library::new(root.join("reference.so")).unwrap();
        let start = oracle.get::<Start>(b"start_case").unwrap();
        let equal = oracle.get::<Equal>(b"equal_contract").unwrap();
        let read = oracle.get::<Read>(b"read_field").unwrap();
        let slot = std::pin::pin!(Storage::<192>::new(Some(store::destroy)));
        let slot = slot.create(|p| view::initial::session_contract(p));
        for (i, line) in std::fs::read_to_string(root.join("cases"))
            .unwrap()
            .lines()
            .enumerate()
        {
            let mut fields = line.splitn(3, '\t').map(|part| CString::new(part).unwrap());
            let id = fields.next().unwrap();
            let version = fields.next().unwrap();
            let xml = fields.next().unwrap();
            let mut node = NULL;
            let ok = start(
                id.as_ptr().cast(),
                version.as_ptr().cast(),
                xml.as_ptr().cast(),
                &raw mut node,
            );
            assert!(!node.is_null() && ok >= 0, "case {i} invalid XML");
            let schema = Contract::read(Cursor(node, &read), id.as_bytes(), version.as_bytes());
            assert_eq!(ok != 0, schema.is_some(), "case {i} {line}");
            if let Some(schema) = schema {
                store::publish(slot, &schema);
                valid += 1;
            } else {
                rejected += 1;
            }
            // A rejected document must leave the preceding contract intact.
            assert!(equal(slot), "case {i} {line}");
        }
    }
    assert!(valid > 500 && rejected > 500);
    println!("Compared {valid} accepted and {rejected} rejected mod sessions");
}
