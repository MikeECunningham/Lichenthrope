// SPDX-License-Identifier: Apache-2.0
//! Test-only adapter to the legacy C++ fixture. The client calls these
//! settings rules directly and carries no native parser or setting records.
#![allow(dead_code, unused_imports)]
#[path = "../../game/src/diagnostics.rs"]
mod diagnostics;
#[path = "../../game/src/view/order/indices.rs"]
pub(crate) mod order_indices;
mod view {
    pub(crate) mod order {
        pub(crate) use crate::order_indices as indices;
    }
}
#[path = "../../game/src/internal/config/rules.rs"]
mod rules;
use rules::{Difficulty, Parser, assign};
use std::ffi::c_void;
type Context = *mut c_void;
#[repr(C)]
#[derive(Clone, Copy)]
struct Text {
    ptr: *const u8,
    len: usize,
}
impl Text {
    const EMPTY: Self = Self {
        ptr: std::ptr::null(),
        len: 0,
    };
    fn new(s: &[u8]) -> Self {
        Self {
            ptr: s.as_ptr(),
            len: s.len(),
        }
    }
    fn bytes(&self) -> &[u8] {
        if self.len == 0 {
            return &[];
        }
        // SAFETY: the bridge keeps strings alive for each synchronous call.
        // A stream line is consumed before reading the next one.
        unsafe { std::slice::from_raw_parts(self.ptr, self.len) }
    }
}
#[repr(C)]
struct Sink {
    ctx: Context,
    put: extern "C" fn(Context, Text),
}
impl Sink {
    fn send(&self, bytes: &[u8]) {
        (self.put)(self.ctx, Text::new(bytes));
    }
}
type Write = extern "C" fn(Context, i32, Text, Text);

#[unsafe(no_mangle)]
extern "C" fn lich_config_parse(
    ctx: Context,
    fill: bool,
    shadow: bool,
    next: extern "C" fn(Context, &mut Text) -> i32,
    primary_contains: extern "C" fn(Context, Text) -> i32,
    insert: extern "C" fn(Context, bool, Text, Text, i32),
) {
    let mut parser = Parser::default();
    let mut line = Text::EMPTY;
    while next(ctx, &mut line) != 0 {
        // Even shadow defaults compare against the ordinary map.
        let skip = |key: &[u8]| fill && primary_contains(ctx, Text::new(key)) != 0;
        if let Some((key, value, order)) = parser.decode(line.bytes(), skip) {
            insert(ctx, shadow, Text::new(key), Text::new(value), order);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Line {
    key: Text,
    value: Text,
    order: i32,
}
#[unsafe(no_mangle)]
extern "C" fn lich_config_save(
    ptr: *mut Line,
    len: usize,
    _legacy_sort: extern "C" fn(*mut Line, usize),
    sink: Sink,
) {
    if len == 0 {
        return;
    }
    // Each pointer remains valid through the synchronous save. Do not ask
    // the C++ fixture to sort. Verify the client's actual tie ordering.
    let rows: Vec<_> = unsafe { std::slice::from_raw_parts(ptr, len) }
        .iter()
        .map(|row| rules::Line {
            key: row.key.bytes(),
            value: row.value.bytes(),
            order: row.order,
        })
        .collect();
    sink.send(&rules::encode(&rows));
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Setting {
    key: Text,
    expected: Text,
    current: Text,
    preset: i32,
}

fn borrow(rows: &[Setting]) -> Vec<rules::Setting<'_>> {
    rows.iter()
        .map(|r| rules::Setting {
            key: r.key.bytes(),
            expected: r.expected.bytes(),
            current: r.current.bytes(),
            preset: r.preset,
        })
        .collect()
}

#[unsafe(no_mangle)]
extern "C" fn lich_config_defaults(ctx: Context, write: Write) {
    rules::defaults(|slot, key, val| write(ctx, slot as i32, Text::new(key), Text::new(val)));
}
#[unsafe(no_mangle)]
extern "C" fn lich_config_graphics(ptr: *const Setting, len: usize, out: Sink) {
    if len == 0 {
        out.send(rules::graphics(&[]).as_bytes());
        return;
    }
    // SAFETY: adapter owns an immutable vector and the strings in its maps.
    let rows = unsafe { std::slice::from_raw_parts(ptr, len) };
    out.send(rules::graphics(&borrow(rows)).as_bytes());
}
#[unsafe(no_mangle)]
extern "C" fn lich_config_set_graphics(
    ptr: *const Setting,
    len: usize,
    name: Text,
    ctx: Context,
    write: Write,
) {
    if len == 0 {
        return;
    }
    // SAFETY: each key and expected value belongs to the separate preset
    // maps. Finish reading the active config before modifying any strings.
    let rows = unsafe { std::slice::from_raw_parts(ptr, len) };
    for (key, value) in rules::changes(&borrow(rows), name.bytes()) {
        write(ctx, 0, Text::new(key), Text::new(value));
    }
}

#[unsafe(no_mangle)]
extern "C" fn lich_config_names(difficulty: bool, out: Sink) {
    rules::names(difficulty, |name| out.send(name.as_bytes()));
}
#[unsafe(no_mangle)]
extern "C" fn lich_config_difficulty(value: Difficulty, ledge: bool, floor: bool, out: Sink) {
    out.send(value.label(ledge, floor).as_bytes());
}
#[unsafe(no_mangle)]
extern "C" fn lich_config_set_difficulty(name: Text, ledge: bool, ctx: Context, write: Write) {
    assign(name.bytes(), ledge, |key, value| {
        write(
            ctx,
            0,
            Text::new(key.as_bytes()),
            Text::new(value.as_bytes()),
        )
    });
}
