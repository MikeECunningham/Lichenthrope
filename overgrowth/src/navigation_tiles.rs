//
// Copyright (c) 2009-2010 Mikko Mononen memon@inside.org
//
// This software is provided 'as-is', without any express or implied
// warranty.  In no event will the authors be held liable for any damages
// arising from the use of this software.
// Permission is granted to anyone to use this software for any purpose,
// including commercial applications, and to alter it and redistribute it
// freely, subject to the following restrictions:
// 1. The origin of this software must not be misrepresented; you must not
//    claim that you wrote the original software. If you use this software
//    in a product, an acknowledgment in the product documentation would be
//    appreciated but is not required.
// 2. Altered source versions must be plainly marked as such, and must not be
//    misrepresented as being the original software.
// 3. This notice may not be removed or altered from any source distribution.
//
//! Altered Rust port of Detour tile storage. Insertion is the only writer
//! of a DNAV block. The renderer and the route planner borrow it between
//! rebuilds. Last-ref restoration is observable when loading a cached map.
use super::super::{FAILURE, SUCCESS, Status};
use super::*;
use std::ptr::{null, null_mut};

const ERROR: Status = 1 << 31;
const OUT_OF_MEMORY: Status = ERROR | 4;
const FREE_DATA: i32 = 1;
const NEIGHBORS: [(i32, i32); 8] = [
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
    (0, -1),
    (1, -1),
];

#[cfg(lich_client)]
#[path = "navigation_owned.rs"]
pub(crate) mod owned;

// The standalone harness installs an allocator to track allocation failures.
// The client always uses the engine allocator, including its deallocator
// on rejected tiles. No process-wide callback or lock is needed there.
#[cfg(not(lich_client))]
mod adapter {
    type Allocate = unsafe extern "C" fn(usize, u32) -> *mut u8;
    type Release = unsafe extern "C" fn(*mut u8);

    #[derive(Clone, Copy)]
    struct Allocator {
        alloc: Option<Allocate>,
        free: Option<Release>,
    }

    static ALLOCATOR: std::sync::Mutex<Allocator> = std::sync::Mutex::new(Allocator {
        alloc: None,
        free: None,
    });

    unsafe extern "C" {
        fn malloc(bytes: usize) -> *mut std::ffi::c_void;
        fn free(ptr: *mut std::ffi::c_void);
    }

    // Installed at startup, before creating a mesh. Both operations must
    // retain the same ownership convention while an allocation is live.
    #[unsafe(no_mangle)]
    extern "C" fn lich_tiles_set_allocator(alloc: Option<Allocate>, free: Option<Release>) {
        *ALLOCATOR.lock().unwrap_or_else(|e| e.into_inner()) = Allocator { alloc, free };
    }
    #[unsafe(export_name = "lich_tiles_allocate")]
    pub(super) unsafe extern "C" fn allocate(bytes: usize, hint: u32) -> *mut u8 {
        let callback = ALLOCATOR.lock().unwrap_or_else(|e| e.into_inner()).alloc;
        unsafe {
            match callback {
                Some(f) => f(bytes, hint),
                None => malloc(bytes).cast(),
            }
        }
    }

    #[unsafe(export_name = "lich_tiles_release")]
    pub(super) unsafe extern "C" fn release(p: *mut u8) {
        if p.is_null() {
            return;
        }
        let callback = ALLOCATOR.lock().unwrap_or_else(|e| e.into_inner()).free;
        unsafe {
            match callback {
                Some(f) => f(p),
                None => free(p.cast()),
            }
        }
    }
}
#[cfg(not(lich_client))]
use adapter::{allocate, release};

#[cfg(lich_client)]
unsafe fn allocate(bytes: usize, _hint: u32) -> *mut u8 {
    unsafe { crate::memory::allocation::og_malloc(bytes as u64, 4) }
}
#[cfg(lich_client)]
unsafe fn release(p: *mut u8) {
    if !p.is_null() {
        unsafe { crate::memory::allocation::og_free(p) }
    }
}

// Detour allows an application to install its own allocator. Keep this
// boundary common to generated, decompressed and caller-owned tiles.
pub(super) fn array<T>(count: i32) -> *mut T {
    let Some(bytes) = size_of::<T>().checked_mul(count as usize) else {
        return null_mut();
    };
    unsafe {
        let dst = allocate(bytes, 0);
        if !dst.is_null() {
            dst.write_bytes(0, bytes)
        }
        dst.cast()
    }
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
extern "C" fn lich_tiles_new() -> *mut Mesh {
    array::<Mesh>(1)
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
unsafe extern "C" fn lich_tiles_free(mesh: *mut Mesh) {
    unsafe {
        let Some(heap) = mesh.as_mut() else { return };
        heap.clear();
        release(mesh.cast());
    }
}

impl Mesh {
    fn clear(&mut self) {
        // All null pointers denote empty entries. Even a partially
        // initialized mesh is disposable.
        unsafe {
            if !self.tiles.is_null() {
                for i in 0..self.capacity {
                    let t = &*self.tiles.add(i as usize);
                    if t.flags & FREE_DATA != 0 {
                        release(t.data.cast_mut());
                    }
                }
            }
            release(self.positions.cast_mut().cast());
            release(self.tiles.cast_mut().cast());
            *self = std::mem::zeroed();
        }
    }
    pub(super) fn base(&self, index: usize) -> Poly {
        let salt = unsafe { (*self.tiles.add(index)).salt };
        (salt << (self.poly_bits + self.tile_bits)) | ((index as u32) << self.poly_bits)
    }
    pub(super) fn slot(&self, id: Poly) -> usize {
        ((id >> self.poly_bits) & mask(self.tile_bits)) as usize
    }
    fn index(&self, t: *const Tile) -> Option<usize> {
        let offset = (t as usize).checked_sub(self.tiles as usize)?;
        let i = offset / size_of::<Tile>();
        (offset.is_multiple_of(size_of::<Tile>()) && i < self.capacity as usize).then_some(i)
    }
    fn reference_at(&self, x: i32, z: i32, layer: i32) -> Poly {
        let mut id = 0;
        if self.valid() {
            self.walk_bucket(x, z, self.capacity, |_, h, base| {
                if h.layer == layer {
                    id = base;
                }
            });
        }
        id
    }

    fn take_slot(&mut self, requested: Poly) -> Option<usize> {
        let slot = if requested == 0 {
            self.index(self.free)?
        } else {
            self.slot(requested)
        };
        if slot >= self.capacity as usize {
            return None;
        }
        // Unlink the selected slot without disturbing the remaining
        // chain. A saved ref may request any currently unused slot.
        unsafe {
            let target = self.tiles.add(slot).cast_mut();
            let mut cursor = &raw mut self.free;
            for _ in 0..self.capacity {
                let head = cursor.read().cast_mut();
                if head.is_null() {
                    return None;
                }
                if head == target {
                    cursor.write((*head).next);
                    if requested != 0 {
                        (*head).salt =
                            (requested >> (self.tile_bits + self.poly_bits)) & mask(self.salt_bits);
                    }
                    return Some(slot);
                }
                cursor = &raw mut (*head).next;
            }
        }
        None
    }

    pub(super) fn adjacent(&self, x: i32, z: i32) -> Vec<(usize, Option<u8>)> {
        let mut slots = Vec::with_capacity(9);
        self.at(x, z, |_, _, id| slots.push((self.slot(id), None)));
        for (side, (dx, dz)) in NEIGHBORS.into_iter().enumerate() {
            self.at(x.wrapping_add(dx), z.wrapping_add(dz), |_, _, id| {
                slots.push((self.slot(id), Some(side as u8)))
            });
        }
        slots
    }

    fn insert(&mut self, mut tile: Tile, last: Poly) -> Result<Poly, Status> {
        let h = unsafe { &*tile.header };
        if self.reference_at(h.x, h.z, h.layer) != 0 {
            return Err(ERROR);
        }
        let slot = self.take_slot(last).ok_or(OUT_OF_MEMORY)?;
        let bucket = hash(h.x, h.z, self.mask as u32);
        unsafe {
            let position = self.positions.add(bucket).cast_mut();
            let target = self.tiles.add(slot).cast_mut();
            tile.salt = (*target).salt;
            tile.next = position.read();
            for i in 0..h.links as usize {
                let link = tile.links.add(i).cast_mut();
                (*link).next = if i + 1 == h.links as usize {
                    u32::MAX
                } else {
                    i as u32 + 1
                };
            }
            target.write(tile);
            position.write(target);
        }
        self.connect(slot);
        Ok(self.base(slot))
    }

    fn detach(&mut self, id: Poly) -> Option<(*mut u8, i32)> {
        if !self.valid() || id == 0 {
            return None;
        }
        let slot = self.slot(id);
        if slot >= self.capacity as usize {
            return None;
        }
        unsafe {
            let target = self.tiles.add(slot).cast_mut();
            let h = (*target).header.as_ref()?;
            let salt = (*target).salt;
            if salt != (id >> (self.tile_bits + self.poly_bits)) & mask(self.salt_bits) {
                return None;
            }
            let bucket = hash(h.x, h.z, self.mask as u32);
            let mut cursor = self.positions.add(bucket).cast_mut();
            for _ in 0..self.capacity {
                let current = cursor.read().cast_mut();
                if current.is_null() {
                    return None;
                }
                if current == target {
                    cursor.write((*target).next);
                    break;
                }
                cursor = &raw mut (*current).next;
            }
            for (other, _) in self.adjacent(h.x, h.z) {
                self.disconnect(other, slot)
            }
            let data = (*target).data.cast_mut();
            let owned = (*target).flags & FREE_DATA != 0;
            let bytes = (*target).bytes;
            target.write(Tile {
                salt: ((salt + 1) & mask(self.salt_bits)).max(1),
                next: self.free,
                ..std::mem::zeroed()
            });
            self.free = target;
            if owned {
                release(data);
                Some((null_mut(), 0))
            } else {
                Some((data, bytes))
            }
        }
    }
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
unsafe extern "C" fn lich_tiles_init(heap: &mut Mesh, settings: *const Parameters) -> Status {
    if settings.is_null() {
        return FAILURE;
    }
    let p = unsafe { settings.read_unaligned() };
    if p.capacity <= 0
        || p.polygons <= 0
        || !(p.width > 0. && p.depth > 0.)
        || !p
            .origin
            .into_iter()
            .chain([p.width, p.depth])
            .all(f32::is_finite)
    {
        return FAILURE;
    }
    let tile_bits = (p.capacity as u32).next_power_of_two().ilog2();
    let poly_bits = (p.polygons as u32).next_power_of_two().ilog2();
    if tile_bits + poly_bits > 22 {
        return FAILURE;
    }
    let buckets = ((p.capacity / 4) as u32).next_power_of_two() as i32;
    let tiles = array::<Tile>(p.capacity);
    if tiles.is_null() {
        return OUT_OF_MEMORY;
    }
    let positions = array::<*const Tile>(buckets);
    if positions.is_null() {
        unsafe { release(tiles.cast()) }
        return OUT_OF_MEMORY;
    }
    heap.clear();
    let mut free = null();
    for index in (0..p.capacity as usize).rev() {
        unsafe {
            let item = tiles.add(index);
            (*item).salt = 1;
            (*item).next = free;
            free = item;
        }
    }
    *heap = Mesh {
        parameters: p,
        origin: p.origin,
        width: p.width,
        depth: p.depth,
        capacity: p.capacity,
        buckets,
        mask: buckets - 1,
        positions,
        free,
        tiles,
        tile_bits,
        poly_bits,
        salt_bits: (32 - tile_bits - poly_bits).min(31),
    };
    SUCCESS
}

#[cfg(not(lich_client))]
#[unsafe(no_mangle)]
extern "C" fn lich_tiles_params(heap: &Mesh) -> *const Parameters {
    &heap.parameters
}
#[cfg(not(lich_client))]
#[unsafe(no_mangle)]
extern "C" fn lich_tiles_capacity(heap: &Mesh) -> i32 {
    heap.capacity
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
extern "C" fn lich_tiles_get(heap: &Mesh, index: i32) -> *const Tile {
    if (0..heap.capacity).contains(&index) && !heap.tiles.is_null() {
        unsafe { heap.tiles.add(index as usize) }
    } else {
        null()
    }
}
#[cfg(not(lich_client))]
#[unsafe(no_mangle)]
extern "C" fn lich_tiles_ref(heap: &Mesh, tile: *const Tile) -> Poly {
    heap.index(tile).map(|i| heap.base(i)).unwrap_or(0)
}
#[cfg(not(lich_client))]
#[unsafe(no_mangle)]
extern "C" fn lich_tiles_at(heap: &Mesh, x: i32, z: i32, layer: i32) -> Poly {
    heap.reference_at(x, z, layer)
}

// Each payload is a single aligned allocation. Validate every range before
// populating the reference table or relinking neighbours. The caller keeps
// ownership on any failure, including a duplicate position.
struct Block {
    cursor: *mut u8,
    remaining: usize,
}

impl Block {
    fn take<T>(&mut self, n: i32) -> Result<*const T, Status> {
        let bytes = usize::try_from(n)
            .ok()
            .and_then(|n| size_of::<T>().checked_mul(n))
            .ok_or(FAILURE)?;
        self.remaining = self.remaining.checked_sub(bytes).ok_or(FAILURE)?;
        let field = self.cursor.cast::<T>();
        if !field.is_aligned() {
            return Err(FAILURE);
        }
        self.cursor = unsafe { self.cursor.add(bytes) };
        Ok(field)
    }
}

impl Tile {
    unsafe fn load(data: *mut u8, bytes: i32, flags: i32, poly_bits: u32) -> Result<Self, Status> {
        if data.is_null() || bytes <= 0 {
            return Err(FAILURE);
        }
        let mut block = Block {
            cursor: data,
            remaining: bytes as usize,
        };
        let header = block.take::<Header>(1)?;
        let h = unsafe { &*header };
        if h.magic != i32::from_be_bytes(*b"DNAV") {
            return Err(ERROR | 1);
        }
        if h.version != 7 {
            return Err(ERROR | 2);
        }
        if h.points <= 0
            || h.polys <= 0
            || h.polys as u32 > 1 << poly_bits
            || h.links <= 0
            || h.detail < 0
            || h.connections < 0
            || h.detail > h.polys
            || h.connections > h.polys
        {
            return Err(FAILURE);
        }
        let tile = Self {
            header,
            points: block.take(h.points)?,
            polys: block.take(h.polys)?,
            links: block.take(h.links)?,
            detail: block.take(h.detail)?,
            extra: block.take(h.extra)?,
            faces: block.take(h.faces)?,
            tree: if h.nodes == 0 {
                null()
            } else {
                block.take(h.nodes)?
            },
            connections: block.take(h.connections)?,
            data,
            bytes,
            flags,
            next: null(),
            salt: 0,
            link_head: 0,
        };
        if block.remaining != 0 {
            return Err(FAILURE);
        }
        for i in 0..h.polys as usize {
            let p = unsafe { &*tile.polys.add(i) };
            let count = p.count as usize;
            if !(2..=6).contains(&count)
                || p.vertices[..count]
                    .iter()
                    .any(|&v| i32::from(v) >= h.points)
                || p.adjacent[..count]
                    .iter()
                    .any(|&n| n & 0x8000 == 0 && i32::from(n) > h.polys)
                || (p.kind_area >> 6 == 0 && (count < 3 || i >= h.detail as usize))
            {
                return Err(FAILURE);
            }
        }
        for i in 0..h.connections as usize {
            let jump = unsafe { &*tile.connections.add(i) };
            let poly = tile.polygon(h, jump.index.into()).ok_or(FAILURE)?;
            if poly.kind_area >> 6 != 1 || poly.count != 2 {
                return Err(FAILURE);
            }
        }
        Ok(tile)
    }
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
unsafe extern "C" fn lich_tiles_add(
    heap: &mut Mesh,
    data: *mut u8,
    bytes: i32,
    flags: i32,
    last: Poly,
    result: *mut Poly,
) -> Status {
    if !heap.valid() {
        return FAILURE;
    }
    let tile = unsafe { Tile::load(data, bytes, flags, heap.poly_bits) };
    match tile.and_then(|tile| heap.insert(tile, last)) {
        Ok(id) => {
            if !result.is_null() {
                unsafe { result.write(id) }
            }
            SUCCESS
        }
        Err(error) => error,
    }
}
#[cfg(not(lich_client))]
#[unsafe(no_mangle)]
unsafe extern "C" fn lich_tiles_remove(
    heap: &mut Mesh,
    id: Poly,
    data: *mut *mut u8,
    bytes: *mut i32,
) -> Status {
    let Some((src, len)) = heap.detach(id) else {
        return FAILURE;
    };
    unsafe {
        if !data.is_null() {
            data.write(src)
        }
        if !bytes.is_null() {
            bytes.write(len)
        }
    }
    SUCCESS
}
