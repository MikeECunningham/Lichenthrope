// SPDX-License-Identifier: Apache-2.0
//! Prepare one private NPC script environment during the gap between spawns.
//! The actor address is final because host properties refer to its fields.
//! It has no ID, AI, collision, RNG calls or gameplay globals until the normal
//! spawn tick. Readiness is a performance hint and never delays a request.
use super::*;
use crate::scripting::angelscript::{
    ascontext, ascrashdump, asmodule::bytecode::preload::Blueprint,
};
use std::{cell::Cell, thread::JoinHandle};

struct Private {
    actor: Ptr,
    blueprint: Blueprint,
    worker: Option<JoinHandle<bool>>,
}
impl Drop for Private {
    fn drop(&mut self) {
        if let Some(job) = self.worker.take() {
            let _ = job.join();
        }
        if !self.actor.is_null() {
            unsafe { view::allocations::lich_delete_scene_object(self.actor) }
        }
    }
}

#[derive(Default)]
struct Pool {
    scene: Ptr,
    next: Option<Private>,
    delay: u8,
    demand: bool,
    disabled: bool,
    trace: bool,
}

thread_local! {
    static POOL: Cell<Pool> = Cell::default();
    // add_description can call into other scripts before Initialize. Claim
    // the prepared module only for the exact actor being added.
    static CLAIM: Cell<Option<(Ptr, Blueprint)>> = const { Cell::new(None) };
}

pub(crate) fn clear(scene: Ptr) {
    POOL.with(|slot| {
        let pool = slot.take();
        if pool.scene != scene {
            slot.set(pool);
        }
    });
}

unsafe fn blueprint(scene: Ptr) -> Option<Blueprint> {
    unsafe {
        let level = scene.add(SCENE_GRAPH_LEVEL).cast::<Ptr>().read();
        if level.is_null() {
            return None;
        }
        let npc = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let name = npc.create(|dst| ffi::level_get_npc_script(dst, level, NULL));
        let assembled = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let file =
            assembled.create(|dst| ffi::assemble_path(dst, ffi::global_script_dir_path(), name));
        let path = std::pin::pin!(Storage::<4108>::new(None));
        let path = path.create(|dst| {
            crate::internal::filesystem::find_file_path(
                dst,
                file,
                (K_DATA_PATHS | K_MOD_PATHS) as i32,
                false,
            )
        });
        Blueprint::lookup(path)
    }
}

// Bind only the registration surface. The object never enters the level.
unsafe fn register(scene: Ptr) -> (Ptr, Ptr) {
    unsafe {
        let actor = view::factory::movement_object();
        let owner = actor.add(OBJECT_SCENEGRAPH).cast::<Ptr>();
        owner.write(scene);
        bind_actor_script(actor);
        owner.write(NULL);
        let context = actor.add(MOVEMENT_OBJECT_AS_CONTEXT).cast::<Ptr>().read();
        // A crash dump must never walk the loader's private module.
        ascrashdump::deregister_angelscript_context(context);
        (actor, context.add(AS_CONTEXT_MODULE))
    }
}

pub(crate) unsafe fn preload_controller(scene: Ptr, name: Ptr) {
    if debug_vm() || std::env::var_os("LICH_DISABLE_WAVE_CACHE").is_some() {
        return;
    }
    unsafe {
        let text = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let full = text.create(|dst| ffi::assemble_path(dst, ffi::global_script_dir_path(), name));
        let mut path = crate::AssetPath::default();
        let resolved = (&raw mut path).cast();
        crate::internal::filesystem::find_file_path(
            resolved,
            full,
            (K_DATA_PATHS | K_MOD_PATHS) as i32,
            false,
        );
        if !path.valid() || Blueprint::lookup(resolved).is_some() {
            return;
        }
        let (actor, module) = register(scene);
        let compiled = Blueprint::compile(module, resolved);
        view::allocations::lich_delete_scene_object(actor);
        if std::env::var_os("LICH_TRACE_SPAWN").is_some() {
            eprintln!(
                "Spawn controller cached {compiled} {}",
                String::from_utf8_lossy(crate::text::bytes(name))
            );
        }
    }
}

unsafe fn prepare(scene: Ptr, blueprint: Blueprint) -> Option<Private> {
    unsafe {
        let (actor, module) = register(scene);
        let mut idle = Private {
            actor,
            blueprint,
            worker: None,
        };
        idle.worker = Some(idle.blueprint.start(module)?);
        Some(idle)
    }
}

fn debug_vm() -> bool {
    crate::globals::ASDEBUGGER_ENABLED.get() || crate::globals::ASPROFILER_ENABLED.get()
}

/// Registration binds the scene's services, so this stage stays on the game
/// thread. Keep it off the expensive spawn tick and off the first map tick.
pub(crate) unsafe fn pump(scene: Ptr) {
    POOL.with(|slot| {
        let mut state = slot.take();
        if state.scene != scene {
            state = Pool {
                scene,
                delay: 4,
                demand: unsafe { ffi::online_is_survival_mode(ffi::online_instance()) },
                disabled: std::env::var_os("LICH_DISABLE_SPAWN_RESERVE").is_some()
                    || std::env::var_os("LICH_DISABLE_WAVE_CACHE").is_some(),
                trace: std::env::var_os("LICH_TRACE_SPAWN").is_some(),
                ..Pool::default()
            };
        }
        if !state.disabled && state.demand && state.next.is_none() && !debug_vm() {
            if state.delay != 0 {
                state.delay -= 1;
            } else {
                state.demand = false;
                if let Some(code) = unsafe { blueprint(scene) } {
                    state.next = unsafe { prepare(scene, code) };
                    if state.trace {
                        eprintln!("Spawn reserve preparing {}", state.next.is_some());
                    }
                }
            }
        }
        slot.set(state);
    });
}

pub(crate) struct Claim;
impl Drop for Claim {
    fn drop(&mut self) {
        CLAIM.set(None);
    }
}

/// Call only for a non-loading movement descriptor. Return None on a cache
/// miss, including a request that would otherwise block on the worker.
pub(crate) unsafe fn describe(scene: Ptr, desc: Ptr) -> Option<(Ptr, Claim)> {
    let mut idle = POOL.with(|slot| {
        let mut state = slot.take();
        let mut result = None;
        if state.scene == scene && !state.disabled {
            state.demand = true;
            state.delay = 2;
            if state
                .next
                .as_ref()
                .and_then(|v| v.worker.as_ref())
                .is_some_and(JoinHandle::is_finished)
            {
                result = state.next.take();
            }
        }
        slot.set(state);
        result
    })?;
    if !idle.worker.take()?.join().unwrap_or(false) || debug_vm() {
        return None;
    }
    unsafe {
        // SetFromDesc must see a fresh actor. In particular, SetScriptParams
        // must not invoke the script's SetParameters before Init.
        let slot = idle.actor.add(MOVEMENT_OBJECT_AS_CONTEXT).cast::<Ptr>();
        let context = slot.replace(NULL);
        let valid = movement_object_set_from_desc(idle.actor, desc);
        slot.write(context);
        if !valid {
            return Some((NULL, Claim));
        }
        let actor = std::mem::replace(&mut idle.actor, NULL);
        CLAIM.set(Some((actor, idle.blueprint.clone())));
        Some((actor, Claim))
    }
}

pub(super) unsafe fn activate(actor: Ptr, path: Ptr) -> bool {
    let Some((owner, code)) = CLAIM.take() else {
        return false;
    };
    if actor != owner {
        CLAIM.set(Some((owner, code)));
        return false;
    }
    unsafe {
        let slot = actor.add(MOVEMENT_OBJECT_AS_CONTEXT);
        let ctx = slot.cast::<Ptr>().read();
        ascrashdump::register_angelscript_context(c_text(c"movement_object"), ctx);
        let ok =
            code.activate(ctx.add(AS_CONTEXT_MODULE), path) && ascontext::finish_load(ctx, path);
        if !ok {
            // A custom controller, hot edit or invalidated cache gets the
            // exact same fresh VM and error handling as an ordinary spawn.
            ffi::unique_ptr_reset_2(slot, NULL);
        }
        if std::env::var_os("LICH_TRACE_SPAWN").is_some() {
            eprintln!("Spawn reserve activated {ok}");
        }
        ok
    }
}
