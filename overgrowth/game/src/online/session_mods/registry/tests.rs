// SPDX-License-Identifier: Apache-2.0
use super::*;

// These tests simulate different games using the process's active session.
static SESSION: Mutex<()> = Mutex::new(());
fn fresh() -> MutexGuard<'static, ()> {
    let guard = SESSION.lock().unwrap_or_else(|p| p.into_inner());
    clear();
    guard
}
fn provider(id: &str, feature: &str, network: &str, save: &str) -> Provider {
    Provider {
        id: id.into(),
        feature: feature.into(),
        network: network.into(),
        save: save.into(),
        sends: !network.is_empty(),
        script: !network.is_empty() || !save.is_empty(),
    }
}
fn row(doc: &mut Value, id: &str, version: &str) {
    let section = doc.member(id.as_bytes());
    *section.member(b"version") = Value::string(version.as_bytes());
    *section.member(b"data") = Value::object();
}
#[derive(Default)]
struct Host {
    events: Vec<String>,
    reject: Option<Runtime>,
}
impl Engine for Host {
    fn snapshot(&mut self, _: Runtime, _: bool) -> Value {
        Value::object()
    }
    fn apply(&mut self, feature: Runtime, _: &Value, check: bool) -> bool {
        self.events.push(format!("{feature:?} {check}"));
        Some(feature) != self.reject
    }
    fn reset(&mut self, feature: Runtime) {
        self.events.push(format!("reset {feature:?}"))
    }
    fn resume(&mut self, run: &str) {
        self.events.push(run.into());
    }
    fn send(&mut self, bytes: &[u8]) {
        // Nested access must not deadlock in a publication callback.
        {
            let state = scripts();
            let delta = parse(bytes).unwrap();
            let (name, section) = delta.field(b"session_mods").entries().next().unwrap();
            let id = std::str::from_utf8(name).unwrap();
            assert_eq!(state.get(id), writer::encode(section.field(b"data"), false));
            for (field, key) in [
                (b"modifiers".as_slice(), modifiers::key(id)),
                (b"wallets", wallets::key(id)),
            ] {
                if let Some(row) = section.lookup(field) {
                    assert_eq!(state.get(&key), writer::encode(row, false));
                } else {
                    assert_eq!(state.get(&key), EMPTY);
                }
            }
        }
        self.events.push(String::from_utf8(bytes.into()).unwrap());
    }
}
#[test]
fn fingerprint_measures_observable_publications_only() {
    let _session = fresh();
    let fields = || {
        let mut fields = vec![];
        visit_publications(|v| fields.push(v.to_vec()));
        fields
    };
    assert!(fields().is_empty());
    scripts().write("idle", EMPTY.into());
    assert!(fields().is_empty());
    let data = b"{\"wave\":2}\n";
    scripts().write("survival", data.into());
    assert_eq!(fields(), [b"survival".to_vec(), data.to_vec()]);
    {
        let _export = Export::begin();
        scripts().write("survival", EMPTY.into());
        assert!(fields().is_empty());
    }
    assert_eq!(fields(), [b"survival".to_vec(), data.to_vec()]);
}
#[test]
fn handoff_carries_only_save_exclusive_data() {
    let mods = Registry(vec![
        provider("net", "", "v2", "v1"),
        provider("private", "", "", "a"),
    ]);
    assert_eq!(mods.0[0].version(NETWORK), Some("v2"));
    assert_eq!(mods.0[0].version(SAVE), Some("v1"));
    assert_eq!(mods.0[0].version(HANDOFF), None);
    let mut h = Host::default();
    let mut doc = Value::object();
    row(&mut doc, "private", "a");
    assert!(mods.validate(&doc, HANDOFF, false, &mut h).is_ok());
    row(&mut doc, "net", "v1");
    assert_eq!(
        mods.validate(&doc, HANDOFF, false, &mut h).unwrap_err(),
        "Enable the required mod net to load this session."
    );
}
#[test]
fn mode_filter_does_not_alter_network_version() {
    let s = provider("s", "survival", "a", "a");
    let c = provider("c", "ctf", "b", "b");
    assert!(!s.enabled(SAVE, false, true));
    assert!(!c.enabled(SAVE, true, false));
    assert!(s.enabled(NETWORK, false, true));
    assert!(c.enabled(NETWORK, true, false));
}
#[test]
fn network_snapshot_is_exhaustive_and_delta_has_one_entry() {
    let _session = fresh();
    let mods = Registry(vec![
        provider("a", "", "1", "1"),
        provider("b", "", "2", "2"),
    ]);
    let mut h = Host::default();
    let mut doc = Value::object();
    assert!(mods.validate(&doc, NETWORK, true, &mut h).is_err());
    row(&mut doc, "a", "1");
    assert_eq!(
        mods.validate(&doc, NETWORK, false, &mut h).unwrap_err(),
        "The host is missing mod b."
    );
    assert!(mods.validate(&doc, NETWORK, true, &mut h).is_ok());
    row(&mut doc, "b", "2");
    assert!(mods.validate(&doc, NETWORK, false, &mut h).is_ok());
    assert!(mods.validate(&doc, NETWORK, true, &mut h).is_err());
    assert!(h.events.is_empty());
}
#[test]
fn invalid_runtime_leaves_script_state_unmodified() {
    let _session = fresh();
    let mods = Registry(vec![
        provider("a", "progression", "2", "1"),
        provider("broken", "scaling", "1", "1"),
    ]);
    let mut h = Host {
        reject: Some(Runtime::Scaling),
        ..Host::default()
    };
    let mut doc = Value::object();
    row(&mut doc, "broken", "1");
    row(&mut doc, "a", "2");
    assert_eq!(
        mods.validate(&doc, NETWORK, false, &mut h).unwrap_err(),
        "Invalid session data for mod broken."
    );
    assert_eq!(h.events, ["Progression true", "Scaling true"]);
    doc.remove_key(b"a");
    assert!(!mods.update(&doc, &mut h));
    assert!(scripts().0.is_empty());
}
#[test]
fn script_only_contract_rejects_runtime_wrong_version_and_non_objects() {
    let mods = Registry(vec![provider("script", "", "1", "2")]);
    let mut doc = Value::object();
    let mut h = Host::default();
    row(&mut doc, "script", "1");
    *doc.member(b"script").member(b"runtime") = Value::boolean(true);
    assert_eq!(
        mods.validate(&doc, NETWORK, false, &mut h).unwrap_err(),
        "Invalid session data for mod script."
    );
    assert_eq!(
        mods.validate(&doc, SAVE, false, &mut h).unwrap_err(),
        "Incompatible save version for mod script."
    );
    doc.member(b"script").remove_key(b"runtime");
    row(&mut doc, "script", "2");
    for data in [Value::default(), Value::array(), Value::boolean(false)] {
        *doc.member(b"script").member(b"data") = data;
        assert!(mods.validate(&doc, SAVE, false, &mut h).is_err());
    }
}
#[test]
fn quotas_cover_newline_exempt_empty_and_count_existing_delta_data() {
    let _session = fresh();
    let data = format!("{{\"v\":\"{}\"}}\n", "x".repeat(MAX_BYTES - 9));
    assert_eq!(data.len(), MAX_BYTES);
    let bytes = data.as_bytes();
    for id in ["one", "two", "three", "four"] {
        assert_eq!(scripts().write(id, bytes.into()), Change::Published);
        assert_eq!(scripts().write(id, bytes.into()), Change::Unchanged);
    }
    assert_eq!(scripts().write("five", EMPTY.into()), Change::Published);
    assert_eq!(
        scripts().write("five", b"{\"x\":1}\n".into()),
        Change::Rejected
    );
    assert_eq!(scripts().get("five"), EMPTY);
    let mods = Registry(vec![provider("five", "", "1", "1")]);
    let mut delta = Value::object();
    row(&mut delta, "five", "1");
    *delta.member(b"five").member(b"data") = parse(bytes).unwrap();
    let mut host = Host::default();
    assert!(!mods.update(&delta, &mut host));
    assert_eq!(scripts().get("five"), EMPTY);
    assert_eq!(scripts().write("one", EMPTY.into()), Change::Published);
    assert!(mods.update(&delta, &mut host));
    assert_eq!(scripts().get("five"), bytes);
    let mut oversized = data.clone();
    oversized.insert(2, 'x');
    assert_eq!(
        scripts().write("five", oversized.into_bytes()),
        Change::Rejected
    );
    assert_eq!(scripts().get("five"), bytes);
    let mods = Registry(
        (0..5)
            .map(|i| provider(&i.to_string(), "", "1", "1"))
            .collect(),
    );
    let mut doc = Value::object();
    for id in 0..5 {
        *doc.member(id.to_string().as_bytes()) = delta.field(b"five").clone();
    }
    assert_eq!(
        mods.validate(&doc, SAVE, false, &mut host).unwrap_err(),
        "Invalid session data for mod 4."
    );
}
#[test]
fn restore_resets_missing_providers_and_does_not_rewind_script_hooks() {
    let _session = fresh();
    let mods = Registry(vec![
        provider("game", "scaling", "1", "2"),
        provider(PROGRESSION, "progression", "1", "a"),
    ]);
    let mut h = Host::default();
    let mut save = Value::object();
    *save.member(b"image_id") = Value::string(b"87");
    row(save.member(b"session_mods"), "game", "2");
    mods.restore(save.field(b"session_mods"), SAVE, &mut h);
    assert_eq!(h.events, ["reset Progression", "Scaling false"]);
    h.events.clear();
    let edit = br#"{"tag":2}"#;
    assert!(!mods.set(b"game", edit, false, false, &mut h));
    assert!(mods.set(b"game", edit, false, true, &mut h));
    mods.restore_gameplay(&save, &mut h);
    assert_eq!(mods.get(b"game"), edit);
    assert_eq!(h.events, ["save-87", "Scaling false"]);
}
#[test]
fn publication_reentrancy_and_checkpoint_failure_are_atomic() {
    let _session = fresh();
    let mods = Registry(vec![provider("a", "", "1", "1")]);
    let mut h = Host::default();
    let data = br#"{"x":3}"#;
    assert!(mods.set(b"a", data, true, false, &mut h));
    assert!(mods.set(b"a", data, true, false, &mut h));
    assert_eq!(h.events.len(), 1);
    assert!(
        checkpoint(true, |rows| {
            rows.insert("a".into(), b"[]\n".into());
            Ok(())
        })
        .is_err()
    );
    assert_eq!(mods.get(b"a"), data);
    assert!(
        checkpoint(true, |rows| {
            rows.clear();
            Err("read error")
        })
        .is_err()
    );
    assert_eq!(mods.get(b"a"), data);
    let mut snapshot = BTreeMap::new();
    checkpoint(false, |data| {
        snapshot.clone_from(data);
        Ok(())
    })
    .unwrap();
    clear();
    checkpoint(true, |data| {
        *data = snapshot;
        Ok(())
    })
    .unwrap();
    assert_eq!(mods.get(b"a"), br#"{"x":3}"#);
}

#[test]
fn modifiers_sum_before_clamping_and_rebuild_after_rewind() {
    let _session = fresh();
    let mods = Registry(vec![
        provider("a", "", "1", "1"),
        provider("b", "", "1", "1"),
        provider("private", "", "", "1"),
    ]);
    let mut h = Host::default();
    let host = (true, false);
    let key = b"speed";
    let rank = |slot| {
        let mut base = [0; 10];
        base[3] = 3;
        let modified = modifiers::apply(slot, &mut base);
        (modified, base[3])
    };
    for (slot, name, n) in [
        (4, b"unknown".as_slice(), 1),
        (u32::MAX, key, 3),
        (4, key, -51),
    ] {
        assert!(!mods.set_modifier(b"a", slot, name, n, host, &mut h));
    }
    assert!(!mods.set_modifier(b"private", 4, key, 1, host, &mut h));
    assert!(!mods.set_modifier(b"a", 4, key, 1, (false, false), &mut h));
    assert!(mods.set_modifier(b"a", 4, key, -15, host, &mut h));
    assert_eq!(rank(4), (true, 0));
    assert!(mods.set_modifier(b"b", 4, key, 16, host, &mut h));
    assert!(mods.set_modifier(b"b", 4, key, 16, host, &mut h));
    assert_eq!(h.events.len(), 2);
    assert_eq!(rank(4), (true, 4));
    assert_eq!(rank(5), (false, 3));
    let mut point = BTreeMap::new();
    checkpoint(false, |rows| {
        point = rows.clone();
        Ok(())
    })
    .unwrap();
    assert!(mods.set_modifier(b"a", 4, key, 50, host, &mut h));
    assert_eq!(rank(4), (true, 50));
    assert!(mods.set_modifier(b"a", 4, key, 0, host, &mut h));
    assert_eq!(rank(4), (true, 19));
    assert!(mods.set_modifier(b"b", 4, key, 0, host, &mut h));
    assert_eq!(rank(4), (false, 3));
    checkpoint(true, |rows| {
        *rows = point;
        Ok(())
    })
    .unwrap();
    assert_eq!(rank(4), (true, 4));
    assert_eq!(modifiers::adjustment(b"a", 4, key), -15);
    assert!(
        checkpoint(true, |rows| {
            rows.insert(modifiers::key("a"), b"{\"03\":{\"speed\":3}}\n".to_vec());
            Ok(())
        })
        .is_err()
    );
    assert_eq!(rank(4), (true, 4));
    clear();
    assert_eq!(rank(4), (false, 3));
}

#[test]
fn a_wallet_alone_is_a_publication_and_old_deltas_clear_it() {
    let _session = fresh();
    let mods = Registry(vec![provider("a", "", "1", "1")]);
    let mut h = Host::default();
    let account = [b"a".as_slice(), b"coins", b"team:2"];
    let empty = mods.snapshot(NETWORK, true, false, &mut h);
    assert!(mods.transact(account, Action::Credit(7., false), true, false, &mut h));
    assert!(mods.transact(account, Action::Commit, true, false, &mut h));
    assert_eq!(h.events.len(), 1);
    let delta = parse(h.events[0].as_bytes()).unwrap();
    assert_eq!(mods.get(b"a"), b"{}");
    assert!(mods.update(&empty, &mut h));
    assert_eq!(mods.balance(account, false), 0.);
    assert!(mods.update(delta.field(b"session_mods"), &mut h));
    assert_eq!(mods.balance(account, false), 7.);
}
#[test]
fn currencies_follow_their_mod_through_replication_save_and_rewind() {
    let _session = fresh();
    let mods = Registry(vec![
        provider("a", "", "1", "1"),
        provider("b", "", "", "2"),
    ]);
    let mut h = Host::default();
    let gold = [b"a".as_slice(), b"gold", b"player:1"];
    let other = [b"b".as_slice(), b"gold", b"player:1"];
    let team = [b"a".as_slice(), b"gold", b"team:1"];
    let silver = [b"a".as_slice(), b"silver", b"player:1"];
    assert!(mods.set(b"a", br#"{"wave":3}"#, true, false, &mut h));
    assert_eq!(mods.balance(gold, false), 0.);
    assert!(!mods.transact(gold, Action::Credit(6., false), false, false, &mut h));
    assert!(!mods.transact(gold, Action::Credit(-1., true), true, false, &mut h));
    assert!(!mods.transact(gold, Action::Credit(f64::NAN, true), true, false, &mut h));
    assert!(mods.transact(gold, Action::Credit(6., true), true, false, &mut h));
    assert!(!mods.transact(gold, Action::Spend(1.), true, false, &mut h));
    assert_eq!(h.events.len(), 2);
    assert_eq!(mods.balance(gold, true), 6.);
    assert_eq!(mods.balance(gold, false), 0.);
    for acct in [team, silver, other] {
        assert_eq!(mods.balance(acct, true), 0.);
    }
    let delta = parse(h.events[1].as_bytes()).unwrap();
    assert!(mods.transact(gold, Action::Commit, true, false, &mut h));
    assert!(mods.transact(gold, Action::Spend(2.5), true, false, &mut h));
    assert!(!mods.transact(gold, Action::Spend(4.), true, false, &mut h));
    assert!(mods.transact(other, Action::Credit(9., false), false, true, &mut h));
    assert!(mods.set(b"a", br#"{"wave":4}"#, true, false, &mut h));
    assert_eq!(mods.get(b"a"), br#"{"wave":4}"#);
    let saved = mods.snapshot(SAVE, true, false, &mut h);
    let handoff = mods.snapshot(HANDOFF, true, false, &mut h);
    let mut checkpoint_data = BTreeMap::new();
    checkpoint(false, |rows| {
        checkpoint_data = rows.clone();
        Ok(())
    })
    .unwrap();
    let mut values = Vec::new();
    visit_publications(|v| values.push(v.to_vec()));
    assert!(
        values
            .iter()
            .any(|v| v.starts_with(wallets::PREFIX.as_bytes()))
    );
    clear();
    assert!(mods.update(delta.field(b"session_mods"), &mut h));
    assert_eq!(mods.balance(gold, true), 6.);
    assert_eq!(mods.balance(other, false), 0.);
    mods.restore(&handoff, HANDOFF, &mut h);
    assert_eq!(mods.balance(other, false), 9.);
    mods.validate(&saved, SAVE, false, &mut h).unwrap();
    mods.restore(&saved, SAVE, &mut h);
    assert_eq!(mods.balance(gold, false), 3.5);
    assert!(mods.transact(gold, Action::Credit(2., true), true, false, &mut h));
    assert!(mods.transact(gold, Action::Lose(3., true), true, false, &mut h));
    assert_eq!(mods.balance(gold, false), 2.5);
    checkpoint(true, |rows| {
        *rows = checkpoint_data;
        Ok(())
    })
    .unwrap();
    assert_eq!(mods.balance(gold, false), 3.5);
    assert_eq!(mods.balance(other, false), 9.);
    assert!(
        checkpoint(true, |rows| {
            rows.insert(wallets::key("a"), b"{\"currency\":false}\n".to_vec());
            Ok(())
        })
        .is_err()
    );
    assert_eq!(mods.balance(gold, false), 3.5);
    let mut malformed = mods.snapshot(NETWORK, true, false, &mut h);
    *malformed
        .member(b"a")
        .member(b"wallets")
        .member(b"gold")
        .member(b"player:1")
        .member(b"held") = Value::integer(-1);
    assert!(!mods.update(&malformed, &mut h));
    assert_eq!(mods.balance(gold, false), 3.5);
    assert!(mods.set(b"a", br#"{"wallets":1}"#, true, false, &mut h));
    assert_eq!(mods.balance(gold, false), 3.5);
    let large = format!("{{\"pad\":\"{}\"}}", "x".repeat(MAX_BYTES - 20));
    assert!(!mods.set(b"a", large.as_bytes(), true, false, &mut h));
    assert_eq!(mods.get(b"a"), br#"{"wallets":1}"#);
    clear();
    assert_eq!(mods.balance(gold, false), 0.);
}
