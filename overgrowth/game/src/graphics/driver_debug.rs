// SPDX-License-Identifier: Apache-2.0
//! The driver may call back synchronously inside a GL command. Never borrow the
//! shader, vertex layout or buffer registry to explain an error from that call.
use super::drivers::api::*;
use crate::json::jsoncpp::Value;
use std::{
    backtrace::Backtrace,
    cell::Cell,
    collections::BTreeMap,
    ffi::{CString, c_char, c_void},
    panic::Location,
    sync::Mutex,
};

#[derive(Clone, Copy, Debug)]
pub(super) enum Binding {
    Vertex { program: i32, vao: u32, slot: u32 },
    Index { program: i32, vao: u32 },
    Uniform { slot: u32 },
    Transfer(&'static str),
}
#[derive(Clone, Copy)]
struct Operation {
    binding: Binding,
    buffer: u32,
    site: &'static Location<'static>,
}
thread_local! {
    static CURRENT: Cell<Option<Operation>> = const { Cell::new(None) };
}

impl Operation {
    fn describe(self) -> String {
        let which = match self.binding {
            Binding::Vertex { program, vao, slot } => {
                format!("vertex slot {slot}, program {program}, VAO {vao}")
            }
            Binding::Index { program, vao } => format!("indices, program {program}, VAO {vao}"),
            Binding::Uniform { slot } => format!("uniform slot {slot}"),
            Binding::Transfer(operation) => operation.to_owned(),
        };
        format!(
            "Binding buffer {} for {which} at {}",
            self.buffer, self.site
        )
    }
}

// A rejected binding won't reach the driver callback. Preserve its source
// in the same game log as real driver messages, including on GUI-only builds.
#[cold]
pub(super) fn rejected(binding: Binding, buffer: u32, site: &'static Location<'static>) {
    let op = Operation {
        binding,
        buffer,
        site,
    };
    let text = format!("Skipping unrecognized GL buffer. {}", op.describe());
    if problems().note(DEBUG_TYPE_ERROR, 0, &text) {
        crate::logging::Line::new(8, b"__", b"driver_debug.rs", line!() as i32)
            .bytes(text.as_bytes())
            .newline();
    }
}

#[inline]
pub(super) fn binding<R>(
    binding: Binding,
    buffer: u32,
    site: &'static Location<'static>,
    bind: impl FnOnce() -> R,
) -> R {
    struct Restore(Option<Operation>);
    impl Drop for Restore {
        fn drop(&mut self) {
            CURRENT.set(self.0);
        }
    }
    let _restore = Restore(CURRENT.replace(Some(Operation {
        binding,
        buffer,
        site,
    })));
    bind()
}

struct Problems {
    alive: bool,
    count: i32,
    messages: BTreeMap<String, i32>,
}
impl Problems {
    const fn new() -> Self {
        Self {
            alive: false,
            count: 0,
            messages: BTreeMap::new(),
        }
    }
    /// Return true on the first occurrence of a retained error. Cap storage
    /// independently of the total count when a driver repeats an error.
    fn note(&mut self, kind: u32, id: u32, text: &str) -> bool {
        if !matches!(
            kind,
            DEBUG_TYPE_ERROR | DEBUG_TYPE_UNDEFINED_BEHAVIOR | DEBUG_TYPE_DEPRECATED_BEHAVIOR
        ) {
            return false;
        }
        self.count = self.count.saturating_add(1);
        let key = format!("{id}: {}", &text[..text.floor_char_boundary(200)]);
        if self.messages.len() >= 64 && !self.messages.contains_key(&key) {
            return false;
        }
        let seen = self.messages.entry(key).or_default();
        *seen = seen.saturating_add(1);
        kind == DEBUG_TYPE_ERROR && *seen == 1
    }
    fn snapshot(&self, out: &mut Value) {
        *out.member(b"alive") = Value::boolean(self.alive);
        *out.member(b"count") = Value::integer(self.count);
        let mut list = Value::array();
        for (key, &count) in &self.messages {
            let mut entry = Value::object();
            *entry.member(b"message") = Value::string(key.as_bytes());
            *entry.member(b"count") = Value::integer(count);
            list.push(entry);
        }
        *out.member(b"problems") = list;
    }
}

fn problems() -> std::sync::MutexGuard<'static, Problems> {
    static LOG: Mutex<Problems> = Mutex::new(Problems::new());
    LOG.lock().unwrap_or_else(|e| e.into_inner())
}
pub(crate) fn count() -> i32 {
    problems().count
}
pub(crate) fn snapshot(out: &mut Value) {
    problems().snapshot(out)
}

fn label(value: u32) -> &'static str {
    match value {
        DEBUG_SOURCE_API => "API",
        DEBUG_SOURCE_WINDOW_SYSTEM => "Window System",
        DEBUG_SOURCE_SHADER_COMPILER => "Shader Compiler",
        DEBUG_SOURCE_THIRD_PARTY => "Third Party",
        DEBUG_SOURCE_APPLICATION => "Application",
        DEBUG_TYPE_ERROR => "Error",
        DEBUG_TYPE_DEPRECATED_BEHAVIOR => "Deprecated Behavior",
        DEBUG_TYPE_UNDEFINED_BEHAVIOR => "Undefined Behavior",
        DEBUG_TYPE_PORTABILITY => "Portability",
        DEBUG_TYPE_PERFORMANCE => "Performance",
        DEBUG_TYPE_MARKER => "Marker",
        DEBUG_SEVERITY_HIGH => "High",
        DEBUG_SEVERITY_MEDIUM => "Medium",
        DEBUG_SEVERITY_LOW => "Low",
        DEBUG_SEVERITY_NOTIFICATION => "Notification",
        _ => "Other",
    }
}

fn receive(source: u32, kind: u32, id: u32, severity: u32, bytes: &[u8]) {
    match (source, kind, id) {
        (DEBUG_SOURCE_APPLICATION, DEBUG_TYPE_MARKER, 20303) => {
            problems().alive = true;
            return;
        }
        (DEBUG_SOURCE_API, DEBUG_TYPE_OTHER, 131185)
        | (DEBUG_SOURCE_API, _, 131186)
        | (DEBUG_SOURCE_API, DEBUG_TYPE_PERFORMANCE, 131218 | 2 | 131154) => return,
        _ => {}
    }
    let msg = String::from_utf8_lossy(bytes);
    // Release the lock before any log write, stack walk or dialog.
    let description = CURRENT
        .try_with(Cell::get)
        .ok()
        .flatten()
        .map(Operation::describe);
    let first = match &description {
        Some(op) => problems().note(kind, id, &format!("{op}\n{msg}")),
        None => problems().note(kind, id, &msg),
    };
    let mut details = format!(
        "Source: {}\nType: {}\nID: {id}\nSeverity: {}\n{msg}",
        label(source),
        label(kind),
        label(severity)
    );
    if let Some(op) = description {
        details.push('\n');
        details.push_str(&op);
    }
    crate::logging::Line::new(8, b"__", b"driver_debug.rs", line!() as i32)
        .bytes(details.as_bytes())
        .newline();
    if first {
        crate::logging::Line::new(16, b"__", b"driver_debug.rs", line!() as i32)
            .bytes(
                format!(
                    "OpenGL driver error call stack for {id}\n{}",
                    Backtrace::force_capture()
                )
                .as_bytes(),
            )
            .newline();
    }
    if crate::globals::OPENGL_CALLBACK_ERROR_DIALOG.get()
        && let Ok(body) = CString::new(details)
    {
        // SAFETY: both NUL-terminated strings live through the dialog call.
        unsafe {
            crate::internal::printing::prompt(
                crate::storage::c_text(c"GL debug error"),
                body.as_ptr().cast_mut().cast(),
            );
        }
    }
}

extern "system" fn callback(
    source: u32,
    kind: u32,
    id: u32,
    severity: u32,
    length: i32,
    message: *const c_char,
    _user: *mut c_void,
) {
    if message.is_null() || length < 0 {
        return;
    }
    // SAFETY: the driver supplies exactly length bytes valid during the
    // callback. Some implementations don't include a trailing NUL.
    let bytes = unsafe { std::slice::from_raw_parts(message.cast(), length as usize) };
    receive(
        source,
        kind,
        id,
        severity,
        bytes.strip_suffix(&[0]).unwrap_or(bytes),
    );
}

extern "system" fn amd(
    id: u32,
    category: u32,
    severity: u32,
    length: i32,
    message: *const c_char,
    user: *mut c_void,
) {
    let (source, kind) = match category {
        DEBUG_CATEGORY_API_ERROR_AMD => (DEBUG_SOURCE_API, DEBUG_TYPE_ERROR),
        DEBUG_CATEGORY_DEPRECATION_AMD => (DEBUG_SOURCE_API, DEBUG_TYPE_DEPRECATED_BEHAVIOR),
        DEBUG_CATEGORY_UNDEFINED_BEHAVIOR_AMD => (DEBUG_SOURCE_API, DEBUG_TYPE_UNDEFINED_BEHAVIOR),
        DEBUG_CATEGORY_PERFORMANCE_AMD => (DEBUG_SOURCE_API, DEBUG_TYPE_PERFORMANCE),
        DEBUG_CATEGORY_WINDOW_SYSTEM_AMD => (DEBUG_SOURCE_WINDOW_SYSTEM, DEBUG_TYPE_OTHER),
        DEBUG_CATEGORY_SHADER_COMPILER_AMD => (DEBUG_SOURCE_SHADER_COMPILER, DEBUG_TYPE_OTHER),
        DEBUG_CATEGORY_APPLICATION_AMD => (DEBUG_SOURCE_APPLICATION, DEBUG_TYPE_OTHER),
        _ => (DEBUG_SOURCE_OTHER, DEBUG_TYPE_OTHER),
    };
    callback(source, kind, id, severity, length, message, user)
}

/// The game config and the GL function table for this context are live.
pub(super) unsafe fn install() {
    use crate::{globals, internal::config::lookup::boolean};
    use std::ptr;
    // SAFETY: the caller has selected a current GL context. Register only
    // callbacks whose extension and entry points are present on this driver.
    unsafe {
        let debug = boolean("gl_debug");
        globals::OPENGL_CALLBACK_ERROR_DIALOG
            .set(!debug && boolean("opengl_callback_error_dialog"));
        if !debug && !boolean("opengl_callback_errors") {
            return;
        }
        problems().alive = false;
        super::drivers::gl(|gl| {
            if (globals::global_gl_khr_debug() || globals::global_gl_version_4_3())
                && gl.DebugMessageCallback.is_loaded()
                && gl.DebugMessageInsert.is_loaded()
            {
                gl.DebugMessageCallback(Some(callback), ptr::null());
                gl.Enable(DEBUG_OUTPUT);
                gl.Enable(DEBUG_OUTPUT_SYNCHRONOUS);
                gl.DebugMessageInsert(
                    DEBUG_SOURCE_APPLICATION,
                    DEBUG_TYPE_MARKER,
                    20303,
                    DEBUG_SEVERITY_HIGH,
                    -1,
                    c"Lichenthrope GL debug output check".as_ptr(),
                );
            } else if globals::global_gl_arb_debug_output()
                && gl.DebugMessageCallbackARB.is_loaded()
            {
                gl.DebugMessageCallbackARB(Some(callback), ptr::null());
                gl.Enable(DEBUG_OUTPUT_SYNCHRONOUS);
            } else if globals::global_gl_amd_debug_output()
                && gl.DebugMessageCallbackAMD.is_loaded()
                && gl.DebugMessageEnableAMD.is_loaded()
            {
                gl.DebugMessageEnableAMD(0, 0, 0, ptr::null(), TRUE);
                gl.DebugMessageCallbackAMD(Some(amd), ptr::null_mut());
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn driver_flood_counts_every_error_with_bounded_utf8_keys() {
        let mut state = Problems::new();
        let text = "雪".repeat(90);
        assert!(!state.note(DEBUG_TYPE_PERFORMANCE, 1282, &text));
        assert!(state.note(DEBUG_TYPE_ERROR, 1282, &text));
        for id in 0..200 {
            state.note(DEBUG_TYPE_UNDEFINED_BEHAVIOR, id, "buffer");
        }
        assert!(!state.note(DEBUG_TYPE_ERROR, 1282, &text));
        assert_eq!(state.messages.len(), 64);
        assert_eq!(state.count, 202);
        assert_eq!(state.messages[&format!("1282: {}", &text[..198])], 2);
    }
    #[test]
    fn buffer_context_does_not_leak_across_operations() {
        let site = Location::caller();
        let describe = || CURRENT.get().unwrap().describe();
        binding(
            Binding::Index {
                program: 7,
                vao: 222,
            },
            200928384,
            site,
            || {
                assert!(describe().contains("200928384 for indices, program 7, VAO 222"));
                binding(Binding::Uniform { slot: 2 }, 8, site, || {
                    assert!(describe().contains("8 for uniform slot 2"));
                });
                assert!(describe().contains("200928384"));
            },
        );
        assert!(CURRENT.get().is_none());
    }
}
