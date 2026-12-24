//! Rebuild the two dynamic bounding-volume trees and their age queues.
//! Reinserting bodies in world order changes tree traversal, the next
//! cleanup candidate and eventually solver ordering. Use a preorder stream
//! with scene-relative leaf IDs. No native allocation order enters a record.
use crate::physics::checkpoint::{Archive, Result, Terrain};
use crate::physics::dbvt::{Axis, Node, Volume, stages::Proxy};
use bevy_platform::collections::HashMap;
use std::{
    mem::MaybeUninit,
    ptr,
    sync::{Arc, Mutex, Weak},
};

type Item = *mut Proxy;
type Link = *mut Node;
#[repr(C)]
#[derive(Clone, Copy)]
struct Tree {
    root: Link,
    leaves: i32,
    path: u32,
}
const NONE: u32 = u32::MAX;
const ZERO: Axis = Axis {
    v: [0.; 3],
    padding: MaybeUninit::new(0.),
};
const EMPTY: Volume = Volume { lo: ZERO, hi: ZERO };

fn bounds(arc: &mut impl Archive, mut v: Volume) -> Result<Volume> {
    // One bounded copy per box. Never copy the two SIMD padding lanes.
    let mut words = [v.lo.v, v.hi.v].map(|axis| axis.map(f32::to_le_bytes));
    arc.data(words.as_flattened_mut().as_flattened_mut())?;
    [v.lo.v, v.hi.v] = words.map(|axis| axis.map(f32::from_le_bytes));
    Ok(v)
}
struct Record {
    volume: Volume,
    leaf: u32,
}
struct TreeImage {
    entries: Vec<Record>,
    leaves: i32,
    path: u32,
}
// The pool remains with Bullet. A tree owns each live node exactly once,
// including while an image of the replacement is being validated.
unsafe fn collect(tree: &Tree) -> Vec<Link> {
    let mut nodes = vec![];
    let mut stack = vec![tree.root];
    while let Some(p) = stack.pop() {
        if p.is_null() {
            continue;
        }
        nodes.push(p);
        let [left, right] = unsafe { (*p).child };
        if !right.is_null() {
            stack.extend([right, left]);
        }
    }
    nodes
}
fn tree_nodes(n: usize) -> usize {
    (n * 2).saturating_sub(1)
}
fn read_index(ids: &HashMap<usize, u32>, addr: Item) -> Result<u32> {
    ids.get(&(addr as usize))
        .copied()
        .ok_or("unknown broadphase leaf")
}
unsafe fn image(
    arc: &mut impl Archive,
    tree: Tree,
    ids: &HashMap<usize, u32>,
    used: &mut [bool],
) -> Result<TreeImage> {
    let leaves = arc.size(tree.leaves as usize, used.len())?;
    let path = arc.word(tree.path)?;
    let mut entries = if arc.loading() {
        Vec::with_capacity(tree_nodes(leaves))
    } else {
        Vec::new()
    };
    // Rebalancing changes preorder even if none of the bodies moved.
    // Stream in left-first order. Only a restore needs a full node pool.
    let mut pending = Vec::new();
    if !arc.loading() && !tree.root.is_null() {
        pending.push(tree.root);
    }
    let mut slots = usize::from(leaves != 0);
    for _ in 0..tree_nodes(leaves) {
        if slots == 0 {
            return Err("excess broadphase branches");
        }
        slots -= 1;
        let (volume, leaf) = if arc.loading() {
            (EMPTY, NONE)
        } else {
            let node = pending.pop().ok_or("missing broadphase node")?;
            let node = unsafe { node.as_ref() }.ok_or("null broadphase node")?;
            (
                node.bounds,
                if node.child[1].is_null() {
                    read_index(ids, node.child[0].cast())?
                } else {
                    pending.extend([node.child[1], node.child[0]]);
                    NONE
                },
            )
        };
        let volume = bounds(arc, volume)?;
        let leaf = arc.word(leaf)?;
        if leaf == NONE {
            slots += 2
        } else {
            let seen = used.get_mut(leaf as usize).ok_or("bad broadphase leaf")?;
            if std::mem::replace(seen, true) {
                return Err("duplicate broadphase leaf");
            }
        }
        if arc.loading() {
            entries.push(Record { volume, leaf });
        }
    }
    if slots != 0 || !pending.is_empty() {
        return Err("missing broadphase branches");
    }
    Ok(TreeImage {
        entries,
        leaves: leaves as i32,
        path,
    })
}
unsafe fn install(to: &mut Tree, source: TreeImage, items: &[Item], pool: &mut Vec<Link>) {
    to.path = source.path;
    to.leaves = source.leaves;
    to.root = ptr::null_mut();
    let mut pending: Vec<(Link, usize)> = vec![];
    for elem in source.entries {
        let p = pool.pop().unwrap();
        let (parent, slot) = pending.pop().unwrap_or((ptr::null_mut(), 0));
        let mut child = [ptr::null_mut(); 2];
        if elem.leaf == NONE {
            pending.extend([(p, 1), (p, 0)])
        } else {
            let item = items[elem.leaf as usize];
            unsafe { (*item).leaf = p };
            child[0] = item.cast();
        }
        unsafe {
            p.write(Node {
                bounds: elem.volume,
                parent,
                child,
            });
            if parent.is_null() {
                to.root = p
            } else {
                (*parent).child[slot] = p
            }
        }
    }
}
struct Identity {
    uid: i32,
    group: i32,
    mask: i32,
    bounds: Volume,
}

// Rebalancing a large tree can move nearly every node without changing
// the static proxy array or the order of its age queue. Retain the reverse
// lookup already built by the visitor. Only the current scene can use it.
// The weak observer keeps no world or historical checkpoint alive.
pub(in super::super) struct FixedOrder {
    ids: HashMap<usize, u32>,
    start: Option<usize>,
}
static WATCH: Mutex<Weak<FixedOrder>> = Mutex::new(Weak::new());

impl FixedOrder {
    fn watch(self) -> Arc<Self> {
        let active = Arc::new(self);
        *WATCH.lock().unwrap_or_else(|e| e.into_inner()) = Arc::downgrade(&active);
        active
    }

    pub(in super::super) fn prefix(&self) -> Option<usize> {
        let active = WATCH.lock().unwrap_or_else(|e| e.into_inner());
        self.start.filter(|_| ptr::eq(active.as_ptr(), self))
    }
}

// Waking or erasing any watched proxy invalidates its original bounds,
// ID and queue position. Sleeping actors only prepend to that queue and
// cannot affect the relative order of the watched prefix.
pub(super) fn forget_order(proxy: Option<Item>) {
    let mut active = WATCH.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(p) = proxy
        && let Some(order) = active.upgrade()
        && !order.ids.contains_key(&p.addr())
    {
        return;
    }
    *active = Weak::new();
}

unsafe fn visit(
    arc: &mut impl Archive,
    trees: &mut [Tree; 2],
    heads: &mut [Item; 3],
    items: &[Item],
) -> Result<FixedOrder> {
    let n = items.len();
    arc.matches(n as u32)?;
    // Lookups only. Proxy ordinals follow the saved world array.
    let ids: HashMap<_, _> = items
        .iter()
        .enumerate()
        .map(|(i, &p)| (p as usize, i as u32))
        .collect();
    if ids.len() != n || ids.contains_key(&0) {
        return Err("stale broadphase proxy");
    }
    let mut proxies = if arc.loading() {
        Vec::with_capacity(n)
    } else {
        Vec::new()
    };
    for &p in items {
        let item = unsafe { &*p };
        let saved = Identity {
            uid: arc.word(item.uid as u32)? as i32,
            group: arc.word(item.group as u32)? as i32,
            mask: arc.word(item.mask as u32)? as i32,
            bounds: bounds(arc, item.bounds)?,
        };
        if arc.loading() {
            proxies.push(saved);
        }
    }
    let mut queues: [Vec<usize>; 3] = Default::default();
    let mut staged = vec![false; n];
    for (&first, queue) in heads.iter().zip(&mut queues) {
        let mut cursor = first;
        loop {
            let current = if arc.loading() || cursor.is_null() {
                NONE
            } else {
                read_index(&ids, cursor)?
            };
            let ordinal = arc.word(current)?;
            if ordinal == NONE {
                break;
            }
            let idx = ordinal as usize;
            let seen = staged.get_mut(idx).ok_or("invalid broadphase stage")?;
            if std::mem::replace(seen, true) {
                return Err("invalid broadphase list");
            }
            queue.push(idx);
            if !arc.loading() {
                cursor = unsafe { (*cursor).links[1] }
            }
        }
    }
    if staged.contains(&false) {
        return Err("incomplete broadphase stages");
    }
    let mut used = vec![false; n];
    let moving = unsafe { image(arc, trees[0], &ids, &mut used)? };
    let start = arc.position();
    let fixed = unsafe { image(arc, trees[1], &ids, &mut used)? };
    if used.contains(&false) || fixed.leaves as usize != queues[2].len() {
        return Err("inconsistent broadphase trees");
    }
    if !arc.loading() {
        return Ok(FixedOrder { ids, start });
    }
    let mut left = unsafe { collect(&trees[0]) };
    left.extend(unsafe { collect(&trees[1]) });
    let need = moving.entries.len() + fixed.entries.len();
    let borrowed = left.len();
    while left.len() < need {
        let p = unsafe { bullet_memory::allocate(size_of::<Node>(), 16).cast::<Node>() };
        if p.is_null() {
            for extra in left.drain(borrowed..) {
                unsafe { bullet_memory::release(extra.cast()) }
            }
            return Err("broadphase allocation failed");
        }
        left.push(p);
    }
    for (&item, proxy) in items.iter().zip(proxies) {
        unsafe {
            (*item).uid = proxy.uid;
            (*item).group = proxy.group;
            (*item).mask = proxy.mask;
            (*item).bounds = proxy.bounds;
        }
    }
    for (stage, queue) in queues.iter().enumerate() {
        heads[stage] = ptr::null_mut();
        for &i in queue.iter().rev() {
            let p = items[i];
            let next = heads[stage];
            unsafe {
                (*p).stage = stage as i32;
                (*p).links = [ptr::null_mut(), next];
                if !next.is_null() {
                    (*next).links[0] = p
                }
            }
            heads[stage] = p;
        }
    }
    unsafe {
        install(&mut trees[0], moving, items, &mut left);
        install(&mut trees[1], fixed, items, &mut left);
        for p in left {
            bullet_memory::release(p.cast())
        }
    }
    Ok(FixedOrder { ids, start })
}

// Bullet 2.89 checkpoint adaptation. See ../BULLET-LICENSE.txt.
// Stable indices and contact values cross this boundary. Allocator addresses,
// user pointers, RTTI and virtual dispatch tables never do.
use super::super::{
    bullet_abi::Raw,
    bullet_array::{Array, method},
    bullet_memory, collision_world,
    compound::collision::checkpoint as compound,
    convex_pair,
    dynamics::bodies::State,
    manifold::{
        Point, algorithms,
        api::{Manifold, Wrapper},
    },
    pair_cache::{Pair, children},
};
use super::broadphase::World as Broadphase;

struct Contacts(Array<*mut Manifold>);
impl Contacts {
    unsafe fn list(algorithm: Raw) -> Self {
        let mut list = Self(Array::default());
        unsafe {
            method::<extern "C" fn(Raw, &mut Array<*mut Manifold>)>(algorithm, 4)(
                algorithm,
                &mut list.0,
            );
        }
        list
    }
}
impl Drop for Contacts {
    fn drop(&mut self) {
        // Only the temporary list belongs to us. The dispatcher owns all
        // manifolds in the list, including on an incompatible checkpoint.
        unsafe { self.0.clear() }
    }
}

unsafe fn point(arc: &mut impl Archive, p: *mut Point) -> Result<()> {
    // A Bullet vector has three meaningful coordinates and a spare SIMD
    // lane. Never read that lane (the externally supplied value can have
    // uninitialized storage). Retain the wire stride for old seek anchors.
    // No user pointer or struct padding is part of the history.
    unsafe {
        if arc.loading() {
            p.write_bytes(0, 1)
        }
        for off in [0, 16, 32, 48, 64] {
            arc.field(p.byte_add(off).cast(), 12)?;
            arc.word(0)?;
        }
        arc.field(p.byte_add(80).cast(), 36)?; // materials & feature IDs
        arc.field(p.byte_add(128).cast(), 44)?; // solver impulses, flags & age
        for off in [172, 188] {
            arc.field(p.byte_add(off).cast(), 12)?;
            arc.word(0)?;
        }
    }
    Ok(())
}

unsafe fn contacts(
    arc: &mut impl Archive,
    dispatcher: Raw,
    p: Raw,
    bodies: [&Wrapper; 2],
) -> Result<()> {
    unsafe {
        let old = if arc.loading() {
            None
        } else {
            Some(Contacts::list(p))
        };
        let count = arc.size(old.as_ref().map_or(0, |v| v.0.len as usize), 4096)?;
        // A factory may skip allocation if both bodies are already asleep
        // when restoring. Reproduce ownership at the original contact.
        if arc.loading()
            && let Some((own, slot, swapped)) =
                convex_pair::api::contact_slot(p).or_else(|| algorithms::contact_slot(p))
        {
            if count == 1 && (*slot).is_null() {
                let [a, b] = if swapped {
                    [bodies[1], bodies[0]]
                } else {
                    bodies
                };
                let create = method::<
                    extern "C" fn(Raw, *const State, *const State) -> *mut Manifold,
                >(dispatcher, 3);
                let m = create(dispatcher, a.body, b.body);
                if m.is_null() {
                    return Err("manifold allocation failed");
                }
                *slot = m;
                *own = true;
            } else if count == 0 && *own && !(*slot).is_null() {
                method::<extern "C" fn(Raw, *mut Manifold)>(dispatcher, 4)(dispatcher, *slot);
                *slot = ptr::null_mut();
                *own = false;
            }
        }
        let all = old.unwrap_or_else(|| Contacts::list(p));
        if count != all.0.len as usize {
            return Err("incompatible contact manifold");
        }
        for idx in 0..count {
            let m = &mut **all.0.data.add(idx);
            m.breaking = f32::from_bits(arc.word(m.breaking.to_bits())?);
            m.processing = f32::from_bits(arc.word(m.processing.to_bits())?);
            let n = arc.size(m.count as usize, m.points.len())?;
            if arc.loading() {
                m.count = n as i32
            }
            for v in &mut m.points[..n] {
                point(arc, v.as_mut_ptr())?
            }
        }
        Ok(())
    }
}

type Body = *const Wrapper;
unsafe fn algorithm(
    arc: &mut impl Archive,
    dispatcher: Raw,
    slot: *mut Raw,
    bodies: [&Wrapper; 2],
    depth: u32,
) -> Result<()> {
    if depth > 48 {
        return Err("compound shape nesting too deep");
    }
    unsafe {
        let mut p = *slot;
        let active = arc.word(u32::from(!p.is_null()))?;
        if active == 0 {
            arc.matches(0)?;
            if !p.is_null() {
                compound::discard(dispatcher, p);
                *slot = ptr::null_mut();
            }
            return Ok(());
        }
        if active != 1 {
            return Err("invalid contact state");
        }
        let [a, b] = bodies;
        if p.is_null() {
            let create =
                method::<extern "C" fn(Raw, Body, Body, *mut Manifold, i32) -> Raw>(dispatcher, 2);
            p = create(dispatcher, a, b, ptr::null_mut(), 1);
            if p.is_null() {
                return Err("missing contact algorithm");
            }
            *slot = p;
        }
        let kind = compound::kind(p);
        arc.matches(kind)?;
        if kind == 1 {
            return contacts(arc, dispatcher, p, bodies);
        }
        let (children, swapped) = compound::children(p);
        let n = (*children).len;
        arc.matches(n as u32)?;
        let [first, other] = if swapped { [b, a] } else { bodies };
        for i in 0..n {
            let mut pose = MaybeUninit::uninit();
            let child = compound::child(first, i, &mut pose).ok_or("invalid child collision")?;
            let sub = (*children).data.add(i as usize);
            algorithm(arc, dispatcher, sub, [&child, other], depth + 1)?;
        }
        if kind == 3 {
            let cache = compound::cached_pairs(p);
            let count = arc.size((*cache).pairs.len as usize, 1 << 20)?;
            for i in 0..count {
                let (x, y) = if arc.loading() {
                    (0, 0)
                } else {
                    let hit = &*(*cache).pairs.data.add(i);
                    (hit.a, hit.b)
                };
                let x = arc.word(x as u32)? as i32;
                let y = arc.word(y as u32)? as i32;
                let mut ta = MaybeUninit::uninit();
                let mut tb = MaybeUninit::uninit();
                let wa = compound::child(a, x, &mut ta).ok_or("invalid first compound child")?;
                let wb = compound::child(b, y, &mut tb).ok_or("invalid second compound child")?;
                let hit = if arc.loading() {
                    let hit = children::add(&mut *cache, x, y);
                    if hit.is_null() || (*cache).pairs.len as usize != i + 1 {
                        return Err("invalid compound pair");
                    }
                    hit
                } else {
                    (*cache).pairs.data.add(i)
                };
                algorithm(
                    arc,
                    dispatcher,
                    (*hit).data.as_mut_ptr(),
                    [&wa, &wb],
                    depth + 1,
                )?;
            }
        }
    }
    Ok(())
}

unsafe fn wrapper(body: *const State) -> Wrapper {
    unsafe {
        Wrapper {
            parent: ptr::null(),
            shape: (*body).shape,
            body,
            world: (&raw const (*body).world).cast(),
            pre_transform: ptr::null(),
            part: -1,
            index: -1,
        }
    }
}

unsafe fn restore_pairs(
    arc: &mut impl Archive,
    dispatcher: Raw,
    cache: Raw,
    objects: &Array<*mut State>,
    pairs: *mut Array<Pair>,
) -> Result<()> {
    unsafe {
        let count = arc.size((*pairs).len as usize, 1 << 20)?;
        for i in 0..count {
            let pair = if arc.loading() {
                let x = arc.word(0)? as usize;
                let y = arc.word(0)? as usize;
                if x == y || x >= objects.len as usize || y >= objects.len as usize {
                    return Err("invalid broadphase pair");
                }
                let first = (**objects.data.add(x)).proxy.cast();
                let second = (**objects.data.add(y)).proxy.cast();
                let pair = method::<extern "C" fn(Raw, Item, Item) -> *mut Pair>(cache, 2)(
                    cache, first, second,
                );
                if pair.is_null()
                    || (*pairs).len as usize != i + 1
                    || (*pair).a.cast() != first
                    || (*pair).b.cast() != second
                {
                    return Err("broadphase pair order changed");
                }
                pair
            } else {
                (*pairs).data.add(i)
            };
            let a = (*(*pair).a).client.cast::<State>();
            let b = (*(*pair).b).client.cast::<State>();
            if !arc.loading() {
                let x = (*a).index as usize;
                let y = (*b).index as usize;
                if x == y || x >= objects.len as usize || y >= objects.len as usize {
                    return Err("stale broadphase pair");
                }
                arc.word(x as u32)?;
                arc.word(y as u32)?;
            }
            algorithm(
                arc,
                dispatcher,
                &raw mut (*pair).algorithm,
                [&wrapper(a), &wrapper(b)],
                0,
            )?;
        }
        Ok(())
    }
}

// A large terrain normally occupies a contiguous prefix of the world array.
// In that case each DBVT can use local leaf ordinals. A ragdoll entering the
// moving tree no longer shifts a single byte of the fixed tree. Reuse the
// full visitor (including validation and node ownership) for each half.
unsafe fn half(
    arc: &mut impl Archive,
    bp: &mut Broadphase,
    fixed: bool,
    proxies: &[Item],
) -> Result<FixedOrder> {
    let i = usize::from(fixed);
    let t = &mut bp.trees[i];
    let mut trees = [Tree {
        root: ptr::null_mut(),
        leaves: 0,
        path: 0,
    }; 2];
    trees[i] = Tree {
        root: t.root,
        leaves: t.leaves,
        path: t.path,
    };
    let mut heads = [ptr::null_mut(); 3];
    let queues = if fixed { 2..3 } else { 0..2 };
    heads[queues.clone()].copy_from_slice(&bp.roots[queues.clone()]);
    let order = unsafe { visit(arc, &mut trees, &mut heads, proxies)? };
    if arc.loading() {
        t.root = trees[i].root;
        t.leaves = trees[i].leaves;
        t.path = trees[i].path;
        bp.roots[queues.clone()].copy_from_slice(&heads[queues]);
    }
    Ok(order)
}

pub(in super::super) unsafe fn checkpoint<A: Archive>(
    arc: &mut A,
    world: *mut collision_world::World,
    terrain: Terrain<A>,
) -> Result<Option<Arc<FixedOrder>>> {
    unsafe {
        let dispatcher = (*world).dispatcher;
        let bp = (*world).broadphase.cast::<Broadphase>();
        let cache = (*bp).cache;
        let pairs = method::<extern "C" fn(Raw) -> *mut Array<Pair>>(cache, 7)(cache);
        if arc.loading() {
            if terrain.skip() == 0 {
                if (*bp).trees[1].leaves >= 1024 {
                    forget_order(None);
                }
                super::broadphase::changing(&*bp);
            }
            // Release in reverse order so the cache's swap removal doesn't
            // introduce an extra permutation into the manifold table.
            for n in (1..=(*pairs).len).rev() {
                let last = (*pairs).data.add((n - 1) as usize);
                method::<extern "C" fn(Raw, Item, Item, Raw) -> Raw>(cache, 3)(
                    cache,
                    (*last).a.cast(),
                    (*last).b.cast(),
                    dispatcher,
                );
                if (*pairs).len != n - 1 {
                    return Err("could not clear broadphase pairs");
                }
            }
        }
        let bp = &mut *bp;
        counters(arc, bp)?;
        let objects = &(*world).objects;
        let n = objects.len as usize;
        let proxies = |range: std::ops::Range<usize>| -> Vec<Item> {
            range
                .map(|i| (**objects.data.add(i)).proxy.cast())
                .collect()
        };
        // The owner already checked the array length and stored order.
        if terrain.count() > n {
            return Err("invalid fixed tree size");
        }
        let keep = terrain.skip() != 0;
        let mut order = None;
        match terrain {
            Terrain::Combined => {
                let mut trees = bp.trees.each_ref().map(|t| Tree {
                    root: t.root,
                    leaves: t.leaves,
                    path: t.path,
                });
                visit(arc, &mut trees, &mut bp.roots, &proxies(0..n))?;
                if arc.loading() {
                    for (t, saved) in bp.trees.iter_mut().zip(trees) {
                        t.root = saved.root;
                        t.leaves = saved.leaves;
                        t.path = saved.path;
                    }
                }
            }
            Terrain::Separate(k, fixed) => {
                order = Some(half(fixed, bp, true, &proxies(0..k))?.watch());
                half(arc, bp, false, &proxies(k..n))?;
            }
            Terrain::Reused(k) => {
                half(arc, bp, false, &proxies(k..n))?;
            }
            Terrain::Rebalanced(saved, fixed) => {
                let previous = saved.order.as_ref().ok_or("missing fixed order")?;
                let k = previous.ids.len();
                let t = &bp.trees[1];
                if fixed.loading()
                    || previous.prefix().is_none()
                    || fixed.position() != previous.start
                    || t.leaves as usize != k
                    || k > n
                {
                    return Err("invalid fixed tree prefix");
                }
                // Emit exactly the same preorder and duplicate checks as the
                // full visitor. The tree path also affects future balancing.
                let tree = Tree {
                    root: t.root,
                    leaves: t.leaves,
                    path: t.path,
                };
                image(fixed, tree, &previous.ids, &mut vec![false; k])?;
                half(arc, bp, false, &proxies(k..n))?;
                order = Some(previous.clone());
            }
        }
        if arc.loading() && !keep {
            super::broadphase::changing(bp);
        }
        restore_pairs(arc, dispatcher, cache, objects, pairs)?;
        Ok(order)
    }
}

/// Every proxy is in exactly one of the two trees. Checking the short
/// active suffix and both counts proves the rest of the list is fixed.
/// Sleeping actors, edited/interleaved arrays and small maps can always
/// use the ordinary combined representation.
pub(in super::super) unsafe fn fixed_revision(
    world: &collision_world::World,
    count: usize,
) -> Option<u64> {
    unsafe {
        let bp = world.broadphase.cast::<Broadphase>().as_ref()?;
        let list = &world.objects;
        if !(1024..=1 << 20).contains(&count)
            || list.len < count as i32
            || list.len > list.cap
            || list.len > 1 << 20
            || list.data.is_null()
            || bp.trees[1].leaves != count as i32
            || bp.trees[0].leaves != list.len - count as i32
        {
            return None;
        }
        for i in count..list.len as usize {
            let body = (*list.data.add(i)).as_ref()?;
            if !(0..2).contains(&body.proxy.cast::<Proxy>().as_ref()?.stage) {
                return None;
            }
        }
        Some(super::broadphase::revision())
    }
}

pub(in super::super) fn counters(arc: &mut impl Archive, bp: &mut Broadphase) -> Result<()> {
    bp.prediction = f32::from_bits(arc.word(bp.prediction.to_bits())?);
    for v in [
        &mut bp.stage,
        &mut bp.fixed_rate,
        &mut bp.dynamic_rate,
        &mut bp.cleanup_rate,
        &mut bp.new_pairs,
        &mut bp.fixed_left,
    ] {
        *v = arc.word(*v as u32)? as i32;
    }
    bp.calls = arc.word(bp.calls)?;
    bp.updates = arc.word(bp.updates)?;
    bp.ratio = f32::from_bits(arc.word(bp.ratio.to_bits())?);
    for v in [&mut bp.pid, &mut bp.cursor, &mut bp.uid] {
        *v = arc.word(*v as u32)? as i32;
    }
    let mut flags = [u8::from(bp.deferred), u8::from(bp.dirty)];
    arc.data(&mut flags)?;
    if flags.iter().any(|&x| x > 1) || !(0..2).contains(&bp.stage) {
        return Err("invalid broadphase stage");
    }
    bp.deferred = flags[0] != 0;
    bp.dirty = flags[1] != 0;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sleeping_visitor_does_not_retire_the_order_but_a_moved_tree_does() {
        let mut keys = [0u8; 2];
        let [tree, visitor] = keys
            .each_mut()
            .map(|cell| ptr::from_mut(cell).cast::<Proxy>());
        let order = || {
            FixedOrder {
                ids: HashMap::from([(tree.addr(), 0)]),
                start: Some(503),
            }
            .watch()
        };
        let saved = order();
        forget_order(Some(visitor));
        assert_eq!(saved.prefix(), Some(503));
        forget_order(Some(tree));
        assert_eq!(saved.prefix(), None);
        let next = order();
        assert_eq!(next.prefix(), Some(503));
        let another = order();
        assert_eq!(next.prefix(), None);
        forget_order(None);
        assert_eq!(another.prefix(), None);
    }

    #[derive(Default)]
    struct Recording(Vec<u8>);
    impl Archive for Recording {
        fn loading(&self) -> bool {
            false
        }
        fn data(&mut self, bytes: &mut [u8]) -> Result<()> {
            self.0.extend_from_slice(bytes);
            Ok(())
        }
        unsafe fn field(&mut self, cell: *mut std::ffi::c_void, size: usize) -> Result<()> {
            self.0
                .extend_from_slice(unsafe { std::slice::from_raw_parts(cell.cast(), size) });
            Ok(())
        }
    }

    #[test]
    fn tree_stream_uses_leaf_ordinals_and_exact_left_first_bounds() {
        let mut keys = [0u8, 0u8];
        let [a, b] = keys.each_mut().map(|p| ptr::from_mut(p).cast::<Node>());
        let ids = HashMap::from([(a.addr(), 0), (b.addr(), 1)]);
        let node = |x: f32, child| Node {
            bounds: Volume {
                lo: Axis {
                    v: [x, -0., 1.],
                    padding: MaybeUninit::uninit(),
                },
                hi: Axis {
                    v: [4., 5., 6.],
                    padding: MaybeUninit::uninit(),
                },
            },
            parent: ptr::null_mut(),
            child,
        };
        let mut left = node(2., [b, ptr::null_mut()]);
        let mut right = node(3., [a, ptr::null_mut()]);
        let mut root = node(1., [&raw mut left, &raw mut right]);
        let tree = Tree {
            root: &raw mut root,
            leaves: 2,
            path: 17,
        };
        let mut out = Recording::default();
        // Leaf keys are opaque. Only the three nodes are read.
        unsafe { image(&mut out, tree, &ids, &mut [false; 2]) }.unwrap();
        let mut expected = vec![2, 17];
        for (x, id) in [(1., NONE), (2., 1), (3., 0)] {
            expected.extend([x, -0., 1., 4., 5., 6.].map(f32::to_bits));
            expected.push(id);
        }
        assert_eq!(
            out.0,
            expected
                .into_iter()
                .flat_map(u32::to_le_bytes)
                .collect::<Vec<_>>()
        );
        let wrong = Tree { leaves: 1, ..tree };
        assert!(unsafe { image(&mut out, wrong, &ids, &mut [false; 2]) }.is_err());
    }

    #[test]
    fn point_history_ignores_pointer_and_unused_vector_lanes() {
        fn record(fill: u8) -> Vec<u8> {
            let mut storage = MaybeUninit::<Point>::zeroed();
            let p = storage.as_mut_ptr().cast::<u8>();
            let mut arc = Recording::default();
            unsafe {
                for off in [12, 28, 44, 60, 76, 184, 200, 204] {
                    p.add(off).write_bytes(fill, 4)
                }
                p.add(116).write_bytes(fill, 12);
                p.add(132).write(53);
                point(&mut arc, p.cast()).unwrap()
            }
            arc.0
        }
        let sample = record(43);
        assert_eq!(record(171), sample);
        assert_eq!(sample.len(), 192);
        assert_eq!(sample[120], 53);
        assert_eq!(sample.iter().filter(|&&v| v != 0).count(), 1);
    }
}
