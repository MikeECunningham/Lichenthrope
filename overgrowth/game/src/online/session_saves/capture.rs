//! Save from a completed world view. Only an owned, downsampled image goes
//! to the task pool. Script hooks, scene reads and publication are ordered on
//! the thread that owns the frame.
use super::*;
use std::{
    pin::pin,
    time::{SystemTime, UNIX_EPOCH},
};

fn local_date() -> Option<String> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).ok()?;
    let tm = lichenthrope_storage::local_time(now.as_secs().try_into().ok()?)?;
    Some(format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
        tm.tm_year + 1900,
        tm.tm_mon + 1,
        tm.tm_mday,
        tm.tm_hour,
        tm.tm_min,
        tm.tm_sec
    ))
}

/// Return the local host's view, or the full image for an unsplit frame.
unsafe fn host_view(net: Ptr, count: u32) -> (i32, i32) {
    // SAFETY: The host owns the active lobby. Local player rows are copied into a pinned
    // vector and consumed before it drops.
    unsafe {
        if count > 1 && ffi::online_is_hosting(net) {
            let locals = pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
            let states = locals.create(|dst| {
                ffi::online_get_local_player_states(dst, net);
            });
            for player in view::elements::<72>(states).iter() {
                let screen = player.add(PLAYER_STATE_SCREEN).cast::<i32>().read();
                let id = player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>().read();
                if (1..=count as i32).contains(&screen) && ffi::online_is_lobby_host(net, id) {
                    return (screen - 1, count as i32);
                }
            }
        }
        (0, 1)
    }
}

unsafe fn read_preview(net: Ptr, views: u32) -> Option<Vec<u8>> {
    // SAFETY: The renderer owns the graphics context until this step returns. The viewport
    // fits the window and the checked RGBA extent below.
    unsafe {
        let g = ffi::graphics_instance();
        let [w, h] = g.add(GRAPHICS_WINDOW_DIMS).cast::<[i32; 2]>().read();
        let (index, count) = host_view(net, views);
        let mut rect = crate::graphics::viewport::preview(index, count, w, h)?;
        let [_, _, width, height] = rect;
        let (width, height) = (width as usize, height as usize);
        let len = width.checked_mul(height)?.checked_mul(4)?;
        let mut pixels = Vec::<u8>::new();
        pixels.try_reserve_exact(len).ok()?;
        pixels.resize(len, 0);
        ffi::graphics_push_render_target(g);
        ffi::graphics_bind_window(g);
        // PixelRect is [x, y, width, height]. RGBA8 rows need no padding.
        ffi::graphics_read_pixels(g, rect.as_mut_ptr().cast(), 6408, 5121, pixels.as_mut_ptr());
        ffi::graphics_pop_render_target(g);
        archive::thumbnail(&pixels, width, height)
    }
}

unsafe fn multiple_slots(net: Ptr) -> bool {
    // SAFETY: The lobby constructs a private vector of 104-byte slot records and the local
    // guard destroys it after the length read.
    unsafe {
        let slots = pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
        let list = slots.create(|dst| {
            ffi::online_get_lobby_slots(dst, net);
        });
        view::elements::<104>(list).len() > 1
    }
}

unsafe fn campaign_titles(record: &mut Value, campaign: Ptr, map: &[u8]) {
    // SAFETY: The pinned campaign owns all 824-byte level rows and both kinds of title
    // occupy exactly 65 bytes. Copy each name before dropping its owner.
    unsafe {
        let metadata = pin!(Storage::<1168>::new(Some(ffi::drop_campaign)));
        let data = metadata.create(|dst| {
            ffi::mod_loading_get_campaign(dst, ffi::mod_loading_instance(), campaign);
        });
        *record.member(b"mode_name") =
            text::with_fixed::<65, _>(data.add(CAMPAIGN_TITLE), |name| {
                Value::string(if name.is_empty() {
                    text::bytes(campaign)
                } else {
                    name
                })
            });
        for entry in view::elements::<824>(data.add(CAMPAIGN_LEVELS)).iter() {
            let path = pin!(Storage::<32>::new(Some(text::destroy)));
            let level = path.create(|dst| {
                ffi::level_asset_path(dst, entry);
            });
            if text::bytes(level) == map {
                let title = text::with_fixed::<65, _>(entry.add(LEVEL_TITLE), |name| {
                    (!name.is_empty()).then(|| Value::string(name))
                });
                if let Some(title) = title {
                    *record.member(b"map_name") = title;
                    break;
                }
            }
        }
    }
}

unsafe fn mode_title(net: Ptr, hosting: bool) -> &'static [u8] {
    // SAFETY: The online mode remains live for these read-only predicates. Only static
    // labels leave the function.
    unsafe {
        let mode = text::bytes(ffi::online_lobby_mode(net));
        if hosting && ffi::online_is_ctf(net) {
            b"Capture the Flag"
        } else if ffi::online_is_competitive(net) {
            crate::online::pvp_settings::title(std::str::from_utf8(mode).unwrap_or_default())
                .unwrap_or("Standard")
                .as_bytes()
        } else if mode == b"wolfire_survivors" {
            b"Wolfire Survivors"
        } else if ffi::online_is_survival_mode(net) {
            b"Survival"
        } else if mode == b"freeplay" {
            b"Freeplay"
        } else if ffi::online_lobby_build(net) {
            b"Build"
        } else {
            b"Sandbox"
        }
    }
}

// Slot UIDs and reserved openings belong to the host. The simulation
// intentionally replaces them with public IDs. Keep private assignments in
// the local save card only, and exclude arrivals still catching up.
unsafe fn party_slots(simulated: &Value) -> Value {
    unsafe {
        crate::screening::with_party(|room| {
            let mut live = ffi::online_save_lobby_slots(room);
            let mut occupied = Vec::new();
            for slot in live.member(b"slots").elements_mut().into_iter().flatten() {
                let Some(row) = simulated
                    .field(b"slots")
                    .elements()
                    .into_iter()
                    .flatten()
                    .find(|r| r.field(b"id").uint() == slot.field(b"id").uint())
                else {
                    continue;
                };
                if row.field_bytes(b"kind") == b"player"
                    && let Some(id) = slot.field(b"uid").to_serde()
                {
                    occupied.push(id);
                }
                for key in [b"team".as_slice(), b"team_reserved"] {
                    if let Some(value) = row.lookup(key) {
                        *slot.member(key) = value.clone();
                    }
                }
            }
            *live.member(b"occupied") = Value::from_serde(&serde_json::Value::Array(occupied));
            live
        })
    }
}

// Competitive saves key the score table, objective holders, timers and
// pending wins by slot UID. Translate only those entries in the host's
// save. The shared timeline and the live HUD keep using public seat IDs.
fn party_score(score: Value, slots: &Value) -> Option<Value> {
    use serde_json::Value as Json;
    use std::collections::BTreeMap;
    fn translate(data: &mut Json, aliases: &BTreeMap<String, String>) -> Option<()> {
        match data {
            Json::Object(items) => {
                for (key, mut child) in std::mem::take(items) {
                    translate(&mut child, aliases)?;
                    let key = aliases.get(&key).cloned().unwrap_or(key);
                    if items.insert(key, child).is_some() {
                        return None;
                    }
                }
            }
            Json::Array(items) => {
                for child in items {
                    translate(child, aliases)?;
                }
            }
            Json::String(id) => {
                if let Some(saved) = aliases.get(id) {
                    id.clone_from(saved);
                }
            }
            _ => {}
        }
        Some(())
    }
    let mut aliases = BTreeMap::new();
    for row in slots.field(b"slots").elements()? {
        let id = row.field(b"id").uint()?;
        let uid = std::str::from_utf8(row.field_bytes(b"uid")).ok()?;
        aliases.insert(format!("link-{id}"), uid.to_string());
    }
    let mut data = score.to_serde()?;
    translate(&mut data, &aliases)?;
    Some(Value::from_serde(&data))
}

#[test]
fn party_save_keeps_pvp_references_with_their_private_slot() {
    use serde_json::json;
    let slots = Value::from_serde(&json!({"slots":[{"id":257,"uid":"lobby-a"}]}));
    let score = Value::from_serde(
        &json!({"players":{"link-257":[4,2]},"pending_winning_slot":"link-257","objectives":{"blades":[["link-257",0]]},"winner":"Blue"}),
    );
    assert_eq!(
        party_score(score, &slots).unwrap().to_serde().unwrap(),
        json!({"players":{"lobby-a":[4,2]},"pending_winning_slot":"lobby-a","objectives":{"blades":[["lobby-a",0]]},"winner":"Blue"})
    );
}

unsafe fn record(engine: Ptr, graph: Ptr, net: Ptr) -> Option<Value> {
    // SAFETY: This frame keeps the engine, graph and session alive. Take all scene and lobby
    // borrows after the script hook, then close the export before publishing.
    unsafe {
        let export = timeline::persistence::export();
        ffi::level_before_session_save(*graph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>());
        if REQUESTS.is_empty() || !ffi::session_saves_can_write() {
            return None;
        }

        let path = pin!(Storage::<32>::new(Some(text::destroy)));
        let map = text::bytes(path.create(|dst| {
            session_saves_anonymous_namespace_current_map(dst);
        }));
        let campaign = ffi::engine_get_current_campaign(engine);
        let name = pin!(Storage::<32>::new(Some(text::destroy)));
        let camp = name.create(|dst| {
            if campaign.is_null() {
                ffi::init_basic_string_4(dst, ffi::online_lobby_campaign(net));
            } else {
                ffi::scriptable_campaign_get_campaign_id(dst, campaign);
            }
        });
        let solo =
            ffi::online_single_player_run(net) && ffi::online_local_lobby_player_count(net) == 1;
        let hosting = ffi::online_is_hosting(net);
        let party = crate::screening::playing();
        let local = !party && ffi::online_is_local_only_session(net);
        let lobby = !solo
            && hosting
            && (!local
                || !text::bytes(ffi::online_lobby_map(net)).is_empty()
                || multiple_slots(net));
        let mode = if ffi::online_is_active(net) || solo {
            ffi::online_lobby_mode(net)
        } else {
            camp
        };
        let level = text::bytes(graph.add(SCENE_GRAPH_LEVEL_NAME));
        let title = if level.is_empty() {
            map.rsplit(|b| matches!(b, b'/' | b'\\'))
                .next()
                .unwrap_or(map)
        } else {
            level
        };

        let mut save = Value::object();
        *save.member(b"version") = Value::integer(2);
        *save.member(b"date") = Value::string(local_date().unwrap_or_default().as_bytes());
        *save.member(b"map") = Value::string(map);
        *save.member(b"layout") = Value::integer(ffi::online_lobby_layout(net) as i32);
        *save.member(b"campaign") = Value::string(text::bytes(camp));
        *save.member(b"single_player") = Value::boolean(solo);
        *save.member(b"mode") = Value::string(text::bytes(mode));
        *save.member(b"lobby") = Value::boolean(lobby);
        *save.member(b"local_only") = Value::boolean(local);
        *save.member(b"map_name") = Value::string(title);
        if text::bytes(camp).is_empty() {
            *save.member(b"mode_name") = Value::string(mode_title(net, hosting));
        } else {
            campaign_titles(&mut save, camp, map);
        }

        let mut rules = ffi::online_save_game_rules(net);
        if ffi::online_is_deathmatch(net) {
            *rules
                .member(b"mode_settings")
                .member(b"deathmatch")
                .member(b"og-online-deathmatch.ffa") =
                Value::integer(i32::from(ffi::online_is_free_for_all(net)));
        }
        *save.member(b"rules") = rules;
        if lobby || (solo && local) {
            let mut slots = ffi::online_save_lobby_slots(net);
            if party {
                slots = party_slots(&slots);
            } else if let Some(people) = Occupants::current(net) {
                people.remember(&mut slots);
            }
            *save.member(b"slots") = slots;
        }
        *save.member(b"session_mods") = ffi::session_mods_snapshot(SAVE);
        let mut world = world::capture(graph, net);
        drop(export);
        if hosting && ffi::online_is_competitive(net) {
            let score = ffi::match_score_save();
            *world.member(b"match_score") = if party {
                party_score(score, save.field(b"slots"))?
            } else {
                score
            };
        }
        *save.member(b"world") = world;
        Some(save)
    }
}

pub(crate) unsafe fn capture_frame(engine: Ptr, graph: Ptr, views: u32) {
    // SAFETY: The render schedule exclusively owns this frame. Only owned pixels move to a
    // Bevy worker. The engine and requests stay on the scene thread.
    unsafe {
        if REQUESTS.is_empty()
            || !ffi::session_saves_can_write()
            || engine.add(ENGINE_WAITING_FOR_INPUT).cast::<bool>().read()
            || timeline::persistence::defer()
        {
            return;
        }
        let net = ffi::online_instance();
        let Some(rgb) = read_preview(net, views) else {
            return;
        };
        // Encode once, overlapping the scene walk. Manual and automatic
        // requests for the same frame get the same bytes, with independent
        // transactional publication for each destination.
        let preview = crate::job::data_pool().spawn(async move {
            crate::images::raster::jpeg(&rgb, archive::WIDTH as u32, archive::HEIGHT as u32, 80)
        });
        let Some(save) = record(engine, graph, net) else {
            return;
        };
        let manifest = writer::encode(&save, false);
        let image = bevy_tasks::block_on(preview);
        for slot in REQUESTS.take() {
            let ok = image
                .as_ref()
                .zip(local_card(slot))
                .is_some_and(|(jpeg, card)| card.publish(&manifest, jpeg).is_ok());
            if !ok {
                text::assign_c(
                    cards::status(),
                    c_text(c"Could not write the save to disk."),
                );
            } else if slot != 0 {
                let message = format!("Saved slot {slot}.");
                text::assign_n(
                    cards::status(),
                    message.as_ptr().cast_mut(),
                    message.len() as u64,
                );
            }
        }
    }
}
