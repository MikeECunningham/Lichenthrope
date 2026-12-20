// SPDX-License-Identifier: Apache-2.0
//! AngelScript combat entry points. In/out parameters may alias. Read all
//! inputs by value before the first write, then publish in script order.
//! ScoreWound objects belong to the caller even if another mod retains a
//! handle. Only copy their flat LichCredit records across this boundary.
use super::*;
use crate::{Ptr, scripting::angelscript::add_on::scriptarray::scriptarray as array};

unsafe extern "C" fn recover_tick(
    block: Ptr,
    temp: Ptr,
    permanent: f32,
    pending: Ptr,
    dt: f32,
    tick: f32,
) -> f32 {
    unsafe {
        let result = lich_recover(
            *block.cast(),
            *temp.cast(),
            permanent,
            *pending.cast(),
            dt,
            tick,
        );
        *block.cast() = result.block;
        *temp.cast() = result.temporary;
        *pending.cast() = result.pending;
        result.bleed
    }
}

unsafe extern "C" fn bleed_tick(
    remaining: Ptr,
    applied: f32,
    damage: Ptr,
    health: Ptr,
    awake: bool,
    flush: Ptr,
    exhausted: Ptr,
) -> f32 {
    unsafe {
        let result = lich_bleed(
            *remaining.cast(),
            applied,
            *damage.cast(),
            *health.cast(),
            awake,
        );
        *remaining.cast() = result.remaining;
        *damage.cast() = result.damage;
        *health.cast() = result.health;
        *flush.cast() = result.flush;
        *exhausted.cast() = result.exhausted;
        result.credit
    }
}

unsafe extern "C" fn partial_heal(
    permanent: Ptr,
    temp: Ptr,
    blood: Ptr,
    block: Ptr,
    pending: Ptr,
    amount: Ptr,
    maximum: f32,
    fraction: f32,
) {
    unsafe {
        let mut p = Pools {
            permanent: *permanent.cast(),
            temp: *temp.cast(),
            blood: *blood.cast(),
            block: *block.cast(),
            pending: *pending.cast(),
            amount: *amount.cast(),
        };
        lich_partial_heal(&mut p, maximum, fraction);
        *permanent.cast() = p.permanent;
        *temp.cast() = p.temp;
        *blood.cast() = p.blood;
        *block.cast() = p.block;
        *pending.cast() = p.pending;
        *amount.cast() = p.amount;
    }
}

unsafe extern "C" fn impact_damage(
    impulse: f32,
    mult: f32,
    scale: f32,
    death: bool,
    controlled: bool,
    difficulty: f32,
    shield: i32,
    air: f32,
    new_shield: Ptr,
) -> f32 {
    unsafe {
        let result = super::impact_damage(ImpactEvent {
            impulse,
            mult,
            scale,
            death,
            controlled,
            difficulty,
            shield,
            air,
        });
        *new_shield.cast() = result.shield;
        result.damage
    }
}

unsafe extern "C" fn resting_damping(
    still: Ptr,
    dt: f32,
    speed: f32,
    free: bool,
    water: bool,
) -> f32 {
    unsafe {
        let result = lich_resting(*still.cast(), dt, speed, free, water);
        *still.cast() = result.still;
        result.amount
    }
}

unsafe extern "C" fn guard_damage(
    health: Ptr,
    damage: f32,
    mult: f32,
    blunt: f32,
    defender: i32,
    attacker: i32,
    countered: bool,
    leg: bool,
    force: Ptr,
) -> f32 {
    unsafe {
        let result = super::guard_damage(GuardStrike {
            health: *health.cast(),
            damage,
            multiplier: mult,
            blunt,
            defender,
            attacker,
            countered,
            leg,
        });
        *health.cast() = result.remaining;
        *force.cast() = result.force;
        result.base
    }
}

unsafe extern "C" fn guard_test(
    block: Ptr,
    blood: f32,
    difficulty: f32,
    dot: f32,
    sharp: f32,
    scale: f32,
    defender: i32,
    attacker: i32,
    flipping: bool,
    grounded: bool,
    ragdoll: bool,
    controlled: bool,
    startled: bool,
    attacking: bool,
    blockable: bool,
    armed: bool,
    armor: bool,
    trainer: bool,
    animate: Ptr,
) -> bool {
    unsafe {
        let guard = Guard {
            block: *block.cast(),
            blood,
            difficulty,
            dot,
            sharp,
            scale,
            defender,
            attacker,
            flipping,
            grounded,
            ragdoll,
            controlled,
            startled,
            attacking,
            blockable,
            armed,
            armor,
            trainer,
        };
        // This chance originally lived in a character script. Use the
        // same lane as the script's other RangedRandomFloat calls.
        let result = guard.resolve(|| crate::random::script_range(0., 0.99));
        *block.cast() = result.health;
        *animate.cast() = result.animate;
        result.allowed
    }
}

unsafe extern "C" fn restore_ledger(scratch: Ptr, flesh: bool, mut amount: f32, removed: Ptr) {
    unsafe {
        array::resize(removed.cast(), 0);
        let count = array::len(scratch.cast());
        if amount <= 0. || amount.is_nan() || count == 0 {
            return;
        }
        // Index each wound so two identical hits can still be retired separately.
        let mut rows = Vec::with_capacity(count as usize);
        for i in 0..count {
            let w = array::at(scratch.cast(), i).cast::<Wound>();
            rows.push(Wound {
                source: i as i32,
                amount: (*w).amount,
                flesh: (*w).flesh,
                ..Wound::default()
            });
        }
        let keep = heal_ledger(&mut rows, flesh, amount);
        array::resize(removed.cast(), count - keep as u32);
        let mut next = 0;
        for i in 0..count {
            let w = array::at(scratch.cast(), i).cast::<Wound>();
            if next < keep && rows[next].source == i as i32 {
                (*w).amount = rows[next].amount;
                next += 1;
            } else {
                // Retain even the tiny residual at the removal threshold until
                // the script drops its last handle.
                let restored = amount.min((*w).amount);
                (*w).amount -= restored;
                amount -= restored;
                *array::at(removed.cast(), i - next as u32).cast::<u32>() = i;
            }
        }
    }
}

unsafe extern "C" fn merge_hit(
    old_source: i32,
    old_kind: Ptr,
    old_amount: Ptr,
    old_when: Ptr,
    old_flesh: bool,
    old_enemy: bool,
    source: i32,
    kind: i32,
    amount: f32,
    when: f32,
    flesh: bool,
    enemy: bool,
) -> bool {
    unsafe {
        let mut last = Wound {
            source: old_source,
            kind: *old_kind.cast(),
            amount: *old_amount.cast(),
            when: *old_when.cast(),
            flesh: old_flesh.into(),
            enemy: old_enemy.into(),
        };
        let hit = Wound {
            source,
            kind,
            amount,
            when,
            flesh: flesh.into(),
            enemy: enemy.into(),
        };
        if !lich_merge_hit(&mut last, hit) {
            return false;
        }
        *old_kind.cast() = last.kind;
        *old_amount.cast() = last.amount;
        *old_when.cast() = last.when;
        true
    }
}

unsafe extern "C" fn record_defeat(
    wounds: Ptr,
    now: f32,
    current: i32,
    assists: Ptr,
    kind: Ptr,
) -> i32 {
    unsafe {
        let rows: Vec<Wound> = (0..array::len(wounds.cast()))
            .map(|i| *array::at(wounds.cast(), i).cast::<Wound>())
            .collect();
        let mut ids = vec![0; rows.len()];
        let result = defeat(&rows, now, current, &mut ids);
        array::resize(assists.cast(), result.count as u32);
        for (i, &id) in ids[..result.count].iter().enumerate() {
            *array::at(assists.cast(), i as u32).cast::<i32>() = id;
        }
        *kind.cast() = result.kind;
        result.source
    }
}

unsafe extern "C" {
    fn lich_actor_hit(actor: i32, pool: f32, permanent: f32, damage: f32, flesh: bool) -> Hit;
}

// Bound to LichHit on the active character's script. The network hint is
// side-effect free for replay, local play and the command-only transport.
unsafe extern "C" fn apply_hit(
    pool: *mut f32,
    permanent: *mut f32,
    damage: f32,
    flesh: bool,
    actor: i32,
) -> f32 {
    unsafe {
        let before = pool.read();
        let hit = lich_actor_hit(actor, before, permanent.read(), damage, flesh);
        pool.write(hit.remaining);
        permanent.write(hit.permanent);
        crate::online::impacts::note(actor, before, hit.remaining);
        hit.credited
    }
}

/// Advertise the actual record layout to the script compiler. The game
/// only publishes addresses for the duration of registration.
pub(crate) unsafe fn attach(context: Ptr) {
    use crate::{c_text, scripting::angelscript::registration};
    use std::mem::offset_of;
    const VALUE_POD: u32 = 2 | 8;
    unsafe {
        let credit = c_text(c"LichCredit");
        registration::object_type(context, credit, size_of::<Wound>() as i32, VALUE_POD);
        for (property, offset) in [
            (c"int source", offset_of!(Wound, source)),
            (c"int kind", offset_of!(Wound, kind)),
            (c"float amount", offset_of!(Wound, amount)),
            (c"float when", offset_of!(Wound, when)),
            (c"bool flesh", offset_of!(Wound, flesh)),
            (c"bool enemy", offset_of!(Wound, enemy)),
        ] {
            registration::object_property(context, credit, c_text(property), offset as i32);
        }
        registration::c_functions(context,&[
            (c"float LichScaleInjury(float,float,float,float,float,int)",lich_scale_injury as *const ()),
            (c"float LichHit(float &inout,float &inout,float,bool,int actor = -1)",apply_hit as *const ()),
            (c"float LichRecover(float &inout,float &inout,float,float &inout,float,float)",recover_tick as *const ()),
            (c"float LichBleed(float &inout,float,float &inout,float &inout,bool,bool &out,bool &out)",bleed_tick as *const ()),
            (c"void LichPartialHeal(float &inout,float &inout,float &inout,float &inout,float &inout,float &inout,float,float)",partial_heal as *const ()),
            (c"float LichLongFall(float,float,float,float)",lich_long_fall as *const ()),
            (c"float LichImpactDamage(float,float,float,bool,bool,float,int,float,int &out)",impact_damage as *const ()),
            (c"float LichLandingDamage(float,bool,float,float,float,float)",lich_landing_injury as *const ()),
            (c"float LichResting(float &inout,float,float,bool,bool)",resting_damping as *const ()),
            (c"float LichGuardDamage(float &inout,float,float,float,int,int,bool,bool,float &out)",guard_damage as *const ()),
            (c"bool LichGuard(float &inout,float,float,float,float,float,int,int,bool,bool,bool,bool,bool,bool,bool,bool,bool,bool,bool &out)",guard_test as *const ()),
            (c"float LichSharp(float,int,int,bool,bool)",lich_sharp as *const ()),
            (c"void LichRestoreLedger(array<LichCredit> &inout,bool,float,array<uint> &inout)",restore_ledger as *const ()),
            (c"bool LichMergeHit(int,int &inout,float &inout,float &inout,bool,bool,int,int,float,float,bool,bool)",merge_hit as *const ()),
            (c"int LichDefeat(const array<LichCredit> &in,float,int,array<int> &inout,int &out)",record_defeat as *const ()),
        ]);
    }
}
