//! Rust document model for Overgrowth's TinyXML 2.6 interface.
//!
//! Altered implementation based on TinyXML by Lee Thomason. See
//! overgrowth/TINYXML-LICENSE.txt. The SDK headers are layout references.
//! Nodes have stable addresses. Ownership flows from the document through
//! a linked list of children. The attribute list has an embedded sentinel.
//! Values are constructed only at their final address (short strings hold a
//! pointer into themselves). Parsing and destruction are iterative.

use crate::{Ptr, text};
use lichenthrope_storage::allocate;
use lichenthrope_storage::release;
use parse::{Event, Position};
use std::{
    ffi::CStr,
    mem::MaybeUninit,
    ptr::{addr_of_mut, null_mut},
};
#[path = "document/file.rs"]
pub(crate) mod file;
#[path = "document/level_ids.rs"]
pub(crate) mod level_ids;
#[path = "document/parse.rs"]
pub(crate) mod parse;
#[path = "document/types.rs"]
mod types;

const DOC: i32 = 0;
const ELEMENT: i32 = 1;
const COMMENT: i32 = 2;
const OTHER: i32 = 3;
const TEXT: i32 = 4;
const DECL: i32 = 5;
type Link = *mut Node;

#[repr(C)]
struct Base {
    table: *const (),
    at: Position,
    user: Ptr,
}
#[repr(C)]
pub(crate) struct Node {
    base: Base,
    parent: Link,
    kind: i32,
    first: Link,
    last: Link,
    value: Field,
    prev: Link,
    next: Link,
}

#[repr(C)]
struct Field([MaybeUninit<u64>; 4]);
impl Field {
    fn initialize(&mut self, s: &[u8]) {
        unsafe {
            text::from_bytes(
                self.0.as_mut_ptr().cast(),
                s.as_ptr().cast_mut(),
                s.len() as u64,
            );
        }
    }
    fn release(&mut self) {
        unsafe {
            text::destroy(self.0.as_mut_ptr().cast());
        }
    }
    fn bytes(&self) -> &[u8] {
        unsafe { text::bytes(self.0.as_ptr().cast_mut().cast()) }
    }
    fn c_str(&self) -> Ptr {
        unsafe { self.0.as_ptr().cast::<Ptr>().read() }
    }
    fn set(&mut self, data: &[u8]) {
        self.release();
        self.initialize(data);
    }
}

#[repr(C)]
struct Attribute {
    base: Base,
    document: Link,
    name: Field,
    value: Field,
    prev: *mut Attribute,
    next: *mut Attribute,
}

#[repr(C)]
struct Element {
    node: Node,
    sentinel: Attribute,
}
#[repr(C)]
pub(crate) struct Document {
    node: Node,
    error: bool,
    code: i32,
    message: Field,
    tab: i32,
    location: Position,
    bom: bool,
}
impl Document {
    /// Entity XML may start directly with a root element or comment.
    /// Only an explicit version selects Overgrowth's extended file format.
    pub(crate) fn version(&self) -> &[u8] {
        // SAFETY: child nodes are owned by this document, with the concrete
        // allocation selected by their tag. The borrow ends with the document.
        unsafe {
            let first = self.node.first;
            if !first.is_null() && (*first).kind == DECL {
                (*first.cast::<Declaration>()).fields[0].bytes()
            } else {
                b"1.0"
            }
        }
    }
}

#[repr(C)]
struct Declaration {
    node: Node,
    fields: [Field; 3],
}
#[repr(C)]
struct Text {
    node: Node,
    cdata: bool,
}

const _: () = {
    assert!(size_of::<Node>() == 104);
    assert!(size_of::<Element>() == 216);
    assert!(size_of::<Document>() == 160);
    assert!(size_of::<Attribute>() == 112);
    assert!(size_of::<Text>() == 112);
    assert!(size_of::<Declaration>() == 200);
};

// The engine can construct a node in caller-owned storage then link it to
// our tree, so children use the same allocation pair as every game class.
unsafe extern "C" {
    fn sscanf(data: Ptr, format: *const std::ffi::c_char, ...) -> i32;
    fn snprintf(out: Ptr, len: u64, format: Ptr, ...) -> i32;
}
fn size(kind: i32) -> usize {
    match kind {
        DOC => size_of::<Document>(),
        ELEMENT => size_of::<Element>(),
        DECL => size_of::<Declaration>(),
        TEXT => size_of::<Text>(),
        _ => size_of::<Node>(),
    }
}

unsafe fn cstr<'a>(p: Ptr) -> &'a [u8] {
    if p.is_null() {
        return &[];
    }
    unsafe { CStr::from_ptr(p.cast()).to_bytes() }
}

unsafe fn init_attribute(
    p: *mut Attribute,
    name: &[u8],
    value: &[u8],
    at: Position,
    document: Link,
) {
    unsafe {
        p.write_bytes(0, 1);
        (*p).base = Base {
            table: types::ATTRIBUTE,
            at,
            user: null_mut(),
        };
        (*p).document = document;
        (*p).name.initialize(name);
        (*p).value.initialize(value);
        (*p).prev = p;
        (*p).next = p;
    }
}

unsafe fn sentinel(p: Link) -> *mut Attribute {
    unsafe { addr_of_mut!((*p.cast::<Element>()).sentinel) }
}

unsafe fn init(p: Link, kind: i32, name: &[u8], at: Position) {
    unsafe {
        p.cast::<u8>().write_bytes(0, size(kind));
        (*p).base = Base {
            table: types::table(kind),
            at,
            user: null_mut(),
        };
        (*p).kind = kind;
        (*p).value.initialize(name);
        match kind {
            DOC => {
                let doc = &mut *p.cast::<Document>();
                doc.tab = 4;
                doc.message.initialize(&[]);
            }
            ELEMENT => init_attribute(sentinel(p), &[], &[], Position::ABSENT, null_mut()),
            DECL => {
                for field in &mut (*p.cast::<Declaration>()).fields {
                    field.initialize(&[]);
                }
            }
            _ => {}
        }
    }
}

unsafe fn create(kind: i32, name: &[u8], at: Position) -> Link {
    unsafe {
        let p = allocate(size(kind)).cast::<Node>();
        init(p, kind, name, at);
        p
    }
}

unsafe fn fields(p: Link, mut visit: impl FnMut(*mut Attribute)) {
    unsafe {
        let end = sentinel(p);
        let mut a = (*end).next;
        while a != end {
            let next = (*a).next;
            visit(a);
            a = next;
        }
    }
}

unsafe fn add_attribute(p: Link, name: &[u8], value: &[u8], at: Position, doc: Link) {
    unsafe {
        let a = allocate(size_of::<Attribute>()).cast::<Attribute>();
        init_attribute(a, name, value, at, doc);
        let end = sentinel(p);
        let last = (*end).prev;
        (*last).next = a;
        (*a).prev = last;
        (*a).next = end;
        (*end).prev = a;
    }
}

unsafe fn append(parent: Link, child: Link) {
    unsafe {
        let prev = (*parent).last;
        (*child).parent = parent;
        (*child).prev = prev;
        (*child).next = null_mut();
        if prev.is_null() {
            (*parent).first = child;
        } else {
            (*prev).next = child;
        }
        (*parent).last = child;
    }
}

unsafe fn release_value(p: Link) {
    unsafe {
        (*p).value.release();
        match (*p).kind {
            DOC => (*p.cast::<Document>()).message.release(),
            ELEMENT => {
                fields(p, |a| {
                    (*a).name.release();
                    (*a).value.release();
                    release(a.cast(), size_of::<Attribute>());
                });
                let end = sentinel(p);
                (*end).name.release();
                (*end).value.release();
            }
            DECL => {
                for field in &mut (*p.cast::<Declaration>()).fields {
                    field.release();
                }
            }
            _ => {}
        }
    }
}

// Detach a whole forest. Parent links make a postorder walk possible even
// for deeply nested build variants without recursion or a temporary stack.
unsafe fn clear(root: Link) {
    unsafe {
        let mut p = (*root).first;
        (*root).first = null_mut();
        (*root).last = null_mut();
        if p.is_null() {
            return;
        }
        loop {
            while !(*p).first.is_null() {
                p = (*p).first;
            }
            loop {
                let next = (*p).next;
                let parent = (*p).parent;
                release_value(p);
                release(p.cast(), size((*p).kind));
                if !next.is_null() {
                    p = next;
                    break;
                }
                if parent == root {
                    return;
                }
                p = parent;
            }
        }
    }
}

unsafe extern "C" fn destroy(p: Link) {
    unsafe {
        clear(p);
        release_value(p);
    }
}

unsafe extern "C" fn delete(p: Link) {
    unsafe {
        destroy(p);
        release(p.cast(), size((*p).kind));
    }
}

unsafe fn cvalue<'a>(p: Link) -> &'a [u8] {
    unsafe { cstr((*p).value.c_str()) }
}

unsafe fn copy_to(dst: Link, src: Link) {
    unsafe {
        if src == dst {
            return;
        }
        clear(dst);
        let mut todo = vec![(src, dst)];
        while let Some((from, to)) = todo.pop() {
            (*to).base.at = (*from).base.at;
            (*to).base.user = (*from).base.user;
            (*to).value.set(cvalue(from));
            match (*from).kind {
                DOC => {
                    let origin = &*from.cast::<Document>();
                    let target = &mut *to.cast::<Document>();
                    target.error = origin.error;
                    target.code = origin.code;
                    target.message.set(origin.message.bytes());
                    target.tab = origin.tab;
                    target.location = origin.location;
                    target.bom = origin.bom;
                }
                ELEMENT => fields(from, |a| {
                    add_attribute(
                        to,
                        cstr((*a).name.c_str()),
                        cstr((*a).value.c_str()),
                        Position::ABSENT,
                        null_mut(),
                    )
                }),
                DECL => {
                    for i in 0..3 {
                        (*to.cast::<Declaration>()).fields[i]
                            .set((*from.cast::<Declaration>()).fields[i].bytes());
                    }
                }
                TEXT => (*to.cast::<Text>()).cdata = (*from.cast::<Text>()).cdata,
                _ => {}
            }
            let mut child = (*from).first;
            while !child.is_null() {
                let next = create((*child).kind, &[], Position::ABSENT);
                append(to, next);
                todo.push((child, next));
                child = (*child).next;
            }
        }
    }
}

unsafe extern "C" fn duplicate(p: Link) -> Link {
    unsafe {
        let new = create((*p).kind, &[], Position::ABSENT);
        copy_to(new, p);
        new
    }
}

unsafe extern "C" fn document(p: Link) {
    unsafe {
        init(p, DOC, &[], Position::ABSENT);
    }
}
unsafe extern "C" fn document_named(p: Link, name: Ptr) {
    unsafe {
        init(p, DOC, cstr(name), Position::ABSENT);
    }
}
unsafe extern "C" fn assign_document(p: Link, src: Link) -> Link {
    unsafe {
        copy_to(p, src);
    }
    p
}

pub(crate) unsafe fn new_element(name: Ptr) -> Ptr {
    unsafe { create(ELEMENT, cstr(name), Position::ABSENT).cast() }
}
pub(crate) unsafe fn new_declaration(version: Ptr, encoding: Ptr, standalone: Ptr) -> Ptr {
    unsafe {
        let p = create(DECL, &[], Position::ABSENT);
        for (i, s) in [version, encoding, standalone].into_iter().enumerate() {
            (*p.cast::<Declaration>()).fields[i].set(cstr(s));
        }
        p.cast()
    }
}

/// The caller supplies uninitialized storage for one Text.
pub(crate) unsafe fn place_text(dst: Ptr, value: &[u8]) {
    unsafe { init(dst.cast(), TEXT, value, Position::ABSENT) }
}

unsafe extern "C" fn link(p: Link, child: Link) -> Link {
    if child.is_null() || child == p {
        return null_mut();
    }
    unsafe {
        if (*child).kind == DOC {
            delete(child);
            file::document_child_error(p);
            return null_mut();
        }
        append(p, child);
    }
    child
}

unsafe fn find(mut p: Link, key: Ptr, element: bool) -> Link {
    unsafe {
        let name = cstr(key);
        while !p.is_null() {
            if (!element || (*p).kind == ELEMENT) && (key.is_null() || cvalue(p) == name) {
                return p;
            }
            p = (*p).next;
        }
        null_mut()
    }
}

pub(crate) unsafe extern "C" fn child(p: Link, name: Ptr) -> Link {
    unsafe { find((*p).first, name, false) }
}
unsafe extern "C" fn after(p: Link, after: Link) -> Link {
    unsafe {
        if after.is_null() {
            (*p).first
        } else {
            (*after).next
        }
    }
}
unsafe extern "C" fn named_after(p: Link, name: Ptr, last: Link) -> Link {
    unsafe { find(after(p, last), name, false) }
}
pub(crate) unsafe extern "C" fn first_named(p: Link, name: Ptr) -> Link {
    unsafe { find((*p).first, name, true) }
}
pub(crate) unsafe extern "C" fn first_element(p: Link) -> Link {
    unsafe { first_named(p, null_mut()) }
}
unsafe extern "C" fn sibling(p: Link, name: Ptr) -> Link {
    unsafe { find((*p).next, name, true) }
}
unsafe extern "C" fn next_element(p: Link) -> Link {
    unsafe { sibling(p, null_mut()) }
}
unsafe extern "C" fn first_text(p: Link) -> Ptr {
    unsafe {
        let first = (*p).first;
        if first.is_null() || (*first).kind != TEXT {
            null_mut()
        } else {
            (*first).value.c_str()
        }
    }
}

unsafe extern "C" fn next(a: *mut Attribute) -> *mut Attribute {
    unsafe {
        let p = (*a).next;
        if (*p).name.bytes().is_empty() && (*p).value.bytes().is_empty() {
            null_mut()
        } else {
            p
        }
    }
}
unsafe fn named(p: Link, key: &[u8]) -> *mut Attribute {
    unsafe {
        let end = sentinel(p);
        let mut a = (*end).next;
        while a != end {
            if (*a).name.bytes() == key {
                return a;
            }
            a = (*a).next;
        }
    }
    null_mut()
}
pub(crate) unsafe extern "C" fn attribute(p: Link, key: Ptr) -> Ptr {
    unsafe {
        let a = named(p, cstr(key));
        if a.is_null() {
            null_mut()
        } else {
            (*a).value.c_str()
        }
    }
}

unsafe fn set(p: Link, key: Ptr, s: &[u8]) {
    unsafe {
        let name = cstr(key);
        let a = named(p, name);
        if a.is_null() {
            add_attribute(p, name, s, Position::ABSENT, null_mut());
        } else {
            // The source can be the current value returned by Attribute().
            let saved = s.to_vec();
            (*a).value.set(&saved);
        }
    }
}

unsafe extern "C" fn set_text(p: Link, key: Ptr, value: Ptr) {
    unsafe {
        set(p, key, cstr(value));
    }
}
unsafe extern "C" fn set_int(p: Link, key: Ptr, value: i32) {
    unsafe {
        set(p, key, value.to_string().as_bytes());
    }
}
unsafe extern "C" fn set_number(p: Link, key: Ptr, value: f64) {
    // Match the SDK's six significant digits and exponent spelling.
    let mut buf = [0; 64];
    unsafe {
        let n = snprintf(
            buf.as_mut_ptr(),
            buf.len() as u64,
            c"%g".as_ptr().cast_mut().cast(),
            value,
        );
        if (0..buf.len() as i32).contains(&n) {
            set(p, key, &buf[..n as usize]);
        }
    }
}

unsafe fn query(p: Link, key: Ptr, out: Ptr, format: &CStr) -> i32 {
    unsafe {
        let s = attribute(p, key);
        if s.is_null() {
            1
        } else if sscanf(s, format.as_ptr(), out) == 1 {
            0
        } else {
            2
        }
    }
}
unsafe extern "C" fn query_int(p: Link, key: Ptr, out: Ptr) -> i32 {
    unsafe { query(p, key, out, c"%d") }
}
pub(crate) unsafe extern "C" fn query_double(p: Link, key: Ptr, out: Ptr) -> i32 {
    unsafe { query(p, key, out, c"%lf") }
}

#[path = "document/nodes.rs"]
pub(crate) mod nodes;
#[path = "document/read.rs"]
mod read;
pub(crate) use read::ElementRef;

#[cfg(test)]
#[test]
fn entity_and_level_versions_allow_optional_xml_declarations() {
    for (input, expected) in [
        (c"<item/>", "1.0"),
        (c"<!-- mod -->\n<item/>", "1.0"),
        (c"<?xml version='1.0'?><Level/>", "1.0"),
        (c"<?xml version='2.0'?><Type>prefab</Type>", "2.0"),
        (c"<?xml version='3.1'?><item/>", "3.1"),
    ] {
        unsafe {
            let root = create(DOC, &[], Position::ABSENT);
            let doc = root.cast::<Document>();
            assert_eq!((*doc).version(), b"1.0");
            file::parse_document(root, input.as_ptr().cast_mut().cast(), null_mut(), 0);
            assert!(!(*doc).error && !first_element(root).is_null());
            assert_eq!((*doc).version(), expected.as_bytes());
            delete(root);
        }
    }
}

#[test]
fn pinned_text_nodes_preserve_counted_bytes_and_own_their_storage() {
    for counted in [false, true] {
        let mut value = MaybeUninit::<Text>::uninit();
        let node = value.as_mut_ptr();
        let source = b"alpha\0beta";
        unsafe {
            let name = if counted { &source[..] } else { &source[..5] };
            place_text(node.cast(), name);
            assert_eq!((*node).node.kind, TEXT);
            assert_eq!((*node).node.base.table, types::table(TEXT));
            assert_eq!((*node).node.value.bytes(), name);
            assert!((*node).node.parent.is_null());
            assert!(!(*node).cdata);
            destroy(node.cast());
        }
    }
}
