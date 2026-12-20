use super::*;
fn bounty(s: &State, id: Id) -> u32 {
    let a = &s.actors[&id];
    amount(
        s,
        [
            "bounty_rat",
            "bounty_rabbit",
            "bounty_cat",
            "bounty_dog",
            "bounty_wolf",
        ][a.race as usize],
        [10, 16, 24, 24, 48][a.race as usize],
    ) * (100 + u32::from(a.armor))
        / 100
}
fn earn(s: &mut State, id: Id, n: u32, bank: bool) {
    let w = wallet(s, id);
    let xp = if bank {
        &mut s.actors.get_mut(&w).unwrap().xp
    } else {
        s.progression.pooled.entry(w).or_default()
    };
    *xp = xp.saturating_add(n);
}
fn lose(s: &mut State, w: Id, cost: u32, committed: bool) {
    let pool = s.progression.pooled.entry(w).or_default();
    let debit = cost.saturating_sub(*pool);
    *pool = pool.saturating_sub(cost);
    if committed {
        let a = s.actors.get_mut(&w).unwrap();
        a.xp = a.xp.saturating_sub(debit)
    }
}
/// Accumulate sub-XP hits in thousandths. Merge gains and penalties by wallet
/// before applying either so hit order cannot decide which wallet is debited.
pub(crate) fn damage(s: &mut State, hits: Vec<(Id, Option<Id>, u32)>, deaths: &[Death]) {
    if !enabled(s) {
        return;
    }
    let cfg = &s.rules.economy;
    let mut events = BTreeMap::<Id, [i64; 4]>::new();
    for (to, source, fraction) in hits {
        let enemy =
            source.filter(|&i| s.actors.contains_key(&i) && crate::modes::hostile(s, i, to));
        if cfg.gain_damage
            && let Some(from) = enemy
            && eligible(s, from)
        {
            events.entry(wallet(s, from)).or_default()[0] +=
                i64::from(bounty(s, to)) * i64::from(fraction)
        }
        if cfg.lose_damage && eligible(s, to) {
            events.entry(wallet(s, to)).or_default()[0] -= i64::from(bounty(s, enemy.unwrap_or(to)))
                * i64::from(fraction)
                * i64::from(milli(s, "damage_loss_factor", 400))
                / 1000
        }
    }
    for d in deaths {
        let enemy = d
            .killer
            .filter(|&i| s.actors.contains_key(&i) && crate::modes::hostile(s, i, d.victim));
        if cfg.gain_kill
            && let Some(from) = enemy
            && eligible(s, from)
        {
            for j in party(s, from)
                .into_iter()
                .filter(|&j| j == wallet(s, j) && (cfg.shared || s.actors[&j].alive()))
            {
                events.entry(j).or_default()[1] += i64::from(bounty(s, d.victim))
            }
        }
        if eligible(s, d.victim) {
            let handicap = cfg.handicaps.contains(&d.victim);
            if handicap || cfg.lose_death {
                events.entry(wallet(s, d.victim)).or_default()[if handicap { 3 } else { 2 }] +=
                    i64::from(bounty(s, enemy.unwrap_or(d.victim)))
                        * if handicap {
                            1000
                        } else {
                            i64::from(milli(s, "death_loss_factor", 1000))
                        }
                        / 1000
            }
        }
    }
    let bank = !cfg.lose_damage && !cfg.lose_death && s.mode != Mode::Campaign;
    for (w, [diff, kill, death, handicap]) in events {
        let rem = s.progression.fractions.entry(w).or_default();
        let delta = diff + *rem;
        *rem = delta % 1000;
        earn(s, w, (delta / 1000).max(0) as u32 + kill as u32, bank);
        if delta < 0 {
            lose(s, w, (-delta / 1000) as u32, false);
            if s.progression.pooled.get(&w) == Some(&0) {
                s.progression.fractions.remove(&w);
            }
        }
        if death > 0 {
            lose(s, w, death as u32, true)
        }
        if handicap > 0 {
            earn(s, w, handicap as u32, true)
        }
    }
}
pub(crate) fn register_wave(s: &mut State, t: Team, n: u32, id: Id) {
    if enabled(s) {
        s.progression
            .wave_members
            .entry((t, n))
            .or_default()
            .push(id)
    }
}
pub(crate) fn begin(s: &mut State) {
    if !enabled(s) {
        return;
    }
    if s.rules.economy.shared {
        let members: Vec<_> = s
            .actors
            .keys()
            .copied()
            .filter(|&j| eligible(s, j) && wallet(s, j) != j)
            .collect();
        for j in members {
            let xp = std::mem::take(&mut s.actors.get_mut(&j).unwrap().xp);
            earn(s, j, xp, true)
        }
    }
    if s.mode == Mode::Survival && s.progression.wave_members.is_empty() && s.game.rest_until == 0 {
        for (&t, f) in &s.game.fronts {
            let group = s
                .actors
                .iter()
                .filter_map(|(&id, a)| (a.team == f.enemy).then_some(id))
                .collect();
            s.progression.wave_members.insert((t, f.launched), group);
        }
    }
}
pub(crate) struct Milestone {
    checkpoint: Option<(usize, usize)>,
    rounds: BTreeMap<Team, u16>,
    rest: Tick,
}
impl Milestone {
    pub(crate) fn capture(s: &State) -> Option<Self> {
        enabled(s).then(|| Self {
            checkpoint: s.game.campaign.as_ref().map(|c| (c.index, c.reached)),
            rounds: s.game.round_wins.clone(),
            rest: s.game.rest_until,
        })
    }
}
fn commit(s: &mut State, t: Team, bonus: u32, stage: bool, free: bool) {
    let recipients: Vec<_> = s
        .actors
        .iter()
        .filter_map(|(&id, a)| (a.team == t && permission(s, id)).then_some(id))
        .collect();
    for id in recipients {
        let n = s.progression.pooled.remove(&id).unwrap_or_default();
        earn(s, id, n.saturating_add(bonus), true);
        if stage {
            for j in group(s, id) {
                *s.progression.stages.entry(j).or_default() += 1;
            }
        }
        if free && s.rules.economy.free_choices {
            roll(s, id)
        }
    }
}
fn roll(s: &mut State, id: Id) {
    let luck = group(s, id)
        .into_iter()
        .filter_map(|j| {
            let luck = gain(9, build(s, j).rank[9]);
            (rng(s.seed, s.tick, j, 940) % 10000 < (2000 + luck) as u64)
                .then(|| (rng(s.seed, s.tick, j, 941), luck))
        })
        .max();
    let Some((_, luck)) = luck else { return };
    let budget = (100 + 2300 * luck / gain(9, 20)) as u64;
    let mut v = catalog(s, id);
    v.sort_by_key(|o| o.2);
    let mut chosen = vec![];
    for draw in 0..4 {
        let mut mass = 1u64 << 48;
        let mut prev: Option<u64> = None;
        let mut total = 0u64;
        let mut acc = vec![];
        for tier in v.chunk_by(|a, b| a.2 == b.2) {
            let cost = u64::from(tier[0].2);
            if let Some(last) = prev {
                let gap = 2 * (cost - last);
                // Piecewise-linear interpolation between adjacent powers of two.
                mass = mass
                    .checked_shr((1 + gap / budget).min(64) as u32)
                    .unwrap_or(0);
                mass = mass * (2 * budget - gap % budget) / (2 * budget);
            }
            prev = Some(cost);
            for _ in tier {
                total += mass / (tier.len() as u64);
                acc.push(total)
            }
        }
        if total == 0 {
            break;
        }
        let draw = rng(s.seed, s.tick, id, 945 + draw) % total;
        chosen.push(v.remove(acc.partition_point(|&n| n <= draw)).0)
    }
    if !chosen.is_empty() {
        s.progression.free.insert(id, chosen);
    }
}
fn open(s: &mut State, survival: bool) {
    if !s.rules.economy.shop && s.progression.free.is_empty() {
        return;
    }
    s.progression.ready.clear();
    let time = s.rules.economy.timer_seconds.map_or(Tick::MAX, |sec| {
        s.tick + (Tick::from(sec) + if survival { 10 } else { 0 }) * u64::from(HZ)
    });
    if survival {
        s.game.rest_until = time
    }
    s.progression.until = Some(time);
}
/// Called before motion and combat commit. Dead humans still have a seat.
pub(crate) fn intermission(s: &mut State, orders: &mut Orders) -> bool {
    if s.progression.until.is_none() {
        return false;
    }
    buy(s, std::mem::take(orders));
    let finished = s
        .actors
        .keys()
        .all(|&i| !permission(s, i) || s.progression.ready.contains(&i));
    if finished || s.progression.until.is_some_and(|t| s.tick >= t) {
        s.progression.until = None;
        s.progression.ready.clear();
        s.progression.free.clear();
        if s.mode == Mode::Survival {
            s.game.rest_until = s.tick;
            let dead: BTreeSet<_> = s
                .actors
                .iter()
                .filter_map(|(&i, a)| (!a.alive()).then_some(i))
                .collect();
            crate::modes::advance(s, &[]);
            let spawned: Vec<_> = s
                .actors
                .iter()
                .filter_map(|(&i, a)| (a.alive() && dead.contains(&i)).then_some(i))
                .collect();
            crate::traits::advance(s, &spawned, false);
            mods::after(
                s,
                &[],
                &spawned,
                crate::script::Events {
                    battery: true,
                    wave: true,
                    ..Default::default()
                },
            );
        }
    }
    true
}
pub(crate) fn after(s: &mut State, old: Option<Milestone>) {
    let Some(old) = old else { return };
    let cfg = &s.rules.economy;
    let round = if cfg.gain_round {
        amount(s, "round_win_xp", 25)
    } else {
        0
    };
    let stage = if cfg.gain_match {
        amount(s, "match_win_xp", 100)
    } else {
        0
    };
    let cp = if cfg.gain_checkpoint {
        amount(s, "checkpoint_xp", 25)
    } else {
        0
    };
    match s.mode {
        Mode::Survival => {
            let mut clear = vec![];
            for (&key, ids) in &s.progression.wave_members {
                if ids
                    .iter()
                    .all(|i| !s.actors.get(i).is_some_and(Actor::alive))
                {
                    clear.push(key)
                }
            }
            for (team, w) in clear {
                s.progression.wave_members.remove(&(team, w));
                if s.game.fronts.get(&team).is_some_and(|f| !f.out) {
                    s.progression.rounds = s.progression.rounds.max(
                        (1..s.game.battery.min(10000))
                            .map(crate::modes::waves_for_battery)
                            .sum::<u32>()
                            + w,
                    );
                    commit(s, team, round, false, false)
                }
            }
            if old.rest == 0 && s.game.rest_until != 0 {
                let teams: Vec<_> = s.game.fronts.keys().copied().collect();
                for team in teams {
                    commit(s, team, stage, true, false)
                }
            }
            if s.game.rest_until == s.tick + 10 * u64::from(HZ) {
                equipment::recall(s, false);
                let seats: Vec<_> = s
                    .actors
                    .keys()
                    .copied()
                    .filter(|&id| permission(s, id))
                    .collect();
                if s.rules.economy.free_choices {
                    for id in seats {
                        roll(s, id)
                    }
                }
                open(s, true);
            }
        }
        Mode::Arena => {
            if let Some((&team, _)) = s
                .game
                .round_wins
                .iter()
                .find(|(t, n)| old.rounds.get(t).unwrap_or(&0) < *n)
            {
                let won = s.game.winner == Some(team);
                s.progression.rounds += 1;
                commit(s, team, round + if won { stage } else { 0 }, won, true);
                if !won {
                    for (&i, b) in &s.progression.builds {
                        if let Some(a) = s.actors.get_mut(&i)
                            && let Some(r) = b.race
                        {
                            change_race(a, r)
                        }
                    }
                    equipment::recall(s, true);
                    open(s, false)
                }
            }
        }
        Mode::Campaign => {
            if let Some((idx, reached)) = old.checkpoint
                && let Some(c) = &s.game.campaign
            {
                let complete = c.index != idx || s.game.winner == Some(1);
                if complete || c.reached > reached {
                    s.progression.rounds += 1;
                    commit(s, 1, cp, complete, true);
                    if complete {
                        equipment::recall(s, true)
                    }
                    if s.game.winner.is_none() && (complete || !s.progression.free.is_empty()) {
                        open(s, false)
                    }
                }
            }
        }
        _ => {}
    }
}
