//! Destruction of owned engine records. The deleting entry in each scene
//! subclass runs the complete destructor before releasing the allocation.
use super::{element::delete_bytes, unique};
use crate::{Ptr, text};
use lichenthrope_storage::array as allocate_array;
use lichenthrope_storage::free as deallocate_array;

use crate::scripting::angelscript::ascollisions::release as destroy_collisions;
use crate::physics::bulletworld::destroy_bullet_world_bullet_world as destroy_world;
use crate::gui::local_player_menus::destroy_local_player_menus_local_player_menus as destroy_menus;
use crate::scripting::angelscript::ascontext::destroy_as_context_as_context as destroy_context;
use crate::physics::bulletobject::destroy_shape_disposal_data_shape_disposal_data as destroy_shape;

// The Recast input mesh owns two independent new[] ranges. Both may be
// empty after a failed bake. Their element types are trivially destructible.
pub(crate) unsafe fn new_chunks() -> Ptr {
    unsafe {
        let dst = super::element::new_bytes(32);
        dst.write_bytes(0, 32);
        dst
    }
}
pub(crate) unsafe fn delete_chunks(mesh: Ptr) {
    if !mesh.is_null() {
        unsafe {
            for offset in [0, 16] {
                let array = mesh.add(offset).cast::<Ptr>().read();
                if !array.is_null() {
                    deallocate_array(array);
                }
            }
            delete_bytes(mesh, 32);
        }
    }
}

unsafe extern "C" fn destroy_plant(_value: Ptr) {}

pub(crate) unsafe extern "C" fn destroy_save(value: Ptr) {
    unsafe {
        text::destroy(value.add(24));
        super::records::saved::release_records(value);
    }
}

unsafe extern "C" fn destroy_menu(value: Ptr) {
    unsafe { unique::destroy(value.add(16), crate::gui::scriptable_ui::delete) }
}

macro_rules! owner {
    ($module:ident, $size:literal, $destructor:path) => {
        pub(crate) mod $module {
            use super::*;
            pub(crate) unsafe extern "C" fn delete(value: Ptr) {
                if !value.is_null() {
                    unsafe {
                        $destructor(value);
                        delete_bytes(value, $size);
                    }
                }
            }
            methods!(delete);
        }
    };
    ($module:ident, $delete:path) => {
        pub(crate) mod $module {
            use super::*;
            methods!($delete);
        }
    };
}
macro_rules! methods {
    ($delete:path) => {
        pub(crate) unsafe extern "C" fn clear(dst: Ptr) {
            unsafe { unique::reset(dst, crate::NULL, $delete) }
        }
        pub(crate) unsafe extern "C" fn reset(dst: Ptr, value: Ptr) {
            unsafe { unique::reset(dst, value, $delete) }
        }
        pub(crate) unsafe extern "C" fn destroy(dst: Ptr) {
            unsafe { unique::destroy(dst, $delete) }
        }
        pub(crate) unsafe extern "C" fn assign(dst: Ptr, src: Ptr) -> Ptr {
            unsafe { unique::assign(dst, src, $delete) }
        }
    };
}

owner!(collisions, 64, destroy_collisions);
owner!(world, 440, destroy_world);
owner!(menus, 144, destroy_menus);
owner!(context, 0x3f68, destroy_context);
owner!(shape, 40, destroy_shape);
owner!(plant, 56, destroy_plant);
owner!(save, 64, destroy_save);
owner!(menu, 32, destroy_menu);
owner!(ui, crate::gui::scriptable_ui::delete);
owner!(ambient, crate::sound::ambient_sound::delete);
owner!(object, lich_delete_scene_object);

// Keep the array family matched even when the SDK overloads allocation.
// These elements have no prefix cookie, constructor or destructor. Every
// migrated type has a corresponding layout check next to its declaration.

fn array_bytes<const WIDTH: u64>(count: u64) -> Option<u64> {
    const { assert!(WIDTH > 0) }
    // The original new[] bound reserves one size_t below PTRDIFF_MAX.
    count
        .checked_mul(WIDTH)
        .filter(|&n| n <= (isize::MAX as u64) - 7)
}

#[inline]
pub(crate) unsafe extern "C" fn new_array<const WIDTH: u64>(count: u64) -> Ptr {
    let bytes = array_bytes::<WIDTH>(count).expect("array extent exceeds address space");
    allocate_array(bytes)
}

#[inline]
pub(crate) unsafe extern "C" fn delete_array(value: Ptr) {
    if !value.is_null() {
        unsafe { deallocate_array(value) }
    }
}

pub(crate) use super::element::delete_scalar;

pub(crate) unsafe fn player_menu() -> Ptr {
    super::element::new_bytes(32)
}

/// Value-initialized allocation for a statically checked SDK layout.
/// Construct owned subobjects in place before exposing them to script.
pub(crate) unsafe fn new_scalar<const N: usize>() -> Ptr {
    unsafe {
        let out = super::element::new_bytes(N);
        out.write_bytes(0, N);
        out
    }
}
pub(crate) unsafe fn copy_scalar(src: Ptr, len: usize) -> Ptr {
    unsafe {
        let out = super::element::new_bytes(len);
        std::ptr::copy_nonoverlapping(src, out, len);
        out
    }
}
pub(crate) unsafe fn free_scalar(p: Ptr, len: usize) {
    if !p.is_null() {
        unsafe {
            delete_bytes(p, len);
        }
    }
}

/// Heap zones and inline profiler records have the same fields. Each
/// child pointer is owned by the tree walk, not by the child vector.
pub(crate) unsafe fn new_profile_zone() -> Ptr {
    unsafe {
        let zone = super::element::new_bytes(104);
        super::initial::zone_time(zone);
        zone
    }
}
pub(crate) unsafe fn delete_profile_zone(zone: Ptr) {
    if !zone.is_null() {
        unsafe {
            super::release::zone_time(zone);
            delete_scalar::<104>(zone);
        }
    }
}

/// One 24-byte record per block. The default index, length and address
/// are zero, including the free entries at the end of the table.
pub(crate) unsafe fn block_table(count: u64) -> Ptr {
    unsafe {
        let value = new_array::<24>(count);
        value.write_bytes(0, count as usize * 24);
        value
    }
}
pub(crate) use super::delete::scene_object as lich_delete_scene_object;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounds_are_checked_before_multiplication_or_allocator_entry() {
        assert_eq!(array_bytes::<20>(13), Some(260));
        assert_eq!(array_bytes::<8>(0), Some(0));
        assert_eq!(
            array_bytes::<4>(0x1fff_ffff_ffff_fffe),
            Some(0x7fff_ffff_ffff_fff8)
        );
        assert_eq!(array_bytes::<4>(0x1fff_ffff_ffff_ffff), None);
        assert_eq!(array_bytes::<24>(u64::MAX), None);
    }
    #[test]
    fn scalar_and_array_storage_use_matching_release_paths() {
        unsafe {
            delete_array(std::ptr::null_mut());
            delete_scalar::<8>(std::ptr::null_mut());
            delete_array(new_array::<4>(0));
            let blocks = block_table(99);
            assert!(
                std::slice::from_raw_parts(blocks, 99 * 24)
                    .iter()
                    .all(|byte| *byte == 0)
            );
            delete_array(blocks);
            for count in [1, 51, 4327] {
                let a = new_array::<20>(count);
                let last = a.add(20 * count as usize - 1);
                last.write(0x72);
                a.write(0x45);
                assert_eq!(last.read(), 0x72);
                delete_array(a);
            }
            delete_scalar::<24>(super::super::element::new_bytes(24));
            let z = new_profile_zone();
            assert_eq!(z.cast::<Ptr>().read(), z.add(16));
            assert!(z.add(32).cast::<Ptr>().read().is_null());
            delete_profile_zone(z);
            delete_profile_zone(std::ptr::null_mut());
        }
    }
}
