//! A purchased item has one serial for its whole lifetime, irrespective of
//! its current wielder. Zero is reserved for equipment authored in the map.
use super::*;
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Weapon {
    pub gear: Gear,
    pub buyer: Id,
    pub assigned: Option<(Id, u8)>,
    pub held: Option<(Id, u8)>,
}
pub fn price(g: Gear) -> u32 {
    match g {
        Gear::Empty => 0,
        Gear::Dagger => 250,
        Gear::Staff => 750,
        Gear::Sword | Gear::Spear => 1500,
    }
}
pub(super) fn cost(s: &State, g: Gear) -> u32 {
    let key = match g {
        Gear::Empty => return 0,
        Gear::Dagger => "weapon_dagger",
        Gear::Staff => "weapon_staff",
        Gear::Sword => "weapon_sword",
        Gear::Spear => "weapon_spear",
    };
    amount(s, key, price(g))
}
pub fn serial(s: &State, id: Id, k: u8) -> u32 {
    s.progression.serial(id, k)
}
impl Runtime {
    pub fn serial(&self, id: Id, k: u8) -> u32 {
        self.weapons
            .iter()
            .position(|w| w.held == Some((id, k)))
            .map_or(0, |i| i as u32 + 1)
    }
    pub(crate) fn release(&mut self, id: Id, k: u8) -> u32 {
        let n = self.serial(id, k);
        if n > 0 {
            self.weapons[n as usize - 1].held = None
        }
        n
    }
    pub(crate) fn swap(&mut self, id: Id, k: u8) {
        for w in &mut self.weapons {
            if let Some((owner, slot)) = w.held
                && owner == id
                && (slot == 0 || slot == k)
            {
                w.held = Some((owner, k - slot))
            }
        }
    }
    pub(crate) fn death(&mut self, id: Id, a: &Actor, at: Option<usize>) {
        let mut idx = 0;
        for (k, g) in a.slots().iter().enumerate() {
            if *g == Gear::Empty {
                continue;
            }
            let n = self.release(id, k as u8);
            if let Some(start) = at
                && n > 0
            {
                self.floor.insert(start + idx, n);
            }
            idx += 1;
        }
    }
    pub(crate) fn take(&mut self, k: usize) -> u32 {
        if k < self.abandoned {
            self.abandoned -= 1;
        }
        let n = self.floor.remove(&k).unwrap_or_default();
        if !self.floor.is_empty() {
            self.floor = std::mem::take(&mut self.floor)
                .into_iter()
                .map(|(i, n)| (i - usize::from(i > k), n))
                .collect()
        }
        n
    }
    /// Reproduce Actor::receive's hand-to-belt moves before filling the new slot.
    pub(crate) fn collect(&mut self, id: Id, a: &Actor, k: usize, g: Gear) -> u32 {
        let n = self.take(k);
        let mut displaced = 0;
        let slot = if g.two_handed() {
            let mut empty = (2..4).filter(|&i| a.slots()[i] == Gear::Empty);
            for j in 0..2 {
                let prev = self.release(id, j);
                if a.slots()[j as usize] == Gear::Dagger
                    && let Some(belt) = empty.next()
                {
                    if prev > 0 {
                        self.weapons[prev as usize - 1].held = Some((id, belt as u8))
                    }
                } else if prev > 0 {
                    displaced = prev
                }
            }
            0
        } else {
            (if a.gear.two_handed() { 2..4 } else { 0..4 })
                .find(|&i| a.slots()[i] == Gear::Empty)
                .unwrap()
        };
        if n > 0 {
            self.weapons[n as usize - 1].held = Some((id, slot as u8));
        }
        displaced
    }
}
fn fits(a: &Actor, slot: u8, g: Gear) -> bool {
    if a.race == Race::Wolf || slot >= 4 || a.slots()[slot as usize] != Gear::Empty {
        return false;
    }
    if g.two_handed() {
        slot == 0 && a.reserve[0] == Gear::Empty
    } else {
        slot >= 2 || !a.gear.two_handed()
    }
}
pub(super) fn destination(s: &State, ids: &[Id], g: Gear) -> Option<(Id, u8)> {
    ids.iter()
        .flat_map(|&j| (0..4).map(move |k| (j, k)))
        .filter(|&(j, k)| fits(&s.actors[&j], k, g))
        .min_by_key(|&(j, k)| {
            let a = &s.actors[&j];
            (!a.alive(), a.gear != Gear::Empty, k, a.bot, j)
        })
}
fn assign(s: &mut State, n: u32, id: Id, k: u8) {
    let i = n as usize - 1;
    if let Some((j, l)) = s.progression.weapons[i].held {
        set(s, j, l, Gear::Empty);
    }
    let gear = s.progression.weapons[i].gear;
    let on_floor = s
        .progression
        .floor
        .iter()
        .find_map(|(&idx, &value)| (n == value).then_some(idx));
    if let Some(idx) = on_floor {
        s.items.remove(idx);
        s.progression.take(idx);
    }
    for w in &mut s.progression.weapons {
        if w.assigned == Some((id, k)) {
            w.assigned = None
        }
    }
    let w = &mut s.progression.weapons[i];
    w.held = Some((id, k));
    w.assigned = Some((id, k));
    set(s, id, k, gear);
}
pub(super) fn grant(s: &mut State, id: Id, ids: &[Id], g: Gear) {
    let (j, k) = destination(s, ids, g).unwrap();
    s.progression.weapons.push(Weapon {
        gear: g,
        buyer: id,
        ..Default::default()
    });
    assign(s, s.progression.weapons.len() as u32, j, k);
}
fn set(s: &mut State, id: Id, k: u8, g: Gear) {
    let a = s.actors.get_mut(&id).unwrap();
    let mut slots = a.slots();
    slots[k as usize] = g;
    a.set_slots(slots)
}
pub fn floor_value(s: &State) -> u32 {
    s.items
        .iter()
        .enumerate()
        .filter(|(i, _)| !s.progression.floor.contains_key(i))
        .map(|(_, x)| cost(s, x.1) / 10)
        .sum()
}
pub(super) fn list(s: &State, id: Id, v: &mut Vec<Offer>) {
    if host(s) == Some(id) {
        v.push((Shop(SellFloor), "Sell floor trash".into(), floor_value(s)))
    }
    for j in group(s, id) {
        let a = &s.actors[&j];
        for (k, g) in a.slots().into_iter().enumerate() {
            let slot = ["main", "off", "left belt", "right belt"][k];
            let k = k as u8;
            if g != Gear::Empty {
                let n = serial(s, j, k);
                if n == 0 {
                    v.push((
                        Shop(Sell(j, k)),
                        format!("#{j} {slot}   Sell {g:?}"),
                        cost(s, g) / 2,
                    ))
                } else if s.progression.weapons[n as usize - 1].buyer == id {
                    v.push((Shop(Clear(j, k)), format!("#{j} {slot}   Store {g:?}"), 0))
                }
                continue;
            }
            let mut types = BTreeSet::new();
            for (i, w) in s.progression.weapons.iter().enumerate() {
                let n = i as u32 + 1;
                if w.buyer != id
                    || !fits(a, k, w.gear)
                    || s.projectiles.iter().any(|p| p.serial == n)
                    || w.held
                        .is_some_and(|(h, _)| !s.actors.contains_key(&h) || wallet(s, h) != id)
                    || !types.insert(w.gear as u8)
                {
                    continue;
                }
                v.push((
                    Shop(Assign(n, j, k)),
                    format!("#{j} {slot}   Equip {:?}", w.gear),
                    0,
                ))
            }
        }
    }
}
pub(super) fn manage(s: &mut State, id: Id, o: &Offer) {
    match o.0 {
        Shop(SellFloor) => {
            for i in (0..s.items.len()).rev() {
                if !s.progression.floor.contains_key(&i) {
                    s.progression.take(i);
                    s.items.remove(i);
                }
            }
            let payees: Vec<_> = party(s, id)
                .into_iter()
                .filter(|&j| wallet(s, j) == j)
                .collect();
            let n = payees.len() as u32;
            for (k, j) in payees.into_iter().enumerate() {
                let a = s.actors.get_mut(&j).unwrap();
                a.xp =
                    a.xp.saturating_add(o.2 / n + u32::from((k as u32) < o.2 % n))
            }
        }
        Shop(Sell(j, k)) => {
            set(s, j, k, Gear::Empty);
            let a = s.actors.get_mut(&id).unwrap();
            a.xp = a.xp.saturating_add(o.2)
        }
        Shop(Clear(j, k)) => {
            let n = s.progression.release(j, k);
            s.progression.weapons[n as usize - 1].assigned = None;
            set(s, j, k, Gear::Empty);
        }
        Shop(Assign(n, j, k)) => assign(s, n, j, k),
        _ => unreachable!(),
    }
}
pub(super) fn recall(s: &mut State, reset: bool) {
    if reset {
        s.progression.floor.clear();
        for w in &mut s.progression.weapons {
            if let Some((id, k)) = w.held
                && s.actors
                    .get(&id)
                    .is_none_or(|a| a.slots()[k as usize] != w.gear)
            {
                w.held = None
            }
        }
    }
    for i in 0..s.progression.weapons.len() {
        let w = &s.progression.weapons[i];
        if let Some((id, k)) = w.assigned
            && w.held.is_none()
            && !s.projectiles.iter().any(|p| p.serial as usize == i + 1)
            && let Some(a) = s.actors.get(&id)
            && let Some(slot) = std::iter::once(k).chain(0..4).find(|&slot| {
                fits(a, slot, w.gear)
                    && (slot == k
                        || !s
                            .progression
                            .weapons
                            .iter()
                            .any(|o| o.assigned == Some((id, slot))))
            })
        {
            assign(s, i as u32 + 1, id, slot)
        }
    }
}
