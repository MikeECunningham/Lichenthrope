//! Editors/object_sanity_state from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: object_sanity_state.cpp
//      Developer: Wolfire Games LLC
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
//
//
//   Copyright 2022 Wolfire Games LLC
//
//   Licensed under the Apache License, Version 2.0 (the "License");
//   you may not use this file except in compliance with the License.
//   You may obtain a copy of the License at
//
//       http://www.apache.org/licenses/LICENSE-2.0
//
//   Unless required by applicable law or agreed to in writing, software
//   distributed under the License is distributed on an "AS IS" BASIS,
//   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//   See the License for the specific language governing permissions and
//   limitations under the License.
//
//-----------------------------------------------------------------------------

#![forbid(unsafe_code)]
use crate::dispatch::values::Sanity;
use std::borrow::Cow;

const PLACEHOLDER: u32 = 35;
const GROUP: u32 = 29;
const PREFAB: u32 = 43;

#[derive(Clone, Copy)]
#[repr(transparent)]
pub(crate) struct Warnings([Sanity; 64]);

const EMPTY: Sanity = Sanity {
    entity_type: 1,
    id: -1,
    flags: u32::MAX,
};
const _: () = assert!(size_of::<Warnings>() == 64 * 12 && align_of::<Warnings>() == 4);

impl Warnings {
    pub const NEW: Self = Self([EMPTY; 64]);

    // Retain the existing row order even if a slot before this one is free.
    // A full panel may still update or clear an existing warning.
    pub fn update(&mut self, state: Sanity) {
        let mut free = None;
        for (i, row) in self.0.iter_mut().enumerate() {
            if row.id == state.id {
                *row = if state.flags == 0 { EMPTY } else { state };
                return;
            }
            if row.id == -1 && free.is_none() {
                free = Some(i);
            }
        }
        if state.flags != 0
            && let Some(i) = free
        {
            self.0[i] = state;
        }
    }

    pub fn remove(&mut self, id: i32) {
        for row in &mut self.0 {
            if row.id == id {
                *row = EMPTY;
            }
        }
    }

    pub fn active(&self) -> impl Iterator<Item = Sanity> + '_ {
        self.0.iter().copied().filter(|s| s.id >= 0 && s.flags != 0)
    }
}

impl Sanity {
    pub(crate) fn messages(self) -> impl Iterator<Item = Cow<'static, str>> {
        let mut remaining = self.flags;
        std::iter::from_fn(move || {
            if remaining == 0 {
                return None;
            }
            let bit = remaining & remaining.wrapping_neg();
            remaining &= !bit;
            Some(match (self.entity_type, bit) {
                (PLACEHOLDER, 1) => "Connect ID is unset (no character tied to dialogue?)".into(),
                (GROUP | PREFAB, 1) => "There is a child object which is a NULL pointer".into(),
                (GROUP, 2) => "Some object in the group fails a sanity check".into(),
                (PREFAB, 2) => "Some object in the prefab fails a sanity check".into(),
                (GROUP, 4) => "Group is empty".into(),
                (PREFAB, 4) => "Prefab is empty".into(),
                (GROUP, 8) => {
                    "There is a connection from inside the group to the outside world".into()
                }
                (PREFAB, 8) => {
                    "There is a connection from inside the prefab to the outside world".into()
                }
                (kind, _) => {
                    let name = match kind {
                        PLACEHOLDER => " for _placeholder_object",
                        GROUP => " for _group",
                        PREFAB => " for _prefab",
                        _ => "",
                    };
                    format!("Unknown error flag{name} {bit:x}\n").into()
                }
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validation_reuses_holes_without_moving_or_duplicating_live_rows() {
        let mut rows = Warnings::NEW;
        for id in 0..65 {
            rows.update(Sanity {
                entity_type: GROUP,
                id,
                flags: 4,
            });
        }
        assert_eq!(rows.active().count(), 64);
        rows.remove(0);
        rows.update(Sanity {
            entity_type: GROUP,
            id: 63,
            flags: 2,
        });
        assert_eq!(rows.active().last().unwrap().flags, 2);
        rows.update(Sanity {
            entity_type: GROUP,
            id: 64,
            flags: 8,
        });
        assert_eq!(rows.active().next().unwrap().id, 64);
        rows.update(Sanity {
            entity_type: GROUP,
            id: 64,
            flags: 0,
        });
        assert_eq!(rows.active().count(), 63);
        assert_eq!(rows.active().next().unwrap().id, 1);
    }
    #[test]
    fn flags_are_reported_including_the_high_bit_in_original_order() {
        let state = Sanity {
            entity_type: PREFAB,
            id: 3,
            flags: 0x80000006,
        };
        assert_eq!(
            state.messages().collect::<Vec<_>>(),
            [
                "Some object in the prefab fails a sanity check",
                "Prefab is empty",
                "Unknown error flag for _prefab 80000000\n"
            ]
        );
    }
}
