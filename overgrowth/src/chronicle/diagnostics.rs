//! Optional trace summaries. These read the finished measurements outside
//! the authoritative hash and never contribute bytes to a saved timeline.
use lichenthrope_game::{BodySample, Measurements};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Default)]
pub(super) enum Bodies {
    #[default]
    Summary,
    Hashes,
    Full,
}

impl Bodies {
    pub(super) fn requested() -> Self {
        match std::env::var_os("LICH_TRACE_BODIES") {
            None => Self::Summary,
            Some(v) if v == "hash" => Self::Hashes,
            Some(_) => Self::Full,
        }
    }
}

// The tick barrier publishes only offsets into the immutable gameplay
// witness. Fingerprinting and formatting happen on the trace worker.
pub(super) type Sections = Vec<(&'static str, usize)>;

#[derive(Serialize)]
struct Fields<'a> {
    #[serde(flatten)]
    values: &'a BTreeMap<String, (i32, u64)>,
    #[serde(rename = "@physics")]
    bodies: (i32, u64),
    #[serde(rename = "@placements")]
    placements: (i32, u64),
    #[serde(rename = "@environment")]
    state: (i32, u64),
    #[serde(flatten)]
    sections: BTreeMap<String, (i32, u64)>,
    #[serde(rename = "@rules")]
    rules: (i32, u64),
}

#[derive(Serialize)]
#[serde(untagged)]
enum PerBody<'a> {
    Hashes(Vec<(u32, u32, u64)>),
    Full(&'a [BodySample]),
}

fn key(bytes: &[u8]) -> u64 {
    u64::from_le_bytes(blake3::hash(bytes).as_bytes()[..8].try_into().unwrap())
}

fn tag(bytes: &[u8]) -> (i32, u64) {
    (bytes.len() as i32, key(bytes))
}

pub(super) fn encode(
    tick: u64,
    rows: &Measurements,
    game: &[u8],
    rules: &[u8],
    sections: &[(&str, usize)],
    detail: Bodies,
) -> Result<Vec<u8>, String> {
    #[cfg(target_endian = "little")]
    let (raw, placements) = (rows.checksum_bytes().1, rows.placement_bytes());
    #[cfg(target_endian = "big")]
    let bytes = |words: &[u32]| {
        words
            .iter()
            .flat_map(|x| x.to_le_bytes())
            .collect::<Vec<_>>()
    };
    #[cfg(target_endian = "big")]
    let (raw, placements) = (
        &bytes(rows.bodies.as_flattened())[..],
        &bytes(&rows.placements)[..],
    );
    let mut start = 0;
    let sections = sections
        .iter()
        .map(|&(label, end)| {
            let hash = tag(&rules[start..end]);
            start = end;
            (format!("@rule:{label}"), hash)
        })
        .collect();
    let fields = Fields {
        sections,
        values: &rows.fields,
        bodies: tag(raw),
        placements: tag(placements),
        state: tag(game),
        rules: tag(rules),
    };
    let bodies = match detail {
        Bodies::Summary => None,
        Bodies::Full => Some(PerBody::Full(&rows.bodies)),
        Bodies::Hashes => Some(PerBody::Hashes(
            rows.bodies
                .iter()
                .zip(raw.as_chunks::<{ size_of::<BodySample>() }>().0)
                .map(|(body, data)| (body[0], body[1], key(data)))
                .collect(),
        )),
    };
    serde_json::to_vec(&(tick, &rows.observed, fields, bodies)).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rule_ranges_report_only_the_changed_subsystem() {
        let rows = Measurements::default();
        let read = |data: &[u8]| {
            let bytes = encode(
                17403,
                &rows,
                b"",
                data,
                &[("gear", 2), ("exp", 6), ("teams", 8)],
                Bodies::Summary,
            )
            .unwrap();
            serde_json::from_slice::<serde_json::Value>(&bytes).unwrap()[2].clone()
        };
        let (a, b) = (read(b"12345678"), read(b"12340678"));
        assert_ne!(a["@rule:exp"], b["@rule:exp"]);
        assert_ne!(a["@rules"], b["@rules"]);
        assert_eq!(a["@rule:exp"][0], 4);
        assert_eq!(a["@rule:gear"], b["@rule:gear"]);
        assert_eq!(a["@rule:teams"], b["@rule:teams"]);
    }

    #[test]
    fn trace_identifies_the_first_velocity_change_without_mutating_the_sample() {
        let mut rows = Measurements::default();
        let mut body = [0; 21];
        body[1] = 176;
        rows.bodies.push(body);
        body[0] = 727;
        rows.bodies.push(body);
        rows.fields.insert("@motion:725".into(), (72, 21));
        let read = |rows: &Measurements, mode| {
            let blob = encode(1477, rows, b"world", b"rules", &[], mode).unwrap();
            serde_json::from_slice::<serde_json::Value>(&blob).unwrap()
        };
        let before = read(&rows, Bodies::Hashes);
        rows.bodies[0][15] = 1;
        let after = read(&rows, Bodies::Hashes);
        assert_ne!(before[2]["@physics"], after[2]["@physics"]);
        assert_eq!(before[2]["@motion:725"], after[2]["@motion:725"]);
        assert_ne!(before[3][0], after[3][0]);
        assert_eq!(before[3][1], after[3][1]);
        assert_eq!(after[3][0][1], 176);
        let full = read(&rows, Bodies::Full);
        assert_eq!(full[2], after[2]);
        assert_eq!(full[3][0][15], 1);
        assert!(read(&rows, Bodies::Summary)[3].is_null());
        assert_eq!(rows.fields.len(), 1);
    }
}
