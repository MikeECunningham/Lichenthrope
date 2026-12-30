// Altered Rust translation of Bullet's btDbvt lifetime and public methods.
// Copyright Erwin Coumans, Nathanael Presson and contributors. Zlib license.
//! One recycled node per tree, exactly as in Bullet 2.89. No allocator
//! address influences either a split decision or the order of equal bounds.
use super::super::{
    bullet_array::{Array, new_array},
    bullet_memory::release,
};
#[cfg(not(feature = "game"))]
use super::super::bullet_array::method;
use super::{rebuild::*, *};

#[repr(C)]
pub(in super::super) struct Dbvt {
    pub(super) root: Link,
    free: Link,
    lookahead: i32,
    pub(super) leaves: i32,
    pub(super) path: u32,
    pub(super) stack: Array<Pair>,
}
const _: () = assert!(size_of::<Dbvt>() == 64 && size_of::<Node>() == 56);
extern "C" fn allocate(pool: Opaque, parent: Link) -> Link {
    unsafe {
        let mut link = pool.cast::<Link>().replace(ptr::null_mut());
        if link.is_null() {
            link = new_array(1);
            link.write_bytes(0, 1)
        }
        (*link).parent = parent;
        (*link).child = [ptr::null_mut(); 2];
        link
    }
}
extern "C" fn recycle(pool: Opaque, link: Link) {
    unsafe { release(pool.cast::<Link>().replace(link).cast()) }
}
impl Dbvt {
    fn edit<T>(&mut self, body: impl FnOnce(&mut Tree) -> T) -> T {
        let mut tree = Tree {
            root: self.root,
            pool: (&raw mut self.free).cast(),
            allocate,
            recycle,
        };
        let result = body(&mut tree);
        self.root = tree.root;
        result
    }
    pub(super) unsafe fn change(
        &mut self,
        leaf: Link,
        bounds: *mut Volume,
        speed: *const [f32; 3],
        margin: *const f32,
    ) -> bool {
        let lookahead = self.lookahead;
        self.edit(|tree| unsafe {
            lich_dbvt_update(tree, leaf, lookahead, bounds, true, speed, margin)
        })
    }
}
#[cfg_attr(not(feature = "game"), unsafe(export_name = "_ZN6btDbvtC1Ev"))]
pub(in super::super) unsafe extern "C" fn create(tree: *mut Dbvt) {
    unsafe {
        tree.write(Dbvt {
            root: ptr::null_mut(),
            free: ptr::null_mut(),
            lookahead: -1,
            leaves: 0,
            path: 0,
            stack: Array::default(),
        })
    }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN6btDbvtC2Ev")]
unsafe extern "C" fn create_base(tree: *mut Dbvt) {
    unsafe { create(tree) }
}
#[cfg_attr(not(feature = "game"), unsafe(export_name = "_ZN6btDbvt5clearEv"))]
pub(super) unsafe extern "C" fn clear(owner: &mut Dbvt) {
    unsafe {
        owner.edit(|tree| lich_dbvt_release(tree));
        release(owner.free.cast());
        owner.stack.clear();
        create(owner);
    }
}
#[cfg_attr(not(feature = "game"), unsafe(export_name = "_ZN6btDbvtD1Ev"))]
pub(in super::super) unsafe extern "C" fn destroy(owner: &mut Dbvt) {
    unsafe { clear(owner) }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN6btDbvtD2Ev")]
unsafe extern "C" fn destroy_base(owner: &mut Dbvt) {
    unsafe { clear(owner) }
}
#[cfg_attr(not(feature = "game"), unsafe(export_name = "_ZN6btDbvt6insertERK12btDbvtAabbMmPv"))]
pub(in super::super) unsafe extern "C" fn insert(
    owner: &mut Dbvt,
    volume: &Volume,
    data: Opaque,
) -> Link {
    let leaf = owner.edit(|tree| unsafe {
        let leaf = allocate(tree.pool, ptr::null_mut());
        (*leaf).bounds = *volume;
        (*leaf).child[0] = data.cast();
        lich_dbvt_insert(tree, leaf);
        leaf
    });
    owner.leaves += 1;
    leaf
}

pub(in super::super) unsafe extern "C" fn remove(owner: &mut Dbvt, leaf: Link) {
    owner.edit(|tree| unsafe {
        lich_dbvt_remove(tree, leaf);
        recycle(tree.pool, leaf)
    });
    owner.leaves -= 1;
}

/// Move a sleeping proxy between the two trees in the same broadphase.
/// Both use the same allocator. The detached leaf can keep its payload,
/// and its former branch can usually serve as the new parent. Insertion
/// must use the proxy's exact bounds, without the moving tree's margin.
pub(super) unsafe fn settle([moving, fixed]: &mut [Dbvt; 2], leaf: Link, bounds: Volume) {
    unsafe {
        moving.edit(|tree| lich_dbvt_remove(tree, leaf));
        moving.leaves -= 1;
        if fixed.free.is_null() {
            std::mem::swap(&mut moving.free, &mut fixed.free);
        }
        (*leaf).bounds = bounds;
        fixed.edit(|tree| lich_dbvt_insert(tree, leaf));
        fixed.leaves += 1;
    }
}

pub(in super::super) unsafe extern "C" fn update(
    owner: &mut Dbvt,
    leaf: Link,
    volume: *mut Volume,
) {
    let ahead = owner.lookahead;
    owner.edit(|tree| unsafe {
        lich_dbvt_update(tree, leaf, ahead, volume, false, ptr::null(), ptr::null())
    });
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN6btDbvt6updateEP10btDbvtNodeR12btDbvtAabbMmRK9btVector3")]
unsafe extern "C" fn moving(
    owner: &mut Dbvt,
    leaf: Link,
    volume: *mut Volume,
    v: *const [f32; 3],
) -> bool {
    unsafe { owner.change(leaf, volume, v, ptr::null()) }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN6btDbvt6updateEP10btDbvtNodeR12btDbvtAabbMmRK9btVector3f")]
unsafe extern "C" fn moving_margin(
    owner: &mut Dbvt,
    leaf: Link,
    volume: *mut Volume,
    v: *const [f32; 3],
    m: f32,
) -> bool {
    unsafe { owner.change(leaf, volume, v, &m) }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN6btDbvt6updateEP10btDbvtNodeR12btDbvtAabbMmf")]
unsafe extern "C" fn padded(owner: &mut Dbvt, leaf: Link, volume: *mut Volume, m: f32) -> bool {
    unsafe { owner.change(leaf, volume, ptr::null(), &m) }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN6btDbvt6updateEP10btDbvtNodei")]
unsafe extern "C" fn ahead(owner: &mut Dbvt, leaf: Link, n: i32) {
    owner.edit(|tree| unsafe {
        lich_dbvt_update(
            tree,
            leaf,
            n,
            ptr::null_mut(),
            false,
            ptr::null(),
            ptr::null(),
        )
    });
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN6btDbvt15optimizeTopDownEi")]
pub(super) unsafe extern "C" fn top_down(owner: &mut Dbvt, threshold: i32) {
    owner.edit(|tree| unsafe { lich_dbvt_rebuild(tree, threshold) });
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN6btDbvt16optimizeBottomUpEv")]
unsafe extern "C" fn bottom_up(owner: &mut Dbvt) {
    unsafe { top_down(owner, i32::MAX) }
}

pub(super) unsafe extern "C" fn optimize(owner: &mut Dbvt, passes: i32) {
    let (path, count) = (owner.path, owner.leaves);
    owner.path = owner.edit(|tree| unsafe { lich_dbvt_incremental(tree, path, passes, count) });
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN6btDbvt11countLeavesEPK10btDbvtNode")]
unsafe extern "C" fn count(node: Link) -> i32 {
    unsafe { lich_dbvt_stats(node, ptr::null_mut(), None) }.count
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN6btDbvt8maxdepthEPK10btDbvtNode")]
unsafe extern "C" fn depth(node: Link) -> i32 {
    unsafe { lich_dbvt_stats(node, ptr::null_mut(), None) }.depth
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZN6btDbvt13extractLeavesEPK10btDbvtNodeR20btAlignedObjectArrayIS2_E")]
unsafe extern "C" fn extract(node: Link, out: Opaque) {
    extern "C" fn append(target: Opaque, leaf: Link) {
        unsafe { (*target.cast::<Array<Link>>()).push(leaf) }
    }
    unsafe {
        lich_dbvt_stats(node, out, Some(append));
    }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZNK6btDbvt5cloneERS_PNS_6ICloneE")]
unsafe extern "C" fn clone(source: *const Dbvt, output: *mut Dbvt, visitor: Opaque) {
    if ptr::eq(source, output) {
        return;
    }
    extern "C" fn copy(visitor: Opaque, leaf: Link) {
        if !visitor.is_null() {
            unsafe { method::<extern "C" fn(Opaque, Link)>(visitor, 2)(visitor, leaf) }
        }
    }
    unsafe {
        let dest = &mut *output;
        clear(dest);
        dest.leaves = dest.edit(|tree| lich_dbvt_clone((*source).root, tree, visitor, copy));
    }
}
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "_ZNK6btDbvt5writeEPNS_7IWriterE")]
unsafe extern "C" fn write(owner: &Dbvt, writer: Opaque) {
    extern "C" fn prepare(writer: Opaque, node: Link, n: i32) {
        unsafe { method::<extern "C" fn(Opaque, Link, i32)>(writer, 2)(writer, node, n) }
    }
    extern "C" fn emit(w: Opaque, n: Link, id: i32, parent: i32, a: i32, b: i32) {
        unsafe {
            if a < 0 {
                method::<extern "C" fn(Opaque, Link, i32, i32)>(w, 4)(w, n, id, parent)
            } else {
                method::<extern "C" fn(Opaque, Link, i32, i32, i32, i32)>(w, 3)(
                    w, n, id, parent, a, b,
                )
            }
        }
    }
    if !writer.is_null() {
        unsafe { lich_dbvt_write(owner.root, writer, prepare, emit) }
    }
}
