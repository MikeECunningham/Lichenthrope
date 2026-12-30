//! Resolve observations once per compiled module. Combat queries and the
//! tick observer use the same rules for scalar and replaceable globals.
use super::{AS_CONTEXT_MODULE, DECISIONS, Ptr, intent};
use crate::script_state::{lich_ck_id, lich_ck_type};
pub(super) use crate::scripting::angelscript::asmodule::variables::Symbol;
// Lookup only. Script order comes from declaration indices, never the
// storage addresses used as local cache keys here.
use bevy_platform::collections::HashMap;
use std::{
    cell::{OnceCell, RefCell},
    rc::Rc,
};

pub(super) struct Symbols {
    module: usize,
    global_count: u32,
    vec3: OnceCell<Option<u32>>,
    int_array: OnceCell<Option<u32>>,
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
    static TABLES: RefCell<HashMap<usize, Rc<Symbols>>> = const { RefCell::new(HashMap::new()) };
}

pub(crate) fn forget_observers(owner: Ptr) {
    let _ = TABLES.try_with(|m| m.borrow_mut().remove(&owner.addr()));
}

impl Symbols {
    // Parsing a template declaration goes through the script compiler. Ask
    // only on first use, so mods without these fields need no extra types.
    pub unsafe fn int_array(&self, ctx: Ptr) -> Option<u32> {
        *self.int_array.get_or_init(|| unsafe {
            u32::try_from(lich_ck_id(ctx.cast(), c"array<int>".as_ptr())).ok()
        })
    }

    pub unsafe fn vec3(&self, ctx: Ptr) -> Option<u32> {
        *self.vec3.get_or_init(|| unsafe {
            let id = lich_ck_id(ctx.cast(), c"vec3".as_ptr());
            (id > 0 && lich_ck_type(ctx.cast(), id).size == 12).then_some(id as u32)
        })
    }

    pub unsafe fn get(ctx: Ptr, module: Ptr) -> Rc<Self> {
        let global_count = if module.is_null() {
            0
        } else {
            unsafe { crate::dispatch::script::module_get_global_var_count(module) }
        };
        TABLES.with(|tables| {
            let key = ctx.addr() + AS_CONTEXT_MODULE;
            if let Some(found) = tables.borrow().get(&key)
                && found.module == module.addr()
                && found.global_count == global_count
            {
                return found.clone();
            }
            let find = |name| unsafe { Symbol::find(module, name) };
            let plan = Rc::new(Self {
                module: module.addr(),
                global_count,
                vec3: OnceCell::new(),
                int_array: OnceCell::new(),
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
