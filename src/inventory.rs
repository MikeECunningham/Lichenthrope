//! Hand and belt state is part of each checkpoint. A long item occupies
//! both hands and may only be replaced explicitly. Belt slots hold daggers.
use crate::model::*;
impl Gear {
    pub fn two_handed(self) -> bool {
        matches!(self, Self::Staff | Self::Spear | Self::Sword)
    }
}
impl Actor {
    pub fn slots(&self) -> [Gear; 4] {
        [self.gear, self.reserve[0], self.reserve[1], self.reserve[2]]
    }
    pub fn draw(&mut self) -> bool {
        if self.gear.two_handed() || self.race == Race::Wolf {
            return false;
        }
        let Some(next) = self.reserve.iter().position(|g| *g != Gear::Empty) else {
            return false;
        };
        std::mem::swap(&mut self.gear, &mut self.reserve[next]);
        true
    }
    pub fn drop_all(&mut self, items: &mut Vec<(V, Gear)>) {
        for slot in std::iter::once(&mut self.gear).chain(&mut self.reserve) {
            if *slot != Gear::Empty {
                items.push((self.pos, std::mem::take(slot)))
            }
        }
    }
    /// Compute the complete transaction without changing the actor. No
    /// successful action can destroy another item or leave a half-equipped pair.
    pub fn receive(&self, item: Gear) -> Option<([Gear; 4], Option<Gear>)> {
        if self.race == Race::Wolf || item == Gear::Empty {
            return None;
        }
        let mut dst = self.slots();
        let mut displaced = None;
        if item.two_handed() {
            dst[0] = item;
            dst[1] = Gear::Empty;
            for g in [self.gear, self.reserve[0]] {
                if g == Gear::Empty {
                    continue;
                }
                if g == Gear::Dagger
                    && let Some(slot) = dst[2..].iter_mut().find(|g| **g == Gear::Empty)
                {
                    *slot = g;
                } else if displaced.replace(g).is_some() {
                    return None;
                }
            }
        } else {
            let first = if self.gear.two_handed() { 2 } else { 0 };
            *dst[first..].iter_mut().find(|slot| **slot == Gear::Empty)? = item;
        }
        Some((dst, displaced))
    }
    pub fn set_slots(&mut self, [main, other, left, right]: [Gear; 4]) {
        self.gear = main;
        self.reserve = [other, left, right]
    }
}
