//! Exact signed totals for simultaneous character injuries. Every finite
//! binary32 is an integer multiple of 2^-149. Five words represent those
//! integers in two's complement, with another 42 bits for summing hits.
//! Keep the author-specified single-precision multipliers, and round only
//! when a script asks for the result. The next addition uses the unrounded
//! signed total. There is no fixed gameplay health cap or minimum injury.
#![forbid(unsafe_code)]
use super::{Hit, lich_hit};
use bevy_ecs::prelude::Resource;
use bevy_platform::collections::HashMap;
use std::cell::RefCell;

#[derive(Clone, Copy, Default)]
struct Exact([u64; 5]);
impl Exact {
    fn from_float(n: f32) -> Self {
        debug_assert!(n.is_finite());
        let raw = n.to_bits();
        let exponent = (raw >> 23) & 255;
        let significand = u64::from((raw & 0x7f_ffff) | (u32::from(exponent != 0) << 23));
        let shift = exponent.saturating_sub(1) as usize;
        let mut result = Self::default();
        result.0[shift / 64] = significand << (shift % 64);
        if shift % 64 > 40 {
            result.0[shift / 64 + 1] = significand >> (64 - shift % 64);
        }
        if n.is_sign_negative() {
            result.negate();
        }
        result
    }
    fn negate(&mut self) {
        let mut carry = true;
        for n in &mut self.0 {
            (*n, carry) = (!*n).overflowing_add(u64::from(carry));
        }
    }
    fn add(&mut self, delta: Self) {
        let mut carry = false;
        for (x, y) in self.0.iter_mut().zip(delta.0) {
            let (sum, c1) = x.overflowing_add(y);
            let (sum, c2) = sum.overflowing_add(u64::from(carry));
            *x = sum;
            carry = c1 || c2;
        }
    }
    fn float(mut self) -> f32 {
        let negative = (self.0[4] >> 63) != 0;
        if negative {
            self.negate()
        }
        let Some(index) = self.0.iter().rposition(|n| *n != 0) else {
            return 0.;
        };
        let sign = u32::from(negative) << 31;
        let top = 64 * index + 63 - self.0[index].leading_zeros() as usize;
        if top > 276 {
            return f32::from_bits(sign | 0x7f80_0000);
        }
        let shift = top.saturating_sub(23);
        let (word, offset) = (shift / 64, shift % 64);
        let mut mantissa = (self.0[word] >> offset) as u32;
        if offset > 40 {
            mantissa |= (self.0[word + 1] << (64 - offset)) as u32;
        }
        if shift != 0 {
            let (i, j) = ((shift - 1) / 64, (shift - 1) % 64);
            let half = 1u64 << j;
            let below = self.0[..i].iter().any(|v| *v != 0) || self.0[i] & (half - 1) != 0;
            if self.0[i] & half != 0 && (below || mantissa & 1 != 0) {
                mantissa += 1;
            }
        }
        // The leading one increments the exponent. Mantissa carry includes
        // the subnormal boundary and correctly overflows to infinity.
        f32::from_bits(sign | (((shift as u32) << 23) + mantissa))
    }
}

#[derive(Default)]
struct Pool {
    total: Exact,
    last: Option<u32>,
}
impl Pool {
    fn update(&mut self, initial: f32, amount: f32) -> f32 {
        if self.last.is_none() {
            self.total = Exact::from_float(initial)
        }
        self.total.add(Exact::from_float(-amount));
        let next = self.total.float();
        self.last = Some(next.to_bits());
        next
    }
}

struct Actor {
    pool: [Pool; 2],
    baseline: f32,
    permanent: u32,
    bone: Exact,
    flesh: Exact,
}
impl Actor {
    fn new(permanent: f32) -> Self {
        Self {
            pool: Default::default(),
            baseline: permanent,
            permanent: permanent.to_bits(),
            bone: Exact::from_float(permanent),
            flesh: Exact::default(),
        }
    }
    fn apply(&mut self, pool: f32, permanent: f32, damage: f32, flesh: bool) -> Hit {
        let i = usize::from(flesh);
        // Explicit game operations (healing, scripted resets, direct mod
        // writes) are barriers. Never overwrite their results with an older
        // sum merely because they happened inside the same fixed step.
        if self.permanent != permanent.to_bits()
            || self.pool[i].last.is_some_and(|v| v != pool.to_bits())
        {
            *self = Self::new(permanent);
        }
        let remaining = self.pool[i].update(pool, damage);
        if flesh {
            self.flesh.add(Exact::from_float(-damage * 0.5));
        } else {
            self.bone.add(Exact::from_float(-damage * 0.4));
        }
        // Test the original strict blood threshold against the same opening
        // permanent health for all hits. Reading a rounded intermediate bone
        // hit here would make the outcome depend on which actor ran first.
        let mut total = self.bone;
        if self.pool[1]
            .last
            .is_some_and(|v| self.baseline > f32::from_bits(v))
        {
            total.add(self.flesh);
        }
        let permanent = total.float();
        self.permanent = permanent.to_bits();
        Hit {
            remaining,
            permanent,
            credited: pool.max(0.).min(damage.max(0.)),
        }
    }
}

/// Per-world storage retained between ticks. Values are only ever looked
/// up by actor ID, so hash table iteration order cannot affect simulation.
#[derive(Default, Resource)]
pub struct Injuries(HashMap<i32, Actor>);

// Script callbacks run on the game thread within one Bevy schedule. Hand
// the scratch map to that thread for the tick, including re-simulated ticks.
// Never let it survive across a rewind, save, or transition to another level.
thread_local! {static BATCH:RefCell<Option<Injuries>>=const{RefCell::new(None)};}
struct Scope<'a>(&'a mut Injuries, Option<Injuries>);
impl Drop for Scope<'_> {
    fn drop(&mut self) {
        *self.0 = BATCH.replace(self.1.take()).unwrap_or_default();
        self.0.0.clear();
    }
}
impl Injuries {
    pub(crate) fn discard(id: i32) {
        BATCH.with_borrow_mut(|batch| {
            if let Some(batch) = batch {
                batch.0.remove(&id);
            }
        });
    }

    /// Bind this world's totals to the fixed tick, including any rollback.
    /// A deleted actor's residue must be cleared before its ID can be reused.
    pub fn run<T>(&mut self, body: impl FnOnce() -> T) -> T {
        let outer = BATCH.replace(Some(std::mem::take(self)));
        let _scope = Scope(self, outer);
        crate::Removals::during(Self::discard, body)
    }
}

pub(super) fn hit(actor: i32, pool: f32, permanent: f32, damage: f32, flesh: bool) -> Hit {
    BATCH.with_borrow_mut(|batch| {
        if let Some(Injuries(actors)) = batch
            && actor >= 0
        {
            if pool.is_finite() && permanent.is_finite() && damage.is_finite() {
                return actors
                    .entry(actor)
                    .or_insert_with(|| Actor::new(permanent))
                    .apply(pool, permanent, damage, flesh);
            }
            actors.remove(&actor);
        }
        lich_hit(pool, permanent, damage, flesh)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn bits(x: f32) -> u32 {
        if x == 0. { 0 } else { x.to_bits() }
    }
    #[test]
    fn binary32_addition_and_rounding_are_exact_at_exponent_boundaries() {
        let mut state = 40591u32;
        let mut draw = || {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            let f = f32::from_bits(state);
            if f.is_finite() { f } else { 0. }
        };
        for e in 0..255u32 {
            let corner = [
                f32::from_bits(e << 23),
                f32::from_bits((e << 23) | 0x7fffff),
                f32::from_bits((e << 23) | 1),
            ];
            for &v in &corner {
                for w in [0., -v, v, -v * 0.5, v * 0.5, draw(), draw(), draw()] {
                    let mut sum = Exact::from_float(v);
                    sum.add(Exact::from_float(w));
                    assert_eq!(bits(sum.float()), bits(v + w), "{v:?} + {w:?}");
                }
            }
        }
        for _ in 0..100_000 {
            let (v, w) = (draw(), draw());
            let mut sum = Exact::from_float(v);
            sum.add(Exact::from_float(w));
            assert_eq!(bits(sum.float()), bits(v + w), "{v:?} + {w:?}");
        }
        let mut sum = Exact::from_float(f32::MAX);
        sum.add(Exact::from_float(f32::from_bits(1)));
        sum.add(Exact::from_float(-f32::MAX));
        assert_eq!(sum.float().to_bits(), 1);
    }
    #[test]
    fn single_hits_match_original_including_blood_boundary_and_overkill() {
        for hp in [0., 0.124, 0.5, 1., 8., -0.4, 0.01] {
            for p in [0., 0.5, 1., 4., -1.] {
                for d in [0., 0.017, 0.5, -0.02, 32., -1.4] {
                    for flesh in [true, false] {
                        let base = lich_hit(hp, p, d, flesh);
                        let h = Actor::new(p).apply(hp, p, d, flesh);
                        assert_eq!(
                            [h.remaining, h.permanent, h.credited],
                            [base.remaining, base.permanent, base.credited]
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn all_permutations_of_mixed_injuries_resolve_to_one_result() {
        fn visit(order: &mut [(bool, f32)], i: usize, result: &mut Option<[u32; 3]>) {
            if i < order.len() {
                for n in i..order.len() {
                    order.swap(i, n);
                    visit(order, i + 1, result);
                    order.swap(i, n);
                }
            } else {
                let mut t = Actor::new(0.8);
                let mut pools = [1., 1., 0.8];
                for &(flesh, d) in order.iter() {
                    let k = usize::from(flesh);
                    let h = t.apply(pools[k], pools[2], d, flesh);
                    pools[k] = h.remaining;
                    pools[2] = h.permanent;
                }
                let bits = pools.map(f32::to_bits);
                assert_eq!(bits, *result.get_or_insert(bits));
            }
        }
        visit(
            &mut [
                (true, 0.16),
                (false, 0.127),
                (true, 0.11),
                (false, -0.065),
                (false, 0.19),
                (true, -0.01),
            ],
            0,
            &mut None,
        );
    }
    #[test]
    fn reused_scene_id_cannot_inherit_sub_ulp_damage() {
        let mut batch = Injuries::default();
        let d = f32::from_bits((127 - 25) << 23);
        batch.run(|| {
            let hit = |id| self::hit(id, 1., 1., d, false).remaining.to_bits();
            let one = 1.0f32.to_bits();
            assert_eq!(hit(5), one);
            assert_eq!(hit(6), one);
            Injuries::discard(5);
            assert_eq!(hit(5), one);
            assert_eq!(hit(6), one - 1);
        });
    }
    #[test]
    fn healing_actor_identity_and_tick_boundaries_do_not_share_residue() {
        let mut batch = Injuries::default();
        // Two half-ulp subtractions survive the rounded script view.
        let d = f32::from_bits((127 - 25) << 23);
        batch.run(|| {
            assert_eq!(hit(5, 1., 1., d, false).remaining, 1.);
            assert_eq!(hit(9, 1., 1., d, false).remaining, 1.);
            assert_eq!(
                hit(5, 1., 1., d, false).remaining.to_bits(),
                1f32.to_bits() - 1
            );
            let h = hit(5, 1., 1., d, false);
            assert_eq!(h.remaining, 1.);
            assert_eq!(hit(5, 2., 2., d, false).remaining, 2.);
        });
        batch.run(|| assert_eq!(hit(9, 1., 1., d, false).remaining, 1.));
        assert!(batch.0.is_empty());
    }
}
