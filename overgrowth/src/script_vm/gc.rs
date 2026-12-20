//! Incremental tracing and refcount sweeps. Altered from AngelScript 2.32
//! as_gc.cpp, Copyright (c) 2003–2017 Andreas Jonsson. See LICENSE.
//!
//! An object becomes visible to collection when its registration completes.
//! The address index is only for looking up a reported edge. Sequence
//! numbers order the work that can invoke script destructors. The numbers
//! are unique within the engine and never go into a command or a replay.
//!
//! Collection is non-reentrant. A finalizer can allocate, query statistics,
//! call back into the collector and even resurrect an object. A short lock
//! protects the tables, but is never held during a VM or application call.
mod cycles;
mod methods;
pub(super) mod order;
use super::{NULL, Ptr, sdk::*};
use std::sync::{Mutex, MutexGuard};

#[derive(Clone, Copy)]
struct Entry {
    object: Ptr,
    ty: Ptr,
    sequence: u64,
    // The SDK registration serial is never rewritten. Only finalization
    // order follows a restored graph, even if its allocation order differs.
    order: u64,
}

// SAFETY: an entry is an owning GC reference to a registered SDK object
// and its type metadata. It can be published by a VM thread. Dereferencing
// it for collection requires exclusive processing, as in the original SDK.
unsafe impl Send for Entry {}

#[derive(Default)]
struct Heap {
    young: Generation,
    old: Generation,
    cycles: cycles::Walk,
    added: u64,
    start: [u64; 3],
    destroyed: u32,
    early: u32,
    detected: u32,
}

#[derive(Default)]
struct Generation {
    entries: Vec<Entry>,
    cursor: Option<usize>,
    repeat: bool,
}

#[derive(Default)]
pub(super) struct Collector {
    callbacks: std::sync::atomic::AtomicBool,
    running: Mutex<()>,
    heap: Mutex<Heap>,
}

// The SDK reserves 360 bytes for this member. The Rust collector owns
// both mutexes, lists, map and sweep cursors. No SDK container or lock
// lives in the reserved tail. The engine writes GC_ENGINE after creation.
#[unsafe(export_name = "_ZN19asCGarbageCollectorC1Ev")]
unsafe extern "C" fn init(gc: Ptr) {
    unsafe {
        gc.add(GC_ENGINE).cast::<Ptr>().write(NULL);
        gc.add(GC_STATE)
            .cast::<*mut Collector>()
            .write(Box::into_raw(Box::default()));
    }
}

#[unsafe(export_name = "_ZN19asCGarbageCollectorC2Ev")]
unsafe extern "C" fn init_base(gc: Ptr) {
    unsafe { init(gc) }
}

#[unsafe(export_name = "_ZN19asCGarbageCollectorD1Ev")]
unsafe extern "C" fn dispose(gc: Ptr) {
    unsafe {
        let heap = gc.add(GC_STATE).cast::<*mut Collector>().read();
        drop(Box::from_raw(heap));
    }
}

#[unsafe(export_name = "_ZN19asCGarbageCollectorD2Ev")]
unsafe extern "C" fn dispose_base(gc: Ptr) {
    unsafe { dispose(gc) }
}

impl Collector {
    unsafe fn from_owner<'a>(gc: Ptr) -> &'a Self {
        // SAFETY: initialized by the embedded collector constructor.
        unsafe { &*field::<*const Self>(gc, GC_STATE) }
    }

    pub(super) unsafe fn may_finalize(engine: Ptr) -> bool {
        let collector = unsafe { Self::from_owner(engine.add(COLLECTOR)) };
        collector
            .callbacks
            .load(std::sync::atomic::Ordering::Relaxed)
    }

    pub(super) unsafe fn track_finalizer(engine: Ptr) {
        let collector = unsafe { Self::from_owner(engine.add(COLLECTOR)) };
        collector
            .callbacks
            .store(true, std::sync::atomic::Ordering::Relaxed);
    }

    fn state(&self) -> MutexGuard<'_, Heap> {
        self.heap.lock().unwrap_or_else(|p| p.into_inner())
    }

    // Each step visits at most one entry. When removing it the element
    // swapped into that slot has not been inspected yet. Complete another
    // pass after a destruction which might have released other objects.
    fn sweep(&self, engine: Ptr, recent: bool) -> bool {
        let (index, entry, promote) = {
            let mut heap = self.state();
            loop {
                let start = heap.start;
                let added = heap.added;
                let generation = if recent {
                    &mut heap.young
                } else {
                    &mut heap.old
                };
                let index = generation.cursor.unwrap_or(0);
                if let Some(&entry) = generation.entries.get(index) {
                    let first = generation.cursor.is_none();
                    generation.cursor = Some(index + 1);
                    if recent && first {
                        heap.start = [start[1], start[2], added];
                    }
                    break (index, entry, recent && entry.sequence < heap.start[0]);
                }
                generation.cursor = None;
                if !std::mem::take(&mut generation.repeat) {
                    return false;
                }
            }
        };

        // No other collector can remove this entry, but a destructor can
        // append entries, so never hold a pointer into the vector here.
        let Some(count) = entry.count(engine) else {
            entry.warn(engine, None);
            let mut heap = self.state();
            let generation = if recent {
                &mut heap.young
            } else {
                &mut heap.old
            };
            generation.entries.swap_remove(index);
            generation.cursor = Some(index);
            heap.destroyed = heap.destroyed.wrapping_add(1);
            return true;
        };
        if count == 1 {
            let dropped = entry.release_last(engine);
            let mut heap = self.state();
            let generation = if recent {
                &mut heap.young
            } else {
                &mut heap.old
            };
            generation.repeat = true;
            if dropped {
                generation.entries.swap_remove(index);
                generation.cursor = Some(index);
                heap.destroyed = heap.destroyed.wrapping_add(1);
                heap.early = heap.early.wrapping_add(u32::from(recent));
            }
        } else if promote {
            let mut heap = self.state();
            heap.young.entries.swap_remove(index);
            heap.young.cursor = Some(index);
            heap.old.entries.push(entry);
        }
        true
    }

    fn full(&self, engine: Ptr, detect: bool, destroy: bool) {
        let mut size = {
            let mut heap = self.state();
            if detect {
                let Heap {
                    young, old, cycles, ..
                } = &mut *heap;
                old.entries.append(&mut young.entries);
                if unsafe { super::boundary::deferred(engine) } {
                    old.entries.sort_unstable_by_key(|e| e.order);
                }
                cycles.restart();
            }
            if destroy {
                for recent in [false, true] {
                    let g = if recent {
                        &mut heap.young
                    } else {
                        &mut heap.old
                    };
                    g.cursor = None;
                    g.repeat = false;
                }
            }
            heap.old.entries.len()
        };
        loop {
            if detect {
                while self.detect(engine) {}
            }
            if destroy {
                if !detect {
                    while self.sweep(engine, true) {}
                }
                while self.sweep(engine, false) {}
            }
            let remaining = self.state().old.entries.len();
            if size == remaining {
                return;
            }
            size = remaining;
        }
    }

    fn on_allocation(&self, engine: Ptr) {
        if self.state().young.entries.is_empty() {
            return;
        }
        let Ok(_active) = self.running.try_lock() else {
            return;
        };
        if !self.state().old.entries.is_empty() {
            self.detect(engine);
            self.sweep(engine, false);
        }
        let steps = self.state().young.entries.len().min(10);
        for _ in 0..steps {
            self.sweep(engine, true);
        }
    }
}

#[unsafe(export_name = "_ZN19asCGarbageCollector19AddScriptObjectToGCEPvP13asCObjectType")]
pub(super) unsafe extern "C-unwind" fn add(gc: Ptr, object: Ptr, ty: Ptr) -> i32 {
    let engine = unsafe { field(gc, GC_ENGINE) };
    if object.is_null() || ty.is_null() {
        unsafe { methods::invalid(engine) };
        return -5;
    }
    let collector = unsafe { Collector::from_owner(gc) };
    let mut entry = Entry {
        object,
        ty,
        sequence: 0,
        order: 0,
    };
    entry.call(engine, ADDREF);
    if unsafe { field(engine, GARBAGE_COLLECT) && !super::boundary::deferred(engine) } {
        collector.on_allocation(engine);
    }
    let mut heap = collector.state();
    entry.sequence = heap.added;
    entry.order = heap.added;
    heap.added += 1;
    heap.young.entries.push(entry);
    entry.sequence as i32
}

#[unsafe(export_name = "_ZN19asCGarbageCollector14GarbageCollectEjj")]
pub(super) unsafe extern "C-unwind" fn collect(gc: Ptr, flags: u32, iterations: u32) -> i32 {
    let engine = unsafe { field(gc, GC_ENGINE) };
    let collector = unsafe { Collector::from_owner(gc) };
    let Ok(_active) = collector.running.try_lock() else {
        return 1;
    };
    let detect = flags & GC_DETECT != 0 || flags & GC_DESTROY == 0;
    let destroy = flags & GC_DESTROY != 0 || flags & GC_DETECT == 0;
    if flags & GC_FULL != 0 {
        collector.full(engine, detect, destroy);
        return 0;
    }
    for _ in 0..iterations {
        if destroy {
            collector.sweep(engine, true);
            collector.sweep(engine, false);
        }
        if detect && !collector.state().old.entries.is_empty() {
            collector.detect(engine);
        }
    }
    1
}

pub(super) unsafe fn object_count(gc: Ptr) -> u32 {
    let heap = unsafe { Collector::from_owner(gc) }.state();
    (heap.young.entries.len() + heap.old.entries.len()) as u32
}

#[unsafe(export_name = "_ZNK19asCGarbageCollector13GetStatisticsEPjS0_S0_S0_S0_")]
unsafe extern "C" fn statistics(
    gc: Ptr,
    count: *mut u32,
    destroyed: *mut u32,
    detected: *mut u32,
    recent: *mut u32,
    early: *mut u32,
) {
    let heap = unsafe { Collector::from_owner(gc) }.state();
    let new = heap.young.entries.len();
    for (dst, value) in [
        (count, (new + heap.old.entries.len()) as u32),
        (destroyed, heap.destroyed),
        (detected, heap.detected),
        (recent, new as u32),
        (early, heap.early),
    ] {
        if !dst.is_null() {
            unsafe { dst.write(value) }
        }
    }
}

#[unsafe(export_name = "_ZN19asCGarbageCollector13GetObjectInGCEjPjPPvPP11asITypeInfo")]
unsafe extern "C" fn get(
    gc: Ptr,
    index: u32,
    sequence: *mut u32,
    object: *mut Ptr,
    ty: *mut Ptr,
) -> i32 {
    let heap = unsafe { Collector::from_owner(gc) }.state();
    let index = index as usize;
    let row = if index < heap.young.entries.len() {
        heap.young.entries.get(index)
    } else {
        heap.old.entries.get(index - heap.young.entries.len())
    };
    unsafe {
        if !sequence.is_null() {
            sequence.write(row.map_or(0, |r| r.sequence as u32))
        }
        if !object.is_null() {
            object.write(row.map_or(NULL, |r| r.object))
        }
        if !ty.is_null() {
            ty.write(row.map_or(NULL, |r| r.ty))
        }
    }
    if row.is_some() { 0 } else { -5 }
}

// As in the SDK this is the final shutdown pass, called after all modules
// and application references should have gone away.
#[unsafe(export_name = "_ZN19asCGarbageCollector34ReportAndReleaseUndestroyedObjectsEv")]
unsafe extern "C-unwind" fn report(gc: Ptr) -> i32 {
    let engine = unsafe { field(gc, GC_ENGINE) };
    let collector = unsafe { Collector::from_owner(gc) };
    let Ok(_active) = collector.running.try_lock() else {
        return 0;
    };
    let mut count = 0;
    loop {
        let entry = collector.state().old.entries.get(count).copied();
        let Some(entry) = entry else { break };
        entry.report(engine);
        count += 1;
    }
    count as i32
}
