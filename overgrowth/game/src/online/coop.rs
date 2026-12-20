//! Co-op control messages on the legacy level channel.
//!
//! Only the four complete generations of the revive message can be queued.
//! Decode the entire request before resolving any scene IDs. In particular,
//! a partial set of vitals is never interpreted as a full-health respawn.
use std::str::SplitAsciiWhitespace;

#[derive(Debug, PartialEq)]
pub(super) enum Checkpoint {
    Other,
    Invalid,
    Restart { peer: u8, avatar: i32 },
    Regroup(i32),
}

fn id(value: &str) -> Option<i32> {
    value.parse().ok().filter(|&v| v >= 0)
}

pub(super) fn checkpoint(bytes: &[u8]) -> Checkpoint {
    use Checkpoint::*;
    if let Some(rest) = bytes.strip_prefix(b"coop_checkpoint_regroup ") {
        return std::str::from_utf8(rest)
            .ok()
            .and_then(|s| id(s.trim_ascii()))
            .map_or(Invalid, Regroup);
    }
    let Some(rest) = bytes.strip_prefix(b"ohr ") else {
        return Other;
    };
    // This prefix comes from the receiving transport. Other requests and
    // mod-defined bytes must remain available to the level script.
    let mut fields = rest
        .split(u8::is_ascii_whitespace)
        .filter(|s| !s.is_empty());
    let Some(sender) = fields.next() else {
        return Other;
    };
    if fields.next() != Some(b"coop_checkpoint_restart") {
        return Other;
    }
    let peer = std::str::from_utf8(sender)
        .ok()
        .and_then(|s| s.parse().ok());
    let avatar = fields
        .next()
        .and_then(|s| s.strip_prefix(b"#"))
        .and_then(|s| std::str::from_utf8(s).ok())
        .and_then(id);
    match (peer, avatar, fields.next()) {
        (Some(peer), Some(avatar), None) => Restart { peer, avatar },
        _ => Invalid,
    }
}

#[derive(Debug, PartialEq)]
pub(super) struct Vitals {
    pub knockout: i32,
    pub temporary: f32,
    pub blood: f32,
    pub permanent: f32,
}

#[derive(Debug, PartialEq)]
pub(super) struct Revive {
    pub actor: i32,
    pub position: [f32; 3],
    pub facing: [f32; 3],
    pub anchor: Option<i32>,
    pub vitals: Option<Vitals>,
}

fn number(fields: &mut SplitAsciiWhitespace<'_>) -> Option<f32> {
    fields.next()?.parse().ok().filter(|x: &f32| x.is_finite())
}

pub(super) fn revive(bytes: &[u8]) -> Option<Revive> {
    let body = bytes.strip_prefix(b"ohg revive ")?;
    let mut fields = std::str::from_utf8(body).ok()?.split_ascii_whitespace();
    let actor = id(fields.next()?)?;
    let position = [
        number(&mut fields)?,
        number(&mut fields)?,
        number(&mut fields)?,
    ];
    let mut result = Revive {
        actor,
        position,
        facing: [0.; 3],
        anchor: None,
        vitals: None,
    };
    if fields.clone().next().is_some() {
        result.facing = [number(&mut fields)?, 0., number(&mut fields)?];
    }
    if let Some(anchor) = fields.next() {
        result.anchor = match anchor {
            "-1" => None,
            s => Some(id(s)?),
        };
    }
    if let Some(k) = fields.next() {
        let knockout = k.parse().ok().filter(|n| (0..=2).contains(n))?;
        result.vitals = Some(Vitals {
            knockout,
            temporary: number(&mut fields)?,
            blood: number(&mut fields)?,
            permanent: number(&mut fields)?,
        });
    }
    fields.next().is_none().then_some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn authenticated_restart_and_private_regroup_are_distinct() {
        use Checkpoint::*;
        assert_eq!(
            checkpoint(b"ohr 3 coop_checkpoint_restart #71"),
            Restart {
                peer: 3,
                avatar: 71
            }
        );
        assert_eq!(checkpoint(b"coop_checkpoint_regroup 71\n"), Regroup(71));
        for line in [
            "ohr 256 coop_checkpoint_restart #12",
            "ohr 8 coop_checkpoint_restart #12 reset",
            "ohr 2 coop_checkpoint_restart #4294967297",
            "ohr 0 coop_checkpoint_restart -3",
            "coop_checkpoint_regroup 42\0reset",
        ] {
            assert_eq!(checkpoint(line.as_bytes()), Invalid);
        }
        assert_eq!(checkpoint(b"ohr 2 custom_payload \xff"), Other);
        assert_eq!(checkpoint(b"ohr 2 coop_checkpoint_regroup 5"), Other);
    }

    #[test]
    fn checkpoint_revives_preserve_all_wire_generations() {
        let mut expected = Revive {
            actor: 45,
            position: [0., -2., 5.25],
            facing: [0.; 3],
            anchor: None,
            vitals: None,
        };
        let packet =
            |suffix: &str| revive(format!("ohg revive 45 0 -2 5.25{suffix}").as_bytes()).unwrap();
        assert_eq!(packet(""), expected);
        expected.facing = [-0.5, 0., 0.25];
        assert_eq!(packet(" -.5 .25"), expected);
        assert_eq!(packet(" -.5 .25 -1"), expected);
        expected.anchor = Some(27);
        assert_eq!(packet(" -.5 .25 27"), expected);
        expected.vitals = Some(Vitals {
            knockout: 1,
            temporary: -0.5,
            blood: 0.23,
            permanent: 1.,
        });
        assert_eq!(packet(" -.5 .25 27 1 -0.5 0.23 1"), expected);
    }

    #[test]
    fn reject_partial_or_nonfinite_state_before_enqueuing() {
        for body in [
            "11 1 2",
            "11 1 2 3 4",
            "-4 0 0 1",
            "999999999999 0 0 1",
            "1 0 NaN 2",
            "1 0 0 1 0 1e99",
            "1 0 0 1 0 1 2 0 0 0",
            "1 0 0 1 0 1 -1 3 1 1 1",
            "1 0 0 1 0 1 -1 0 1 1 inf",
            "1 0 0 1 0 1 -1 0 1 1 1 42",
        ] {
            assert!(
                revive(format!("ohg revive {body}").as_bytes()).is_none(),
                "{body}"
            );
        }
    }
}
