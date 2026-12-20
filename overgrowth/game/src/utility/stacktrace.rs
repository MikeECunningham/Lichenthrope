//! Diagnostic stack traces for the error log and the debug overlay.
//! Resolve regular executable symbols as well as dynamic imports.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
use crate::{Ptr, text};
use std::backtrace::Backtrace;

#[inline(never)]
fn capture() -> String {
    let trace = Backtrace::force_capture().to_string();
    let mut out = String::new();
    let mut frames = 0;
    for line in trace.lines() {
        if line
            .trim_start()
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_digit)
        {
            if frames == 20 {
                break;
            }
            frames += 1;
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

pub(crate) unsafe fn generate_stacktrace(dst: Ptr) {
    let message = capture();
    unsafe {
        text::from_bytes(dst, message.as_ptr().cast_mut(), message.len() as u64);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn resolves_game_frames_without_export_dynamic() {
        let trace = super::capture();
        assert!(trace.contains("stacktrace::capture"), "{trace}");
        assert!(trace.ends_with('\n'));
        assert!(!trace.lines().any(|s| s.trim_start().starts_with("20:")));
    }
}
