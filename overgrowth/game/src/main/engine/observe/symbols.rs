//! Named globals for actor snapshots. Only indices are cached. Rebuilding
//! a module invalidates both successful and missing lookups. Fetch the
//! declared type and live value on each read, even on a cache hit.
use super::{AS_CONTEXT_MODULE, CStr, DECISIONS, Ptr, ffi, intent};
use std::{cell::RefCell, collections::BTreeMap, rc::Rc};

#[derive(Clone, Copy)]
pub(super) struct Symbol(pub i32);

impl Symbol {
    pub unsafe fn find(module: Ptr, name: &CStr) -> Self {
        if module.is_null() {
            return Self(-1);
        }
        Self(unsafe {
            ffi::as_i_script_module_get_global_var_index_by_name(
                module,
                name.as_ptr().cast_mut().cast(),
            )
        })
    }
}

pub(super) struct Symbols {
    module: usize,
    pub decisions: [Symbol; DECISIONS.len()],
    pub values: [Symbol; intent::VALUES.len()],
    pub vectors: [Symbol; intent::VECTORS.len()],
    pub state: Symbol,
    pub knocked_out: Symbol,
    pub on_ground: Symbol,
    pub target_id: Symbol,
    pub chase_target_id: Symbol,
    pub goal: Symbol,
    pub lobby_pvp_ai: Symbol,
    pub pvp_focus: Symbol,
    pub pvp_assignment: Symbol,
    pub lobby_escort_player_id: Symbol,
    pub time: Symbol,
    pub pvp_sight_time: Symbol,
    pub pvp_seen_count: Symbol,
    pub pvp_seen_ids: Symbol,
    pub temp_health: Symbol,
    pub permanent_health: Symbol,
    pub blood_health: Symbol,
    pub weapon_slots: Symbol,
}

thread_local! {
    static TABLES: RefCell<BTreeMap<usize, Rc<Symbols>>> = const { RefCell::new(BTreeMap::new()) };
}

pub(crate) fn forget_observers(owner: Ptr) {
    let _ = TABLES.try_with(|m| m.borrow_mut().remove(&owner.addr()));
}

impl Symbols {
    pub unsafe fn get(ctx: Ptr, module: Ptr) -> Rc<Self> {
        TABLES.with(|tables| {
            let key = ctx.addr() + AS_CONTEXT_MODULE;
            if let Some(found) = tables.borrow().get(&key)
                && found.module == module.addr()
            {
                return found.clone();
            }
            let find = |name| unsafe { Symbol::find(module, name) };
            let plan = Rc::new(Self {
                module: module.addr(),
                decisions: DECISIONS.map(find),
                values: intent::VALUES.map(find),
                vectors: intent::VECTORS.map(find),
                state: find(c"state"),
                knocked_out: find(c"knocked_out"),
                on_ground: find(c"on_ground"),
                target_id: find(c"target_id"),
                chase_target_id: find(c"chase_target_id"),
                goal: find(c"goal"),
                lobby_pvp_ai: find(c"lobby_pvp_ai"),
                pvp_focus: find(c"pvp_focus"),
                pvp_assignment: find(c"pvp_assignment"),
                lobby_escort_player_id: find(c"lobby_escort_player_id"),
                time: find(c"time"),
                pvp_sight_time: find(c"pvp_sight_time"),
                pvp_seen_count: find(c"pvp_seen_count"),
                pvp_seen_ids: find(c"pvp_seen_ids"),
                temp_health: find(c"temp_health"),
                permanent_health: find(c"permanent_health"),
                blood_health: find(c"blood_health"),
                weapon_slots: find(c"weapon_slots"),
            });
            tables.borrow_mut().insert(key, plan.clone());
            plan
        })
    }
}
