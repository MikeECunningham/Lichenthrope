//! Owned Detour meshes, queries and tile payloads for the game.
//! The editor still borrows these through two pointer slots. Keep the owners
//! together so changing a surface also detaches any unfinished search.
use super::super::super::query::Query;
use super::*;
use crate::Ptr;
use std::ptr::NonNull;

/// A complete DNAV block from the builder or an aligned copy of an MSET tile.
/// Publication transfers ownership only if the mesh actually accepted the tile.
pub(crate) struct Payload {
    data: NonNull<u8>,
    bytes: i32,
}

impl Drop for Payload {
    fn drop(&mut self) {
        // SAFETY: Both constructors use the tile allocator. Insertion takes ownership only
        // on success and consumes this guard.
        unsafe { release(self.data.as_ptr()) }
    }
}

impl Payload {
    /// # Safety
    /// The storage referenced by the descriptor must be valid for the bake.
    pub(crate) unsafe fn bake(source: &crate::ai::tilemesh::descriptor::Source) -> Option<Self> {
        let mut data = null_mut();
        let mut bytes = 0;
        // SAFETY: The caller supplies the bake inputs. Both outputs are writable locals.
        if !unsafe { builder::lich_tiles_build(source, &mut data, &mut bytes) } {
            return None;
        }
        Some(Self {
            data: NonNull::new(data)?,
            bytes,
        })
    }

    pub(crate) fn len(&self) -> i32 {
        self.bytes
    }

    fn copy(bytes: &[u8]) -> Option<Self> {
        let size = i32::try_from(bytes.len()).ok()?;
        if size == 0 {
            return None;
        }
        // MSET payloads needn't be aligned. Detour both casts and modifies them.
        // SAFETY: len is positive and fits Detour’s size field. The allocator returns
        // aligned storage or null.
        let data = NonNull::new(unsafe { allocate(bytes.len(), 0) })?;
        // SAFETY: This fresh allocation cannot overlap the input. Both ranges have exactly
        // bytes.len() bytes.
        unsafe {
            data.as_ptr()
                .copy_from_nonoverlapping(bytes.as_ptr(), bytes.len())
        };
        Some(Self { data, bytes: size })
    }
}

#[repr(transparent)]
pub(crate) struct OwnedMesh(NonNull<Mesh>);

impl Drop for OwnedMesh {
    fn drop(&mut self) {
        // SAFETY: The mesh is uniquely owned. Only borrowed handles are visible to the
        // editor and teardown releases all inserted payloads.
        unsafe { lich_tiles_free(self.0.as_ptr()) }
    }
}

impl OwnedMesh {
    fn empty() -> Option<Self> {
        Some(Self(NonNull::new(lich_tiles_new())?))
    }

    fn make(params: Parameters) -> Option<Self> {
        let mut grid = Self::empty()?;
        // SAFETY: Only this constructor can access the fresh mesh and initialization copies
        // the parameters.
        let status = unsafe { lich_tiles_init(grid.0.as_mut(), &params) };
        (status == SUCCESS).then_some(grid)
    }

    pub(crate) fn new(origin: V, size: f32, capacity: i32, polygons: i32) -> Option<Self> {
        Self::make(Parameters {
            origin,
            width: size,
            depth: size,
            capacity,
            polygons,
        })
    }

    pub(crate) fn restore(params: &[u8; 28]) -> Option<Self> {
        Self::make(bytemuck::pod_read_unaligned(params))
    }

    pub(crate) fn add(&mut self, id: Poly, bytes: &[u8]) -> Option<()> {
        let payload = Payload::copy(bytes)?;
        self.insert(id, payload)
    }

    fn insert(&mut self, id: Poly, payload: Payload) -> Option<()> {
        // SAFETY: The mesh is exclusively borrowed. The payload owns the complete writable
        // allocation through the size and topology checks.
        let result = unsafe {
            lich_tiles_add(
                self.0.as_mut(),
                payload.data.as_ptr(),
                payload.bytes,
                FREE_DATA,
                id,
                null_mut(),
            )
        };
        if result != SUCCESS {
            return None;
        }
        std::mem::forget(payload);
        Some(())
    }
}

/// The two fields correspond to the mesh and inspector query in both Sample
/// and TileMesh. Their addresses are borrowed by the editor until rebinding.
#[repr(C)]
#[derive(Default)]
pub(crate) struct Navigation {
    mesh: Option<OwnedMesh>,
    query: Option<Box<Query>>,
}

const _: () = {
    assert!(size_of::<Navigation>() == 2 * size_of::<Ptr>());
    assert!(std::mem::offset_of!(Navigation, query) == size_of::<Ptr>());
};

impl Navigation {
    pub(crate) fn empty() -> Self {
        Self {
            mesh: OwnedMesh::empty(),
            query: Some(Box::default()),
        }
    }

    pub(crate) fn detach(&mut self) {
        if let Some(q) = self.query.as_deref_mut() {
            q.detach();
        }
        self.mesh = None;
    }

    /// Keep the inspector's query address stable across mesh changes. A
    /// rejected bake leaves its current mesh and active search intact.
    pub(crate) fn install(&mut self, surface: OwnedMesh) {
        let query = self.query.get_or_insert_with(Box::default);
        query.attach(surface.0.as_ptr());
        self.mesh = Some(surface);
    }

    pub(crate) fn replace(&mut self, x: i32, z: i32, payload: Payload) {
        let Some(surface) = &mut self.mesh else {
            return;
        };
        if let Some(q) = self.query.as_deref_mut() {
            q.end_search();
        }
        // SAFETY: The only attached query has ended its search and replace holds the unique
        // navigation borrow.
        let heap = unsafe { surface.0.as_mut() };
        let previous = heap.reference_at(x, z, 0);
        heap.detach(previous);
        // Keep the original first-free ordering and salt after removal.
        let _ = surface.insert(0, payload);
    }
}

/// The renderer borrows a tile for the duration of a debug draw only.
pub(crate) unsafe fn tile_at(mesh: Ptr, i: i32) -> Ptr {
    // SAFETY: The draw callback borrows a live editor mesh or passes null. lich_tiles_get
    // checks the index.
    let Some(mesh) = (unsafe { mesh.cast::<Mesh>().as_ref() }) else {
        return null_mut();
    };
    lich_tiles_get(mesh, i).cast_mut().cast()
}
pub(crate) unsafe fn capacity(mesh: Ptr) -> i32 {
    // SAFETY: The caller owns a live surface during this read. Empty surfaces have a null
    // pointer.
    unsafe { mesh.cast::<Mesh>().as_ref() }.map_or(0, |mesh| mesh.capacity)
}

/// # Safety
/// The mesh and its payload allocations must be live and immutable throughout
/// the visit. The closure may only read the borrowed tile.
pub(crate) unsafe fn visit(
    mesh: Ptr,
    mut visit: impl FnMut(u32, &[u8]) -> Result<(), &'static str>,
) -> Result<[u8; 28], &'static str> {
    // SAFETY: The caller holds the surface immutably for the entire visit.
    let heap = unsafe { mesh.cast::<Mesh>().as_ref() }
        .ok_or("missing mesh on a loaded navigation surface")?;
    if !(0..=1 << 22).contains(&heap.capacity) || (heap.capacity > 0 && heap.tiles.is_null()) {
        return Err("invalid navigation grid");
    }
    for i in 0..heap.capacity as usize {
        // SAFETY: Mesh initialization reserves and initializes every slot up to capacity.
        let tile = unsafe { &*heap.tiles.add(i) };
        if tile.header.is_null() || tile.data.is_null() || tile.bytes == 0 {
            continue;
        }
        let id = heap.base(i);
        if tile.bytes < size_of::<Header>() as i32 || id == 0 {
            return Err("invalid loaded navigation tile");
        }
        // SAFETY: An occupied slot owns the validated allocation of tile.bytes bytes until
        // detach. The visitor cannot retain the slice.
        let data = unsafe { std::slice::from_raw_parts(tile.data, tile.bytes as usize) };
        visit(id, data)?;
    }
    Ok(bytemuck::cast(heap.parameters))
}
