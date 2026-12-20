//! Standalone tutorial.as adaptation. The two authored placeholders become
//! route anchors. Campaign progress and the ordinary combat state are enough
//! for rollback and replay, with no client-side counter or additional inputs.
use super::*;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lesson {
    Move,
    Jump,
    Sneak,
    Dodge,
    Climb,
    Strike,
    Air,
    Grab,
    Guard,
    Defeat,
    Knife,
    Throw,
    Sword,
    Wolf,
}
use Lesson::*;
const TASKS: &[Lesson] = &[
    Move, Jump, Sneak, Dodge, Climb, Strike, Air, Grab, Guard, Defeat, Knife, Throw, Sword, Wolf,
];
const TARGET: Id = 33;

pub(super) fn chapter(entry: &Entry, cast: &Cast, enemy: V, weapon: V) -> Result<Chapter> {
    let mut arena = import::load_focus(&entry.path, cast.player.pos)?;
    arena.name = entry.title.clone();
    let mut player = cast.player.clone();
    player.pos = site(&arena, player.pos, &[], 0);
    arena.spawns[0] = player.pos;
    let target = site(&arena, enemy, &[], 0);
    let route = vec![target, site(&arena, weapon, &[target], 3 * M / 2)];
    Ok(Chapter {
        id: entry.id.clone(),
        arena,
        route,
        story: Some(story::Script {
            player: cast.player_key,
            people: BTreeMap::from([(cast.player_key, player.clone())]),
            ..Default::default()
        }),
        player,
        ..Default::default()
    })
}
pub(super) fn is(c: &Campaign) -> bool {
    c.chapters.get(c.index).is_some_and(|ch| {
        ch.id == "training"
            && ch.route.len() == 2
            && ch.story.as_ref().is_some_and(|s| s.goals.is_empty())
    })
}
pub fn lesson(s: &State) -> Option<(usize, usize, Lesson)> {
    let c = s.game.campaign.as_ref()?;
    if !is(c) {
        return None;
    }
    Some((c.reached + 1, TASKS.len(), *TASKS.get(c.reached)?))
}
pub(crate) fn dummy(s: &State, id: Id) -> bool {
    id == TARGET && lesson(s).is_some_and(|(_, _, task)| !matches!(task, Guard | Defeat | Wolf))
}
pub(super) fn markers(s: &State, c: &Campaign) -> Vec<(V, Team, String)> {
    if matches!(TASKS.get(c.reached), Some(Knife | Throw | Sword)) && !s.items.is_empty() {
        return s
            .items
            .iter()
            .map(|&(p, _)| (p, 1, "Equipment".into()))
            .collect();
    }
    s.actors
        .get(&TARGET)
        .map(|a| (a.pos, 2, "Spar".into()))
        .into_iter()
        .collect()
}
fn reset(c: &Campaign, s: &mut State) {
    s.actors.remove(&TARGET);
    s.routes.remove(&TARGET);
    s.ragdolls.remove(&TARGET);
    s.wounds.remove(&TARGET);
    s.strikes.remove(&TARGET);
    s.last_seen.retain(|&(a, b), _| a != TARGET && b != TARGET);
    s.memory.retain(|&(a, b), _| a != TARGET && b != TARGET);
    for a in s.actors.values_mut() {
        if a.held_by == Some(TARGET) {
            a.held_by = None;
            a.hold_ticks = 0;
        }
    }
    let Some(task) = TASKS.get(c.reached) else {
        return;
    };
    let anchor = &c.chapters[c.index].route;
    if matches!(task, Strike | Air | Grab | Guard | Defeat | Throw | Wolf) {
        let race = if *task == Wolf {
            Race::Wolf
        } else {
            Race::Rabbit
        };
        let mut target = Actor::new(2, true, anchor[0], race);
        target.facing = if *task == Grab {
            (anchor[0] - s.actors[&1].pos).flat().unit()
        } else {
            (s.actors[&1].pos - anchor[0]).flat().unit()
        };
        s.actors.insert(TARGET, target);
    }
}
pub(super) fn advance(c: &mut Campaign, s: &mut State) {
    respawn_party(s, c.progress.rally);
    let Some(&task) = TASKS.get(c.reached) else {
        return;
    };
    let mut heroes = s
        .actors
        .values()
        .filter(|a| !a.bot && a.team == 1 && a.alive());
    let guard = heroes.clone().any(|a| a.action == Action::Guard);
    let enemy = s.actors.get(&TARGET);
    let done = heroes.any(|a| match task {
        Move => (a.pos - c.progress.rally).flat().len() >= 2 * M,
        Jump => !a.grounded && a.jump_fuel > 0,
        Sneak => a.action == Action::Crouch,
        Dodge => a.action == Action::Dodge,
        Climb => a.parkour.grip.is_some() || a.parkour.wall.is_some(),
        Strike => enemy.is_some_and(|b| b.hp < b.max_hp),
        Air => {
            a.action == Action::Strike
                && !a.grounded
                && enemy.is_some_and(|b| (a.pos - b.pos).len() < 3 * M)
        }
        Grab => enemy.is_some_and(|b| b.held_by.is_some()),
        Guard => guard,
        Defeat | Wolf => enemy.is_some_and(|b| !b.alive()),
        Knife => a.gear == Gear::Dagger,
        Throw => a.action == Action::Throw,
        Sword => a.gear == Gear::Sword,
    });
    if done || c.progress.duration >= 2 * u64::from(HZ) {
        c.reached += 1;
        c.progress.began = s.tick;
        c.progress.sting = Some(s.tick);
        c.progress.latched = c.progress.duration > 0;
        c.progress.duration = 0;
        c.progress.complete = c.reached == TASKS.len();
        reset(c, s);
    } else if enemy.is_some_and(|b| !b.alive() && b.dead_ticks > HZ) {
        reset(c, s);
    }
    let gear = match TASKS.get(c.reached) {
        Some(Knife | Throw) => Gear::Dagger,
        Some(Sword) => Gear::Sword,
        _ => return,
    };
    if !s.items.iter().any(|(_, g)| *g == gear)
        && !s
            .actors
            .values()
            .any(|a| !a.bot && a.alive() && a.slots().contains(&gear))
    {
        s.items.push((c.chapters[c.index].route[1], gear));
    }
}
