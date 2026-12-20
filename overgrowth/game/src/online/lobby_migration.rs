// SPDX-License-Identifier: Apache-2.0
//! The transport owns live addresses and connections. Only owned values
//! cross into the handoff protocol. The final send uses the existing
//! LobbyControl wire encoding, including the nested lobby snapshot.
mod protocol;
use crate::{
    Ptr, Storage,
    online::{
        host_values::{output_bytes, with_string},
        online::{
            ONLINE_LOBBY_MIGRATION_TRANSPORT_LOST, ONLINE_NET, ONLINE_ONLINE_SESSION,
            ONLINE_SESSION_PLAYER_STATES, PEER_CONN_ID, PEER_PEER_ID, PLAYER_STATE_PEER_ID,
            PLAYER_STATE_PLAYER_ID,
        },
        session_mods,
    },
    text as strings, view,
};
use protocol::{Effect, Event, SERVER, dispatch, flag, id, peer, text};
use serde_json::Value as J;
use serde_json::json;
use std::sync::atomic::{AtomicBool, Ordering};
#[rustfmt::skip]
#[path = "bindings/lobby_migration.rs"]
mod ffi;

unsafe fn request(game: Ptr, event: Event, input: &J) -> bool {
    let now = crate::wall::now().seconds();
    dispatch(event, now, input, |kind, args| unsafe {
        execute(game, kind, args)
    })
}

unsafe fn returned(get: unsafe extern "C" fn(Ptr, Ptr) -> Ptr, owner: Ptr) -> Vec<u8> {
    unsafe {
        let buffer = std::pin::pin!(Storage::<32>::new(Some(strings::destroy)));
        let value = buffer.create(|dst| {
            get(dst, owner);
        });
        strings::bytes(value).to_vec()
    }
}

unsafe fn address(net: Ptr, connection: u8) -> J {
    unsafe {
        let mut steam = 0u64;
        with_string(b"", |ip| {
            let ok = ffi::transport_remote_address(net, connection, ip, (&raw mut steam).cast());
            json!({"ok":ok, "ip":String::from_utf8_lossy(strings::bytes(ip)), "steam":steam})
        })
    }
}

fn key_text(key: &[u8; 32]) -> String {
    String::from_utf8(encoded_ticket(key).into()).expect("hex digits are ASCII")
}

unsafe fn discover(game: Ptr, net: Ptr, a: &J) -> J {
    unsafe {
        let (Some(mut target), Some(actor)) = (id(&a["target"]), id(&a["actor"])) else {
            return J::Null;
        };
        let session = game.add(ONLINE_ONLINE_SESSION).cast::<Ptr>().read();
        if session.is_null()
            || !ffi::online_is_hosting(game)
            || !ffi::online_can_promote_lobby_host(game, target, actor)
        {
            return J::Null;
        }
        let Some(entry) = view::hash::Key::Unsigned.pair(
            session.add(ONLINE_SESSION_PLAYER_STATES),
            (&raw mut target).cast(),
        ) else {
            return J::Null;
        };
        // Value in the aligned pair<PlayerID, PlayerState>.
        let candidate = entry.add(8 + PLAYER_STATE_PEER_ID).read();
        let mut result = json!({"allowed":true, "candidate":candidate});
        let players = {
            let copy = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
            let peers = copy.create(|dst| {
                ffi::online_get_peers(dst, game);
            });
            let seats = view::elements::<152>(peers);
            let mut players = vec![SERVER];
            for n in 0..seats.len() {
                let p = seats.get(n);
                let peer = p.add(PEER_PEER_ID).read();
                if peer == candidate {
                    let addr = address(net, p.add(PEER_CONN_ID).read());
                    for key in ["ok", "ip", "steam"] {
                        result[key] = addr[key].clone();
                    }
                }
                players.push(peer);
            }
            players
        };
        if !flag(&result["ok"]) {
            return result;
        }
        let Ok(keys) =
            std::fs::File::open("/dev/urandom").and_then(|source| tickets(source, players.len()))
        else {
            result["ok"] = J::Bool(false);
            return result;
        };
        let bytes = returned(ffi::online_export_lobby_for_migration, game);
        let Ok(snapshot) = serde_json::from_slice::<J>(&bytes) else {
            result["ok"] = J::Bool(false);
            return result;
        };
        result["snapshot"] = snapshot;
        result["secret"] = J::String(key_text(&keys[0]));
        result["tokens"] = J::Array(
            players
                .iter()
                .zip(&keys[1..])
                .map(|(player, key)| json!({"peer":player, "token":key_text(key)}))
                .collect(),
        );
        result
    }
}

// The current host advertises a numeric peer address. Migration switches
// the port while retaining IPv6 scope and normalizing IPv4-mapped peers.
fn destination(host: &str, port: u16) -> Option<String> {
    use std::net::{IpAddr, SocketAddr};
    let mut addr = host.parse::<SocketAddr>().ok().or_else(|| {
        let ip = host
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .unwrap_or(host);
        Some(SocketAddr::new(ip.parse::<IpAddr>().ok()?, port))
    })?;
    addr.set_port(port);
    if let IpAddr::V4(ip) = addr.ip().to_canonical() {
        addr = (ip, port).into();
    }
    (!addr.ip().is_unspecified() && port != 0).then(|| addr.to_string())
}

#[test]
fn migration_replaces_only_the_service_port() {
    assert_eq!(
        destination("127.0.0.1:81", 9).as_deref(),
        Some("127.0.0.1:9")
    );
    assert_eq!(
        destination("[::ffff:127.0.0.1]:44", 9).as_deref(),
        Some("127.0.0.1:9")
    );
    assert_eq!(destination("::1", 9).as_deref(), Some("[::1]:9"));
    assert_eq!(
        destination("[fe80::1%7]:123", 9).as_deref(),
        Some("[fe80::1%7]:9")
    );
    assert_eq!(destination("not an address", 9), None);
    assert_eq!(destination("[::]", 9), None);
}

unsafe fn connection(game: Ptr, peer: u8) -> Option<u8> {
    unsafe {
        let p = ffi::online_get_peer_from_id(game, peer);
        (!p.is_null()).then(|| p.add(PEER_CONN_ID).read())
    }
}

unsafe fn execute(game: Ptr, effect: Effect, a: &J) -> J {
    unsafe {
        let net = game.add(ONLINE_NET);
        let string = |key: &str| text(&a[key]).as_bytes();
        let steam = || a["steam"].as_u64().unwrap_or_default();
        let port = || ffi::transport_default_port();
        match effect {
            Effect::Discover => return discover(game, net, a),
            Effect::RememberHost => {
                if let Some(host) = connection(game, 0) {
                    return address(net, host);
                }
            }
            Effect::Listen => {
                let compatible = session_mods::accept_handoff(&a["saved_mods"]);
                let ok = compatible
                    && with_string(string("secret"), |key| {
                        ffi::transport_begin_migration_listener(net, key)
                    });
                return json!({"compatible":compatible,"ok":ok,"port":port()});
            }
            Effect::Port => {
                let value = id(&a["port"])
                    .and_then(|v| u16::try_from(v).ok())
                    .unwrap_or_else(port);
                if let Some(address) = destination(text(&a["ip"]), value) {
                    return json!({"ip":address});
                }
            }
            Effect::Submit | Effect::Broadcast => {
                if matches!(effect, Effect::Broadcast) || ffi::online_is_client(game) {
                    with_string(a.to_string().as_bytes(), |msg| {
                        ffi::online_send(game, msg);
                    });
                }
            }
            Effect::Direct => {
                if let Some(recipient) = peer(&a["peer"]).and_then(|p| connection(game, p)) {
                    with_string(a["message"].to_string().as_bytes(), |msg| {
                        ffi::online_send_to(game, recipient, msg);
                    });
                }
            }
            Effect::Probe => {
                with_string(string("ip"), |ip| {
                    with_string(string("secret"), |key| {
                        ffi::transport_begin_migration_probe(net, ip, steam(), key);
                    });
                });
            }
            Effect::Reply => with_string(string("value"), |v| {
                ffi::transport_set_migration_reply(net, v);
            }),
            Effect::StopProbes => ffi::transport_stop_migration_probes(net),
            Effect::Restore => {
                let (Some(origin), Some(target)) = (peer(&a["origin"]), id(&a["target"])) else {
                    return J::Null;
                };
                if flag(&a["start"]) {
                    ffi::online_start_hosting_multiplayer(game);
                }
                let ok = with_string(a["snapshot"].to_string().as_bytes(), |value| {
                    ffi::online_restore_lobby_for_migration(game, value, origin, target)
                });
                return json!({"ok":ok});
            }
            Effect::Join => {
                let id = steam();
                if id != 0 {
                    ffi::online_connect_p2_p(game, id);
                } else {
                    with_string(string("ip"), |endpoint| {
                        ffi::online_connect_by_ip_address(game, endpoint);
                    });
                }
            }
            Effect::Stop => ffi::online_stop_multiplayer(game),
            Effect::Admit => {
                let (Some(new), Some(previous)) = (peer(&a["new"]), peer(&a["old"])) else {
                    return J::Null;
                };
                return json!({"ok":ffi::online_restore_migrated_peer(game,new,previous)});
            }
            Effect::Invite => {
                ffi::online_open_to_friends(game, false);
            }
        }
        J::Null
    }
}

unsafe fn update(game: Ptr) {
    let flags = protocol::flags();
    if flags == 0 {
        return;
    }
    unsafe {
        let mut args = json!({"hosting":ffi::online_is_hosting(game)});
        if flags & 4 != 0 {
            let bytes = returned(ffi::transport_migration_reply, game.add(ONLINE_NET));
            args["reply"] = J::String(String::from_utf8_lossy(&bytes).into_owned());
        }
        if flags & 8 != 0 {
            let client = ffi::online_is_client(game);
            let waiting = ffi::online_lobby_waiting(game);
            args["client"] = J::Bool(client);
            args["waiting"] = J::Bool(waiting);
            args["host"] = json!(ffi::online_lobby_host_player_id(game));
            args["active"] = J::Bool(ffi::online_is_active(game));
            args["stopping"] = J::Bool(ffi::online_is_awaiting_shutdown(game));
            if client && waiting {
                let locals = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
                let list = locals.create(|dst| {
                    ffi::online_get_local_player_states(dst, game);
                });
                let players = view::elements::<72>(list);
                args["local"] = J::Array(
                    (0..players.len())
                        .map(|i| {
                            J::from(
                                players
                                    .get(i)
                                    .add(PLAYER_STATE_PLAYER_ID)
                                    .cast::<u32>()
                                    .read(),
                            )
                        })
                        .collect(),
                );
            }
        }
        request(game, Event::Update, &args);
    }
}

// A handoff is outside the recorded game. Generate a listener key and a
// separate ticket for each peer, including the old host. Acquire the full
// set before publishing any of it. An entropy failure aborts the handoff.
fn tickets(source: impl std::io::Read, players: usize) -> std::io::Result<Vec<[u8; 32]>> {
    let mut source = source;
    let mut keys = vec![[0u8; 32]; players + 1];
    source.read_exact(keys.as_flattened_mut())?;
    Ok(keys)
}

fn encoded_ticket(key: &[u8; 32]) -> [u8; 64] {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut encoded = [0; 64];
    for (&b, pair) in key.iter().zip(encoded.as_chunks_mut::<2>().0) {
        pair[0] = HEX[usize::from(b >> 4)];
        pair[1] = HEX[usize::from(b & 15)];
    }
    encoded
}

pub(crate) unsafe extern "C" fn online_migration_join_token(output: Ptr, _this: Ptr) -> Ptr {
    let value = protocol::join_token();
    unsafe { output_bytes(output, value.as_bytes()) }
}

pub(crate) unsafe extern "C" fn online_migration_origin_peer(_this: Ptr) -> u32 {
    protocol::origin()
}

pub(crate) unsafe extern "C" fn online_lobby_migration_status(output: Ptr, _this: Ptr) -> Ptr {
    let value = protocol::status();
    unsafe { output_bytes(output, value.as_bytes()) }
}

pub(crate) unsafe extern "C" fn online_lobby_migration_busy(_this: Ptr) -> bool {
    protocol::busy()
}

pub(crate) unsafe extern "C" fn online_on_lobby_session_stopping(this: Ptr) {
    unsafe {
        let lost = AtomicBool::from_ptr(this.add(ONLINE_LOBBY_MIGRATION_TRANSPORT_LOST).cast())
            .swap(false, Ordering::SeqCst);
        request(this, Event::Stopping, &json!({"lost":lost}));
    }
}

pub(crate) unsafe extern "C" fn online_begin_lobby_host_migration(
    this: Ptr,
    target: u32,
    actor: u32,
) -> bool {
    unsafe {
        let allowed = ffi::online_is_hosting(this)
            && ffi::online_lobby_waiting(this)
            && ffi::online_can_promote_lobby_host(this, target, actor);
        request(
            this,
            Event::Begin,
            &json!({"target":target,"actor":actor,"allowed":allowed,"supported":true}),
        )
    }
}

pub(crate) unsafe extern "C" fn online_admit_migrating_peer(
    this: Ptr,
    peer: u8,
    token: Ptr,
    old: u8,
) -> bool {
    unsafe {
        let Ok(value) = std::str::from_utf8(strings::bytes(token)) else {
            return false;
        };
        request(
            this,
            Event::Admission,
            &json!({
                "hosting":ffi::online_is_hosting(this),"token":value,"new":peer,"old":old
            }),
        )
    }
}

pub(crate) unsafe extern "C" fn online_handle_lobby_migration_control(
    this: Ptr,
    from: u8,
    payload: Ptr,
) -> bool {
    unsafe {
        let bytes = strings::bytes(payload);
        if !bytes.windows(b"handoff_".len()).any(|x| x == b"handoff_") {
            return false;
        }
        let Ok(message) = serde_json::from_slice::<J>(bytes) else {
            return false;
        };
        let input = json!({
            "message": message, "from":from,"origin":ffi::online_local_peer_id(this),
            "client":ffi::online_is_client(this), "hosting":ffi::online_is_hosting(this),
            "waiting":ffi::online_lobby_waiting(this), "supported":true
        });
        request(this, Event::Control, &input)
    }
}

pub(crate) unsafe extern "C" fn online_update_lobby_host_migration(this: Ptr) {
    unsafe { update(this) }
}

#[cfg(test)]
mod ticket_tests {
    use super::*;

    #[test]
    fn listener_and_seats_require_separate_complete_keys() {
        let source = (0..96u8).collect::<Vec<_>>();
        assert!(tickets(&source[..95], 2).is_err());
        let got = tickets(&source[..], 2).unwrap();
        assert_eq!(got.len(), 3);
        for (i, key) in got.iter().enumerate() {
            let text: String = source[32 * i..32 * i + 32]
                .iter()
                .map(|n| format!("{n:02x}"))
                .collect();
            assert_eq!(encoded_ticket(key).as_slice(), text.as_bytes());
        }
    }
}
