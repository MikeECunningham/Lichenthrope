//! Preserve the existing timeline record exactly. Store keys in actor order,
//! arrays in game slot order, and floating-point fields by raw IEEE bits.
use super::equipment::{Loadout, State, state};
use crate::online::checkpoint::{Archive, Result};
use std::collections::BTreeMap;

fn table<A: Archive, T: Default>(
    archive: &mut A,
    data: &mut BTreeMap<i32, T>,
    mut record: impl FnMut(&mut A, &mut T) -> Result<()>,
) -> Result<()> {
    let size = u32::try_from(data.len()).map_err(|_| "game table size overflow")?;
    let n = archive.word(size)?;
    if n > 1 << 20 {
        return Err("game table exceeds row limit");
    }
    if archive.reading() {
        for _ in 0..n {
            let id = archive.word(0)? as i32;
            let mut value = T::default();
            record(archive, &mut value)?;
            if data.insert(id, value).is_some() {
                return Err("duplicate game table key");
            }
        }
    } else {
        for (&key, row) in data.iter_mut() {
            archive.word(key as u32)?;
            record(archive, row)?;
        }
    }
    Ok(())
}

fn visit(archive: &mut impl Archive, data: &mut State) -> Result<()> {
    table(archive, &mut data.loadouts, |a, row: &mut Loadout| {
        for v in row.assigned.iter_mut().chain(&mut row.issued) {
            *v = a.word(*v as u32)? as i32;
        }
        for v in &mut row.replace_at {
            *v = f32::from_bits(a.word(v.to_bits())?);
        }
        row.offhand_blocked = a.flag(row.offhand_blocked)?;
        Ok(())
    })?;
    table(archive, &mut data.health, |a, pools| {
        for v in pools {
            *v = f32::from_bits(a.word(v.to_bits())?);
        }
        Ok(())
    })?;
    data.next_equipment = f32::from_bits(archive.word(data.next_equipment.to_bits())?);
    Ok(())
}

fn transfer(archive: &mut impl Archive, data: &mut State) -> Result<()> {
    if archive.reading() {
        let mut next = State::default();
        visit(archive, &mut next)?;
        *data = next;
        Ok(())
    } else {
        visit(archive, data)
    }
}

/// # Safety
/// Invoke between simulation steps, outside of equipment and script callbacks.
pub unsafe fn loadouts(archive: &mut impl Archive) -> Result<()> {
    transfer(archive, &mut state())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parameters;

    #[derive(Default)]
    struct Test {
        data: Vec<u8>,
        at: Option<usize>,
    }
    impl Test {
        fn visit(&mut self, buf: &mut [u8]) -> Result<()> {
            if let Some(pos) = self.at {
                let end = pos + buf.len();
                buf.copy_from_slice(self.data.get(pos..end).ok_or("short record")?);
                self.at = Some(end);
            } else {
                self.data.extend_from_slice(buf);
            }
            Ok(())
        }
    }
    impl parameters::Archive for Test {
        fn reading(&self) -> bool {
            self.at.is_some()
        }
        fn word(&mut self, v: u32) -> Result<u32> {
            let mut b = v.to_le_bytes();
            self.visit(&mut b)?;
            Ok(u32::from_le_bytes(b))
        }
        fn string(&mut self, _: &[u8]) -> Result<&[u8]> {
            unreachable!()
        }
    }
    impl Archive for Test {
        unsafe fn region(&mut self, _: *mut u8, _: usize) -> Result<()> {
            unreachable!()
        }
        fn flag(&mut self, input: bool) -> Result<bool> {
            let mut b = [u8::from(input)];
            self.visit(&mut b)?;
            Ok(b[0] != 0)
        }
    }

    #[test]
    fn original_layout_and_truncated_load_is_atomic() {
        let mut source = State {
            next_equipment: 45.25,
            ..Default::default()
        };
        source.health.insert(2, [0.5, 0.25]);
        source.loadouts.insert(
            5,
            Loadout {
                issued: [-1, 288, -1, 9],
                assigned: [0, 32, 0, 2],
                replace_at: [0., 45.75, 0., 0.],
                offhand_blocked: true,
            },
        );
        let mut buffer = Test::default();
        transfer(&mut buffer, &mut source).unwrap();
        assert_eq!(buffer.data.len(), 4 + 4 + 48 + 1 + 4 + 4 + 8 + 4);
        assert_eq!(&buffer.data[24..28], &(-1i32).to_le_bytes());
        assert_eq!(buffer.data[56], 1);
        let mut restored = State::default();
        buffer.at = Some(0);
        transfer(&mut buffer, &mut restored).unwrap();
        assert_eq!(source, restored);
        buffer.data.pop();
        buffer.at = Some(0);
        restored.next_equipment = 99.0;
        assert!(transfer(&mut buffer, &mut restored).is_err());
        assert_eq!(restored.next_equipment, 99.0);
        assert_eq!(restored.loadouts, source.loadouts);
    }
}
