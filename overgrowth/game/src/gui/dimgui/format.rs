// SPDX-License-Identifier: Apache-2.0
//! Labels already formatted at the Rust call site. Script strings never
//! enter a second formatter and percent signs in dynamic text are literal.
use crate::{
    Ptr,
    gui::controls::{rgba, string, with},
};
pub(crate) fn text(value: impl AsRef<str>) {
    with(|u| u.label(value.as_ref(), None, false));
}
pub(crate) fn bullet(value: impl AsRef<str>) {
    with(|u| {
        u.bullet();
        u.label(value.as_ref(), None, false)
    });
}
pub(crate) unsafe fn colored(color: Ptr, value: impl AsRef<str>) {
    let ink = lichenthrope_interface::rgba_float(unsafe { rgba(color) });
    with(|u| u.label(value.as_ref(), Some(ink), false));
}
pub(crate) fn wrapped(value: impl AsRef<str>) {
    with(|u| u.label(value.as_ref(), None, true));
}
pub(crate) fn disabled(value: impl AsRef<str>) {
    with(|u| u.label(value.as_ref(), Some(u.style.paint(1)), false));
}
pub(crate) fn tooltip(value: impl AsRef<str>) {
    with(|u| {
        u.tooltip();
        u.label(value.as_ref(), None, false);
        u.end()
    })
}
pub(crate) unsafe fn label(name: Ptr, value: impl AsRef<str>) {
    let name = unsafe { string(name) };
    named(&name, value.as_ref());
}
pub(crate) fn named(name: &str, value: &str) {
    with(|u| {
        u.label(value, None, false);
        if !name.is_empty() {
            u.same_line(0., -1.);
            u.label(name, None, false)
        }
    })
}
pub(crate) unsafe fn tree(key: Ptr, value: impl AsRef<str>) -> bool {
    unsafe { tree_flags(key, 0, value) }
}
pub(crate) fn tree_address(address: Ptr, value: impl AsRef<str>) -> bool {
    tree_address_flags(address, 0, value)
}
pub(crate) unsafe fn tree_flags(key: Ptr, flags: i32, value: impl AsRef<str>) -> bool {
    let name = unsafe { string(key) };
    with(|u| u.tree(u.id(name.as_bytes()), value.as_ref(), flags, false, None))
}
pub(crate) fn tree_address_flags(address: Ptr, flags: i32, value: impl AsRef<str>) -> bool {
    tree_number(address.addr(), flags, value)
}
pub(crate) fn tree_number(id: usize, flags: i32, value: impl AsRef<str>) -> bool {
    with(|u| {
        u.tree(
            u.id(id.to_le_bytes()),
            value.as_ref(),
            flags,
            false,
            None,
        )
    })
}
