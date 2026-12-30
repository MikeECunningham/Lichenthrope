// SPDX-License-Identifier: Apache-2.0
//! A read-only view of the document tree. Child nodes, names and attribute
//! values borrow the document. None of them can outlive a load or a reload.
use super::{Document, ELEMENT, Element, Field, Node, TEXT};
use std::ffi::CStr;

#[derive(Clone, Copy)]
pub(crate) struct ElementRef<'doc>(&'doc Element);

impl Document {
    pub(crate) fn root(&self) -> Option<ElementRef<'_>> {
        elements(&self.node).next()
    }
}

fn elements(node: &Node) -> impl Iterator<Item = ElementRef<'_>> {
    let mut next = node.first;
    std::iter::from_fn(move || {
        // SAFETY: children are owned by the parent. Only ELEMENT nodes
        // have a full Element allocation with a trailing attribute sentinel.
        while let Some(child) = unsafe { next.as_ref() } {
            let current = next;
            next = child.next;
            if child.kind == ELEMENT {
                // SAFETY: The tag was checked against ELEMENT above. The parent owns the
                // complete allocation for this borrow.
                return Some(ElementRef(unsafe { &*current.cast::<Element>() }));
            }
        }
        None
    })
}

impl Field {
    fn string(&self) -> &CStr {
        // SAFETY: Field embeds an initialized, NUL-terminated engine string.
        // Preserve the SDK's treatment of an embedded NUL as the end.
        unsafe { CStr::from_ptr(self.c_str().cast()) }
    }
}

impl<'doc> ElementRef<'doc> {
    pub(crate) fn children(self) -> impl Iterator<Item = Self> {
        elements(&self.0.node)
    }

    pub(crate) fn key(self) -> &'doc CStr {
        self.0.node.value.string()
    }

    pub(crate) fn name(self) -> &'doc [u8] {
        self.key().to_bytes()
    }

    pub(crate) fn text(self) -> Option<&'doc CStr> {
        // SAFETY: even a non-text first child is a live Node. Match GetText,
        // which does not skip a leading comment or nested element.
        let first = unsafe { self.0.node.first.as_ref()? };
        (first.kind == TEXT).then(|| first.value.string())
    }

    fn fields(self) -> impl Iterator<Item = &'doc super::Attribute> {
        let end = &self.0.sentinel;
        let mut next = end.next;
        std::iter::from_fn(move || {
            if std::ptr::eq(next, end) {
                return None;
            }
            // SAFETY: a circular list of live attributes belongs to this
            // element. Its links cannot change during the immutable borrow.
            let attr = unsafe { &*next };
            next = attr.next;
            Some(attr)
        })
    }

    pub(crate) fn attributes(self) -> impl Iterator<Item = (&'doc CStr, &'doc CStr)> {
        self.fields().map(|a| (a.name.string(), a.value.string()))
    }

    pub(crate) fn get(self, key: &CStr) -> Option<&'doc CStr> {
        self.fields()
            .find(|a| a.name.bytes() == key.to_bytes())
            .map(|a| a.value.string())
    }

    pub(crate) fn val(self, key: &CStr) -> Option<&'doc [u8]> {
        self.get(key).map(CStr::to_bytes)
    }

    pub(crate) fn int(self, key: &CStr) -> Option<i32> {
        let mut value = 0i32;
        // SAFETY: the format and destination have matching types. Use the
        // same numeric prefix and overflow rules as the legacy XML reader.
        let ok = unsafe {
            super::sscanf(
                self.get(key)?.as_ptr().cast_mut().cast(),
                c"%d".as_ptr(),
                &raw mut value,
            )
        };
        (ok == 1).then_some(value)
    }

    pub(crate) fn number(self, key: &CStr) -> Option<f32> {
        let mut value = 0f64;
        // SAFETY: QueryFloatAttribute parses with %lf before rounding to f32.
        let ok = unsafe {
            super::sscanf(
                self.get(key)?.as_ptr().cast_mut().cast(),
                c"%lf".as_ptr(),
                &raw mut value,
            )
        };
        (ok == 1).then_some(value as f32)
    }
}
