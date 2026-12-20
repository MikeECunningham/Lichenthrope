//! Runtime counterpart of the shipped shader builder's interface patch.
//! Only decorations move. Type and name instructions keep their word offsets.
// Portions copyright Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

use std::collections::BTreeMap;

const LOCATION: u32 = 30;
const BINDING: u32 = 33;
const SET: u32 = 34;
const UNIFORM_CONSTANT: u32 = 0;
const INPUT: u32 = 1;
const UNIFORM: u32 = 2;
const OUTPUT: u32 = 3;
const STORAGE_BUFFER: u32 = 12;
const MATRIX: u32 = 24;
const ARRAY: u32 = 28;
const STRUCT: u32 = 30;
const VERTEX: usize = 0;
const CONTROL: usize = 1;
const EVALUATION: usize = 2;
const GEOMETRY: usize = 3;
const FRAGMENT: usize = 4;

#[derive(Default)]
struct Index {
    names: BTreeMap<u32, String>,
    decorations: BTreeMap<(u32, u32), usize>,
    // Preserve declaration order when reporting unsupported bindings.
    variables: Vec<(u32, u32, u32)>,
    constants: BTreeMap<u32, u32>,
    types: BTreeMap<u32, (u32, Vec<u32>)>,
}

impl Index {
    fn parse(words: &[u32]) -> Result<Self, String> {
        let mut index = Self::default();
        let mut i = 5;
        while i < words.len() {
            let count = (words[i] >> 16) as usize;
            let op = words[i] & 0xffff;
            let a = words
                .get(i + 1..i + count)
                .ok_or_else(|| format!("bad SPIR-V instruction at word {i}"))?;
            match (op, a) {
                (5, [id, name @ ..]) if !name.is_empty() => {
                    let bytes: Vec<_> = name
                        .iter()
                        .flat_map(|w| w.to_le_bytes())
                        .take_while(|&b| b != 0)
                        .collect();
                    index
                        .names
                        .insert(*id, String::from_utf8_lossy(&bytes).into_owned());
                }
                (71, [id, key @ (LOCATION | BINDING | SET), _, ..]) => {
                    index.decorations.insert((*id, *key), i + 3);
                }
                (59, [pointer, id, storage, ..]) => index.variables.push((*id, *pointer, *storage)),
                (43, [_, id, value @ ..]) => {
                    index
                        .constants
                        .insert(*id, value.first().copied().unwrap_or(0));
                }
                (20..=24 | ARRAY | STRUCT | 32, [id, operands @ ..]) => {
                    index.types.insert(*id, (op, operands.to_vec()));
                }
                _ => {}
            }
            i += count;
        }
        Ok(index)
    }

    fn pointee(&self, pointer: u32) -> u32 {
        self.types
            .get(&pointer)
            .and_then(|(_, args)| args.get(1))
            .copied()
            .unwrap_or(0)
    }

    fn interface(&self, storage: u32) -> BTreeMap<String, (usize, u32)> {
        self.variables
            .iter()
            .filter_map(|&(id, pointer, class)| {
                if class != storage {
                    return None;
                }
                let &slot = self.decorations.get(&(id, LOCATION))?;
                let name = self
                    .names
                    .get(&id)
                    .cloned()
                    .unwrap_or_else(|| format!("%{id}"));
                Some((name, (slot, self.pointee(pointer))))
            })
            .collect()
    }

    // A per-vertex input is one interface element even when the IR carries
    // an outer array for all vertices. Inner arrays still consume locations.
    fn locations(&self, ty: u32, per_vertex: bool) -> u32 {
        let Some((op, args)) = self.types.get(&ty) else {
            return 1;
        };
        match (*op, args.as_slice()) {
            (ARRAY, [inner, length, ..]) => {
                let n = if per_vertex {
                    1
                } else {
                    self.constants.get(length).copied().unwrap_or(1)
                };
                n.wrapping_mul(self.locations(*inner, false))
            }
            (MATRIX, [_, columns, ..]) => *columns,
            (STRUCT, members) => members
                .iter()
                .fold(0u32, |n, m| n.wrapping_add(self.locations(*m, false))),
            _ => 1,
        }
    }

    fn bindings(&self, words: &mut [u32], unknown: &mut Vec<String>) {
        for &(id, pointer, class) in &self.variables {
            let Some(&binding) = self.decorations.get(&(id, BINDING)) else {
                continue;
            };
            let type_name = self.names.get(&self.pointee(pointer));
            let variable = self.names.get(&id);
            let name = match class {
                STORAGE_BUFFER => type_name.or(variable),
                UNIFORM_CONSTANT => variable,
                _ => type_name,
            }
            .map_or("", String::as_str);
            if let Some((set, slot)) = resource(class, name) {
                words[binding] = slot;
                if let Some(&offset) = self.decorations.get(&(id, SET)) {
                    words[offset] = set;
                }
            } else {
                unknown.push(name.to_owned());
            }
        }
    }
}

fn resource(class: u32, name: &str) -> Option<(u32, u32)> {
    Some(match (class, name) {
        (UNIFORM_CONSTANT | STORAGE_BUFFER, "rt_scene") => (3, 0),
        (UNIFORM_CONSTANT | STORAGE_BUFFER, "RtMaterials") => (3, 1),
        (UNIFORM_CONSTANT | STORAGE_BUFFER, "rt_textures") => (2, 0),
        (UNIFORM_CONSTANT, "tex") => (1, 0),
        (UNIFORM_CONSTANT, _) => {
            let unit = name.strip_prefix("tex")?;
            if !unit.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            (1, unit.parse().ok()?)
        }
        (UNIFORM, "InstanceInfo") => (0, 0),
        (UNIFORM, "ClusterInfo") => (0, 1),
        (UNIFORM, "ShadowCascades") => (0, 2),
        (UNIFORM, "gl_DefaultUniformBlock") => (0, 3),
        (UNIFORM, "LightProbeInfo") => (0, 4),
        _ => return None,
    })
}

pub(super) fn patch(stages: &mut [Vec<u32>; 5]) -> Result<(), String> {
    let mut locations = BTreeMap::<String, u32>::new();
    let mut edits = Vec::new();
    let mut unknown = Vec::new();
    let mut outputs = BTreeMap::new();
    for (stage, words) in stages.iter_mut().enumerate().filter(|(_, w)| !w.is_empty()) {
        let index = Index::parse(words)?;
        for storage in [INPUT, OUTPUT] {
            if stage == VERTEX && storage == INPUT {
                continue;
            }
            if stage == FRAGMENT && storage == OUTPUT {
                outputs = index.interface(OUTPUT);
                continue;
            }
            let per_vertex =
                stage == CONTROL || (storage == INPUT && matches!(stage, EVALUATION | GEOMETRY));
            for (name, (offset, ty)) in index.interface(storage) {
                let size = index.locations(ty, per_vertex);
                let width = locations.entry(name.clone()).or_default();
                *width = (*width).max(size);
                edits.push((stage, offset, name));
            }
        }
        index.bindings(words, &mut unknown);
    }
    if !unknown.is_empty() {
        return Err(format!(
            "resources the engine doesn't bind: {}",
            unknown.join(", ")
        ));
    }
    // Assign in lexical order across the whole linked program. Inputs and
    // outputs of a given name must agree even across optional middle stages.
    let mut next = 0u32;
    for width in locations.values_mut() {
        let start = next;
        next = next.wrapping_add(*width);
        *width = start;
    }
    for (stage, offset, name) in edits {
        stages[stage][offset] = locations[&name];
    }
    for (name, (offset, _)) in outputs {
        let actual = stages[FRAGMENT][offset];
        let expected = match name.as_str() {
            "out_color" => 0,
            "out_vel" => 1,
            "out_mv" => 2,
            "out_rr_albedo" => 3,
            "out_rr_specular" => 4,
            "out_rr_normal" => 5,
            _ => continue,
        };
        if actual != expected {
            return Err(format!("{name} at location {actual}"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(name: &[u8; 4], class: u32, slot: u32) -> Vec<u32> {
        let mut code = vec![0x07230203, 0x10500, 0, 10, 0];
        code.extend([
            3 << 16 | 5,
            7,
            u32::from_le_bytes(*name),
            4 << 16 | 71,
            7,
            if class == UNIFORM_CONSTANT {
                BINDING
            } else {
                LOCATION
            },
            slot,
            4 << 16 | 59,
            2,
            7,
            class,
        ]);
        code
    }

    #[test]
    fn transfer_locations_between_nonadjacent_stages() {
        let mut stages = [
            sample(b"uv\0\0", OUTPUT, 8),
            vec![],
            vec![],
            vec![],
            sample(b"uv\0\0", INPUT, 7),
        ];
        patch(&mut stages).unwrap();
        assert_eq!((stages[0][11], stages[4][11]), (0, 0));
        stages[0] = sample(b"pos\0", INPUT, 4);
        stages[4] = sample(b"rgb\0", OUTPUT, 3);
        patch(&mut stages).unwrap();
        assert_eq!((stages[0][11], stages[4][11]), (4, 3));
    }

    #[test]
    fn per_vertex_does_not_collapse_member_arrays() {
        let mut idx = Index::default();
        idx.constants.insert(4, 6);
        idx.types.insert(5, (MATRIX, vec![0, 3]));
        idx.types.insert(6, (ARRAY, vec![5, 4]));
        idx.types.insert(7, (STRUCT, vec![6, 5, 0]));
        idx.types.insert(8, (ARRAY, vec![7, 4]));
        assert_eq!(idx.locations(8, false), 132);
        assert_eq!(idx.locations(8, true), 22);
    }

    #[test]
    fn rt_reserved_sets_and_regular_texture_units() {
        assert_eq!(resource(UNIFORM_CONSTANT, "tex"), Some((1, 0)));
        assert_eq!(resource(UNIFORM_CONSTANT, "tex15"), Some((1, 15)));
        assert_eq!(resource(UNIFORM_CONSTANT, "tex-1"), None);
        assert_eq!(resource(UNIFORM_CONSTANT, "rt_scene"), Some((3, 0)));
        assert_eq!(resource(STORAGE_BUFFER, "RtMaterials"), Some((3, 1)));
        assert_eq!(resource(UNIFORM_CONSTANT, "rt_textures"), Some((2, 0)));
        assert_eq!(resource(UNIFORM, "ShadowCascades"), Some((0, 2)));
        let mut words = sample(b"tex5", UNIFORM_CONSTANT, 90);
        words.extend([4 << 16 | 71, 7, SET, 14]);
        let mut stages = [words, vec![], vec![], vec![], vec![]];
        patch(&mut stages).unwrap();
        assert_eq!((stages[0][11], stages[0][19]), (5, 1));
        stages[0] = sample(b"bad\0", UNIFORM_CONSTANT, 0);
        assert!(patch(&mut stages).unwrap_err().ends_with("bad"));
    }

    #[test]
    fn reject_incomplete_or_zero_length_instruction() {
        for bad in [0, 100 << 16 | 5] {
            let mut words = sample(b"test", OUTPUT, 7);
            words.push(bad);
            assert!(Index::parse(&words).is_err());
        }
    }
}
