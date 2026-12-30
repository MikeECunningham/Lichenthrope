//! Local checkpoint metadata for classes with observable finalizers.
//! Script callbacks can inspect other objects or update shared globals.
//! Rebuilding by declaration order alone can reverse two such callbacks.
use super::{Collector, Heap, Ptr};
use crate::script_vm::object;
use crate::script_vm::sdk::*;
use std::collections::BTreeMap;

/// A finalizer may re-publish its receiver. Such an instance must never
/// receive a second callback, including after it is restored from disk.
///
/// # Safety
/// The object must be a live, exclusively accessible SDK script object.
pub unsafe fn completed(obj: Ptr, restore: Option<bool>) -> Option<bool> {
    unsafe {
        if !object::has_finalizer(field(obj, CLASS)) {
            return None;
        }
        let bit = obj.add(FINALIZED).cast::<bool>();
        if let Some(value) = restore {
            bit.write(value);
        }
        Some(bit.read())
    }
}

/// Capture only relative graph ordinals. A raw allocator address, SDK
/// registration number or a stale object not reachable from a root must
/// not affect the checkpoint or the witness.
///
/// # Safety
/// The caller must hold a live engine and prevent concurrent graph edits.
pub unsafe fn capture_order(engine: Ptr, nodes: &BTreeMap<usize, u32>) -> Vec<u32> {
    let collector = unsafe { Collector::from_owner(engine.add(COLLECTOR)) };
    let heap = collector.state();
    let mut live: Vec<_> = heap
        .old
        .entries
        .iter()
        .chain(&heap.young.entries)
        .filter_map(|e| nodes.get(&e.object.addr()).map(|n| (e.order, *n)))
        .collect();
    live.sort_unstable();
    live.into_iter().map(|(_, n)| n).collect()
}

/// Permute the order keys already owned by this graph. Objects external to
/// the archive keep their keys and every future allocation follows the live
/// set. This must run after a complete collection of the discarded graph.
///
/// # Safety
/// The engine must be live and its graph quiescent during restoration.
pub unsafe fn restore_order(engine: Ptr, nodes: &[usize]) -> Result<(), &'static str> {
    if nodes.len() < 2 {
        return Ok(());
    }
    let collector = unsafe { Collector::from_owner(engine.add(COLLECTOR)) };
    let _active = collector
        .running
        .try_lock()
        .map_err(|_| "collector already active")?;
    let mut heap = collector.state();
    let Heap { old, young, .. } = &mut *heap;
    let mut positions = BTreeMap::new();
    for (i, &addr) in nodes.iter().enumerate() {
        if positions.insert(addr, i).is_some() {
            return Err("repeated collector node");
        }
    }
    let mut live: Vec<_> = old
        .entries
        .iter_mut()
        .chain(&mut young.entries)
        .filter_map(|e| positions.get(&e.object.addr()).map(|i| (*i, e)))
        .collect();
    if live.len() != nodes.len() {
        return Err("missing collector node");
    }
    live.sort_unstable_by_key(|(i, _)| *i);
    let mut ranks: Vec<_> = live.iter().map(|(_, e)| e.order).collect();
    ranks.sort_unstable();
    for (index, ((i, e), rank)) in live.into_iter().zip(ranks).enumerate() {
        if index != i {
            return Err("repeated live collector node");
        }
        e.order = rank;
    }
    Ok(())
}
