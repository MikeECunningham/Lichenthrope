//! Scene operations that require the live game rather than just a field
//! schema. In particular an AssetRef must pass through the real loader.
use super::{Archive, Format, Map, Name, Result, Wide};
use crate::{
    asset::assetref,
    game::attackscript,
    graphics::{animationreader, camera::active, skeleton},
    objects::riggedobject,
    online::checkpoint::EventQueue,
    physics::{bulletobject, bulletworld::sight},
};
use std::ffi::c_void;
type Handle = *mut c_void;

/// Append live level adapters in the order of their script names.
///
/// # Safety
/// Pass the map of a loaded HookedASContext. References expire on script reload.
pub unsafe fn adapters(map: Handle, out: &mut Vec<Handle>) {
    unsafe {
        Map::<Name, Wide>::entries(map.cast(), |_, slot| {
            let ctx = slot.cast::<Handle>().read();
            if !ctx.is_null() {
                out.push(ctx);
            }
        });
    }
}

/// # Safety
/// Call on the game thread with a loaded camera table.
pub unsafe fn camera_focus(a: &mut impl Archive) -> Result<()> {
    // Restore which existing view is selected, without allocating cameras
    // from a serialized index. Virtual cameras cannot be made active.
    unsafe {
        let current = active::current_id();
        let id = a.word(current as u32)? as i32;
        if a.reading() && current != id && !active::select_existing(id) {
            return Err("missing active camera");
        }
        Ok(())
    }
}

/// # Safety
/// Call on the game thread with a loaded camera table.
pub unsafe fn camera_count() -> i32 {
    unsafe { active::count() }
}
/// # Safety
/// Index must be in the current local camera list. Never retain across reset.
pub unsafe fn camera(i: i32) -> Handle {
    unsafe { active::get(i).cast() }
}
/// # Safety
/// Call on the game thread with a loaded camera table.
pub unsafe fn virtual_count() -> u64 {
    unsafe { active::virtual_count() }
}
/// # Safety
/// Index must be in the virtual camera list. Never retain across a script call.
pub unsafe fn virtual_camera(i: u64) -> Handle {
    unsafe { active::virtual_camera(i).cast() }
}

/// Read the current asset path or the one to restore. Never follow a
/// reference retained across a clip replacement.
///
/// # Safety
/// Pass a live AnimationAssetRef. Archive methods may not mutate the asset.
pub unsafe fn clip_path(p: Handle, a: &mut impl Archive) -> Result<Vec<u8>> {
    let path = if a.reading() {
        a.string(&[])?
    } else {
        let path = unsafe { animationreader::checkpoint::path(p.cast()) };
        a.string(path)?;
        path
    };
    if path.contains(&0) {
        return Err("invalid animation path");
    }
    Ok(path.to_vec())
}

/// # Safety
/// Pass the live reader and its secondary animation reference, with
/// exclusive access. No script may run while these assets are rebound.
pub unsafe fn rebind_clips(
    reader: Handle,
    secondary: Handle,
    base: &[u8],
    blend: &[u8],
) -> Result<()> {
    unsafe {
        let reader = reader.cast();
        if base.is_empty() {
            animationreader::animation_reader_clear(reader);
        } else if !animationreader::checkpoint::load(reader, base, false) {
            return Err("missing base animation");
        }
        if blend.is_empty() {
            assetref::clear(secondary.cast());
        } else if !animationreader::checkpoint::load(reader, blend, true) {
            return Err("missing blend animation");
        }
        Ok(())
    }
}

/// # Safety
/// Pass the animation reader's live event deque. Loading needs exclusive access.
pub unsafe fn events(p: Handle, a: &mut impl Archive) -> Result<()> {
    unsafe { EventQueue::visit(p.cast(), a) }
}

/// # Safety
/// Pass an exclusively borrowed live attack getter and its reference.
pub unsafe fn rebind_attack(getter: Handle, reference: Handle, key: &[u8]) -> Result<()> {
    unsafe {
        if key.is_empty() {
            assetref::clear(reference.cast());
        } else if key.len() < 2
            || key.contains(&0)
            || !attackscript::load_checkpoint(getter.cast(), key)
        {
            return Err("invalid attack asset");
        }
    }
    Ok(())
}

/// # Safety
/// Pass the live skeleton when its physics linkage changes. No physics
/// step may be running during the transition.
pub unsafe fn link(p: Handle, enabled: bool) {
    unsafe {
        if enabled {
            skeleton::skeleton_link_to_bullet_world(p.cast());
        } else {
            skeleton::skeleton_unlink_from_bullet_world(p.cast());
        }
    }
}

/// # Safety
/// Pass the live, exclusively borrowed rig and the restored primary item ID.
pub unsafe fn primary(p: Handle, id: i32) {
    unsafe { riggedobject::rigged_object_set_primary_weapon_id(p.cast(), id) }
}

/// # Safety
/// Pass a live BulletObject with an initialized collision shape. No physics
/// step may run while restoring the margin.
pub unsafe fn margin(p: Handle, a: &mut impl Archive) -> Result<()> {
    unsafe {
        let body = p.cast();
        let old = bulletobject::bullet_object_get_margin(body);
        let value = f32::from_bits(a.word(old.to_bits())?);
        if a.reading() {
            bulletobject::bullet_object_set_margin(body, value);
        }
    }
    Ok(())
}

/// # Safety
/// Pass the live physics query world and a validated sight cache key and
/// points. This must run outside a physics step.
pub unsafe fn create_hull(world: Handle, key: &[u8], points: &[[f32; 3]]) {
    unsafe { sight::create(world.cast(), key, points) }
}

/// # Safety
/// The live world's query cache must still own the given key and shape.
/// This must run outside a physics step.
pub unsafe fn remove_hull(world: Handle, key: &[u8], shape: Handle) {
    unsafe { sight::remove(world.cast(), key, shape.cast()) }
}
