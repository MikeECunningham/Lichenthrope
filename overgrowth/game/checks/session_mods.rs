// SPDX-License-Identifier: Apache-2.0
// Same providers and actions as session_mods_check.cpp. Print actual publications,
// hook arguments and snapshot documents, leaving comparison to the Python driver.
use jsoncpp::{Value, reader, writer};
use registry::{Engine, HANDOFF, NETWORK, Provider, Registry, Runtime, SAVE};

fn from(s: &str) -> Value {
    let mut v = Value::default();
    reader::decode(s.as_bytes(), &mut v, false).unwrap();
    v
}
fn string(bytes: &[u8]) -> &str {
    std::str::from_utf8(bytes).unwrap()
}
fn dump(data: &Value) -> String {
    String::from_utf8(writer::encode(data, false)).unwrap()
}

struct Fixture;
impl Engine for Fixture {
    fn snapshot(&mut self, r: Runtime, network: bool) -> Value {
        match r {
            Runtime::Progression => from(&format!(r#"{{"network":{network},"ms_left":273}}"#)),
            Runtime::Scaling => from(r#"{"difficulty":2}"#),
        }
    }
    fn apply(&mut self, r: Runtime, data: &Value, check: bool) -> bool {
        let label = match r {
            Runtime::Progression => "progression",
            Runtime::Scaling => "challenge",
        };
        print!("{label} {} {}", check as i32, dump(data));
        r == Runtime::Scaling || data.is_object()
    }
    fn reset(&mut self, r: Runtime) {
        println!(
            "{}",
            match r {
                Runtime::Progression => "new progression",
                Runtime::Scaling => "reset challenge",
            }
        );
    }
    fn resume(&mut self, id: &str) {
        println!("resume {id}");
    }
    fn send(&mut self, data: &[u8]) {
        print!("send {}", string(data));
    }
}

fn main() {
    let mut host = Fixture;
    let registry = Registry(
        [
            ("stats", "2", "1", "scaling"),
            ("og-online-progression", "1", "4", "progression"),
            ("private", "", "3", ""),
            ("ctf", "1", "2", "ctf"),
            ("waves", "7", "8", "survival"),
        ]
        .into_iter()
        .map(|(id, n, s, f)| Provider {
            id: id.into(),
            network: n.into(),
            save: s.into(),
            feature: f.into(),
            sends: !n.is_empty(),
            script: true,
        })
        .collect(),
    );
    for raw in [
        "{}",
        r#"{"q":1.1755,"i":-2}"#,
        r#"{"i":-2,"q":1.1755}"#,
        "[]",
        "null",
        "{",
    ] {
        let ok = registry.set(b"stats", raw.as_bytes(), true, false, &mut host);
        println!("set {} {}", ok as i32, string(&registry.get(b"stats")));
    }
    registry.set(b"private", br#"{"p":true}"#, true, false, &mut host);
    registry.publish(b"progression", &mut host);
    for scope in [SAVE, NETWORK, HANDOFF] {
        let doc = registry.snapshot(scope, true, false, &mut host);
        print!("snapshot {}", dump(&doc));
        let result = registry.validate(&doc, scope, false, &mut host);
        println!(
            "validate {} {}",
            result.is_ok() as i32,
            result.err().unwrap_or_default()
        );
        registry::clear();
        registry.restore(&doc, scope, &mut host);
        println!(
            "read {} {}",
            string(&registry.get(b"stats")),
            string(&registry.get(b"private"))
        );
    }
    let mut doc = registry.snapshot(NETWORK, true, false, &mut host);
    for test in 0..4 {
        let mut bad = doc.clone();
        match test {
            0 => *bad.member(b"stats").member(b"version") = Value::string(b"0"),
            1 => *bad.member(b"waves").member(b"runtime") = Value::boolean(false),
            2 => {
                bad.remove_key(b"ctf");
            }
            _ => *bad.member(b"missing") = Value::boolean(false),
        }
        print!("invalid ");
        let result = registry.validate(&bad, NETWORK, false, &mut host);
        println!(
            "{} {}",
            result.is_ok() as i32,
            result.err().unwrap_or_default()
        );
    }
    let mut tail = Value::object();
    *tail.member(b"stats") = doc.field(b"stats").clone();
    *tail.member(b"stats").member(b"data").member(b"value") = from("3");
    let applied = registry.update(&tail, &mut host);
    println!("{} {}", applied as i32, string(&registry.get(b"stats")));
    let mut card = from(r#"{"image_id":"456"}"#);
    *card.member(b"session_mods") = tail.clone();
    registry.restore(&tail, SAVE, &mut host);
    registry.restore_gameplay(&card, &mut host);
    *doc.member(b"og-online-progression")
        .member(b"runtime")
        .member(b"ms_left") = from("987");
    registry.shop(&mut doc, false, &mut host);
    print!("{}", dump(&doc));
    registry.shop(&mut doc, true, &mut host);
    print!("{}", dump(&doc));
}
