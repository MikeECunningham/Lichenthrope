//! CPU-side shader programs. A renderer handle may be released and recreated
//! without changing the slot referred to by the scene or a draw list.
//! SPDX-License-Identifier: Apache-2.0
#![forbid(unsafe_code)]

use bevy_platform::collections::HashMap;
use std::sync::Arc;

pub(super) const UNLOADED: u32 = u32::MAX - 1;
pub(super) const MEMBER_BASE: i32 = 1 << 30;

#[derive(Default)]
pub(super) struct Programs {
    names: HashMap<Arc<[u8]>, i32>,
    slots: Vec<Program>,
}

impl Programs {
    pub fn find(&self, name: &[u8]) -> Option<i32> {
        self.names.get(name).copied()
    }

    pub fn insert(&mut self, name: &[u8], flags: u32, stages: [i32; 5]) -> i32 {
        // The name includes the full sequence of defines. Keep the original
        // first-match behavior even if another lookup ran during compilation.
        if let Some(slot) = self.find(name) {
            return slot;
        }
        let slot = i32::try_from(self.slots.len()).expect("program index overflow");
        let name = Arc::<[u8]>::from(name);
        self.names.insert(name.clone(), slot);
        self.slots.push(Program {
            name,
            flags,
            stages,
            handle: UNLOADED,
            failed: false,
            interface: Interface::default(),
        });
        slot
    }

    pub fn get(&self, id: i32) -> Option<&Program> {
        self.slots.get(id as usize)
    }
    pub fn get_mut(&mut self, id: i32) -> Option<&mut Program> {
        self.slots.get_mut(id as usize)
    }
    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut Program> {
        self.slots.iter_mut()
    }
    pub fn clear(&mut self) {
        self.names.clear();
        self.slots.clear();
    }
}

pub(crate) struct Program {
    pub name: Arc<[u8]>,
    pub flags: u32,
    pub stages: [i32; 5],
    pub handle: u32,
    pub failed: bool,
    pub interface: Interface,
}

impl Program {
    pub fn reset(&mut self) {
        self.handle = UNLOADED;
        self.failed = false;
        self.interface = Interface::default();
    }
}

type Names = HashMap<Box<[u8]>, i32>;

/// These namespaces belong to one link. A location, reflection index and
/// block index may all be zero, including for fields of the same name.
pub(crate) struct Interface {
    pub samplers: [i32; 32],
    pub units: Vec<i32>,
    pub attributes: Names,
    pub uniforms: Names,
    pub indices: Names,
    pub blocks: Names,
    pub offsets: HashMap<i32, i32>,
    pub sizes: HashMap<i32, i32>,
    values: HashMap<i32, Cached>,
    pub shadow: Shadow,
}

impl Default for Interface {
    fn default() -> Self {
        Self {
            samplers: [-1; 32],
            units: Vec::new(),
            attributes: Names::default(),
            uniforms: Names::default(),
            indices: Names::default(),
            blocks: Names::default(),
            offsets: HashMap::default(),
            sizes: HashMap::default(),
            values: HashMap::default(),
            shadow: Shadow::default(),
        }
    }
}

#[derive(PartialEq)]
enum Cached {
    Integer(i32),
    Floats(Box<[f32]>),
}

impl Interface {
    /// Cache loose uniforms only. Drivers compare typed integer and floating
    /// point values differently, and arrays can overlap an indexed write.
    pub(super) fn changed(&mut self, id: i32, value: Uniform<'_>) -> bool {
        match value {
            Uniform::Integer(i) => {
                if matches!(self.values.get(&id), Some(Cached::Integer(v)) if *v == i) {
                    return false;
                }
                self.values.insert(id, Cached::Integer(i));
            }
            _ => {
                let src = value.floats();
                if let Some(Cached::Floats(old)) = self.values.get_mut(&id)
                    && old.len() == src.len()
                {
                    if **old == *src {
                        return false;
                    }
                    old.copy_from_slice(src);
                } else {
                    self.values.insert(id, Cached::Floats(src.into()));
                }
            }
        }
        true
    }

    pub(super) fn invalidate_array(&mut self, start: i32, len: usize) {
        if !self.values.is_empty() {
            self.values
                .retain(|&location, _| (location.wrapping_sub(start) as usize) >= len);
        }
    }
}

#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub(crate) struct Member {
    pub offset: u32,
    pub array_stride: u32,
    pub matrix_stride: u32,
    pub count: u32,
    pub kind: u32,
}

#[derive(Clone, Copy)]
pub(super) enum Uniform<'a> {
    Integer(i32),
    Float(f32),
    Vec2(&'a [[f32; 2]]),
    Vec3(&'a [[f32; 3]]),
    Vec4(&'a [[f32; 4]]),
    Mat3(&'a [[f32; 9]]),
    Mat4(&'a [[f32; 16]]),
}

impl Uniform<'_> {
    fn floats(&self) -> &[f32] {
        match self {
            Self::Integer(_) => unreachable!("separate integer storage"),
            Self::Float(f) => std::slice::from_ref(f),
            Self::Vec2(v) => v.as_flattened(),
            Self::Vec3(v) => v.as_flattened(),
            Self::Vec4(v) => v.as_flattened(),
            Self::Mat3(v) => v.as_flattened(),
            Self::Mat4(v) => v.as_flattened(),
        }
    }

    // GL type, columns per element, scalars per column.
    fn layout(self) -> (u32, usize, usize) {
        match self {
            Self::Integer(_) => (0x1404, 1, 1),
            Self::Float(_) => (0x1406, 1, 1),
            Self::Vec2(_) => (0x8b50, 1, 2),
            Self::Vec3(_) => (0x8b51, 1, 3),
            Self::Vec4(_) => (0x8b52, 1, 4),
            Self::Mat3(_) => (0x8b5b, 3, 3),
            Self::Mat4(_) => (0x8b5c, 4, 4),
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Sent {
    pub frame: u64,
    pub buffer: u32,
    pub offset: u32,
}

#[derive(Default)]
pub(crate) struct Shadow {
    names: Names,
    members: Vec<(Member, bool)>,
    pub(super) bytes: Vec<u8>,
    pub(super) sent: Option<Sent>,
}

impl Shadow {
    pub fn new(size: usize) -> Self {
        Self {
            bytes: vec![0; size],
            ..Self::default()
        }
    }

    pub fn register(&mut self, name: &[u8], member: Member) {
        let location = MEMBER_BASE + self.members.len() as i32;
        self.members.push((member, false));
        self.names.insert(name.into(), location);
        if let Some(base) = name.strip_suffix(b"[0]") {
            self.names.insert(base.into(), location);
        }
    }

    pub(super) fn location(&self, name: &[u8]) -> i32 {
        self.names.get(name).copied().unwrap_or(-1)
    }

    /// Return the expected and supplied type once per incompatible setter.
    /// Validate the entire range before changing even the first column.
    pub(super) fn write(&mut self, id: i32, value: Uniform<'_>) -> Option<(u32, u32)> {
        let (m, reported) = self
            .members
            .get_mut(id.checked_sub(MEMBER_BASE)? as usize)?;
        let (kind, columns, rows) = value.layout();
        let boolean = columns == 1 && m.kind == 0x8b56 + rows as u32 - 1;
        if kind != m.kind && !boolean {
            return (!std::mem::replace(reported, true)).then_some((m.kind, kind));
        }
        let raw = if let Uniform::Integer(i) = &value {
            bytemuck::bytes_of(i)
        } else {
            bytemuck::cast_slice(value.floats())
        };
        let width = rows * 4;
        let item_size = width * columns;
        let count = (raw.len() / item_size).min(m.count as usize);
        let offset = m.offset as usize;
        let stride = m.array_stride as usize;
        let matrix = m.matrix_stride as usize;
        if (count > 1 && stride == 0) || (columns > 1 && matrix < width) {
            return None;
        }
        let last = count
            .checked_sub(1)?
            .checked_mul(stride)?
            .checked_add((columns - 1).checked_mul(matrix)?)?
            .checked_add(offset)?
            .checked_add(width)?;
        if last > self.bytes.len() {
            return None;
        }
        for (i, item) in raw.chunks_exact(item_size).take(count).enumerate() {
            for (col, src) in item.chunks_exact(width).enumerate() {
                let mut bools = [0u32; 4];
                let src = if boolean {
                    for (dest, component) in bools.iter_mut().zip(src.chunks_exact(4)) {
                        let bits = bytemuck::pod_read_unaligned::<u32>(component);
                        *dest = u32::from(if matches!(value, Uniform::Integer(_)) {
                            bits != 0
                        } else {
                            f32::from_bits(bits) != 0.0
                        });
                    }
                    bytemuck::cast_slice(&bools[..rows])
                } else {
                    src
                };
                let pos = offset + i * stride + col * matrix;
                let dest = &mut self.bytes[pos..pos + width];
                if dest != src {
                    dest.copy_from_slice(src);
                    self.sent = None;
                }
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn linking_preserves_names_and_indices_but_discards_every_cached_binding_on_reset() {
        let mut table = Programs::default();
        let first = table.insert(b"env #ALPHA", 2, [9; 5]);
        assert_eq!(first, table.insert(b"env #ALPHA", 1, [0; 5]));
        assert_eq!(table.find(b"env"), None);
        assert!(table.get(-1).is_none());
        let program = table.get_mut(first).unwrap();
        program.handle = 13;
        let i = &mut program.interface;
        i.units.push(5);
        i.samplers[5] = 17;
        i.shadow = Shadow::new(32);
        i.uniforms.insert(b"pos".as_slice().into(), 42);
        i.attributes.insert(b"pos".as_slice().into(), 13);
        i.indices.insert(b"pos".as_slice().into(), 9);
        i.offsets.insert(3, 4);
        i.sizes.insert(3, 16);
        assert!(i.changed(1, Uniform::Float(0.5)));
        for n in 0..128 {
            table.insert(&n.to_string().into_bytes(), 1, [-1; 5]);
        }
        let program = table.get_mut(first).unwrap();
        assert_eq!(program.stages, [9; 5]);
        assert_eq!(program.flags, 2);
        assert_eq!(program.interface.attributes[b"pos".as_slice()], 13);
        assert_eq!(program.interface.indices[b"pos".as_slice()], 9);
        program.failed = true;
        program.reset();
        assert!(!program.failed);
        assert_eq!(program.handle, UNLOADED);
        let i = &mut program.interface;
        assert_eq!(i.samplers[5], -1);
        assert!(i.units.is_empty() && i.shadow.bytes.is_empty());
        assert!(i.uniforms.is_empty() && i.attributes.is_empty() && i.indices.is_empty());
        assert!(i.offsets.is_empty() && i.sizes.is_empty());
        assert!(i.changed(1, Uniform::Float(0.5)));
        assert_eq!(table.find(b"env #ALPHA"), Some(first));
        table.clear();
        assert_eq!(table.find(b"env #ALPHA"), None);
        assert!(table.get(first).is_none());
    }

    #[test]
    fn exact_integers_aliasing_arrays_and_redundant_writes() {
        let mut i = Interface::default();
        assert!(i.changed(4, Uniform::Integer(1 << 24)));
        assert!(i.changed(4, Uniform::Integer((1 << 24) + 1)));
        assert!(!i.changed(4, Uniform::Integer((1 << 24) + 1)));
        assert!(i.changed(5, Uniform::Float(-0.0)));
        assert!(!i.changed(5, Uniform::Float(0.0)));
        assert!(i.changed(6, Uniform::Float(f32::NAN)));
        assert!(i.changed(6, Uniform::Float(f32::NAN)));
        i.invalidate_array(5, 2);
        assert!(!i.changed(4, Uniform::Integer((1 << 24) + 1)));
        assert!(i.changed(5, Uniform::Float(0.0)));
    }

    #[test]
    fn std140_matrix_padding_and_array_stride_are_preserved() {
        let mut shadow = Shadow::new(112);
        shadow.register(
            b"normal[0]",
            Member {
                kind: 0x8b5b,
                offset: 4,
                count: 2,
                array_stride: 64,
                matrix_stride: 16,
            },
        );
        let input = [
            [1.0f32, 2., 3., 4., 5., 6., 7., 8., 9.],
            [10., 11., 12., 13., 14., 15., 16., 17., 18.],
        ];
        let id = shadow.location(b"normal");
        assert_eq!(id, shadow.location(b"normal[0]"));
        assert_eq!(shadow.write(id, Uniform::Mat3(&input)), None);
        let expected = [
            0f32, 1., 2., 3., 0., 4., 5., 6., 0., 7., 8., 9., 0., 0., 0., 0., 0., 10., 11., 12.,
            0., 13., 14., 15., 0., 16., 17., 18.,
        ];
        assert_eq!(shadow.bytes, bytemuck::bytes_of(&expected));
        shadow.sent = Some(Sent {
            frame: 9,
            buffer: 1,
            offset: 0,
        });
        shadow.write(id, Uniform::Mat3(&input));
        assert!(shadow.sent.is_some());
        shadow.write(id, Uniform::Mat3(&[[0.; 9]]));
        assert!(shadow.sent.is_none());
        assert_eq!(
            shadow.write(id, Uniform::Float(0.0)),
            Some((0x8b5b, 0x1406))
        );
        assert_eq!(shadow.write(id, Uniform::Float(1.0)), None);
    }

    #[test]
    fn boolean_arrays_convert_each_component_and_bad_reflection_never_partially_writes() {
        let mut shadow = Shadow::new(28);
        let member = Member {
            kind: 0x8b58,
            count: 2,
            array_stride: 16,
            ..Default::default()
        };
        let values = Uniform::Vec3(&[[1., -0., -9.], [0., f32::NAN, 0.]]);
        shadow.register(
            b"bad",
            Member {
                offset: 4,
                ..member
            },
        );
        shadow.register(
            b"huge",
            Member {
                offset: 4,
                array_stride: u32::MAX,
                ..member
            },
        );
        shadow.register(b"good", member);
        for name in [b"bad".as_slice(), b"huge", b"missing"] {
            shadow.write(shadow.location(name), values);
            assert_eq!(shadow.bytes, [0; 28]);
        }
        shadow.write(shadow.location(b"good"), values);
        assert_eq!(shadow.bytes, bytemuck::bytes_of(&[1u32, 0, 1, 0, 0, 1, 0]));
    }
}
