// SPDX-License-Identifier: Apache-2.0
//! Relocate a private movement module before a spawn. Only the immutable
//! output of a successful local compile qualifies. Never compile from disk,
//! resolve paths, run initializers or enter the scene on the worker.
use super::*;
use crate::dispatch::script;
use std::sync::{Arc, atomic::AtomicPtr};
use std::thread::{Builder, JoinHandle};

const INIT_GLOBALS_AFTER_BUILD: u32 = 9;

use lichenthrope_language::host::as_thread_cleanup as asThreadCleanup;

#[derive(Clone)]
pub(crate) struct Blueprint(Arc<Image>);

impl Blueprint {
    /// A mod has explicitly declared an actor for this level. Compile the
    /// actor's controller in its own disposable VM on the loading thread.
    /// No init functions, global constructors, hooks or gameplay bindings
    /// are executed. Failed builds leave diagnostics to the normal loader.
    pub(crate) unsafe fn compile(module: Ptr, path: Ptr) -> bool {
        unsafe {
            let file = ffi::script_file_util_get_script_file(path);
            if file.is_null() {
                return false;
            }
            let contents = file.add(SCRIPT_FILE_CONTENTS);
            let source = crate::text::bytes(contents);
            let hash = file.add(SCRIPT_FILE_HASH).cast::<u64>().read();
            let Some(key) = key(module, path, hash) else {
                return false;
            };
            let script = module.add(AS_MODULE_MODULE).cast::<Ptr>().read();
            let engine = script::module_get_engine(script);
            let errors = module
                .add(AS_MODULE_ACTIVE_ANGELSCRIPT_ERROR_STRING)
                .cast::<Ptr>()
                .read();
            if errors.is_null()
                || source.is_empty()
                || source.len() > LIMIT
                || script::engine_set_engine_property(engine, INIT_GLOBALS_AFTER_BUILD, 0) < 0
            {
                return false;
            }
            ffi::basic_string_clear(errors);
            if ffi::as_i_script_module_add_script_section(
                script,
                c_text(c"script"),
                source.as_ptr().cast_mut(),
                source.len() as u64,
            ) < 0
                || ffi::as_i_script_module_build(script) < 0
                || !view::characters(errors).is_empty()
            {
                return false;
            }
            remember(module, key, contents);
            Self::lookup(path).is_some()
        }
    }

    pub(crate) unsafe fn lookup(path: Ptr) -> Option<Self> {
        let name = unsafe { std::ffi::CStr::from_ptr(ffi::path_get_full_path(path).cast()) };
        let cache = MOVEMENT.lock().unwrap_or_else(|p| p.into_inner());
        cache
            .0
            .iter()
            .find(|e| e.key.path == name.to_bytes())
            .map(|e| Self(e.data.clone()))
    }

    /// The owner must keep this newly registered VM private and join the
    /// job before activating, replacing or destroying that VM. No live
    /// actor, context, asset handle or game callback is sent to this thread.
    pub(crate) unsafe fn start(&self, module: Ptr) -> Option<JoinHandle<bool>> {
        let script = unsafe { module.add(AS_MODULE_MODULE).cast::<Ptr>().read() };
        let engine = unsafe { script::module_get_engine(script) };
        if unsafe { script::engine_set_engine_property(engine, INIT_GLOBALS_AFTER_BUILD, 0) } < 0 {
            return None;
        }
        let mut module = AtomicPtr::new(script);
        let bytes = self.0.clone();
        Builder::new()
            .name("NPC bytecode".into())
            .spawn(move || unsafe {
                let ok = read_image(*module.get_mut(), &bytes);
                asThreadCleanup();
                ok
            })
            .ok()
    }

    /// An actor can override the map's script. Edits to a mounted include
    /// can also change the source in between the forecast and the spawn.
    pub(crate) unsafe fn activate(&self, module: Ptr, path: Ptr) -> bool {
        unsafe {
            let file = ffi::script_file_util_get_script_file(path);
            let hash = file.add(SCRIPT_FILE_HASH).cast::<u64>().read();
            let Some(key) = key(module, path, hash) else {
                return false;
            };
            let Some(found) = MOVEMENT
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .read(&key, crate::text::bytes(file.add(SCRIPT_FILE_CONTENTS)))
            else {
                return false;
            };
            if !Arc::ptr_eq(&found, &self.0) {
                return false;
            }
            let script = module.add(AS_MODULE_MODULE).cast::<Ptr>().read();
            let engine = script::module_get_engine(script);
            if script::engine_set_engine_property(engine, INIT_GLOBALS_AFTER_BUILD, 1) < 0 {
                return false;
            }
            module
                .add(AS_MODULE_SCRIPT_FILE_PTR)
                .cast::<Ptr>()
                .write(file);
            module.add(AS_MODULE_MODIFIED).cast::<i64>().write(
                file.add(SCRIPT_FILE_LATEST_MODIFICATION)
                    .cast::<i64>()
                    .read(),
            );
            // The cache lock must be gone: a global constructor may spawn
            // another actor, look up its script or even edit the mount table.
            if script::module_reset_global_vars_default(script) < 0 {
                return false;
            }
            ffi::path_assign_2(module.add(AS_MODULE_SCRIPT_PATH), path);
            true
        }
    }
}
