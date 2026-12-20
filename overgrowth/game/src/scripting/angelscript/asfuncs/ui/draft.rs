// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
//! The shared text field is observable through the script API. It belongs
//! to the UI thread. Editing a caller's draft updates the shared one too.
use crate::{EngineText, gui::controls};
use lichenthrope_interface::Vec2;
use std::{borrow::Cow, cell::RefCell};

const CAPACITY: i32 = 262_144;
#[derive(Default)]
struct Draft {
    text: String,
    // SetTextBuf and GetTextBuf also accept non-UTF-8 engine strings.
    // Preserve their bytes until a widget actually edits the text.
    raw: Option<Vec<u8>>,
}

thread_local! { static DRAFT: RefCell<Draft> = RefCell::default(); }

fn terminated(bytes: &[u8]) -> &[u8] {
    bytes.split(|b| *b == 0).next().unwrap_or_default()
}

fn limit(capacity: i32) -> usize {
    capacity.clamp(1, CAPACITY) as usize - 1
}

impl Draft {
    fn set(&mut self, input: &[u8]) {
        let bytes = terminated(input);
        let text = String::from_utf8_lossy(bytes);
        self.raw = matches!(text, Cow::Owned(_))
            .then(|| bytes[..bytes.len().min(limit(CAPACITY))].to_vec());
        let n = text.floor_char_boundary(limit(CAPACITY));
        self.text.clear();
        self.text.push_str(&text[..n]);
    }
    fn bytes(&self) -> &[u8] {
        self.raw.as_deref().unwrap_or_else(|| self.text.as_bytes())
    }
    fn constrain(&mut self, n: usize) {
        self.raw = None;
        self.text.truncate(self.text.floor_char_boundary(n));
    }
    fn edit(&mut self, label: &[u8], capacity: i32, size: Option<Vec2>, flags: i32) -> bool {
        let label = String::from_utf8_lossy(terminated(label));
        let n = limit(capacity);
        self.constrain(n);
        let (changed, selection) = controls::with(|ui| {
            let changed = ui.edit(&label, &mut self.text, n, size, flags);
            (changed, size.and_then(|_| ui.selection(&self.text)))
        });
        if let Some((pos, a, b)) = selection {
            // SAFETY: The VM registers these three i32 properties at fixed
            // addresses. Only the UI thread accesses them during this call.
            unsafe {
                use crate::globals::*;
                global_imgui_text_input_cursor_pos()
                    .cast::<i32>()
                    .write(pos);
                global_imgui_text_input_selection_start()
                    .cast::<i32>()
                    .write(a);
                global_imgui_text_input_selection_end()
                    .cast::<i32>()
                    .write(b);
            }
        }
        changed
    }
}

// SAFETY: AngelScript supplies a live string for each input, writable
// uninitialized space for the return, and a live mutable string for inout.
// A mod may reuse the same string for the label and the draft. Read all
// inputs before taking an exclusive reference to the output.
pub(in super::super) unsafe extern "C" fn get(output: *mut EngineText) -> *mut EngineText {
    DRAFT.with_borrow(|draft| unsafe { EngineText::create(output, draft.bytes()) })
}
pub(in super::super) extern "C" fn set(text: &EngineText) {
    DRAFT.with_borrow_mut(|draft| draft.set(text.bytes()));
}
pub(in super::super) extern "C" fn input(label: &EngineText, flags: i32) -> bool {
    DRAFT.with_borrow_mut(|draft| draft.edit(label.bytes(), CAPACITY, None, flags))
}
pub(in super::super) extern "C" fn multiline(
    label: &EngineText,
    size: &[f32; 2],
    flags: i32,
) -> bool {
    DRAFT.with_borrow_mut(|draft| draft.edit(label.bytes(), CAPACITY, Some((*size).into()), flags))
}
unsafe fn edit(
    label: *const EngineText,
    value: *mut EngineText,
    capacity: i32,
    size: Option<Vec2>,
    flags: i32,
) -> bool {
    DRAFT.with_borrow_mut(|draft| {
        let changed = unsafe {
            draft.set((*value).bytes());
            draft.edit((*label).bytes(), capacity, size, flags)
        };
        // EnterReturnsTrue changes only the activation result. Clicking
        // Save must still see edits made before the focus change.
        let output = unsafe { &mut *value };
        if output.bytes() != draft.bytes() {
            output.set(draft.bytes());
        }
        changed
    })
}
pub(in super::super) unsafe extern "C" fn edit_one(
    label: *const EngineText,
    value: *mut EngineText,
    capacity: i32,
    flags: i32,
) -> bool {
    unsafe { edit(label, value, capacity, None, flags) }
}
pub(in super::super) unsafe extern "C" fn edit_many(
    label: *const EngineText,
    value: *mut EngineText,
    capacity: i32,
    size: &[f32; 2],
    flags: i32,
) -> bool {
    unsafe { edit(label, value, capacity, Some((*size).into()), flags) }
}

#[test]
fn shared_buffer_stops_at_nul_and_preserves_opaque_bytes_before_editing() {
    let mut text = Draft::default();
    text.set(b"example\0data");
    assert_eq!(text.bytes(), b"example");
    text.set(b"\xffx");
    assert_eq!(text.bytes(), b"\xffx");
    text.constrain(limit(4));
    assert_eq!(text.bytes(), "�".as_bytes());
    text.set(b"a");
    assert_eq!(text.bytes(), b"a");
}
#[test]
fn byte_limits_reserve_the_terminator_and_preserve_whole_characters() {
    let mut text = Draft::default();
    text.set("é🌿".as_bytes());
    text.constrain(limit(6));
    assert_eq!(text.bytes(), "é".as_bytes());
    text.constrain(limit(-3));
    assert_eq!(text.bytes(), b"");
    text.set("🌿".repeat(70_000).as_bytes());
    assert_eq!(text.bytes().len(), 262_140);
}
