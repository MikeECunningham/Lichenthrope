// Altered port of Bullet 2.89 btSoftBodyWorldInfo and btSparseSdf<3>.
// Copyright Erwin Coumans, Nathanael Presson and contributors. See ../BULLET-LICENSE.txt.
//! The Overdone rigid-world configuration embeds this table even when
//! soft-body simulation is disabled. The owner and the grid survive resets.
use super::{Ptr, Vector};
use crate::physics::{bullet_abi, bullet_array::Array};
use std::{mem::MaybeUninit, ptr::null_mut};

#[repr(C)]
struct Cell {
    samples: MaybeUninit<[[[f32; 4]; 4]; 4]>,
    location: [i32; 3],
    age: i32,
    hash: u32,
    shape: Ptr,
    next: *mut Cell,
}

#[repr(C)]
struct Grid {
    slots: Array<*mut Cell>,
    voxel_size: f32,
    default_size: f32,
    generation: i32,
    count: i32,
    limit: i32,
    probes: i32,
    queries: i32,
}

#[repr(C)]
struct Info {
    air: f32,
    water: f32,
    level: f32,
    max_displacement: f32,
    normal: Vector,
    broadphase: Ptr,
    dispatcher: Ptr,
    gravity: Vector,
    grid: Grid,
}

const _: () = {
    assert!(size_of::<Cell>() == 296 && std::mem::offset_of!(Cell, next) == 288);
    assert!(size_of::<Grid>() == 64 && std::mem::offset_of!(Info, grid) == 64);
    assert!(size_of::<Info>() == 128);
};

impl Grid {
    fn empty() -> Self {
        Self {
            slots: Array::default(),
            voxel_size: 0.25,
            default_size: 0.25,
            generation: 0,
            count: 0,
            limit: 256 * 1024,
            probes: 1,
            queries: 1,
        }
    }
}

/// # Safety
/// Pass fresh, aligned storage for one world info embedded in BulletWorld.
pub unsafe fn init_soft_info(p: Ptr) {
    unsafe {
        p.cast::<Info>().write(Info {
            air: 1.2,
            water: 0.,
            level: 0.,
            max_displacement: 1000.,
            normal: Vector::new([0.; 3]),
            broadphase: null_mut(),
            dispatcher: null_mut(),
            gravity: Vector::new([0., -10., 0.]),
            grid: Grid::empty(),
        });
    }
}

/// # Safety
/// Pass a live, exclusive sparse grid. Each cell must be uniquely owned
/// by a chain in this grid and allocated by the SDK's ordinary allocator.
pub unsafe fn init_sparse_grid(p: Ptr) {
    unsafe {
        let grid = &mut *p.cast::<Grid>();
        grid.remove_cells();
        let mut slots = std::mem::take(&mut grid.slots);
        let data = slots.resize_raw(2383);
        data.write_bytes(0, 2383);
        *grid = Grid {
            slots,
            ..Grid::empty()
        };
    }
}

impl Grid {
    unsafe fn remove_cells(&mut self) {
        unsafe {
            for i in 0..self.slots.len {
                let mut cell = self.slots.data.add(i as usize).replace(null_mut());
                while !cell.is_null() {
                    let next = (*cell).next;
                    bullet_abi::delete(cell.cast(), size_of::<Cell>());
                    cell = next;
                }
            }
        }
    }
}

/// # Safety
/// Pass the same initialized world information as in `init_soft_info`, once,
/// after releasing the dynamics world and before freeing the owner.
pub unsafe fn drop_soft_info(p: Ptr) {
    unsafe {
        let grid = &mut (*p.cast::<Info>()).grid;
        grid.remove_cells();
        grid.slots.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rebuilding_and_destroying_world_info_releases_chains_and_storage() {
        for repeat in 0..8 {
            let mut info = MaybeUninit::<Info>::uninit();
            let ptr = info.as_mut_ptr().cast();
            unsafe {
                init_soft_info(ptr);
                for _ in 0..repeat {
                    init_sparse_grid(ptr.cast::<Info>().cast::<u8>().add(64).cast());
                    let grid = &mut (*info.as_mut_ptr()).grid;
                    assert_eq!(grid.slots.len, 2383);
                    assert!(grid.slots.data.add(11).read().is_null());
                    for _ in 0..3 {
                        let cell = super::super::ordinary::<Cell>();
                        cell.write(Cell {
                            samples: MaybeUninit::uninit(),
                            location: [0; 3],
                            age: 0,
                            hash: 0,
                            shape: null_mut(),
                            next: grid.slots.data.add(11).read(),
                        });
                        grid.slots.data.add(11).write(cell);
                    }
                }
                drop_soft_info(ptr);
                let grid = &(*info.as_ptr()).grid;
                assert!(grid.slots.data.is_null());
                assert_eq!(grid.slots.len, 0);
            }
        }
    }
}
