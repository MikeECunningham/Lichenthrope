//! Variant rules. Scores, streaks and penalties are settled together, against
//! the teams, active roles and wounds from before a simultaneous defeat batch.
use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum TeamScore {
    #[default]
    Standard,
    Sum,
    Lowest,
    Highest,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum AssaultMode {
    #[default]
    Multiple,
    Neutral,
    OneSided,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum GoalMotion {
    #[default]
    Stationary,
    Timer,
    Arrival,
    Succession,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum FirstWolf {
    #[default]
    Random,
    FirstKill,
    FirstDeath,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum NextWolf {
    #[default]
    Killer,
    Victim,
    Same,
    Random,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum NextVip {
    #[default]
    Random,
    Same,
    NextDeath,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Points {
    Kill,
    Assist,
    Suicide,
    Betrayal,
    Leader,
    Weapon,
    Unarmed,
    Choke,
    Throw,
    Fall,
    Spree,
    Eliminate,
    Carry,
    CarrierKill,
    CarrierDown,
    Hill,
    Control,
    Outside,
    Goal,
    SpecialKill,
    SpecialDown,
    SpecialDeath,
    Last,
    ZombieKill,
}
impl Points {
    pub fn standard(self, mode: Mode) -> i16 {
        use Points::*;
        match self {
            Kill => i16::from(matches!(mode, Mode::Deathmatch | Mode::Infection)),
            Carry | Control | Goal | SpecialDown | ZombieKill => 1,
            SpecialKill => i16::from(mode == Mode::Juggernaut),
            Last => 2,
            _ => 0,
        }
    }
}
#[derive(Clone, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Versus {
    pub scoring: BTreeMap<Points, i16>,
    pub teams: u8,
    pub hold_points: Option<i16>,
    pub overtime: Option<u32>,
    pub aggregate: TeamScore,
    pub death_growth: u32,
    pub suicide_delay: u32,
    pub betrayal_delay: u32,
    pub assault: AssaultMode,
    pub leave_on_disarm: bool,
    pub starting_infected: u8,
    pub infected_percent: bool,
    pub goals: bool,
    pub random_order: bool,
    pub motion: GoalMotion,
    pub first_wolf: FirstWolf,
    pub next_wolf: NextWolf,
    pub wolf_delay: Option<u32>,
    pub hostile_pack: bool,
    pub restore_lives: bool,
    pub next_vip: NextVip,
    pub vip_elimination: bool,
    pub respawn_on_capture: bool,
}
impl Versus {
    pub(super) fn standard(&self) -> bool {
        self == &Self::default()
    }
    pub fn value(&self, mode: Mode, key: Points) -> i16 {
        self.scoring
            .get(&key)
            .copied()
            .unwrap_or_else(|| key.standard(mode))
    }
}

#[derive(Clone, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Contest {
    pub personal: BTreeMap<Id, i32>,
    pub streaks: BTreeMap<Id, u32>,
    pub initial_infected: BTreeSet<Id>,
    pub(super) delay: BTreeMap<Id, u32>,
    pub(super) goal_occupied: BTreeSet<Id>,
    pub(super) planted_by: BTreeMap<Team, Team>,
    pub(super) waiting_vip: BTreeSet<Team>,
    pub(super) credit: BTreeMap<Id, Credit>,
}
#[derive(Clone, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Credit {
    pub helpers: Vec<Id>,
    pub friend: Option<Id>,
    pub cause: Option<Points>,
}
impl Contest {
    pub(super) fn empty(&self) -> bool {
        self == &Self::default()
    }
}
pub(crate) fn credit(
    s: &mut State,
    victim: Id,
    killer: Option<Id>,
    wounds: &[Wound],
    cause: Option<Points>,
) {
    let rules = &s.game.options.versus;
    if rules.scoring.is_empty() && rules.betrayal_delay == 0 && rules.suicide_delay == 0 {
        return;
    }
    let mut helpers = BTreeSet::new();
    let mut friends = Vec::new();
    for h in wounds.iter().filter(|h| {
        s.tick.saturating_sub(h.at) <= 10 * SEC
            && h.source != victim
            && s.actors.contains_key(&h.source)
    }) {
        if hostile(s, victim, h.source) {
            if Some(h.source) != killer {
                helpers.insert(h.source);
            }
        } else {
            friends.push((h.at, rng(s.seed, s.tick, h.source, victim), h.source));
        }
    }
    s.game.contest.credit.insert(
        victim,
        Credit {
            helpers: helpers.into_iter().collect(),
            friend: friends.into_iter().max().map(|v| v.2),
            cause,
        },
    );
}
/// Sum before clamping. A penalty and a bonus on the same frame do not
/// truncate one another at the scoreboard limits.
pub(super) fn award(s: &mut State, grants: Vec<(Id, i32)>) {
    let mut personal = BTreeMap::<Id, i64>::new();
    let mut team = BTreeMap::<Team, i64>::new();
    for (id, points) in grants {
        if points != 0
            && let Some(a) = s.actors.get(&id)
        {
            *personal.entry(id).or_default() += i64::from(points);
            *team.entry(a.team).or_default() += i64::from(points);
        }
    }
    let bounded = |x: i64| x.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32;
    let g = &mut s.game;
    for (id, p) in personal {
        let old = g.contest.personal.entry(id).or_default();
        *old = bounded(i64::from(*old) + p);
    }
    for (t, p) in team {
        let values = s
            .actors
            .iter()
            .filter(|(_, a)| a.team == t)
            .map(|(id, _)| g.contest.personal.get(id).copied().unwrap_or(0));
        let value = match g.options.versus.aggregate {
            TeamScore::Highest => values.max().unwrap_or(0),
            TeamScore::Lowest => values.min().unwrap_or(0),
            _ => bounded(i64::from(g.scores.get(&t).copied().unwrap_or(0)) + p),
        };
        g.scores.insert(t, value);
    }
}
pub(super) fn defeats(s: &mut State, deaths: &[Death]) {
    let rules = &s.game.options.versus;
    if deaths.is_empty() || rules.standard() {
        return;
    }
    let mode = s.mode;
    let value = |key| i32::from(rules.value(mode, key));
    let special = |id| s.game.juggernaut == Some(id) || s.game.vips.values().any(|&v| v == id);
    let credits = std::mem::take(&mut s.game.contest.credit);
    let mut grants = Vec::new();
    let mut penalties = BTreeMap::<Id, u32>::new();
    let mut losses = BTreeSet::new();
    let mut streaks = BTreeMap::<Id, u32>::new();
    let mut final_hits = BTreeMap::<Team, Vec<Id>>::new();
    let mut batch = BTreeMap::<Id, u32>::new();
    for d in deaths {
        if let Some(k) = d.killer.filter(|&k| hostile(s, k, d.victim)) {
            *batch.entry(k).or_default() += 1;
        }
    }
    let prior = |id: &Id| {
        s.actors[id]
            .kills
            .saturating_sub(*batch.get(id).unwrap_or(&0))
    };
    let top = s.actors.keys().map(prior).max().unwrap_or(0);
    for d in deaths {
        let id = d.victim;
        let Some(v) = s.actors.get(&id) else { continue };
        losses.insert(id);
        let credit = credits.get(&id).cloned().unwrap_or_default();
        if special(id) {
            grants.push((id, value(Points::SpecialDeath)))
        }
        let Some(k) = d.killer.filter(|&k| hostile(s, k, id)) else {
            let by = d
                .killer
                .or(credit.friend)
                .filter(|&j| j != id && s.actors.contains_key(&j));
            if let Some(j) = by {
                grants.push((j, value(Points::Betrayal)));
                let extra = penalties.entry(j).or_default();
                *extra = extra.saturating_add(rules.betrayal_delay);
            } else {
                grants.push((id, value(Points::Suicide)));
                penalties
                    .entry(id)
                    .and_modify(|p| *p = p.saturating_add(rules.suicide_delay))
                    .or_insert(rules.suicide_delay);
            }
            continue;
        };
        if rules.scoring.is_empty() && rules.aggregate == TeamScore::Standard {
            continue;
        }
        let mut p =
            if mode == Mode::Infection && !s.game.options.symmetric && s.actors[&k].team == 2 {
                value(Points::ZombieKill)
            } else {
                value(Points::Kill)
            };
        if special(id) {
            p += value(Points::SpecialDown)
        }
        if special(k) {
            p += value(Points::SpecialKill)
        }
        if s.game.blade == Some(id) {
            p += value(Points::CarrierDown)
        }
        if s.game.blade == Some(k) {
            p += value(Points::CarrierKill)
        }
        if top > 0 && prior(&id) == top {
            p += value(Points::Leader)
        }
        if let Some(cause) = credit.cause {
            p += value(cause)
        }
        for helper in credit.helpers {
            grants.push((helper, value(Points::Assist)));
        }
        grants.push((k, p));
        *streaks.entry(k).or_default() += 1;
        final_hits.entry(v.team).or_default().push(k);
    }
    if value(Points::Eliminate) != 0 {
        for (team, killers) in final_hits {
            if s.actors.values().any(|a| a.team == team && a.alive()) {
                continue;
            }
            if let Some(k) = pick(s, 760 + u32::from(team), killers.into_iter()) {
                grants.push((k, value(Points::Eliminate)));
            }
        }
    }
    let c = &mut s.game.contest;
    for (id, n) in streaks {
        let total = c.streaks.entry(id).or_default();
        let count = total.saturating_add(n);
        grants.push((id, value(Points::Spree) * (count / 5 - *total / 5) as i32));
        *total = count;
    }
    for id in losses {
        c.streaks.remove(&id);
    }
    for (id, p) in penalties {
        if p != 0 {
            let d = c.delay.entry(id).or_default();
            *d = d.saturating_add(p);
        }
    }
    award(s, grants);
}
pub(super) fn custom_scoring(s: &State) -> bool {
    let v = &s.game.options.versus;
    !v.scoring.is_empty() || v.aggregate != TeamScore::Standard
}

pub(super) fn hill(s: &mut State) {
    let g = &s.game;
    let Some(z) = g.zones.get(g.hill) else { return };
    if !custom_scoring(s) {
        let t = z.owner;
        if t != 0 {
            add(&mut s.game, t, 1)
        }
        return;
    }
    let rules = &g.options.versus;
    let mut grants = Vec::new();
    let mut groups = BTreeMap::<(Team, bool), Vec<Id>>::new();
    for (&id, a) in &s.actors {
        if a.alive() {
            groups
                .entry((a.team, near(a.pos, z.pos, ZONE)))
                .or_default()
                .push(id);
        }
    }
    for ((team, inside), members) in groups {
        let points = if inside {
            i32::from(rules.value(s.mode, Points::Hill))
                + if team == z.owner {
                    i32::from(rules.value(s.mode, Points::Control))
                } else {
                    0
                }
        } else {
            i32::from(rules.value(s.mode, Points::Outside))
        };
        if rules.aggregate == TeamScore::Standard {
            let turn = s.tick.saturating_sub(g.round_start) / SEC;
            let index = turn.saturating_sub(1) % members.len() as u64;
            grants.push((members[index as usize], points));
        } else {
            grants.extend(members.into_iter().map(|id| (id, points)));
        }
    }
    award(s, grants);
}

pub(super) fn goals(s: &State) -> Vec<Zone> {
    let mut positions = s.arena.goals.clone();
    if positions.is_empty() {
        let center = s.arena.spawn(1).scale(1, 2) + s.arena.spawn(2).scale(1, 2);
        positions.push(ground(s, center).unwrap_or_else(|| s.arena.spawn(1)));
    }
    positions
        .into_iter()
        .map(|pos| Zone {
            pos,
            ..Default::default()
        })
        .collect()
}
fn next_goal(s: &mut State) {
    let g = &mut s.game;
    let n = g.zones.len();
    if n < 2 {
        return;
    }
    let step = if g.options.versus.random_order {
        1 + (rng(s.seed, s.tick, g.hill as u32, 870) % (n - 1) as u64) as usize
    } else {
        1
    };
    g.hill = (g.hill + step) % n;
    g.contest.goal_occupied.clear();
}
pub(super) fn goal_tick(s: &mut State, elapsed: Tick, changed: bool) {
    let v = &s.game.options.versus;
    let motion = v.motion;
    let timer =
        elapsed > 1 && (elapsed - 1).is_multiple_of(u64::from(s.game.options.hill_interval.max(1)));
    if s.mode == Mode::Hill {
        if v.random_order && timer {
            next_goal(s)
        }
        return;
    }
    if !v.goals || !matches!(s.mode, Mode::Vip | Mode::Juggernaut) {
        return;
    }
    if (motion == GoalMotion::Succession && changed) || (motion == GoalMotion::Timer && timer) {
        next_goal(s)
    }
    let g = &s.game;
    let Some(z) = g.zones.get(g.hill) else { return };
    let inside = g
        .vips
        .values()
        .copied()
        .chain(g.juggernaut)
        .filter(|&id| live(s, id).is_some_and(|a| near(a.pos, z.pos, ZONE)))
        .collect::<BTreeSet<_>>();
    let grants = inside
        .difference(&g.contest.goal_occupied)
        .map(|&id| (id, i32::from(g.options.versus.value(s.mode, Points::Goal))))
        .collect::<Vec<_>>();
    let advance = !grants.is_empty() && motion == GoalMotion::Arrival;
    s.game.contest.goal_occupied = inside;
    award(s, grants);
    if advance {
        next_goal(s)
    }
}

pub(super) fn setup(s: &mut State) {
    let v = &s.game.options.versus;
    match s.mode {
        Mode::Juggernaut | Mode::Vip => {
            if v.goals {
                s.game.zones = goals(s)
            } else {
                s.game.zones.clear()
            }
            if s.mode == Mode::Juggernaut
                && v.first_wolf != FirstWolf::Random
                && let Some(old) = s.game.juggernaut.take()
                && let Some(a) = s.actors.get_mut(&old)
                && let Some(&(_, race, hp)) = s.game.initial.get(&old)
            {
                a.race = race;
                a.max_hp = hp;
                a.hp = hp;
                a.bleed = 1000;
            }
            if s.mode == Mode::Vip && s.game.options.one_sided {
                let owner = defender(s);
                s.game.vips.retain(|&team, _| team == owner);
            }
        }
        Mode::Infection if !s.game.options.symmetric && v.starting_infected > 0 => {
            let mut ids = s.actors.keys().copied().collect::<Vec<_>>();
            ids.sort_by_key(|&id| (rng(s.seed, s.tick, id, 104), id));
            let requested = usize::from(v.starting_infected);
            let count = if v.infected_percent {
                (ids.len() * requested).div_ceil(100)
            } else {
                requested
            };
            let n = count.min(ids.len().saturating_sub(1)).max(1);
            s.game.contest.initial_infected = ids.into_iter().take(n).collect();
            for (&id, a) in &mut s.actors {
                a.team = if s.game.contest.initial_infected.contains(&id) {
                    2
                } else {
                    1
                };
            }
        }
        Mode::Territories => {
            let holder = if s.game.options.one_sided {
                defender(s)
            } else {
                0
            };
            for z in &mut s.game.zones {
                z.owner = holder;
            }
        }
        Mode::Assault => {
            s.game.flags.clear();
            s.game.zones.clear();
            let d = defender(s);
            if v.assault == AssaultMode::Neutral {
                s.game.zones = goals(s);
                s.game.flags.insert(0, Flag::at(s.game.zones[0].pos));
            } else {
                for (&t, &p) in &s.game.bases {
                    if v.assault != AssaultMode::OneSided || t != d {
                        s.game.flags.insert(t, Flag::at(p));
                    }
                }
            }
        }
        _ => {}
    }
}
pub(super) fn defender(s: &State) -> Team {
    let n = s.game.bases.len().max(1);
    let k = usize::from(s.game.round.saturating_sub(1)) % n;
    s.game.bases.keys().nth(k).copied().unwrap_or(1)
}
pub(super) fn can_plant(s: &State, carrier: Team, other: Team) -> bool {
    carrier != other
        && (s.game.options.versus.assault != AssaultMode::OneSided || other == defender(s))
}

/// Recalculate sides from the saved seat order every round. The preset
/// keeps the lobby assignments even while running a free-for-all.
pub(super) fn sides(s: &mut State) {
    let n = s.game.options.versus.teams;
    if !matches!(s.mode, Mode::Blade | Mode::Hill | Mode::Deathmatch)
        && !(s.mode == Mode::Infection && s.game.options.symmetric)
    {
        return;
    }
    let count = if n == 1 {
        s.actors.len().max(1)
    } else {
        usize::from(n)
    };
    for (index, (&id, a)) in s.actors.iter_mut().enumerate() {
        a.team = if count == 0 {
            s.game.initial.get(&id).map_or(a.team, |v| v.0)
        } else {
            (1 + index % count) as Team
        };
    }
    s.game.scores.clear();
    s.game.bases.clear();
    for actor in s.actors.values() {
        let side = actor.team;
        s.game.scores.insert(side, 0);
        s.game.bases.insert(side, s.arena.spawn(side));
    }
}
pub(super) fn overtime(g: &ModeState, elapsed: Tick) -> bool {
    let Some(extra) = g.options.versus.overtime else {
        return false;
    };
    if extra != u32::MAX && elapsed >= Tick::from(g.options.time_limit) + Tick::from(extra) {
        return false;
    }
    g.flags
        .values()
        .any(|f| f.carrier.is_some() || f.armed_at.is_some() || f.dropped)
        || g.zones.iter().any(|z| z.ticks > 0 || z.contested)
}
