//! Online/campaign_factions from Overdone. Modified and translated to Rust.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

mod rules;
use super::checkpoint::Result;
use super::host_values::{output_bytes, with_string};
use crate::{Ptr, text, view};
pub use rules::CHECKS;
use rules::{Factions, Roster};

#[rustfmt::skip]
#[path = "bindings/campaign_factions.rs"]
mod ffi;

const ONLINE_ONLINE_SESSION: usize = 2736;
const ONLINE_SESSION_PLAYER_STATES: usize = 448;
const PAIR_SECOND: usize = 8;
const PLAYER_STATE_IS_BOT: usize = 21;
const PLAYER_STATE_TEAM: usize = 12;
const ONLINE_CAMPAIGN_FACTION_STATE: usize = 6536;
const ONLINE_LEVEL_NAME: usize = 2624;
const ONLINE_CAMPAIGN_MAIN_PLAYER_ID: usize = 6580;
const ONLINE_LOBBY_FORCE_TEAMS: usize = 6597;
const ONLINE_LOADING: usize = 4036;
const SCENE_GRAPH_MOVEMENT_OBJECTS: usize = 13336;
const MOVEMENT_OBJECT_IS_PLAYER: usize = 1488;
const OBJECT_CREATED_ON_THE_FLY: usize = 225;
const MOVEMENT_OBJECT_CONTROLLED: usize = 792;
const MOVEMENT_OBJECT: u32 = 21u32;
/// The owner lives inside Online. It is read only on the engine thread.
/// No references to the state or to player slots survive a lobby broadcast.
struct Session(Ptr);
impl Session {
    fn seats(&self) -> Option<Ptr> {
        unsafe {
            let s = self.0.add(ONLINE_ONLINE_SESSION).cast::<Ptr>().read();
            (!s.is_null()).then(|| s.add(ONLINE_SESSION_PLAYER_STATES))
        }
    }
    fn level(&self) -> &[u8] {
        unsafe { text::bytes(self.0.add(ONLINE_LEVEL_NAME)) }
    }
    fn forced(&self) -> bool {
        unsafe { self.0.add(ONLINE_LOBBY_FORCE_TEAMS).cast::<bool>().read() }
    }
    fn owner(&self) -> Ptr {
        unsafe { self.0.add(ONLINE_CAMPAIGN_FACTION_STATE) }
    }
    fn state(&self) -> *mut Factions {
        unsafe { view::borrow::first(self.owner()).cast() }
    }
    fn active(&self) -> Option<&Factions> {
        unsafe { rules::current(self.state().as_ref(), self.level()) }
    }
    fn install(&mut self, state: Factions) {
        unsafe { view::shared::store(self.owner(), state) }
    }
    fn assignment(&self, team: i32, label: bool) -> Vec<u8> {
        let state = self.active();
        if label
            && (!self.forced()
                || !state.is_some_and(|s| unsafe {
                    let engine = ffi::engine_instance();
                    ffi::engine_is_level_loaded(engine)
                        && s.attached(ffi::engine_get_scene_graph(engine).addr())
                }))
        {
            return Vec::new();
        }
        let mut teams = Vec::new();
        if let Some(players) = self.seats() {
            unsafe {
                view::hash::entries(players, |pair| {
                    teams.push(
                        pair.add(PAIR_SECOND + PLAYER_STATE_TEAM)
                            .cast::<i32>()
                            .read(),
                    );
                });
            }
        }
        // Assignment sorts and deduplicates teams before choosing a profile.
        rules::assignment(state, rules::team(state, self), team, &mut teams, label)
    }
}
impl Roster for Session {
    fn story(&self) -> u32 {
        unsafe {
            self.0
                .add(ONLINE_CAMPAIGN_MAIN_PLAYER_ID)
                .cast::<u32>()
                .read()
        }
    }
    fn team(&self, mut id: u32, humans_only: bool) -> Option<i32> {
        unsafe {
            let players = self.seats()?;
            let entry = view::hash::Key::Unsigned
                .pair(players, (&raw mut id).cast())?
                .add(PAIR_SECOND);
            if humans_only && entry.add(PLAYER_STATE_IS_BOT).cast::<bool>().read() {
                return None;
            }
            Some(entry.add(PLAYER_STATE_TEAM).cast::<i32>().read())
        }
    }
}

/// # Safety
/// Called on the engine thread between updates. The visitor can fail before a
/// replacement is installed. No process address enters the byte stream.
pub unsafe fn visit(
    scene: usize,
    reading: bool,
    visitor: impl FnOnce(&mut Option<(Factions, bool)>) -> Result<()>,
) -> Result<()> {
    unsafe {
        let mut session = Session(crate::services::online_instance());
        let mut value = if reading {
            None
        } else {
            session.state().as_ref().map(|v| (v.clone(), v.graph != 0))
        };
        visitor(&mut value)?;
        if reading {
            if let Some((mut state, attached)) = value {
                state.graph = if attached { scene } else { 0 };
                session.install(state);
            } else {
                view::shared::reset(session.owner())
            }
        }
        Ok(())
    }
}

unsafe fn scan(game: Ptr, graph: Ptr, need_main: bool) {
    unsafe {
        let objects = view::elements::<8>(graph.add(SCENE_GRAPH_MOVEMENT_OBJECTS));
        let actors = objects.read_slice::<Ptr>();
        with_string(b"Teams", |teams| {
            let mut main_tags = Vec::new();
            if need_main {
                let avatar = ffi::scene_graph_get_object_from_id(
                    graph,
                    ffi::online_campaign_main_avatar_id(game),
                );
                let main = if !avatar.is_null()
                    && ffi::object_get_type(avatar) as u32 == MOVEMENT_OBJECT
                {
                    avatar
                } else {
                    let Some(&original) = actors.iter().find(|&&actor| {
                        actor.add(MOVEMENT_OBJECT_IS_PLAYER).cast::<bool>().read()
                            && !actor.add(OBJECT_CREATED_ON_THE_FLY).cast::<bool>().read()
                    }) else {
                        return;
                    };
                    original
                };
                let params = ffi::object_get_script_params(main);
                if ffi::script_params_has_param(params, teams) {
                    main_tags.extend_from_slice(text::bytes(ffi::script_params_get_string_val(
                        params, teams,
                    )));
                }
            }
            let profiles = with_string(b"Campaign Scaling Source", |scaling| {
                let mut profiles = Vec::new();
                for &actor in actors {
                    if actor.add(MOVEMENT_OBJECT_IS_PLAYER).cast::<bool>().read()
                        || actor.add(MOVEMENT_OBJECT_CONTROLLED).cast::<bool>().read()
                        || actor.add(OBJECT_CREATED_ON_THE_FLY).cast::<bool>().read()
                        || ffi::online_is_player_character(game, ffi::object_get_id(actor))
                    {
                        continue;
                    }
                    let params = ffi::object_get_script_params(actor);
                    if !ffi::script_params_has_param(params, scaling)
                        && ffi::script_params_has_param(params, teams)
                    {
                        profiles.push(
                            text::bytes(ffi::script_params_get_string_val(params, teams)).to_vec(),
                        );
                    }
                }
                profiles
            });
            if let Some(state) = Session(game).state().as_mut() {
                state.scan(&main_tags, profiles.iter().map(Vec::as_slice));
                ffi::online_broadcast_lobby(game);
            }
        });
    }
}
pub(crate) unsafe extern "C" fn online_campaign_main_lobby_team(this: Ptr) -> i32 {
    let session = Session(this);
    rules::team(session.active(), &session)
}

pub(crate) unsafe extern "C" fn online_campaign_faction_anchor_player(this: Ptr) -> u32 {
    let session = Session(this);
    rules::player(session.active(), session.story())
}

pub(crate) unsafe extern "C" fn online_campaign_player_on_main_team(
    this: Ptr,
    player: u32,
) -> bool {
    let session = Session(this);
    rules::member(session.active(), &session, player, session.forced())
}

pub(crate) unsafe extern "C" fn online_reset_campaign_factions(this: Ptr) {
    unsafe { view::shared::reset(Session(this).owner()) }
}

pub(crate) unsafe extern "C" fn online_refresh_campaign_factions(
    this: Ptr,
    tags: Ptr,
    known: bool,
) {
    unsafe {
        let mut session = Session(this);
        if session.seats().is_none() {
            return;
        }
        let engine = ffi::engine_instance();
        let graph = ffi::engine_get_scene_graph(engine);
        let scene = rules::Scene {
            graph: graph.addr(),
            level: session.level(),
            client: ffi::online_is_client(this),
            host: ffi::online_is_hosting(this),
            loaded: !this.add(ONLINE_LOADING).cast::<bool>().read()
                && ffi::engine_is_level_loaded(engine),
        };
        let plan = rules::refresh(
            session.state().as_mut(),
            &scene,
            &session,
            known.then(|| text::bytes(tags)),
        );
        if let Some(new) = plan.replacement {
            session.install(new)
        }
        if plan.scan && ffi::online_coop_campaign(this) {
            scan(this, graph, plan.need_main)
        }
    }
}

pub(crate) unsafe extern "C" fn online_campaign_team_tags(
    output: Ptr,
    this: Ptr,
    team: i32,
) -> Ptr {
    unsafe { output_bytes(output, &Session(this).assignment(team, false)) }
}

pub(crate) unsafe extern "C" fn online_campaign_team_affiliation(
    output: Ptr,
    this: Ptr,
    team: i32,
) -> Ptr {
    unsafe { output_bytes(output, &Session(this).assignment(team, true)) }
}

pub(crate) unsafe extern "C" fn online_campaign_faction_main_tags(output: Ptr, this: Ptr) -> Ptr {
    unsafe { output_bytes(output, Session(this).active().map_or(&[], Factions::main)) }
}

pub(crate) unsafe extern "C" fn online_campaign_enemy_faction_profiles(
    output: Ptr,
    this: Ptr,
) -> Ptr {
    unsafe {
        let session = Session(this);
        let profiles = session.active().map_or(&[][..], |s| s.enemies.as_slice());
        view::vector::collect::<32, _>(output, profiles, |dst, bytes| {
            output_bytes(dst, bytes);
        });
        output
    }
}

pub(crate) unsafe extern "C" fn online_campaign_faction_prefix(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        output_bytes(
            output,
            Session(this).active().map_or(rules::LOBBY, |s| &s.prefix),
        )
    }
}

pub(crate) unsafe extern "C" fn online_receive_campaign_factions(
    this: Ptr,
    level: Ptr,
    main_tags: Ptr,
    profiles: Ptr,
    prefix: Ptr,
    main_team: i32,
    anchor_player: u32,
) {
    unsafe {
        if !ffi::online_is_client(this) {
            return;
        }
        let items = view::elements::<32>(profiles);
        if items.len() > 256 {
            return;
        }
        let actors: Vec<_> = (0..items.len())
            .map(|i| text::bytes(items.get(i)))
            .collect();
        let graph = ffi::engine_get_scene_graph(ffi::engine_instance());
        if let Some(state) = rules::receive(
            graph.addr(),
            text::bytes(level),
            text::bytes(main_tags),
            &actors,
            text::bytes(prefix),
            main_team,
            anchor_player,
        ) {
            Session(this).install(state);
        }
    }
}
