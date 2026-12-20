// Copyright 2022 Wolfire Games LLC. Modified by Overgrowth Online (crxhvrd).
// SPDX-License-Identifier: Apache-2.0
// Rust port of Source/Online/campaign_factions.{cpp,h} for Lichenthrope.

//! The co-op faction roster retains an opaque scene identity across ticks.

// Scene identities are tested only for equality. Checkpoints carry one
// attachment bit and rebind it to the scene that owns the restored actors.
pub(super) const LOBBY: &[u8] = b"__og_campaign_lobby_";

fn tags(text: &[u8]) -> Vec<&[u8]> {
    let mut tags: Vec<_> = text
        .split(|&b| b == b',')
        .filter_map(|part| {
            let start = part.iter().position(|&b| b != b' ')?;
            let end = part.iter().rposition(|&b| b != b' ')?;
            Some(&part[start..=end])
        })
        .collect();
    tags.sort_unstable();
    tags.dedup();
    tags
}

fn canonical(text: &[u8]) -> Vec<u8> {
    tags(text).join(&b',')
}

/// Keep complete authored profiles. Two NPCs with overlapping tags are
/// friendly, but a bridging profile must not merge their distinct teams.
fn discover<'a>(main: &[u8], authored: impl Iterator<Item = &'a [u8]>) -> (Vec<Vec<u8>>, Vec<u8>) {
    let friends = tags(main);
    let mut enemies = Vec::new();
    let mut prefix = LOBBY.to_vec();
    let mut reserve = |tag: &[u8]| {
        while tag.starts_with(&prefix) {
            prefix.push(b'_');
        }
    };
    for tag in &friends {
        reserve(tag);
    }
    for profile in authored {
        let parts = tags(profile);
        for tag in &parts {
            reserve(tag);
        }
        if !parts.is_empty() && !parts.iter().any(|tag| friends.binary_search(tag).is_ok()) {
            enemies.push(parts.join(&b','));
        }
    }
    enemies.sort_unstable();
    enemies.dedup();
    (enemies, prefix)
}

pub(super) trait Roster {
    fn story(&self) -> u32;
    fn team(&self, id: u32, humans_only: bool) -> Option<i32>;
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
struct Anchor {
    player: u32,
    team: i32,
}

impl Anchor {
    const NONE: Self = Self {
        player: u32::MAX,
        team: 0,
    };

    fn resolve(self, roster: &impl Roster) -> i32 {
        if self.team > 0 {
            roster.team(self.player, true).unwrap_or(self.team)
        } else {
            roster.team(roster.story(), true).unwrap_or(1)
        }
    }

    fn refresh(&mut self, roster: &impl Roster) {
        if self.team > 0
            && let Some(team) = roster.team(self.player, true)
        {
            self.team = team;
            return;
        }
        // The story player may change on disconnect. A surviving teammate
        // can inherit the original actor, an opposing fallback cannot.
        if let Some(team) = roster.team(roster.story(), true)
            && (self.team <= 0 || self.team == team)
        {
            self.player = roster.story();
            self.team = team;
        }
    }
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Factions {
    #[serde(skip)]
    pub(in crate::online) graph: usize,
    level: Vec<u8>,
    anchor: Anchor,
    main: Option<Vec<u8>>,
    pub(super) enemies: Vec<Vec<u8>>,
    pub(super) prefix: Vec<u8>,
    discovered: bool,
}

impl Factions {
    fn new(graph: usize, level: &[u8]) -> Self {
        Self {
            graph,
            level: level.to_vec(),
            anchor: Anchor::NONE,
            main: None,
            enemies: Vec::new(),
            prefix: LOBBY.to_vec(),
            discovered: false,
        }
    }

    pub(super) fn main(&self) -> &[u8] {
        self.main.as_deref().unwrap_or_default()
    }
}

pub(super) fn current<'a>(state: Option<&'a Factions>, level: &[u8]) -> Option<&'a Factions> {
    state.filter(|s| s.level == level)
}

pub(super) fn team(state: Option<&Factions>, roster: &impl Roster) -> i32 {
    state.map_or(Anchor::NONE, |s| s.anchor).resolve(roster)
}

pub(super) fn player(state: Option<&Factions>, story: u32) -> u32 {
    state
        .filter(|s| s.anchor.team > 0)
        .map_or(story, |s| s.anchor.player)
}

pub(super) fn member(
    state: Option<&Factions>,
    roster: &impl Roster,
    id: u32,
    forced: bool,
) -> bool {
    roster
        .team(id, false)
        .is_some_and(|t| !forced || t == team(state, roster))
}

pub(super) struct Scene<'a> {
    pub graph: usize,
    pub level: &'a [u8],
    pub client: bool,
    pub host: bool,
    pub loaded: bool,
}

#[derive(Default)]
pub(super) struct Discovery {
    pub replacement: Option<Factions>,
    pub scan: bool,
    pub need_main: bool,
}

pub(super) fn refresh(
    state: Option<&mut Factions>,
    scene: &Scene<'_>,
    roster: &impl Roster,
    supplied: Option<&[u8]>,
) -> Discovery {
    let level = scene.level;
    if scene.client {
        // The client can rebind its scene identity, but only the host has
        // the full authored roster. Keep profiles received from the host.
        if let Some(s) = state
            && s.level == level
            && scene.loaded
        {
            s.graph = scene.graph;
        }
        return Discovery::default();
    }
    if !scene.host {
        return Discovery::default();
    }
    let mut replacement = None;
    let s = match state {
        Some(s) if s.graph == scene.graph && s.level == level => s,
        _ => replacement.insert(Factions::new(scene.graph, level)),
    };
    s.anchor.refresh(roster);
    if let Some(supplied) = supplied {
        let main = canonical(supplied);
        if s.main.as_ref() != Some(&main) {
            // Empty authored tags are still known. Never capture a lobby tag
            // as the original faction after it has already been overridden.
            s.main = Some(main);
            s.discovered = false;
        }
    }
    let scan = scene.graph != 0 && scene.loaded && !s.discovered;
    let need_main = s.main.is_none();
    Discovery {
        replacement,
        scan,
        need_main,
    }
}

impl Factions {
    pub(super) fn attached(&self, graph: usize) -> bool {
        self.discovered && self.graph == graph
    }

    pub(super) fn scan<'a>(&mut self, main: &[u8], actors: impl Iterator<Item = &'a [u8]>) {
        if self.main.is_none() {
            self.main = Some(
                tags(main)
                    .into_iter()
                    .filter(|tag| !tag.starts_with(&self.prefix))
                    .collect::<Vec<_>>()
                    .join(&b','),
            );
        }
        (self.enemies, self.prefix) = discover(self.main(), actors);
        self.discovered = true;
    }
}

pub(super) fn receive(
    graph: usize,
    level: &[u8],
    main: &[u8],
    profiles: &[&[u8]],
    prefix: &[u8],
    main_team: i32,
    anchor_player: u32,
) -> Option<Factions> {
    if level.len() > 4096
        || main.len() > 4096
        || profiles.len() > 256
        || prefix.is_empty()
        || prefix.len() > 256
        || prefix.contains(&b',')
        || profiles.iter().any(|p| p.len() > 4096)
    {
        return None;
    }
    let mut state = Factions::new(graph, level);
    state.main = Some(canonical(main));
    state.enemies = discover(state.main(), profiles.iter().copied()).0;
    state.prefix = prefix.to_vec();
    state.discovered = true;
    if main_team > 0 {
        state.anchor = Anchor {
            player: anchor_player,
            team: main_team,
        };
    }
    Some(state)
}

pub(super) fn assignment(
    state: Option<&Factions>,
    main: i32,
    team: i32,
    occupied: &mut [i32],
    label: bool,
) -> Vec<u8> {
    // Non-main lobby teams receive one enemy profile each in ascending order.
    // Reserve the main team even during loading when no one is seated there.
    let profile = if team == main {
        if label {
            return b"Main character team".to_vec();
        }
        state.map_or(&[][..], Factions::main)
    } else {
        occupied.sort_unstable();
        let index = occupied
            .chunk_by(|a, b| a == b)
            .map(|group| group[0])
            .filter(|&id| id != main)
            .position(|id| id == team);
        let Some(index) = index else {
            return if label {
                Vec::new()
            } else {
                [LOBBY, team.to_string().as_bytes()].concat()
            };
        };
        let profile = state.and_then(|s| s.enemies.get(index));
        if label {
            return match profile {
                None => b"Wildcard".to_vec(),
                Some(tags) if tags.len() > 48 => {
                    [b"NPC faction ".as_slice(), &tags[..45], b"..."].concat()
                }
                Some(tags) => [b"NPC faction ".as_slice(), tags].concat(),
            };
        }
        profile.map_or(&[][..], Vec::as_slice)
    };
    let prefix = state.map_or(LOBBY, |s| &s.prefix);
    let mut result = profile.to_vec();
    if !result.is_empty() {
        result.push(b',');
    }
    result.extend(prefix);
    result.extend(team.to_string().as_bytes());
    result
}

pub use tests::CHECKS;
mod tests {
    crate::diagnostics::suite!(
        "CampaignFactions",
        overlapping_profiles_keep_distinct_authored_enemy_groups,
        ascending_team_assignment_skips_the_main_team_and_deduplicates_seats,
        generated_prefix_cannot_overlap_an_authored_faction,
        an_opponent_or_bot_cannot_inherit_the_story_team_on_disconnect,
        a_known_empty_story_profile_survives_a_second_refresh,
        a_late_client_rebinds_its_scene_without_overwriting_host_profiles,
    );
    use super::*;
    #[cfg_attr(test, test)]
    fn overlapping_profiles_keep_distinct_authored_enemy_groups() {
        let authored: &[&[u8]] = &[b"a", b"a,b", b"b", b"c,b", b"c", b"b,c", b""];
        let (enemies, prefix) = discover(b"a", authored.iter().copied());
        assert_eq!(enemies, [b"b".to_vec(), b"b,c".to_vec(), b"c".to_vec()]);
        assert_eq!(prefix, LOBBY);
        assert_eq!(canonical(b" b, c,b,  "), b"b,c");
    }

    #[cfg_attr(test, test)]
    fn ascending_team_assignment_skips_the_main_team_and_deduplicates_seats() {
        let mut state = Factions::new(0, b"level");
        state.main = Some(b"a".to_vec());
        state.prefix = b"unique_".to_vec();
        state.enemies = vec![b"b".to_vec(), b"b,c".to_vec(), b"c".to_vec()];
        let mut occupied = [5, 1, 9, 2, 2, 7, 10];
        for (team, text) in [
            (1, "b,unique_1"),
            (2, "b,c,unique_2"),
            (5, "c,unique_5"),
            (7, "a,unique_7"),
            (9, "unique_9"),
            (10, "unique_10"),
        ] {
            assert_eq!(
                assignment(Some(&state), 7, team, &mut occupied, false),
                text.as_bytes()
            );
        }
        assert_eq!(
            assignment(Some(&state), 7, 7, &mut [], false),
            b"a,unique_7"
        );
        assert_eq!(
            assignment(Some(&state), 7, 9, &mut occupied, true),
            b"Wildcard"
        );
        assert_eq!(
            assignment(Some(&state), 7, 11, &mut occupied, false),
            b"__og_campaign_lobby_11"
        );
    }

    #[cfg_attr(test, test)]
    fn generated_prefix_cannot_overlap_an_authored_faction() {
        let authored: &[&[u8]] = &[
            b"a",
            b"a,__og_campaign_lobby_2",
            b"b,__og_campaign_lobby__3",
        ];
        let (_, prefix) = discover(b"a", authored.iter().copied());
        assert_eq!(prefix, b"__og_campaign_lobby___");
    }

    type Players = Vec<(u32, i32, bool)>;

    struct Seats<'a>(&'a Players, u32);
    impl Roster for Seats<'_> {
        fn story(&self) -> u32 {
            self.1
        }
        fn team(&self, id: u32, human: bool) -> Option<i32> {
            self.0
                .iter()
                .find(|&&(player, _, bot)| player == id && !(human && bot))
                .map(|s| s.1)
        }
    }
    fn roster(players: &Players, story: u32) -> Seats<'_> {
        Seats(players, story)
    }
    #[cfg_attr(test, test)]
    fn an_opponent_or_bot_cannot_inherit_the_story_team_on_disconnect() {
        let mut humans = vec![
            (100, 7, false),
            (1, 2, false),
            (256, 7, false),
            (4, 7, true),
        ];
        let mut anchor = Anchor::NONE;
        anchor.refresh(&roster(&humans, 100));
        humans.remove(0);
        anchor.refresh(&roster(&humans, 1));
        anchor.refresh(&roster(&humans, 4));
        assert_eq!(
            anchor,
            Anchor {
                player: 100,
                team: 7
            }
        );
        anchor.refresh(&roster(&humans, 256));
        assert_eq!(anchor.player, 256);
        humans[1].1 = 9;
        assert_eq!(anchor.resolve(&roster(&humans, 1)), 9);
        anchor.refresh(&roster(&humans, 256));
        humans.remove(1);
        assert_eq!(anchor.resolve(&roster(&humans, 1)), 9);
    }

    #[cfg_attr(test, test)]
    fn a_known_empty_story_profile_survives_a_second_refresh() {
        let players = vec![(1, 3, false)];
        let roster = roster(&players, 1);
        let scene = Scene {
            graph: 1,
            level: b"A",
            client: false,
            host: true,
            loaded: true,
        };
        let result = refresh(None, &scene, &roster, Some(b""));
        assert!(result.scan && !result.need_main);
        let mut state = result.replacement.unwrap();
        state.scan(b"override", std::iter::once(b"a,b".as_slice()));
        assert_eq!(state.main(), b"");
        assert_eq!(state.enemies, [b"a,b".to_vec()]);
        let next = refresh(Some(&mut state), &scene, &roster, None);
        assert!(!next.scan && next.replacement.is_none());
    }

    #[cfg_attr(test, test)]
    fn a_late_client_rebinds_its_scene_without_overwriting_host_profiles() {
        let actors: &[&[u8]] = &[b"b,a", b"d,c"];
        let inbound = |prefix: &[u8]| receive(0, b"A", b"a", actors, prefix, 7, 8);
        assert!(inbound(b"bad,prefix").is_none());
        assert!(inbound(b"").is_none());
        let mut state = inbound(b"host_").unwrap();
        let scene = Scene {
            graph: 1,
            level: b"A",
            client: true,
            host: false,
            loaded: true,
        };
        let players = vec![];
        let plan = refresh(
            Some(&mut state),
            &scene,
            &roster(&players, 0),
            Some(b"override"),
        );
        assert!(!plan.scan && plan.replacement.is_none());
        assert_eq!(state.graph, scene.graph);
        assert_eq!(state.main(), b"a");
        assert_eq!(state.enemies, [b"c,d".to_vec()]);
        assert_eq!(state.anchor, Anchor { team: 7, player: 8 });
        assert_eq!(player(current(Some(&state), b"other"), 77), 77);
    }

    #[test]
    fn changing_scenes_invalidates_assignments_even_with_the_same_name() {
        let players = vec![(7, 2, false), (2, 5, true)];
        let roster = roster(&players, 7);
        let mut old = receive(4, b"map", b"a", &[b"z"], b"host_", 2, 7).unwrap();
        assert!(old.attached(4));
        assert!(!old.attached(5));
        assert!(member(Some(&old), &roster, 2, false));
        assert!(!member(Some(&old), &roster, 2, true));
        let scene = Scene {
            graph: 5,
            level: b"map",
            client: false,
            host: true,
            loaded: true,
        };
        let plan = refresh(Some(&mut old), &scene, &roster, None);
        assert!(plan.scan && plan.need_main);
        let next = plan.replacement.unwrap();
        assert!(next.enemies.is_empty());
        assert!(!next.attached(5));
        assert_eq!(player(Some(&next), 0), 7);
    }
}
