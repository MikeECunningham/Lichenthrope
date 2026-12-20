//! Particle impacts create short-lived decals. Fires create dynamic lights.
//! Rendering settings, particle LOD,
//! and rewinding can all change their count. They remain fully addressable by
//! scripts but never advance the first-free allocator for gameplay objects.
//! Other very large explicit IDs are stored sparsely here as well.
use super::Ptr;
use std::cell::Cell;
use std::collections::BTreeMap;
use std::sync::Mutex;

// Keep the ordinary effect range exactly representable by script floats.
pub(super) const FIRST: i32 = 1 << 23;
// A character retains the IDs of its shadow projectors in script globals.
// Give those a disjoint range from particle marks, which can be absent on seek.
pub(super) const SHADOWS: i32 = FIRST + (1 << 20);
// The render pass can add a dynamic light before the first simulation
// tick or much later when a fire enters a local viewport. Never let either
// case change the next ID of a collision shape, weapon, or character.
pub(super) const LIGHTS: i32 = SHADOWS + (1 << 20);
thread_local! {
    static DRAWING: Cell<bool> = const { Cell::new(false) };
}

pub(crate) struct Drawing(bool);
impl Drawing {
    pub(crate) fn enter() -> Self {
        Self(DRAWING.replace(true))
    }
}
impl Drop for Drawing {
    fn drop(&mut self) {
        DRAWING.set(self.0);
    }
}
#[cfg(test)]
fn during_draw<T>(run: impl FnOnce() -> T) -> T {
    let _scope = Drawing::enter();
    run()
}

pub(super) fn local_light() -> bool {
    DRAWING.get() && super::placements::separate_lights()
}

pub(super) const SHADOW_PATH: &str = "Data/Objects/Decals/blob_shadow.xml";
type Index = BTreeMap<(usize, i32), usize>;
static INDEX: Mutex<Index> = Mutex::new(BTreeMap::new());
fn index() -> std::sync::MutexGuard<'static, Index> {
    INDEX.lock().unwrap_or_else(|e| e.into_inner())
}

fn free(entries: &Index, owner: usize, start: i32) -> i32 {
    let mut candidate = start;
    for (&(_, id), _) in entries.range((owner, start)..=(owner, i32::MAX)) {
        if id != candidate {
            break;
        }
        candidate += 1;
    }
    candidate
}
pub(super) fn next(table: Ptr, start: i32) -> i32 {
    free(&index(), table.addr(), start)
}
pub(super) fn set(table: Ptr, id: i32, object: Ptr) {
    let key = (table.addr(), id);
    if object.is_null() {
        index().remove(&key);
    } else {
        index().insert(key, object.expose_provenance());
    }
}
pub(super) fn get(table: Ptr, id: i32) -> Ptr {
    let addr = index()
        .get(&(table.addr(), id))
        .copied()
        .unwrap_or_default();
    std::ptr::with_exposed_provenance_mut(addr)
}
pub(super) fn clear(table: Ptr) {
    index().retain(|(owner, _), _| *owner != table.addr());
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn render_ownership_is_local_and_restored_on_exit() {
        assert!(!DRAWING.get());
        during_draw(|| {
            assert!(DRAWING.get());
            during_draw(|| assert!(DRAWING.get()));
            std::thread::spawn(|| assert!(!DRAWING.get()))
                .join()
                .unwrap();
            assert!(DRAWING.get());
        });
        assert!(!DRAWING.get());
    }

    #[test]
    fn isolated_effects_reuse_the_first_free_slot() {
        let mut slots = Index::from([((0, FIRST), 1), ((1, FIRST + 1), 2), ((2, FIRST), 3)]);
        assert_eq!(free(&slots, 0, FIRST), FIRST + 1);
        assert_eq!(free(&slots, 1, FIRST), FIRST);
        slots.insert((0, LIGHTS), 5);
        assert_eq!(free(&slots, 0, LIGHTS), LIGHTS + 1);
        assert_eq!(free(&slots, 0, SHADOWS), SHADOWS);
        assert_eq!(free(&slots, 0, FIRST), FIRST + 1);
        slots.insert((1, FIRST), 4);
        assert_eq!(free(&slots, 1, FIRST), FIRST + 2);
        slots.remove(&(1, FIRST + 1));
        assert_eq!(free(&slots, 1, FIRST), FIRST + 1);
        assert_eq!(free(&slots, 2, FIRST), FIRST + 1);
    }
}
