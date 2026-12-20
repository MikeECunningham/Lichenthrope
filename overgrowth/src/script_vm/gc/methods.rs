//! Collector callbacks on registered script types. Altered from AngelScript
//! 2.32 as_gc.cpp, Copyright (c) 2003–2017 Andreas Jonsson. See ../LICENSE.
//! A callback can run arbitrary script, release another object or change
//! the engine's function table. Never retain a slot across two callbacks.
use super::*;
use std::ffi::{CStr, CString, c_char};

unsafe extern "C-unwind" {
    #[link_name = "_ZNK15asCScriptEngine16CallObjectMethodEPvi"]
    fn behavior(engine: Ptr, object: Ptr, id: i32);
    #[link_name = "_ZNK15asCScriptEngine16CallObjectMethodEPvS0_i"]
    fn visit(engine: Ptr, object: Ptr, target: Ptr, id: i32);
    #[link_name = "_ZNK15asCScriptEngine22CallObjectMethodRetIntEPvi"]
    fn read_count(engine: Ptr, object: Ptr, id: i32) -> i32;
    #[link_name = "_ZNK15asCScriptEngine23CallObjectMethodRetBoolEPvi"]
    fn get_flag(engine: Ptr, object: Ptr, id: i32) -> bool;
    #[link_name = "_ZNK15asCScriptObject7ReleaseEv"]
    fn script_release(object: Ptr) -> i32;
    #[link_name = "_ZN15asCScriptObject14CallDestructorEv"]
    fn script_destructor(object: Ptr);
    #[link_name = "_ZNK11asCTypeInfo7GetNameEv"]
    fn type_name(ty: Ptr) -> *const c_char;
    #[link_name = "_ZNK17asCScriptFunction7GetNameEv"]
    fn function_name(f: Ptr) -> *const c_char;
    #[link_name = "_ZN15asCScriptEngine12WriteMessageEPKcii10asEMsgTypeS1_"]
    fn message(
        engine: Ptr,
        section: *const c_char,
        row: i32,
        col: i32,
        kind: i32,
        text: *const c_char,
    ) -> i32;
}

pub(super) unsafe fn invalid(engine: Ptr) {
    unsafe {
        message(
            engine,
            c"".as_ptr(),
            0,
            0,
            0,
            c"AddScriptObjectToGC called with null pointer".as_ptr(),
        );
    }
}

impl Entry {
    fn id(self, offset: usize) -> i32 {
        // SAFETY: the collector owns this reference and a live object
        // retains its type. The SDK checks all behavior offsets at build.
        unsafe { field(self.ty, offset) }
    }

    fn script(self) -> bool {
        unsafe { field::<u32>(self.ty, FLAGS) & SCRIPT_OBJECT != 0 }
    }

    pub(super) fn call(self, engine: Ptr, offset: usize) {
        unsafe { behavior(engine, self.object, self.id(offset)) }
    }

    pub(super) fn count(self, engine: Ptr) -> Option<i32> {
        let id = self.id(GC_REFS);
        (id != 0).then(|| unsafe { read_count(engine, self.object, id) })
    }

    pub(super) fn release_last(self, engine: Ptr) -> bool {
        if self.script() {
            // A destructor can re-publish this object. Give the collector
            // back its own reference before retrying the sweep.
            if unsafe { script_release(self.object) } > 0 {
                self.call(engine, ADDREF);
                return false;
            }
        } else {
            self.call(engine, RELEASE);
        }
        true
    }

    pub(super) fn marked(self, engine: Ptr) -> bool {
        unsafe { get_flag(engine, self.object, self.id(GC_MARKED)) }
    }

    pub(super) fn edges(self, engine: Ptr) {
        unsafe { visit(engine, self.object, engine, self.id(GC_ENUM)) }
    }

    pub(super) fn unlink(self, engine: Ptr) {
        // The destructor must see the handles before we clear their edges.
        if self.script() {
            unsafe { script_destructor(self.object) };
        }
        unsafe { visit(engine, self.object, engine, self.id(GC_BREAK)) }
    }

    fn available(self, engine: Ptr, offset: usize) -> bool {
        // The engine may already have discarded the behavior on shutdown.
        unsafe {
            let id = self.id(offset) as u32;
            let (table, len) = array(engine, FUNCTIONS);
            id > 0 && id < len && !table.cast::<Ptr>().add(id as usize).read().is_null()
        }
    }

    pub(super) fn report(self, engine: Ptr) {
        let refs = if self.available(engine, GC_REFS) {
            self.count(engine).unwrap_or(0)
        } else {
            0
        };
        self.warn(engine, Some(refs.saturating_sub(1)));
        if self.available(engine, RELEASE) {
            self.call(engine, RELEASE);
        }
    }

    pub(super) fn warn(self, engine: Ptr, refs: Option<i32>) {
        let send = |kind, text| {
            if let Ok(line) = CString::new(text) {
                unsafe {
                    message(engine, c"".as_ptr(), 0, 0, kind, line.as_ptr());
                }
            }
        };
        let name = unsafe { CStr::from_ptr(type_name(self.ty)) }
            .to_string_lossy()
            .into_owned();
        let seq = self.sequence as i32;
        let prefix = format!("Object {{{seq}}}. GC cannot destroy an object of type '{name}'");
        let Some(count) = refs else {
            send(
                0,
                format!("{prefix} as it doesn't know how many references to there are."),
            );
            return;
        };
        send(
            0,
            format!("{prefix} as it can't see all references. Current ref count is {count}."),
        );
        if name == "$func" {
            let label = unsafe { CStr::from_ptr(function_name(self.object)) }.to_string_lossy();
            let kind = unsafe { field::<i32>(self.object, KIND) };
            send(
                2,
                format!(
                    "The function in previous message is named '{label}'. The func type is {kind}"
                ),
            );
        } else if name == "$obj" {
            let name = unsafe { CStr::from_ptr(type_name(self.object)) }.to_string_lossy();
            send(
                2,
                format!("The builtin type in previous message is named '{name}'"),
            );
        }
    }
}
