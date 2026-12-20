//! Allocate a finite encounter budget, with no live rerolls on the same actor.
use super::*;
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub time: u8,
    pub completion: u8,
    pub performance: u8,
    pub rate: u8,
    pub stats: u8,
    pub ai: u8,
    pub equipment: u8,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            time: 2,
            completion: 2,
            performance: 0,
            rate: 2,
            stats: 2,
            ai: 2,
            equipment: 2,
        }
    }
}
impl Config {
    pub(super) fn valid(&self) -> bool {
        self.performance <= 3
            && [
                self.time,
                self.completion,
                self.rate,
                self.stats,
                self.ai,
                self.equipment,
            ]
            .iter()
            .all(|&n| n <= 4)
    }
}
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Runtime {
    pub active: Tick,
    pub cleared: u32,
    pub pressure: i32,
    pub actors: BTreeMap<Id, Allocation>,
}
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Allocation {
    pub budget: u32,
    pub ranks: [u8; 8],
}
fn rate(n: u8) -> u32 {
    [0, 1, 2, 3, 5][n.min(4) as usize]
}
pub fn difficulty(s: &State) -> u32 {
    if !pve(s) || !s.rules.scaling {
        return 0;
    }
    let c = &s.rules.difficulty;
    let run = &s.scripts.scaling;
    let completed = match s.mode {
        Mode::Survival => s.game.battery.saturating_sub(1),
        Mode::Arena => u32::from(s.game.round.saturating_sub(1)),
        _ => s.game.campaign.as_ref().map_or(0, |c| c.index as u32),
    };
    let time = (run.active / ((HZ as u64) * 60)).min(600) as u32;
    let load = completed.min(100)
        * rate(c.completion)
        * manifest::milli(&s.rules, "og-online-scaling", "completion_gain", 80)
        / 20
        + time
            * rate(c.time)
            * manifest::milli(&s.rules, "og-online-scaling", "five_minute_gain", 50)
            / 100;
    (load as i32 + run.pressure).clamp(0, 400) as u32
}
/// One wave point buys a mouse. The director can save its points for
/// individual specialties instead of increasing the population.
pub(crate) fn wave(s: &State, t: Team, n: u32, members: u32) -> (u32, u32) {
    let base = crate::modes::wave_budget(s.game.battery, n, members);
    let credits = base * difficulty(s);
    let increment = (credits / 100).min(128);
    let extra = (rng(s.seed, Tick::from(s.game.battery), u32::from(t), n + 500)
        % (u64::from(increment) + 1)) as u32;
    (base + extra, credits - extra * 100)
}
fn enemy(s: &State, id: Id) -> bool {
    let a = &s.actors[&id];
    a.bot
        && match s.mode {
            Mode::Survival => s.game.fronts.values().any(|f| f.enemy == a.team),
            Mode::Campaign => a.team != 1 && !crate::campaign::passive(s, id),
            Mode::Arena => !s.actors.values().any(|b| !b.bot && b.team == a.team),
            _ => false,
        }
}
pub(crate) fn allocate(s: &mut State, id: Id, credits: u32) {
    if !s.rules.scaling || !pve(s) || !enemy(s, id) || s.scripts.scaling.actors.contains_key(&id) {
        return;
    }
    let c = &s.rules.difficulty;
    let mut left = credits.min(600);
    let mut alloc = Allocation {
        budget: left,
        ..Default::default()
    };
    let a = s.actors.get_mut(&id).unwrap();
    let kit = s.mode != Mode::Survival || s.game.battery >= 4;
    for turn in 0..64 {
        let mut choices = vec![];
        for (slot, price) in [9, 14, 13, 10, 8, 12, 16, 9].into_iter().enumerate() {
            let weight = match slot {
                5 | 7 => rate(c.ai),
                6 => rate(c.equipment),
                _ => rate(c.stats),
            };
            let price = price + u32::from(alloc.ranks[slot]) * 3;
            if price <= left && alloc.ranks[slot] < 8 && (slot != 6 || kit && a.armor < 70) {
                choices.extend(std::iter::repeat_n(
                    (slot, price, Gear::Empty),
                    weight as usize,
                ))
            }
        }
        if kit && a.gear == Gear::Empty && a.race != Race::Wolf && c.equipment != 0 {
            for (g, cost) in [
                (Gear::Dagger, 20),
                (Gear::Staff, 54),
                (Gear::Sword, 68),
                (Gear::Spear, 84),
            ] {
                if cost <= left {
                    choices.push((8, cost, g))
                }
            }
        }
        if choices.is_empty() {
            break;
        }
        let draw = rng(s.seed, s.tick, id, 3000 + turn) % choices.len() as u64;
        let (k, cost, g) = choices[draw as usize];
        left -= cost;
        if k == 8 {
            a.gear = g
        } else {
            alloc.ranks[k] += 1;
            if k == 6 {
                a.armor += 6
            }
        }
    }
    s.scripts.scaling.actors.insert(id, alloc);
}
pub(crate) fn start(s: &mut State) {
    if !s.rules.scaling || !pve(s) {
        return;
    }
    let party = s.actors.values().filter(|a| !a.bot).count().clamp(1, 32) as u32;
    let budget = difficulty(s)
        + if s.mode == Mode::Survival {
            0
        } else {
            (party - 1) * 18
        };
    let ids = s
        .actors
        .keys()
        .copied()
        .filter(|i| !s.scripts.scaling.actors.contains_key(i))
        .collect::<Vec<_>>();
    for id in ids {
        allocate(s, id, budget)
    }
}
pub(crate) fn advance(s: &mut State, reset: bool, win: bool) {
    if !s.rules.scaling || !pve(s) {
        return;
    }
    let run = &mut s.scripts.scaling;
    if s.game.rest_until == 0 {
        run.active += 1
    }
    if reset {
        run.actors.clear()
    } else {
        run.actors.retain(|id, _| s.actors.contains_key(id))
    }
    let c = &s.rules.difficulty;
    if win {
        run.cleared += 1
    }
    if win || reset || s.game.winner.is_some() {
        let change_for =
            |key, n| manifest::milli(&s.rules, "og-online-scaling", key, n) as i32 / 10;
        let change = match (c.performance, win) {
            (1, true) => change_for("win_gain", 40),
            (2, false) => -change_for("wipe_gain", 50),
            (3, true) => change_for("forced_win_gain", 80),
            (3, false) => -change_for("wipe_gain", 50),
            _ => 0,
        };
        run.pressure = (run.pressure + change * rate(c.rate) as i32 / 2).clamp(-100, 200);
    }
    start(s)
}
pub(crate) fn modify(s: &State, id: Id, r: &mut crate::traits::Resolved) {
    let Some(alloc) = s.scripts.scaling.actors.get(&id) else {
        return;
    };
    let [tough, strong, fast, range, speed, ai, _, eyes] = alloc.ranks.map(i32::from);
    r.bone += tough * 8;
    r.bleed += tough * 8;
    r.damage += strong * 2;
    r.speed += fast * 3;
    r.throw_distance += range * 3;
    r.throw_speed += speed * 2;
    r.sight += eyes * 6;
    r.hearing += eyes * 6;
    r.recognition = r.recognition.saturating_sub((ai * 12) as u16);
}
pub(crate) fn training(s: &State, id: Id) -> u64 {
    let level = s.scripts.scaling.actors.get(&id).map_or(0, |a| a.ranks[5]);
    u64::from(level.min(4))
}
pub(crate) fn adapter(s: &State, id: &str) -> bool {
    s.rules
        .packages
        .get(id)
        .is_some_and(|p| p.adapter().is_some())
}
