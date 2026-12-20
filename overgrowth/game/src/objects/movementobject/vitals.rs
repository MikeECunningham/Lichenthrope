//! Actor ownership at the live snapshot boundary. Only an owner's script
//! simulates injury. A playback proxy gets the latest confirmed health with
//! delayed movement, and reconciles held items separately at packet arrival.
use super::*;
use crate::snapshot::{self, Vitals};
use std::ffi::CStr;

type Name = &'static CStr;
const HEALTH: [Name; 4] = [
    c"temp_health",
    c"permanent_health",
    c"blood_health",
    c"block_health",
];
const STATE: [Name; 15] = [
    c"knocked_out",
    c"state",
    c"on_ground",
    c"startled",
    c"active_blocking",
    c"ko_shield",
    c"duck_amount",
    c"target_id",
    c"tethered",
    c"tether_id",
    c"block_stunned",
    c"block_stunned_by_id",
    c"weapon_slots",
    c"primary_weapon_slot",
    c"attacked_by_id",
];

// The actor owns these globals. Resolve through the module's name cache on
// every access. Never keep an address across a script callback or hot reload.
struct Actor(Ptr);

impl Actor {
    fn context(&self) -> Ptr {
        unsafe { ffi::unique_ptr_get(self.0.add(MOVEMENT_OBJECT_AS_CONTEXT)) }
    }

    fn field(&self, name: Name) -> Ptr {
        unsafe {
            let context = self.context();
            if context.is_null() {
                return NULL;
            }
            ffi::as_context_get_var_ptr(context, c_text(name))
        }
    }

    fn supported(&self) -> bool {
        unsafe {
            let support = self.0.add(MOVEMENT_OBJECT_NET_VITALS_SUPPORT).cast::<i32>();
            if support.read() == -1 && !self.context().is_null() {
                support.write(i32::from(
                    STATE
                        .into_iter()
                        .chain(HEALTH)
                        .all(|key| !self.field(key).is_null()),
                ));
            }
            support.read() == 1 && !self.context().is_null()
        }
    }

    fn int(&self, name: Name) -> i32 {
        unsafe {
            self.field(name)
                .cast::<i32>()
                .as_ref()
                .copied()
                .unwrap_or_default()
        }
    }

    fn float(&self, name: Name) -> f32 {
        unsafe {
            self.field(name)
                .cast::<f32>()
                .as_ref()
                .copied()
                .unwrap_or_default()
        }
    }

    fn flag(&self, name: Name) -> bool {
        unsafe { self.field(name).as_ref().is_some_and(|&v| v != 0) }
    }

    fn wounded(&self) -> bool {
        self.float(c"blood_damage") > 0.0
            || self.flag(c"cut_throat")
            || self.flag(c"on_fire")
            || (!self.field(c"max_ko_shield").is_null()
                && self.int(c"ko_shield") < self.int(c"max_ko_shield"))
    }

    fn unaware(&self) -> bool {
        let mut value = 0i32;
        unsafe {
            let context = self.context();
            let id = self
                .0
                .add(MOVEMENT_OBJECT_AS_FUNCS)
                .add(IS_UNAWARE)
                .cast::<i32>()
                .read();
            if ffi::as_context_has_function(context, id) {
                let result = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_as_arg)));
                let out = result.create(|dst| {
                    ffi::init_as_arg(dst);
                });
                out.add(AS_ARG_TYPE).cast::<u32>().write(AS_INT);
                out.add(AS_ARG_DATA)
                    .cast::<Ptr>()
                    .write((&raw mut value).cast());
                let args = std::pin::pin!(Storage::<144>::new(Some(ffi::drop_as_arglist)));
                ffi::as_context_call_script_function(
                    context,
                    id,
                    args.create(|dst| {
                        ffi::init_as_arglist(dst);
                    }),
                    out,
                );
            }
        }
        value == 1
    }
}

pub(super) unsafe fn supported(this: Ptr) -> bool {
    Actor(this).supported()
}

pub(super) unsafe fn capture(this: Ptr, out: Ptr) {
    let a = Actor(this);
    unsafe {
        if !a.supported() {
            out.add(VITALS_VALID).write(0);
            return;
        }
        let online = ffi::online_instance();
        let original = |id| {
            if id == -1 {
                -1
            } else {
                ffi::online_get_original_id(online, id)
            }
        };
        let knocked_out = a.int(c"knocked_out") as u8;
        let state = a.int(c"state") as u8;
        let unaware = a.unaware();
        let flags = [
            (a.flag(c"on_ground"), snapshot::ON_GROUND),
            (a.flag(c"startled"), snapshot::STARTLED),
            (a.flag(c"active_blocking"), snapshot::BLOCKING),
            (unaware, snapshot::UNAWARE),
            (a.wounded(), snapshot::HAS_WOUND),
            (
                this.add(MOVEMENT_OBJECT_NET_RESTORE_PHASE).read() != 0,
                snapshot::RESTORE_PHASE,
            ),
            (
                this.add(MOVEMENT_OBJECT_NET_RESTORE_SUCCEEDED).read() != 0,
                snapshot::RESTORE_SUCCEEDED,
            ),
        ]
        .into_iter()
        .fold(0, |bits, (set, mask)| if set { bits | mask } else { bits });
        let weapons = a.field(c"weapon_slots");
        let count = if weapons.is_null() {
            0
        } else {
            ffi::c_script_array_get_size(weapons) as usize
        };
        out.cast::<Vitals>().write(Vitals {
            valid: true,
            knocked_out,
            state,
            flags,
            shield: a.int(c"ko_shield").clamp(0, 255) as u8,
            health: HEALTH.map(|key| a.float(key)),
            duck: a.float(c"duck_amount"),
            target: original(a.int(c"target_id")),
            tethered: a.int(c"tethered") as u8,
            tether_id: original(a.int(c"tether_id")),
            stunned: a.float(c"block_stunned"),
            stunned_by: original(a.int(c"block_stunned_by_id")),
            attacked_by: original(a.int(c"attacked_by_id")),
            primary: a.int(c"primary_weapon_slot") as u8,
            slots: std::array::from_fn(|i| {
                if i < count {
                    original(
                        ffi::c_script_array_at(weapons, i as u32)
                            .cast::<i32>()
                            .read(),
                    )
                } else {
                    -1
                }
            }),
        });
    }
}

pub(super) unsafe fn apply(this: Ptr, v: Vitals) {
    let a = Actor(this);
    unsafe {
        if this.add(MOVEMENT_OBJECT_NETWORK_PROXY).read() == 0 || !v.valid || !a.supported() {
            return;
        }
        let effects = snapshot::proxy_health(
            &v,
            a.float(c"temp_health"),
            a.float(c"blood_health"),
            a.int(c"knocked_out"),
            this.add(MOVEMENT_OBJECT_NET_RESTORE_PHASE).read() != 0,
        );
        let online = ffi::online_instance();
        let local = |id| {
            if id == -1 {
                -1
            } else {
                ffi::online_get_object_id(online, id)
            }
        };
        this.add(MOVEMENT_OBJECT_NET_UNAWARE)
            .write(u8::from(v.flags & snapshot::UNAWARE != 0));
        this.add(MOVEMENT_OBJECT_NET_HAS_WOUND)
            .write(u8::from(effects.wound));
        this.add(MOVEMENT_OBJECT_NET_RESTORE_SUCCEEDED)
            .write(u8::from(effects.succeeded));
        if effects.acknowledged {
            this.add(MOVEMENT_OBJECT_NET_RESTORE_PHASE)
                .write(u8::from(effects.phase));
            this.add(MOVEMENT_OBJECT_NET_RESTORE_PENDING).write(0);
            if effects.clean {
                ffi::rigged_object_clean_blood(ffi::movement_object_rigged_object(this));
            }
        }
        if effects.damaged {
            let last = a.field(c"last_damaged_time").cast::<f32>();
            let time = a.field(c"time").cast::<f32>();
            if !last.is_null() && !time.is_null() {
                last.write(time.read());
            }
        }
        for (key, value) in [
            (c"knocked_out", i32::from(v.knocked_out)),
            (c"state", i32::from(v.state)),
            (c"ko_shield", i32::from(v.shield)),
            (c"target_id", local(v.target)),
            (c"tethered", i32::from(v.tethered)),
            (c"tether_id", local(v.tether_id)),
            (c"block_stunned_by_id", local(v.stunned_by)),
            (c"attacked_by_id", local(v.attacked_by)),
        ] {
            a.field(key).cast::<i32>().write(value);
        }
        for (key, flag) in [
            (c"on_ground", snapshot::ON_GROUND),
            (c"startled", snapshot::STARTLED),
            (c"active_blocking", snapshot::BLOCKING),
        ] {
            a.field(key).write(u8::from(v.flags & flag != 0));
        }
        for (key, value) in HEALTH
            .into_iter()
            .zip(v.health)
            .chain([(c"duck_amount", v.duck), (c"block_stunned", v.stunned)])
        {
            a.field(key).cast::<f32>().write(value);
        }
        // The receiver applied slots immediately on arrival, before playback.
        if effects.knockout {
            let graph = this.add(OBJECT_SCENEGRAPH).cast::<Ptr>().read();
            if graph.is_null() {
                return;
            }
            let level = graph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>().read();
            if level.is_null() {
                return;
            }
            let event = if effects.died {
                "character_died"
            } else {
                "character_knocked_out"
            };
            let text = format!("{event} {}", ffi::object_get_id(this));
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::level_message(
                level,
                tmp.create(|dst| {
                    crate::text::from_bytes(dst, text.as_ptr().cast_mut(), text.len() as u64)
                }),
            );
        }
    }
}

// The SDK exposes this by value. Keep one representation for the shop and
// the owner deciding whether a restore may actually be consumed.
#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub(crate) struct RestoreState {
    pub(crate) available: bool,
    pub(crate) damage: f32,
    ongoing: bool,
}
const _: () = assert!(size_of::<RestoreState>() == 12 && align_of::<RestoreState>() == 4);

impl RestoreState {
    fn active(health: [f32; 4], ongoing: bool) -> Self {
        let least = health.into_iter().fold(1.0_f32, f32::min);
        Self {
            available: true,
            damage: 1.0 - least.max(0.0),
            ongoing,
        }
    }

    pub(crate) fn injured(&self) -> bool {
        self.damage > 0.0 || self.ongoing
    }

    pub(crate) fn price(&self, ceiling: i32) -> i32 {
        crate::economy::heal_price(self.damage, self.ongoing, ceiling)
    }
}

fn named<T>(name: Name, f: impl FnOnce(Ptr) -> T) -> T {
    unsafe {
        let text = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        f(text.create(|dst| {
            ffi::init_basic_string(dst, c_text(name));
        }))
    }
}

const FULL: Name = c"void RecoverHealth()";
const PARTIAL: Name = c"void RecoverPartialHealth(float)";

pub(crate) unsafe extern "C" fn restore_state(this: Ptr) -> RestoreState {
    let a = Actor(this);
    unsafe {
        if this.add(OBJECT_ENABLED).read() == 0
            || !a.supported()
            || this.add(MOVEMENT_OBJECT_NET_RESTORE_PENDING).read() != 0
            || !named(FULL, |decl| ffi::movement_object_has_function(this, decl))
        {
            return RestoreState::default();
        }
        let online = ffi::online_instance();
        if a.int(c"knocked_out") != 0 {
            return if ffi::online_is_survival_mode(online)
                && named(c"progression_shop_heal", |key| {
                    ffi::online_mode_setting(online, key) != 0
                }) {
                RestoreState {
                    available: true,
                    damage: 1.0,
                    ongoing: true,
                }
            } else {
                RestoreState::default()
            };
        }
        let health = HEALTH.map(|key| a.float(key));
        let ongoing = if ffi::online_is_local_avatar(online, ffi::object_get_id(this)) {
            a.wounded()
        } else {
            this.add(MOVEMENT_OBJECT_NET_HAS_WOUND).read() != 0
        };
        RestoreState::active(health, ongoing)
    }
}

fn partial_health(value: f32, downed: bool, fraction: f32) -> f32 {
    let start = if downed { 0.0 } else { value };
    start + (1.0 - start) * fraction
}

impl Actor {
    fn full(&self) -> bool {
        named(FULL, |decl| unsafe {
            ffi::as_context_call_script_function_5(self.context(), decl)
        })
    }

    fn partial(&self, mut fraction: f32) -> bool {
        unsafe {
            named(PARTIAL, |decl| {
                if ffi::movement_object_has_function(self.0, decl) {
                    let args = std::pin::pin!(Storage::<144>::new(Some(ffi::drop_as_arglist)));
                    let list = args.create(|dst| {
                        ffi::init_as_arglist(dst);
                    });
                    ffi::as_arglist_add_2(list, (&raw mut fraction).cast());
                    return ffi::as_context_call_script_function_4(self.context(), decl, list);
                }
                // Third-party character scripts can implement only full recovery.
                let downed = self.int(c"knocked_out") != 0;
                if downed {
                    self.full();
                }
                for key in [
                    c"permanent_health",
                    c"temp_health",
                    c"blood_health",
                    c"block_health",
                ] {
                    let p = self.field(key).cast::<f32>();
                    if !p.is_null() {
                        p.write(partial_health(p.read(), downed, fraction));
                    }
                }
                let bleeding = self.field(c"blood_damage").cast::<f32>();
                if !bleeding.is_null() {
                    bleeding.write(bleeding.read() * (1.0 - fraction));
                }
                true
            })
        }
    }
}

pub(super) unsafe fn restore(this: Ptr, phase: bool, fraction: f32) {
    unsafe {
        let pending = this.add(MOVEMENT_OBJECT_NET_RESTORE_PENDING);
        let applied = this.add(MOVEMENT_OBJECT_NET_RESTORE_PHASE);
        if applied.read() == u8::from(phase) {
            pending.write(0);
            return;
        }
        this.add(MOVEMENT_OBJECT_NET_RESTORE_FRACTION)
            .cast::<f32>()
            .write(fraction);
        if !ffi::online_is_local_avatar(ffi::online_instance(), ffi::object_get_id(this)) {
            // Don't quote a second purchase while waiting for the owner's ack.
            pending.write(1);
            return;
        }
        pending.write(0);
        let a = Actor(this);
        let succeeded = this.add(MOVEMENT_OBJECT_NET_RESTORE_SUCCEEDED);
        let injured = restore_state(this).injured();
        succeeded.write(u8::from(injured));
        if injured {
            let ok = if fraction < 1.0 {
                a.partial(fraction)
            } else {
                a.full()
            };
            succeeded.write(u8::from(ok));
            if ok && fraction >= 1.0 {
                let wound = a.field(c"cut_throat");
                if !wound.is_null() {
                    wound.write(0);
                }
                ffi::rigged_object_clean_blood(ffi::movement_object_rigged_object(this));
            }
        }
        applied.write(u8::from(phase));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shop_charges_for_the_largest_wound_including_ongoing_damage() {
        for i in 0..4 {
            let mut h = [1.0; 4];
            h[i] = 0.375;
            assert_eq!(RestoreState::active(h, false).price(80), 50);
            h[i] = -0.875;
            assert_eq!(RestoreState::active(h, false).price(80), 80);
        }
        let well = RestoreState::active([1.0; 4], false);
        assert!(well.available && !well.injured());
        assert_eq!(well.price(80), 0);
        let bleeding = RestoreState::active([1.0; 4], true);
        assert!(bleeding.injured());
        assert_eq!(bleeding.price(80), 1);
        assert!(!RestoreState::default().available);
    }

    #[test]
    fn fallback_revival_applies_the_purchased_fraction_from_zero() {
        assert_eq!(partial_health(0.5, true, 0.25), 0.25);
        assert_eq!(partial_health(0.5, false, 0.25), 0.625);
        assert_eq!(partial_health(-0.125, true, 0.5), 0.5);
    }
}
