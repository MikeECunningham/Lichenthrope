//! A host's BeforeSessionSave hooks can put spawn recipes on live actors.
//! Let the card writer see those values, but never publish them to the next
//! simulation tick. The VM checkpoint only owns globals, not scene tables.
//!
//! Swap in a private copy on the first write to an owner. Untouched tables
//! need no work and the original nodes (including borrowed strings) survive.
use super::{Ptr, SCRIPT_PARAMS_PARAMETER_MAP, Storage, owned};
use crate::{SceneReference, view::tree};
use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
    pin::Pin,
};

thread_local! {
    static ACTIVE: Cell<bool> = const { Cell::new(false) };
    static COPIES: RefCell<BTreeMap<Ptr, Saved>> = const { RefCell::new(BTreeMap::new()) };
}

struct Saved {
    owner: (u32, u32),
    original: Pin<Box<Storage<48>>>,
}

impl Saved {
    // The live table and this pinned copy have separate nodes. Swapping
    // the roots also retargets both trees' sentinel links.
    unsafe fn take(owner: (u32, u32), params: Ptr) -> Self {
        let mut original = Box::pin(Storage::new(Some(owned::free)));
        // SAFETY: The scene owns params. The new tree is pinned before initializing its
        // sentinel and the copy finishes before either root changes.
        unsafe {
            let table = params.add(SCRIPT_PARAMS_PARAMETER_MAP);
            let copy = original.as_mut().create(|p| owned::copy_init(p, table));
            tree::balance::swap(table, copy);
        }
        Self { owner, original }
    }

    unsafe fn restore(mut self, params: Ptr) {
        // SAFETY: Drop resolved the same live owner before swapping its table with the
        // separately pinned original.
        unsafe {
            tree::balance::swap(
                params.add(SCRIPT_PARAMS_PARAMETER_MAP),
                self.original.as_mut().address_mut(),
            );
        }
        // The temporary values now belong to original and drop here.
    }
}

#[inline]
pub(super) unsafe fn writing(params: Ptr) -> bool {
    if !ACTIVE.get() {
        return false;
    }
    // SAFETY: called with a live ScriptParams immediately before mutation.
    unsafe { isolate(params) };
    true
}

#[cold]
unsafe fn isolate(params: Ptr) {
    COPIES.with_borrow_mut(|copies| {
        if let std::collections::btree_map::Entry::Vacant(entry) = copies.entry(params) {
            // Transient tables that aren't part of this world don't survive
            // the export. Never hold a reference to them for restoration.
            // SAFETY: The write barrier passes a live parameter table before any update.
            if let Some(owner) = unsafe { SceneReference::parameter_owner(params) } {
                // SAFETY: This is the first mutation, and no script runs between lookup and
                // copy.
                entry.insert(unsafe { Saved::take(owner, params) });
            }
        }
    })
}

/// A single synchronous card export on the scene thread.
pub(crate) struct Export(std::marker::PhantomData<*mut ()>);

impl Export {
    /// # Safety
    /// The engine thread must have a loaded scene through the end of capture.
    pub(crate) unsafe fn begin() -> Self {
        assert!(!ACTIVE.replace(true), "nested session capture");
        Self(std::marker::PhantomData)
    }
}

impl Drop for Export {
    fn drop(&mut self) {
        ACTIVE.set(false);
        let reference = SceneReference::for_script(b"ScriptParams").unwrap();
        for (previous, saved) in COPIES.take() {
            // Reacquire the owner by ID and type. A save hook may have
            // retired an actor. Never dereference a remembered address.
            let (id, kind) = saved.owner;
            // SAFETY: The export keeps the scene alive. Resolution checks the owner by ID
            // and kind without reading the old pointer.
            if let Ok(current) = unsafe { reference.resolve(id, kind) }
                && current.cast::<u8>() == previous
            {
                // SAFETY: The resolved parameter address also matches the saved owner.
                unsafe { saved.restore(current.cast()) }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{c_text, scripting::scriptparams::*, text};

    #[test]
    fn actor_recipe_is_visible_for_capture_only_and_original_nodes_survive() {
        unsafe {
            let params = std::pin::pin!(Storage::<56>::new(Some(owned::drop_params)));
            let p = params.create(|out| owned::init_params(out));
            let key = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
            let key = key.create(|out| text::from_c(out, c_text(c"Survival Kind")));
            let recipe = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
            let recipe = recipe.create(|out| text::from_c(out, c_text(c"Session Spawn")));
            let value = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
            let value = value.create(|out| {
                text::from_c(out, c_text(c"spawn data larger than the inline buffer"))
            });
            script_params_as_add_int(p, key, 2);
            let node = parameter(p, b"Survival Kind").unwrap();
            let saved = Saved::take((3, 4), p);
            assert_ne!(node, parameter(p, b"Survival Kind").unwrap());
            script_params_as_remove(p, key);
            script_params_as_add_string(p, recipe, value);
            assert!(!script_params_has_param(p, key));
            assert!(script_params_has_param(p, recipe));
            saved.restore(p);
            assert_eq!(Some(node), parameter(p, b"Survival Kind"));
            assert_eq!(script_params_as_get_int(p, key), 2);
            assert!(!script_params_has_param(p, recipe));
        }
    }

    #[test]
    fn empty_owner_can_gain_and_lose_its_first_parameter() {
        unsafe {
            let params = std::pin::pin!(Storage::<56>::new(Some(owned::drop_params)));
            let p = params.create(|out| owned::init_params(out));
            let key = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
            let key = key.create(|out| text::from_c(out, c_text(c"export")));
            let saved = Saved::take((0, 0), p);
            script_params_as_add_int(p, key, 1);
            assert!(script_params_has_param(p, key));
            saved.restore(p);
            assert!(!script_params_has_param(p, key));
        }
    }
}
