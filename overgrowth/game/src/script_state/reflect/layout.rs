//! Checkpoints walk thousands of script globals, often multiple times in
//! one display frame. Resolve their declarations once per compiled module.
//! Retain only integer slots and type IDs. In particular a script object
//! stored by reference can move on restore, even without a recompilation.
use super::*;
use std::{cell::RefCell, collections::BTreeMap, ffi::CStr, rc::Rc};

#[derive(Clone, Copy)]
struct Slot {
    index: u32,
    id: i32,
    width: u8,
    actor_local: bool,
    fire_local: bool,
}

struct Layout {
    module: usize,
    count: u32,
    slots: Vec<Slot>,
    synced: Vec<Slot>,
    draw_clock: Option<u32>,
    fire: bool,
    audio_start: Option<u32>,
}
thread_local! {
    static LAYOUTS: RefCell<BTreeMap<usize, Rc<Layout>>> = const { RefCell::new(BTreeMap::new()) };
}

// ASContext owns its ASModule member. Invalidate before every compile,
// bytecode load or reattachment, even if it reuses an address and count.
pub(crate) fn forget_layout(as_module: *mut u8) {
    crate::main::engine::forget_observers(as_module);
    crate::scripting::angelscript::asmodule::variables::forget(as_module);
    let _ = LAYOUTS.try_with(|m| m.borrow_mut().remove(&as_module.addr()));
}

/// Only these types have a flat, fully initialized checkpoint image. An
/// arbitrary asOBJ_POD can contain a pointer or uninitialized padding.
///
/// # Safety
/// Supply the metadata returned by lich_ck_type while that module is live.
pub unsafe fn flat_width(kind: Kind) -> u8 {
    if kind.handle || kind.script {
        return 0;
    }
    let size = kind.size;
    if kind.name.is_null() {
        return if matches!(size, 1 | 2 | 4 | 8) {
            size as u8
        } else {
            0
        };
    }
    // SAFETY: called only with type metadata from this active module.
    if (1..=64).contains(&size)
        && (kind.enumeration
            || matches!(
                unsafe { CStr::from_ptr(kind.name) }.to_bytes(),
                b"vec2"
                    | b"vec3"
                    | b"vec4"
                    | b"mat3"
                    | b"mat4"
                    | b"ivec2"
                    | b"ivec3"
                    | b"ivec4"
                    | b"quaternion"
                    | b"BoneTransform"
            ))
    {
        size as u8
    } else {
        0
    }
}

fn local(name: &[u8]) -> bool {
    // Actor-only renderer handles and a presentation timestamp.
    matches!(
        name,
        b"shadow_id" | b"lf_shadow_id" | b"rf_shadow_id" | b"fire_object_id" | b"last_game_time"
    )
}

unsafe fn plan(context: Handle, module: Ptr, count: u32) -> Rc<Layout> {
    let mut slots = Vec::with_capacity(count as usize);
    let mut synced = Vec::new();
    let mut draw_clock = None;
    let mut light = false;
    let mut ribbons = false;
    let mut audio_start = None;
    let mut sizes = BTreeMap::new();
    for index in 0..count {
        let mut name: *const c_char = std::ptr::null();
        let mut id = 0;
        let mut constant = true;
        if unsafe {
            vm::module_get_global_var(
                module,
                index,
                (&raw mut name).cast(),
                NULL,
                (&raw mut id).cast(),
                (&raw mut constant).cast(),
            )
        } < 0
            || constant
        {
            continue;
        }
        let name = if name.is_null() {
            &[][..]
        } else {
            unsafe { CStr::from_ptr(name) }.to_bytes()
        };
        // A newly reconstructed campfire has neither the light nor the
        // sound of the computer that wrote a checkpoint. Its PreDraw owns
        // both handles. Recognize the fire layout, not arbitrary timers
        // with the same names in scripted game rules.
        light |= name == b"fire_object_id" && id == 4; // asTYPEID_INT32
        ribbons |= name == b"ribbons";
        if id == 10 {
            // asTYPEID_FLOAT
            match name {
                b"last_game_time" => draw_clock = Some(index),
                b"sound_start_time" => audio_start = Some(index),
                _ => (),
            }
        }
        let width = *sizes
            .entry(id)
            .or_insert_with(|| unsafe { flat_width(lich_ck_type(context, id)) });
        let slot = Slot {
            index,
            id,
            width,
            actor_local: local(name),
            fire_local: matches!(
                name,
                b"fire_object_id" | b"sound_handle" | b"last_game_time" | b"sound_start_time"
            ),
        };
        slots.push(slot);
        if name.starts_with(b"lich_sync_") {
            synced.push(slot);
        }
    }
    Rc::new(Layout {
        module: module.addr(),
        count,
        slots,
        synced,
        draw_clock,
        fire: light && ribbons && draw_clock.is_some() && audio_start.is_some(),
        audio_start,
    })
}

/// PreDrawCameraNoCull interpolates damage tint with the elapsed time
/// since PreDrawCamera. This renderer-only clock is deliberately absent
/// from archives. Rebase it after a restore so neither the vignette nor
/// the fire ribbons take a negative step from the old future.
///
/// # Safety
/// Called immediately after visiting a trigger or actor on the VM owner thread.
pub unsafe fn rebase_draw_clock(context: Handle, actor: bool) {
    let module = unsafe { module(context) };
    let key = context.addr() + AS_CONTEXT_MODULE;
    let Some(layout) = LAYOUTS.with_borrow(|rows| {
        rows.get(&key)
            .filter(|r| r.module == module.addr() && (actor || r.fire))
            .cloned()
    }) else {
        return;
    };
    unsafe {
        use crate::internal::timer;
        let now = timer::timer_get_render_time(timer::global_game_timer());
        if let Some(index) = layout.draw_clock {
            let cell = vm::module_get_address_of_global_var(module, index).cast::<f32>();
            if !cell.is_null() {
                cell.write_unaligned(now);
            }
        }
        if layout.fire
            && let Some(index) = layout.audio_start
        {
            let cell = vm::module_get_address_of_global_var(module, index).cast::<f32>();
            if !cell.is_null() && cell.read_unaligned() > now {
                cell.write_unaligned(now);
            }
        }
    }
}

/// Visit mutable globals in declaration order. The final argument is the
/// initialized byte length, or zero for fields requiring graph traversal.
///
/// # Safety
/// Use the module's owner thread and a live ASContext. Do not execute
/// script code, change the module or retain a cell during the visit.
pub unsafe fn visit_globals<E>(
    context: Handle,
    count: u32,
    actor: bool,
    hotspot: bool,
    visit: impl FnMut(u32, Handle, i32, usize) -> Result<(), E>,
) -> Result<(), E> {
    unsafe { walk(context, count, actor, hotspot, false, visit) }
}

/// Only visit roots that opt in to the command-stream checksum. Presentation
/// and diagnostic globals can legitimately differ between two computers.
///
/// # Safety
/// The same lifetime and threading constraints as `visit_globals` apply.
pub unsafe fn visit_synced<E>(
    context: Handle,
    visit: impl FnMut(u32, Handle, i32, usize) -> Result<(), E>,
) -> Result<(), E> {
    unsafe { walk(context, lich_ck_globals(context), false, false, true, visit) }
}

unsafe fn walk<E>(
    context: Handle,
    count: u32,
    actor: bool,
    hotspot: bool,
    synced: bool,
    mut visit: impl FnMut(u32, Handle, i32, usize) -> Result<(), E>,
) -> Result<(), E> {
    if count == 0 {
        return Ok(());
    }
    let module = unsafe { module(context) };
    let key = context.addr() + AS_CONTEXT_MODULE;
    let layout = LAYOUTS.with(|cache| {
        let hit = cache.borrow().get(&key).cloned();
        if let Some(layout) = hit
            && layout.count == count
            && layout.module == module.addr()
        {
            return layout;
        }
        let layout = unsafe { plan(context, module, count) };
        cache.borrow_mut().insert(key, layout.clone());
        layout
    });
    let chosen = if synced {
        &layout.synced
    } else {
        &layout.slots
    };
    for slot in chosen {
        if (actor && slot.actor_local) || (hotspot && layout.fire && slot.fire_local) {
            continue;
        }
        let cell = unsafe { vm::module_get_address_of_global_var(module, slot.index) };
        if !cell.is_null() {
            visit(slot.index, cell.cast(), slot.id, slot.width.into())?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn never_flatten_object_handles_or_unknown_applications() {
        let mut ty = Kind {
            size: 12,
            name: c"vec3".as_ptr(),
            ..Default::default()
        };
        assert_eq!(unsafe { flat_width(ty) }, 12);
        ty.handle = true;
        assert_eq!(unsafe { flat_width(ty) }, 0);
        ty.handle = false;
        ty.script = true;
        assert_eq!(unsafe { flat_width(ty) }, 0);
        ty.script = false;
        ty.name = c"Ptr".as_ptr();
        ty.pod = true;
        assert_eq!(unsafe { flat_width(ty) }, 0);
    }

    #[test]
    fn rebuilding_a_module_retires_its_plan_even_at_the_same_address() {
        let m = std::ptr::dangling_mut::<u8>();
        let plan = Rc::new(Layout {
            module: 0,
            count: 0,
            slots: vec![],
            synced: vec![],
            draw_clock: None,
            fire: false,
            audio_start: None,
        });
        LAYOUTS.with(|v| v.borrow_mut().insert(m.addr(), plan.clone()));
        forget_layout(m);
        assert_eq!(Rc::strong_count(&plan), 1);
    }
}
