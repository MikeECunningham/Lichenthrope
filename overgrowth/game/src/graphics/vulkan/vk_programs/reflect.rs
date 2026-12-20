// SPDX-License-Identifier: Apache-2.0
//! Reflect the shader interface, then patch the descriptor numbers in the
//! original word stream. No native reflection object or pointer survives
//! parsing. The GL bridge and pipeline cache see a single merged interface.
use ash::vk;
use rspirv::{
    dr::{Instruction as Inst, Module, Operand as Arg},
    spirv::{Decoration as Dec, Dim, Op, StorageClass as Class},
};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    path::Path,
};
type Result<T> = std::result::Result<T, &'static str>;
type Id = u32;
const INVALID: &str = "invalid SPIR-V operand";

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(crate) struct Binding {
    pub binding: u32,
    pub ty: u32,
    pub unit: u32,
    pub bytes: u32,
    pub view: u32,
    pub multisample: bool,
    pub depth: bool,
    pub integer: bool,
    pub used: bool,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Member {
    pub offset: u32,
    array_stride: u32,
    matrix_stride: u32,
    pub count: u32,
    kind: u32,
    boolean: bool,
    _pad: [u8; 3],
}
const _: () = assert!(size_of::<Member>() == 24 && size_of::<Binding>() == 24);
#[derive(Default)]
pub(super) struct Block {
    pub name: String,
    pub bytes: u32,
    pub members: BTreeMap<String, Member>,
    pub arrays: HashSet<String>,
}
#[derive(Default)]
pub(super) struct Layout {
    pub bindings: BTreeMap<u32, (Binding, vk::ShaderStageFlags)>,
    pub blocks: BTreeMap<u32, Block>,
    pub inputs: BTreeMap<String, (u32, u32)>,
    pub colors: u32,
    pub traces: bool,
    pub tessellation: bool,
}

#[derive(Clone, Copy, Default)]
struct Decoration {
    offset: Option<u32>,
    matrix_stride: Option<u32>,
    array_stride: Option<u32>,
    location: Option<u32>,
    binding: Option<u32>,
    set: Option<u32>,
    builtin: bool,
    row_major: bool,
}
fn reference(o: &Arg) -> Result<Id> {
    if let Arg::IdRef(i) = o {
        Ok(*i)
    } else {
        Err(INVALID)
    }
}
fn literal(o: &Arg) -> Result<u32> {
    if let Arg::LiteralBit32(n) = o {
        Ok(*n)
    } else {
        Err(INVALID)
    }
}

struct Interface<'a> {
    types: HashMap<Id, &'a Inst>,
    labels: HashMap<(Id, Option<u32>), &'a str>,
    meta: HashMap<(Id, Option<u32>), Decoration>,
    accessed: HashSet<Id>,
}

impl<'a> Interface<'a> {
    fn new(module: &'a Module) -> Result<Self> {
        let mut meta = HashMap::<_, Decoration>::new();
        for inst in &module.annotations {
            let (key, decoration, args) = match &inst.operands[..] {
                [Arg::IdRef(id), Arg::Decoration(d), a @ ..] => ((*id, None), *d, a),
                [
                    Arg::IdRef(id),
                    Arg::LiteralBit32(i),
                    Arg::Decoration(d),
                    a @ ..,
                ] => ((*id, Some(*i)), *d, a),
                _ => continue,
            };
            let desc = meta.entry(key).or_default();
            let n = || literal(args.first().ok_or(INVALID)?);
            match decoration {
                Dec::Offset => desc.offset = Some(n()?),
                Dec::ArrayStride => desc.array_stride = Some(n()?),
                Dec::MatrixStride => desc.matrix_stride = Some(n()?),
                Dec::Location => desc.location = Some(n()?),
                Dec::Binding => desc.binding = Some(n()?),
                Dec::DescriptorSet => desc.set = Some(n()?),
                Dec::BuiltIn => desc.builtin = true,
                Dec::RowMajor => desc.row_major = true,
                _ => {}
            }
        }
        let mut labels = HashMap::new();
        for inst in &module.debug_names {
            match &inst.operands[..] {
                [Arg::IdRef(id), Arg::LiteralString(s)] => {
                    labels.insert((*id, None), s.as_str());
                }
                [Arg::IdRef(id), Arg::LiteralBit32(i), Arg::LiteralString(s)] => {
                    labels.insert((*id, Some(*i)), s.as_str());
                }
                _ => {}
            }
        }
        let types = module
            .types_global_values
            .iter()
            .filter_map(|inst| Some((inst.result_id?, inst)))
            .collect();
        let accessed = module
            .functions
            .iter()
            .flat_map(|f| &f.blocks)
            .flat_map(|b| &b.instructions)
            .flat_map(|i| &i.operands)
            .filter_map(|o| reference(o).ok())
            .collect();
        Ok(Self {
            types,
            labels,
            meta,
            accessed,
        })
    }
    fn ty(&self, id: Id) -> Result<&'a Inst> {
        self.types.get(&id).copied().ok_or("unresolved SPIR-V type")
    }
    fn desc(&self, id: Id, index: Option<u32>) -> Decoration {
        self.meta.get(&(id, index)).copied().unwrap_or_default()
    }
    fn base(&self, id: Id) -> Result<Id> {
        let inst = self.ty(id)?;
        if let [Arg::StorageClass(_), Arg::IdRef(pointee)] = &inst.operands[..] {
            Ok(*pointee)
        } else {
            Err("expected a pointer")
        }
    }
    fn number(&self, mut id: Id) -> Result<(Op, u32, u32, bool)> {
        let (mut cols, mut rows) = (1, 1);
        for _ in 0..16 {
            let inst = self.ty(id)?;
            match (inst.class.opcode, &inst.operands[..]) {
                (Op::TypeArray | Op::TypeRuntimeArray, [Arg::IdRef(t), ..]) => id = *t,
                (Op::TypeMatrix, [Arg::IdRef(t), Arg::LiteralBit32(n)]) => {
                    id = *t;
                    cols = *n;
                }
                (Op::TypeVector, [Arg::IdRef(t), Arg::LiteralBit32(n)]) => {
                    id = *t;
                    rows = *n;
                }
                (op @ (Op::TypeFloat | Op::TypeBool | Op::TypeInt), args) => {
                    if !(1..=4).contains(&rows) || !(1..=4).contains(&cols) {
                        return Err("invalid vector size");
                    }
                    return Ok((op, cols, rows, matches!(args, [_, Arg::LiteralBit32(1)])));
                }
                _ => return Ok((inst.class.opcode, 1, 1, false)),
            }
        }
        Err("recursive number type")
    }
    fn length(&self, array: &Inst) -> Result<u32> {
        let id = reference(array.operands.get(1).ok_or(INVALID)?)?;
        literal(self.ty(id)?.operands.first().ok_or(INVALID)?)
    }
    fn size(&self, id: Id, desc: Decoration, depth: u8) -> Result<u32> {
        if depth >= 16 {
            return Err("excessive block nesting");
        }
        let i = self.ty(id)?;
        match (i.class.opcode, &i.operands[..]) {
            (Op::TypeInt | Op::TypeFloat, [Arg::LiteralBit32(w), ..]) => Ok(w.div_ceil(8)),
            (Op::TypeBool, _) => Ok(4),
            (Op::TypeVector, [Arg::IdRef(t), Arg::LiteralBit32(n)]) => self
                .size(*t, desc, depth + 1)?
                .checked_mul(*n)
                .ok_or(INVALID),
            (Op::TypeMatrix, _) => {
                let (_, cols, rows, _) = self.number(id)?;
                desc.matrix_stride
                    .unwrap_or(16)
                    .checked_mul(if desc.row_major { rows } else { cols })
                    .ok_or(INVALID)
            }
            (Op::TypeArray, _) => self
                .desc(id, None)
                .array_stride
                .ok_or("missing array stride")?
                .checked_mul(self.length(i)?)
                .ok_or(INVALID),
            (Op::TypeStruct, fields) => {
                let mut bytes = 0;
                for (idx, field) in fields.iter().enumerate() {
                    let d = self.desc(id, Some(idx as u32));
                    let end = d
                        .offset
                        .ok_or("missing member offset")?
                        .checked_add(self.size(reference(field)?, d, depth + 1)?)
                        .ok_or(INVALID)?;
                    bytes = bytes.max(end);
                }
                bytes
                    .checked_add(15)
                    .map(|n| n & !15)
                    .filter(|&n| n <= 16 * 1024 * 1024)
                    .ok_or("uniform block too large")
            }
            _ => Err("unsupported uniform type"),
        }
    }
    fn merge_block(&self, block: &mut Block, id: Id, var: Id) -> Result<u32> {
        let width = self.size(id, Decoration::default(), 0)?;
        block.bytes = block.bytes.max(width);
        if block.name.is_empty() {
            block.name = self
                .labels
                .get(&(id, None))
                .or_else(|| self.labels.get(&(var, None)))
                .copied()
                .unwrap_or("")
                .to_owned();
        }
        for (i, field) in self.ty(id)?.operands.iter().enumerate() {
            let key = Some(i as u32);
            let Some(&name) = self.labels.get(&(id, key)) else {
                continue;
            };
            let member = self.desc(id, key);
            let ty = reference(field)?;
            let t = self.ty(ty)?;
            let (op, c, r, signed) = self.number(ty)?;
            let count = if t.class.opcode == Op::TypeArray {
                block.arrays.insert(name.to_owned());
                self.length(t)?.max(1)
            } else {
                1
            };
            let boolean = op == Op::TypeBool || op == Op::TypeInt && !signed;
            let kind = match (c, r) {
                (1, n) => {
                    let choices = match op {
                        Op::TypeFloat => [0x1406, 0x8b50, 0x8b51, 0x8b52],
                        Op::TypeInt if signed => [0x1404, 0x8b53, 0x8b54, 0x8b55],
                        Op::TypeBool | Op::TypeInt => [0x8b56, 0x8b57, 0x8b58, 0x8b59],
                        _ => [0; 4],
                    };
                    choices[n as usize - 1]
                }
                (2, 2) => 0x8b5a,
                (3, 3) => 0x8b5b,
                (4, 4) => 0x8b5c,
                (2, 3) => 0x8b65,
                (2, 4) => 0x8b66,
                (3, 2) => 0x8b67,
                (3, 4) => 0x8b68,
                (4, 2) => 0x8b69,
                (4, 3) => 0x8b6a,
                _ => 0,
            };
            let m = Member {
                offset: member.offset.ok_or(INVALID)?,
                count,
                kind,
                boolean,
                array_stride: self.desc(ty, None).array_stride.unwrap_or(0),
                matrix_stride: member.matrix_stride.unwrap_or(if c > 1 { 16 } else { 0 }),
                _pad: [0; 3],
            };
            if let Some(previous) = block.members.insert(name.to_owned(), m)
                && previous.offset != m.offset
            {
                return Err("conflicting uniform offsets across stages");
            }
        }
        Ok(width)
    }
    fn image(&self, mut id: Id, b: &mut Binding) -> Result<()> {
        for _ in 0..16 {
            let t = self.ty(id)?;
            match (t.class.opcode, &t.operands[..]) {
                (
                    Op::TypeSampledImage | Op::TypeArray | Op::TypeRuntimeArray,
                    [Arg::IdRef(child), ..],
                ) => id = *child,
                (Op::TypeImage, [Arg::IdRef(ty), Arg::Dim(dim), depth, array, ms, ..]) => {
                    let array = literal(array)? != 0;
                    b.view = match dim {
                        Dim::Dim1D => {
                            if array {
                                4
                            } else {
                                0
                            }
                        }
                        Dim::Dim3D => 2,
                        Dim::DimCube => {
                            if array {
                                6
                            } else {
                                3
                            }
                        }
                        _ => {
                            if array {
                                5
                            } else {
                                1
                            }
                        }
                    };
                    b.depth = literal(depth)? == 1;
                    b.multisample = literal(ms)? != 0;
                    b.integer = self.ty(*ty)?.class.opcode == Op::TypeInt;
                    b.ty = if *dim == Dim::DimBuffer { 4 } else { 1 };
                    return Ok(());
                }
                _ => return Err("unsupported sampler"),
            }
        }
        Err("recursive sampler")
    }
    fn input_format(&self, id: Id) -> Result<u32> {
        let (op, _, n, signed) = self.number(id)?;
        Ok(match op {
            Op::TypeFloat => vk::Format::R32_SFLOAT.as_raw() as u32,
            Op::TypeInt if signed => vk::Format::R32_SINT.as_raw() as u32,
            Op::TypeInt => vk::Format::R32_UINT.as_raw() as u32,
            _ => return Err("unsupported input type"),
        } + 3 * (n - 1))
    }
}

impl Layout {
    pub fn reflect(&mut self, words: &mut [u32], stage: vk::ShaderStageFlags) -> Result<()> {
        if words.len() < 5 || words.len() > 4 * 1024 * 1024 || words[0] != 0x07230203 {
            return Err("invalid SPIR-V header");
        }
        let module = rspirv::dr::load_words(&*words).map_err(|_| "invalid SPIR-V module")?;
        let table = Interface::new(&module)?;
        let mut patches = HashMap::new();
        self.tessellation |= stage == vk::ShaderStageFlags::TESSELLATION_CONTROL;
        for inst in &module.types_global_values {
            if inst.class.opcode != Op::Variable {
                continue;
            }
            let id = inst.result_id.ok_or(INVALID)?;
            let Some(Arg::StorageClass(class)) = inst.operands.first() else {
                return Err(INVALID);
            };
            let meta = table.desc(id, None);
            if meta.builtin {
                continue;
            }
            if let Some(loc) = meta.location {
                if *class == Class::Input
                    && stage == vk::ShaderStageFlags::VERTEX
                    && let Some(&name) = table.labels.get(&(id, None))
                {
                    let ptr = table.base(inst.result_type.ok_or(INVALID)?)?;
                    self.inputs
                        .insert(name.to_owned(), (loc, table.input_format(ptr)?));
                } else if *class == Class::Output && stage == vk::ShaderStageFlags::FRAGMENT {
                    self.colors = self.colors.max(loc.checked_add(1).ok_or(INVALID)?);
                }
            }
            let (Some(set), Some(slot)) = (meta.set, meta.binding) else {
                continue;
            };
            let ty = table.base(inst.result_type.ok_or(INVALID)?)?;
            let mut b = Binding {
                binding: slot,
                unit: slot,
                view: 1,
                used: table.accessed.contains(&id),
                ..Default::default()
            };
            match (set, class) {
                (0, Class::Uniform) => {
                    b.ty = 6;
                    b.binding = slot.checked_add(64).ok_or(INVALID)?;
                    b.bytes = table.merge_block(self.blocks.entry(slot).or_default(), ty, id)?;
                }
                (1, Class::UniformConstant) => table.image(ty, &mut b)?,
                (2, Class::UniformConstant) => {
                    self.traces = true;
                    patches.insert(id, (1, 0));
                    continue;
                }
                (3, Class::UniformConstant)
                    if table.ty(ty)?.class.opcode == Op::TypeAccelerationStructureKHR =>
                {
                    b.binding = 96;
                    b.unit = 96;
                    b.ty = vk::DescriptorType::ACCELERATION_STRUCTURE_KHR.as_raw() as u32;
                }
                (3, Class::StorageBuffer | Class::Uniform) => {
                    b.binding = 97;
                    b.unit = 97;
                    b.ty = 7;
                }
                _ => return Err("unsupported descriptor"),
            }
            patches.insert(id, (0, b.binding));
            let (current, stages) = self.bindings.entry(b.binding).or_insert((b, stage));
            if current.ty != b.ty {
                return Err("conflicting descriptor types");
            }
            current.used |= b.used;
            current.bytes = current.bytes.max(b.bytes);
            *stages |= stage;
        }
        // Preserve all debug records, IDs and ordering. Only rewrite operands
        // of the two OpDecorate instructions for each descriptor.
        let mut pos = 5;
        while pos < words.len() {
            let n = (words[pos] >> 16) as usize;
            if n == 0 || pos + n > words.len() {
                return Err("bad SPIR-V instruction length");
            }
            if words[pos] & 0xffff == Op::Decorate as u32
                && n == 4
                && let Some(&(set, slot)) = patches.get(&words[pos + 1])
            {
                if words[pos + 2] == Dec::DescriptorSet as u32 {
                    words[pos + 3] = set;
                }
                if words[pos + 2] == Dec::Binding as u32 {
                    words[pos + 3] = slot;
                }
            }
            pos += n;
        }
        Ok(())
    }
}

pub(super) fn read(path: &Path) -> std::io::Result<Vec<u32>> {
    use std::io::{ErrorKind, Read};
    let mut f = std::fs::File::open(path)?;
    let len = f.metadata()?.len();
    if !(20..=16 * 1024 * 1024).contains(&len) || len % 4 != 0 {
        return Err(ErrorKind::InvalidData.into());
    }
    let mut words = vec![0u32; len as usize / 4];
    f.read_exact(bytemuck::cast_slice_mut(&mut words))?;
    Ok(words)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_bad_modules() {
        for mut data in [vec![], vec![0; 8], vec![0x07230203, 0x10000, 0, 10, 0, 0]] {
            assert!(
                Layout::default()
                    .reflect(&mut data, vk::ShaderStageFlags::VERTEX)
                    .is_err()
            )
        }
    }

    #[test]
    fn installed_shaders() {
        let Some(dir) = std::env::var_os("LICH_TEST_SPIRV") else {
            return;
        };
        let mut count = 0;
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            if !entry.path().is_dir() {
                continue;
            }
            let mut layout = Layout::default();
            for (stage, bits) in [
                ("vert", 1),
                ("tesc", 2),
                ("tese", 4),
                ("geom", 8),
                ("frag", 16),
            ] {
                let p = entry.path().join(format!("{stage}.spv"));
                if p.is_file() {
                    let mut words = read(&p).unwrap();
                    layout
                        .reflect(&mut words, vk::ShaderStageFlags::from_raw(bits))
                        .unwrap_or_else(|e| panic!("{} ({e})", p.display()));
                    count += 1;
                    assert!(rspirv::dr::load_words(&words).is_ok());
                }
            }
        }
        assert!(count > 0);
        eprintln!("Checked {count} SPIR-V stages");
    }
}
