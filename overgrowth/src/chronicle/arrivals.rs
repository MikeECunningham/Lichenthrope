//! A join is a host-authorized one-tick change. The event also lives on
//! disk, so neither a replay nor a takeover consults the current lobby.
use super::{Action, Change, State, orders};
use lichenthrope_game::timeline::Arrival;

const JOIN: &[u8] = b"\0L-join";
pub(super) fn tagged(key: &[u8]) -> bool {
    key.starts_with(JOIN)
}

pub(super) fn command(row: &Arrival) -> Change {
    let mut key = JOIN.to_vec();
    key.extend([
        row.index as u8,
        row.policy as u8 | (u8::from(row.ledge_assist) << 7),
    ]);
    key.extend(row.id.to_le_bytes());
    key.extend((row.team as u16).to_le_bytes());
    key.extend(row.name.as_bytes());
    Change(Action(0, key), orders::PULSE)
}

fn decode(seat: u32, name: &[u8], state: State) -> Option<Arrival> {
    if seat != 0 || state != orders::PULSE {
        return None;
    }
    let (fields, name) = name.strip_prefix(JOIN)?.split_first_chunk::<8>()?;
    let row = Arrival {
        index: fields[0].into(),
        policy: (fields[1] & 0x7f).into(),
        ledge_assist: fields[1] & 0x80 != 0,
        id: u32::from_le_bytes(fields[2..6].try_into().ok()?),
        team: u16::from_le_bytes(fields[6..8].try_into().ok()?).into(),
        name: std::str::from_utf8(name).ok()?.to_owned(),
    };
    row.valid().then_some(row)
}
pub(super) fn valid(seat: u32, key: &[u8], state: State) -> bool {
    decode(seat, key, state).is_some()
}
pub(super) fn total(mut count: u8, changes: &[Change]) -> u8 {
    for Change(a, s) in changes {
        if let Some(add) = decode(a.0, &a.1, *s) {
            count = count.max(add.index as u8 + 1);
        }
    }
    count
}

pub(crate) fn apply() -> bool {
    let rows = super::with(|s| {
        s.current
            .iter()
            .filter_map(|(a, v)| decode(a.0, &a.1, *v))
            .collect::<Vec<_>>()
    });
    if rows.is_empty() {
        return false;
    }
    // SAFETY: exclusive input system at a non-predicted tick, outside any
    // borrow of the command session. Appending a seat may call scripts.
    let applied = unsafe { Arrival::apply(&rows) };
    super::with(|s| {
        if let Err(e) = applied {
            s.error = Some(e);
            return false;
        }
        if let Some(link) = &mut s.link
            && s.reader.is_none()
        {
            link.joined(rows.len() as u32);
        }
        lichenthrope_game::timeline::log(
            false,
            &format!(
                "Added {} player(s) at timeline tick {} (ledge assist mask {:#x})",
                rows.len(),
                s.frame,
                lichenthrope_game::timeline::views::ledge_mask().unwrap_or_default()
            ),
        );
        true
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_a_valid_host_arrival_is_a_command() {
        let mut row = Arrival {
            id: 45,
            team: 3,
            index: 2,
            policy: 0,
            ledge_assist: true,
            name: "Rook".into(),
        };
        let item = command(&row);
        assert_eq!(decode(0, &item.0.1, item.1), Some(row.clone()));
        assert!(!valid(1, &item.0.1, item.1));
        assert!(!valid(0, &item.0.1, State::default()));
        for n in 0..=JOIN.len() + 8 {
            assert!(!valid(0, &item.0.1[..n], item.1));
        }
        row.policy = 9;
        assert!(!valid(0, &command(&row).0.1, item.1));
    }
}
