//! A live view of the current simulation snapshot. No separate counters to
//! reconcile after rollback, loading a checkpoint or switching teams.
use super::*;
use overlay::{BACK, DARK, FOG, Ink, RED, SKY, WARM, WHITE, rect};
use std::cmp::Reverse;

#[derive(Default)]
pub struct Board {
    held: bool,
    page: usize,
}

fn page_size(split: bool) -> usize {
    if split { 7 } else { 15 }
}
fn counted(s: &Snapshot, a: &Actor) -> bool {
    s.mode != Mode::Survival || s.game.fronts.contains_key(&a.team)
}
pub fn last_page(s: &Snapshot, split: bool) -> usize {
    s.actors
        .values()
        .filter(|a| counted(s, a))
        .count()
        .saturating_sub(1)
        / page_size(split)
}
fn standings(s: &Snapshot) -> Vec<Id> {
    let mut ids: Vec<_> = s
        .actors
        .iter()
        .filter(|(_, a)| counted(s, a))
        .map(|(&id, _)| id)
        .collect();
    ids.sort_by_key(|&id| {
        let a = &s.actors[&id];
        let score = s.game.scores.get(&a.team).copied().unwrap_or_default();
        (
            Reverse(score),
            a.team,
            Reverse(a.kills),
            a.deaths,
            Reverse(a.assists),
            id,
        )
    });
    ids
}

fn accent(team: Team) -> Color {
    match team {
        1 => Color::srgb(0.39, 0.85, 0.99),
        2 => RED,
        3 => Color::srgb(0.82, 0.65, 1.),
        4 => SKY,
        _ => Color::hsl((f32::from(team) * 137.51) % 360., 0.72, 0.73),
    }
}
fn role(s: &Snapshot, id: Id) -> String {
    let a = &s.actors[&id];
    let g = &s.game;
    if let Some(flag) = g.flags.values().find(|f| f.carrier == Some(id)) {
        if flag.arming_at.is_some() {
            return format!(
                "Arming {}%",
                u64::from(flag.arming) * 100 / u64::from(g.options.arm_ticks.max(1))
            );
        }
        return "Carrier".into();
    }
    if g.vips.get(&a.team) == Some(&id) {
        return "VIP".into();
    }
    if g.juggernaut == Some(id) {
        return "Wolf".into();
    }
    if !a.alive() {
        return "Out".into();
    }
    if s.mode == Mode::Infection && !g.options.symmetric {
        return if a.team == 2 { "Infected" } else { "Survivor" }.into();
    }
    if s.mode == Mode::Territories {
        return format!(
            "{} held",
            g.zones.iter().filter(|z| z.owner == a.team).count()
        );
    }
    if s.mode == Mode::Hill
        && let Some(z) = g.zones.get(g.hill)
        && (a.pos - z.pos).len() <= 3 * M
    {
        return if z.contested { "Contested" } else { "On hill" }.into();
    }
    if s.mode == Mode::Assault && g.flags.get(&a.team).is_some_and(|f| f.armed_at.is_some()) {
        return "Armed".into();
    }
    "Alive".into()
}

impl Board {
    pub fn input(
        &mut self,
        screen: Screen,
        enabled: bool,
        keys: &ButtonInput<KeyCode>,
        wheel: f32,
        last: usize,
    ) {
        self.held = enabled
            && matches!(screen, Screen::Play | Screen::Finished)
            && keys.pressed(KeyCode::Tab);
        if !self.held {
            self.page = 0;
            return;
        }
        self.page = self.page.min(last);
        if wheel < 0. || keys.just_pressed(KeyCode::PageDown) {
            self.page = (self.page + 1).min(last)
        } else if wheel > 0. || keys.just_pressed(KeyCode::PageUp) {
            self.page = self.page.saturating_sub(1)
        }
    }
    pub fn visible(&self, screen: Screen) -> bool {
        self.held && matches!(screen, Screen::Play | Screen::Finished)
    }
    pub fn draw(&self, c: &Client, height: f32, ink: &mut Ink) {
        let s = c.state();
        let g = &s.game;
        let split = c.partner.is_some();
        let count = if split { 2 } else { 1 };
        let h = height / count as f32;
        let row_h = if split { 30. } else { 36. };
        let capacity = page_size(split);
        let ids = standings(s);
        let pages = ids.len().div_ceil(capacity).max(1);
        let page = self.page.min(pages - 1);
        let rows = &ids[(page * capacity)..ids.len().min((page + 1) * capacity)];
        let size = 123. + rows.len() as f32 * row_h;
        let label = if s.mode == Mode::Juggernaut {
            "PLAYER"
        } else {
            "TEAM"
        };
        let round = match g.winner {
            Some(_) if s.mode == Mode::Survival => format!("Game over   /   Battery {}", g.battery),
            Some(0) => "Draw".into(),
            Some(n) => format!("{label} {n} wins"),
            None if s.mode == Mode::Survival => {
                format!("Battery {}   /   Wave {}", g.battery, g.wave)
            }
            None => g
                .campaign
                .as_ref()
                .map(|story| format!("Encounter {}", story.index + 1))
                .unwrap_or_else(|| format!("Round {} of {}", g.round, g.options.rounds)),
        };
        let custom = !g.options.versus.scoring.is_empty()
            || g.options.versus.aggregate != modes::TeamScore::Standard;
        let headers = match s.mode {
            Mode::Ctf => ["CAPTURES", "RETURNS"],
            Mode::Survival | Mode::Arena | Mode::Campaign => ["XP", "ARMOR"],
            _ if custom => ["POINTS", "STREAK"],
            _ => ["SPECIES", "GEAR"],
        };
        for view in 0..count {
            let y = view as f32 * h + (h - size) * 0.5;
            let focus = if view == 0 {
                c.actor
            } else {
                c.partner.unwrap_or(c.actor)
            };
            ink.panel(rect(69., y, 1142., size), BACK);
            ink.text(93., y + 7., 29., WHITE, s.mode.label());
            ink.text(480., y + 15., 17., WARM, &round);
            if g.options.limit > 0 {
                ink.text(
                    933.,
                    y + 15.,
                    16.,
                    FOG,
                    format!("Score to win    {}", g.options.limit),
                );
            }
            for (x, text) in [
                (96., label),
                (179., "SCORE"),
                (261., "WINS"),
                (337., "FIGHTER"),
                (570., "K"),
                (630., "D"),
                (690., "A"),
                (747., "K/D"),
                (833., headers[0]),
                (947., headers[1]),
                (1061., "STATUS"),
            ] {
                ink.text(x, y + 53., 14., FOG, text)
            }
            if matches!(c.session, Match::Peer(_)) {
                ink.text(498., y + 53., 14., FOG, "PING");
            }
            let mut last = None;
            for (i, &id) in rows.iter().enumerate() {
                let a = &s.actors[&id];
                let top = y + 76. + i as f32 * row_h;
                let accent = accent(a.team);
                ink.panel(
                    rect(86., top, 1108., row_h - 2.),
                    if id == focus {
                        DARK
                    } else {
                        accent.with_alpha(0.115)
                    },
                );
                ink.panel(rect(86., top, 4., row_h - 2.), accent);
                let row = top + (row_h - 22.) * 0.5;
                if last != Some(a.team) {
                    for (x, value) in [
                        (96., a.team.to_string()),
                        (
                            179.,
                            g.scores
                                .get(&a.team)
                                .copied()
                                .unwrap_or_default()
                                .to_string(),
                        ),
                        (
                            261.,
                            g.round_wins
                                .get(&a.team)
                                .copied()
                                .unwrap_or_default()
                                .to_string(),
                        ),
                    ] {
                        ink.text(x, row, 17., accent, value);
                    }
                }
                last = Some(a.team);
                let profile = c.timeline().profile(id);
                let name = if !profile.is_empty() {
                    profile
                        .chars()
                        .take(if matches!(c.session, Match::Peer(_)) {
                            12
                        } else {
                            16
                        })
                        .collect()
                } else if a.bot && id > 32 {
                    format!("{:?} AI", a.race)
                } else if a.bot {
                    format!("Bot {id}")
                } else {
                    format!("Player {id}")
                };
                let tint = if id == focus {
                    WARM
                } else if a.alive() {
                    WHITE
                } else {
                    FOG
                };
                ink.text(
                    337.,
                    row,
                    17.,
                    tint,
                    if id == focus {
                        format!(">  {name}")
                    } else {
                        name
                    },
                );
                if let Match::Peer(link) = &c.session
                    && !a.bot
                {
                    let latency = link
                        .ping_ms(id)
                        .map_or_else(|| "...".to_string(), |ms| format!("{ms} ms"));
                    ink.text(498., row, 14., FOG, latency);
                }
                let stats = match s.mode {
                    Mode::Ctf => [
                        g.captures.get(&id).copied().unwrap_or_default().to_string(),
                        g.returns.get(&id).copied().unwrap_or_default().to_string(),
                    ],
                    Mode::Survival | Mode::Arena | Mode::Campaign => [
                        lichenthrope::shop::balance(s, id).0.to_string(),
                        format!("{}%", a.armor),
                    ],
                    _ if custom => [
                        g.contest
                            .personal
                            .get(&id)
                            .copied()
                            .unwrap_or(0)
                            .to_string(),
                        g.contest.streaks.get(&id).copied().unwrap_or(0).to_string(),
                    ],
                    _ => [format!("{:?}", a.race), format!("{:?}", a.gear)],
                };
                for (x, v) in [
                    (570., a.kills.to_string()),
                    (630., a.deaths.to_string()),
                    (690., a.assists.to_string()),
                    (
                        747.,
                        format!("{:.2}", a.kills as f64 / a.deaths.max(1) as f64),
                    ),
                    (833., stats[0].clone()),
                    (947., stats[1].clone()),
                    (1061., role(s, id)),
                ] {
                    ink.text(x, row, 16., tint, v);
                }
            }
            let footer = y + size - 33.;
            ink.text(96., footer, 15., FOG, "Release Tab to close");
            if pages > 1 {
                ink.text(
                    330.,
                    footer,
                    15.,
                    SKY,
                    format!(
                        "Page {} of {pages}    /    Wheel or Page Up and Down",
                        page + 1
                    ),
                );
            }
            if let Match::Peer(link) = &c.session {
                if link.notice().is_empty() {
                    ink.text(775., footer, 14., FOG, link.status())
                } else {
                    ink.text(
                        775.,
                        footer,
                        14.,
                        RED,
                        link.notice().chars().take(55).collect::<String>(),
                    )
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn board_groups_teams_and_uses_live_objective_stats() {
        let mut c = Client::launch(["--mode".to_owned(), "Ctf".to_owned()].into_iter()).unwrap();
        let mut s = c.state().clone();
        s.game.scores.insert(2, 1);
        s.actors.get_mut(&4).unwrap().kills = 5;
        s.actors.get_mut(&1).unwrap().assists = 11;
        s.game.captures.insert(4, 3);
        s.game.returns.insert(3, 7);
        assert_eq!(standings(&s), [4, 3, 1, 2]);
        c.session = Match::Local(Box::new(Timeline::new(s)));
        let mut ink = Ink::default();
        c.board.draw(&c, 720., &mut ink);
        for value in ["CAPTURES", "RETURNS", "11", "3", "7", "5.00"] {
            assert!(ink.has(value), "{value}");
        }
    }
    #[test]
    fn survival_hides_wave_enemies_and_split_views_paginate_the_same_roster() {
        let mut s = Snapshot::new(Mode::Survival, 7, Arena::training());
        let team = s.actors[&1].team;
        let enemy = s.game.fronts[&team].enemy;
        for id in 3..=8 {
            s.actors
                .insert(id, Actor::new(team, true, V::ZERO, Race::Rabbit));
        }
        s.actors
            .insert(10, Actor::new(enemy, true, V::ZERO, Race::Mouse));
        assert_eq!(standings(&s).len(), 8);
        assert!(!standings(&s).contains(&10));
        assert_eq!(last_page(&s, true), 1);
        assert_eq!(last_page(&s, false), 0);
    }
    #[test]
    fn scoreboard_input_leaves_menu_and_replay_tab_alone() {
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::Tab);
        let mut board = Board::default();
        for (screen, shown) in [
            (Screen::Menu, false),
            (Screen::Play, true),
            (Screen::Replay, false),
            (Screen::Paused, false),
            (Screen::Finished, true),
        ] {
            board.input(screen, true, &keys, -1., 1);
            assert_eq!(board.visible(screen), shown);
            assert_eq!(board.page, usize::from(shown));
        }
        board.input(Screen::Finished, true, &keys, -1., 1);
        assert_eq!(board.page, 1);
        board.input(Screen::Finished, true, &keys, 1., 1);
        assert_eq!(board.page, 0);
        keys.release(KeyCode::Tab);
        board.input(Screen::Play, true, &keys, 0., 1);
        assert!(!board.visible(Screen::Play));
    }
}
