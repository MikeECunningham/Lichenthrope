//! Reflect user script state in declaration order. Reference objects have
//! local graph IDs, including aliases and cycles. Do not serialize addresses.
mod native;
use super::{Archive, Handle, Result};
use lichenthrope_game::dictionary::{
    Dictionary, Value as Variant, lich_dict_create, lich_dict_release, lich_dict_retain,
};
use crate::host_abi::Text;
use lichenthrope_game::script_state::{
    Kind, Value, lich_ck_count, lich_ck_decl, lich_ck_engine, lich_ck_global, lich_ck_globals,
    lich_ck_id, lich_ck_implements, lich_ck_instance, lich_ck_kind, lich_ck_object_id,
    lich_ck_properties, lich_ck_property, lich_ck_resize, lich_ck_slot, lich_ck_type,
};
use std::{collections::BTreeMap, ffi::CStr, ptr};

#[derive(Clone, Copy)]
struct Node {
    object: Handle,
    kind: i32,
}

const QUALIFIERS: i32 = 0x6000_0000;

// Mods often keep linked lists of script objects, with one node per line
// of dialogue or action. Visit them in the same depth-first wire order
// without putting one Rust call frame on the thread stack per node.
// Keep one cursor per open container, never one per unvisited element.
enum Cursor {
    Properties(Handle, std::ops::Range<u32>),
    Elements(Handle, std::ops::Range<u32>, i32, Kind),
    WriteDictionary(std::vec::IntoIter<(Vec<u8>, *mut Variant)>),
    ReadDictionary(*mut Dictionary, usize, Option<Vec<u8>>),
    Variant(*mut Variant),
}

struct Vm<'a> {
    context: Handle,
    primitives: [Option<Kind>; 12],
    types: BTreeMap<i32, Kind>,
    type_names: BTreeMap<i32, Vec<u8>>,
    type_ids: BTreeMap<Vec<u8>, i32>,
    indices: BTreeMap<usize, u32>,
    refs: Vec<Node>,
    pending: Vec<Cursor>,
    finalizers: bool,
    arc: &'a mut Archive,
}
impl<'a> Vm<'a> {
    fn new(context: Handle, arc: &'a mut Archive) -> Self {
        Self {
            context,
            primitives: Default::default(),
            types: Default::default(),
            type_names: Default::default(),
            type_ids: Default::default(),
            indices: Default::default(),
            refs: vec![],
            pending: vec![],
            finalizers: false,
            arc,
        }
    }
    fn kind(&mut self, id: i32) -> Kind {
        if let Some(scalar) = self.primitives.get_mut(id as usize) {
            return *scalar.get_or_insert_with(|| unsafe { lich_ck_type(self.context, id) });
        }
        *self
            .types
            .entry(id)
            .or_insert_with(|| unsafe { lich_ck_type(self.context, id) })
    }
    fn bytes(arc: &mut Archive, mut data: Vec<u8>) -> Result<Vec<u8>> {
        let n = arc.size(data.len(), 1 << 20)?;
        if arc.reading {
            data.resize(n, 0);
        }
        arc.data(&mut data)?;
        Ok(data)
    }
    // A type number can depend on the order of template instantiations
    // in this VM. Carry the declaration and re-resolve it on the receiver.
    fn declaration(&mut self, saving: i32) -> Result<i32> {
        // Type IDs are module-local. Resolve each unique declaration once
        // per visit, without retaining SDK pointers across VM operations.
        use lichenthrope_game::parameters::Archive as _;
        if !self.arc.reading {
            if saving == 0 {
                self.arc.word(0)?;
            } else {
                let decl = match self.type_names.entry(saving) {
                    std::collections::btree_map::Entry::Occupied(it) => it.into_mut(),
                    std::collections::btree_map::Entry::Vacant(it) => {
                        let name = unsafe { lich_ck_decl(self.context, saving) };
                        if name.is_null() {
                            return Err("unknown script type");
                        }
                        it.insert(unsafe { CStr::from_ptr(name) }.to_bytes().to_vec())
                    }
                };
                self.arc.string(decl)?;
            }
            return Ok(saving);
        }
        let bytes = self.arc.string(&[])?;
        if bytes.is_empty() {
            return Ok(0);
        }
        if let Some(&id) = self.type_ids.get(bytes) {
            return Ok(id);
        }
        let decl = std::ffi::CString::new(bytes).map_err(|_| "invalid script type declaration")?;
        let id = unsafe { lich_ck_id(self.context, decl.as_ptr()) };
        if id <= 0 {
            return Err("unavailable script type");
        }
        self.type_ids.insert(decl.into_bytes(), id);
        Ok(id)
    }

    fn compatible(&mut self, actual: i32, expected: i32, script: bool) -> Result<()> {
        if (actual ^ expected) & !QUALIFIERS == 0 {
            return Ok(());
        }
        if script
            && self.kind(actual).script
            && unsafe { lich_ck_implements(lich_ck_engine(self.context), actual, expected) }
        {
            return Ok(());
        }
        Err("incompatible script handle type")
    }

    // Retain aliases before releasing old edges. A failed construction must
    // leave the old edge intact so the saved seek anchor remains usable.
    unsafe fn assign(&self, cell: Handle, id: i32, value: Handle, alias: bool) {
        unsafe {
            let engine = lich_ck_engine(self.context);
            if alias && !value.is_null() {
                lich_dict_retain(engine.cast(), value.cast(), id);
            }
            // AngelScript lays out class properties on DWORD boundaries.
            // A handle following an int can be only four-byte aligned.
            let slot = cell.cast::<Handle>();
            let old = slot.read_unaligned();
            slot.write_unaligned(value);
            if !old.is_null() {
                lich_dict_release(engine.cast(), old.cast(), id);
            }
        }
    }

    fn variant(&mut self, cell: *mut Variant) -> Result<()> {
        let value = unsafe { &mut *cell };
        let ty = self.declaration(value.type_id())?;
        if self.arc.reading {
            let engine = unsafe { lich_ck_engine(self.context) };
            let script = self.kind(ty).script;
            // SAFETY: the archive has resolved ty in the target engine.
            // Both constructors return a new value or null on failure.
            let restored = unsafe {
                value.init(engine.cast(), ty, || {
                    if script {
                        lich_ck_instance(engine, ty).cast()
                    } else {
                        lich_dict_create(engine.cast(), ty)
                    }
                })
            };
            if !restored {
                return Err("cannot allocate dictionary value");
            }
        }
        let id = value.type_id();
        if id != 0 {
            let ty = self.kind(id);
            self.item(value.storage().cast(), id, ty)?;
        }
        Ok(())
    }
    fn dictionary(&mut self, object: Handle) -> Result<()> {
        let dict = object.cast::<Dictionary>();
        if self.arc.reading {
            let count = self.arc.size(0, 1 << 20)?;
            unsafe { (*dict).clear() };
            self.pending.push(Cursor::ReadDictionary(dict, count, None));
        } else {
            let rows = unsafe { (*dict).entries() };
            self.arc.size(rows.len(), 1 << 20)?;
            self.pending.push(Cursor::WriteDictionary(rows.into_iter()));
        }
        Ok(())
    }
    // No-count scene handles can occur in globals, dictionary variants,
    // array slots or nested script classes. Resolve only after the graph
    // has reconstructed deletions, spawns and ownership for this tick.
    fn scene_reference(
        &mut self,
        ty: lichenthrope_game::SceneReference,
        cell: Handle,
        object: Handle,
    ) -> Result<()> {
        if self.arc.reading {
            let id = self.arc.word(0)?;
            let value = if id == u32::MAX {
                ptr::null_mut()
            } else {
                unsafe { ty.resolve(id, self.arc.word(0)?)? }
            };
            // Never retain or release these pointers. The graph owns them.
            unsafe {
                cell.cast::<Handle>().write_unaligned(value);
            }
        } else if let Some((id, kind)) = unsafe { ty.identify(object)? } {
            self.arc.word(id)?;
            self.arc.word(kind)?;
        } else {
            self.arc.word(u32::MAX)?;
        }
        Ok(())
    }
    fn property(&mut self, value: Value) -> Result<()> {
        if !value.cell.is_null() {
            let kind = self.kind(value.kind);
            self.item(value.cell, value.kind, kind)?;
        }
        Ok(())
    }
    fn value(&mut self, root: Value) -> Result<()> {
        debug_assert!(self.pending.is_empty());
        self.property(root)?;
        // Parent objects remain live while their children are visited.
        // Complete each dictionary value before inserting the next key,
        // which may move entries in its storage.
        while let Some(cursor) = self.pending.last_mut() {
            match cursor {
                Cursor::Properties(object, index) if index.start < index.end => {
                    let child = unsafe { lich_ck_property(*object, index.next().unwrap()) };
                    self.property(child)?;
                }
                Cursor::Elements(object, index, id, kind) if index.start < index.end => {
                    let slot = unsafe { lich_ck_slot(*object, index.next().unwrap()) };
                    if slot.is_null() {
                        return Err("missing script element");
                    }
                    let (id, kind) = (*id, *kind);
                    self.item(slot, id, kind)?;
                }
                Cursor::ReadDictionary(dict, count, last) if *count > 0 => {
                    let key = Self::bytes(self.arc, vec![])?;
                    if last.as_ref().is_some_and(|s| *s >= key) {
                        return Err("invalid dictionary key order");
                    }
                    let cell = unsafe { (**dict).blank(&key) };
                    *count -= 1;
                    *last = Some(key);
                    self.variant(cell)?;
                }
                Cursor::WriteDictionary(rows) if rows.len() > 0 => {
                    let (key, cell) = rows.next().unwrap();
                    Self::bytes(self.arc, key)?;
                    self.variant(cell)?;
                }
                Cursor::Variant(cell) => {
                    let cell = *cell;
                    self.pending.pop();
                    self.variant(cell)?;
                }
                _ => {
                    self.pending.pop();
                }
            }
        }
        Ok(())
    }
    // A script value array stores pointers, but the archive contains
    // only the corresponding initialized values in index order. Check
    // the whole byte range before overwriting live elements.
    unsafe fn flat_array(
        &mut self,
        cells: *const Handle,
        count: usize,
        width: usize,
    ) -> Result<()> {
        let span = self.arc.range(count * width)?;
        if !self.arc.loading() {
            self.arc.bytes.resize(span.end, 0);
        }
        let data = &mut self.arc.bytes[span];
        for (i, chunk) in data.chunks_exact_mut(width).enumerate() {
            let cell = unsafe { cells.add(i).read_unaligned() };
            if cell.is_null() {
                return Err("missing script element");
            }
            if self.arc.reading {
                unsafe { ptr::copy_nonoverlapping(chunk.as_ptr(), cell.cast(), width) };
            } else {
                unsafe { ptr::copy_nonoverlapping(cell.cast(), chunk.as_mut_ptr(), width) };
            }
        }
        Ok(())
    }
    fn item(&mut self, cell: Handle, id: i32, kind: Kind) -> Result<()> {
        if self.pending.len() > 8192 {
            return Err("script graph exceeds nesting limit");
        }
        if kind.name.is_null() {
            if !matches!(kind.size, 1 | 2 | 4 | 8) {
                return Err("unknown VM scalar");
            }
            return unsafe { self.arc.field(cell, kind.size as usize) };
        }
        let name = unsafe { CStr::from_ptr(kind.name) }.to_bytes();
        let mut object = if kind.handle {
            unsafe { cell.cast::<Handle>().read_unaligned() }
        } else {
            cell
        };
        let array = name == b"array";
        let dictionary = name == b"dictionary";
        if kind.script || array || dictionary {
            // 0 is null. New nodes are registered before visiting their
            // children, so a cyclic graph visits every instance only once.
            // Only capture needs the address-to-index table. Restore
            // resolves the reverse mapping by ordinal in the saved graph.
            let count = if self.arc.reading {
                self.refs.len()
            } else {
                self.indices.len()
            };
            let new = count as u32 + 1;
            let index = if self.arc.reading || object.is_null() {
                0
            } else {
                *self.indices.entry(object.addr()).or_insert(new)
            };
            let n = self.arc.word(index)?;
            if n < new {
                if self.arc.reading {
                    let target = if n == 0 {
                        ptr::null_mut()
                    } else {
                        let node = self.refs[n as usize - 1];
                        self.compatible(node.kind, id, kind.script)?;
                        node.object
                    };
                    if target != object {
                        if !kind.handle {
                            return Err("script reference aliases inline storage");
                        }
                        unsafe { self.assign(cell, id, target, true) };
                    }
                }
                return Ok(());
            }
            if n != new || n > 1_000_000 {
                return Err("invalid script reference");
            }
            // A base or interface handle can reference a derived instance.
            // A constructor may take arguments, draw RNG or mutate globals.
            // Construct shell storage only and populate it by reflection.
            let actual = if kind.script && kind.handle {
                let runtime = if self.arc.reading {
                    0
                } else {
                    unsafe { lich_ck_object_id(object) }
                };
                let actual = self.declaration(runtime)?;
                self.compatible(actual, id, true)?;
                actual
            } else {
                id
            };
            if self.arc.reading && kind.handle {
                let engine = unsafe { lich_ck_engine(self.context) };
                object = unsafe {
                    if kind.script {
                        lich_ck_instance(engine, actual)
                    } else {
                        lich_dict_create(engine.cast(), id).cast()
                    }
                };
                if !object.is_null() {
                    unsafe { self.assign(cell, id, object, false) }
                }
            }
            if object.is_null() {
                eprintln!(
                    "Cannot restore VM object {} at index {n}, type {id:#x}",
                    String::from_utf8_lossy(name)
                );
                return Err("script object could not be restored");
            }
            if self.arc.reading {
                self.refs.push(Node {
                    object,
                    kind: actual,
                });
            }
            if dictionary {
                self.dictionary(object)?;
            } else if array {
                let size = self
                    .arc
                    .size(unsafe { lich_ck_count(object) } as usize, 1 << 20)?
                    as u32;
                if self.arc.reading && !unsafe { lich_ck_resize(object, size) } {
                    return Err("cannot restore script array");
                }
                let id = unsafe { lich_ck_kind(object) };
                let kind = self.kind(id);
                // Arrays of vectors are frequent in rigs and AI. Inspect
                // the element type once, not once per bone or waypoint.
                if size != 0 {
                    use lichenthrope_game::script_state as state;
                    let width = unsafe { state::flat_width(kind) } as usize;
                    if width != 0 {
                        if kind.name.is_null() {
                            let data = unsafe { state::primitive_data(object, size, kind.size) };
                            if !data.is_null() {
                                return unsafe { self.arc.field(data, size as usize * width) };
                            }
                        } else {
                            let cells = unsafe { state::value_cells(object, size) };
                            if !cells.is_null() {
                                return unsafe { self.flat_array(cells, size as usize, width) };
                            }
                        }
                    }
                }
                self.pending
                    .push(Cursor::Elements(object, 0..size, id, kind));
            } else {
                if let Some(done) = unsafe { crate::script_vm::completed(object.cast(), None) } {
                    self.finalizers = true;
                    let value = self.arc.word(u32::from(done))?;
                    if self.arc.reading {
                        if value > 1 {
                            return Err("invalid script finalizer state");
                        }
                        unsafe { crate::script_vm::completed(object.cast(), Some(value != 0)) };
                    }
                }
                let count = unsafe { lich_ck_properties(object) };
                self.arc.matches(count)?;
                self.pending.push(Cursor::Properties(object, 0..count));
            }
        } else if kind.handle {
            if let Some(ty) = lichenthrope_game::SceneReference::for_script(name) {
                return self.scene_reference(ty, cell, object);
            }
            native::external(self.arc, name, true)?;
        } else if kind.enumeration
            || matches!(
                name,
                b"vec2"
                    | b"vec3"
                    | b"vec4"
                    | b"mat3"
                    | b"mat4"
                    | b"ivec2"
                    | b"ivec3"
                    | b"ivec4"
                    | b"quaternion"
                    | b"BoneTransform"
            )
        {
            if kind.size == 0 || kind.size > 64 {
                return Err("unexpected vector width");
            }
            unsafe { self.arc.field(object, kind.size as usize) }?;
        } else if name == b"dictionaryValue" {
            self.pending.push(Cursor::Variant(object.cast()));
        } else if name == b"string" {
            let text = unsafe { &mut *object.cast::<Text>() };
            self.arc.text(text)?;
        } else if matches!(name, b"JSONValue" | b"JSON") {
            unsafe { lichenthrope_game::rules::json(self.arc, object, name == b"JSON")? }
        } else if name == b"TextureAssetRef" {
            if kind.size != 16 {
                return Err("texture handle size mismatch");
            }
            unsafe { self.arc.texture(object)? }
        } else if name == b"FontSetup" {
            if kind.size != 64 {
                return Err("font size mismatch");
            }
            unsafe { self.arc.font_setup(object)? }
        } else if name == b"NavPath" {
            unsafe { super::scene::nav(self.arc, object)? }
        } else if name == b"AttackScriptGetter" {
            unsafe { super::scene::attack(self.arc, object)? }
        } else if !unsafe { native::transfer(self.arc, name, kind, object)? } {
            native::external(self.arc, name, false)?;
        }
        Ok(())
    }
    fn collector_order(&mut self) -> Result<()> {
        if !self.finalizers {
            return Ok(());
        }
        let engine = unsafe { lich_ck_engine(self.context).cast() };
        if self.arc.reading {
            let n = self.arc.size(0, self.refs.len())?;
            let mut nodes = Vec::with_capacity(n);
            for _ in 0..n {
                let id = self
                    .arc
                    .word(0)?
                    .checked_sub(1)
                    .ok_or("null collector node")?;
                let node = self.refs.get(id as usize).ok_or("unknown collector node")?;
                nodes.push(node.object.addr());
            }
            unsafe { crate::script_vm::restore_order(engine, &nodes) }
        } else {
            let nodes = unsafe { crate::script_vm::capture_order(engine, &self.indices) };
            self.arc.size(nodes.len(), self.indices.len())?;
            for id in nodes {
                self.arc.word(id)?;
            }
            Ok(())
        }
    }
    fn run(&mut self, owner: i32, index: i32) -> Result<()> {
        self.arc.matches(owner as u32)?;
        self.arc.matches(index as u32)?;
        let count = unsafe { lich_ck_globals(self.context) };
        self.arc.matches(count)?;
        // Only the module layout is shared across visits. The VM graph,
        // aliases, cell addresses and mutable contents are always fresh.
        unsafe {
            lichenthrope_game::script_state::visit_globals(
                self.context,
                count,
                owner >= 0 && index == 1,
                owner >= 0 && index == 0,
                |slot, cell, id, width| {
                    let result = if width != 0 {
                        self.arc.field(cell, width)
                    } else {
                        self.value(Value {
                            cell,
                            kind: id,
                            name: ptr::null(),
                        })
                    };
                    if let Err(error) = result {
                        let v = lich_ck_global(self.context, slot);
                        if !v.name.is_null() {
                            let global = CStr::from_ptr(v.name);
                            eprintln!("Checkpoint script {owner}.{index} at {global:?}: {error}");
                        }
                    }
                    result
                },
            )
        }
    }
}
/// Verify explicit gameplay globals without invoking any provider callbacks.
/// The selected roots share one index space per context so that changing
/// one alias into a deep copy is visible even if the contents still match.
pub(super) unsafe fn witness(
    arc: &mut Archive,
    owner: i32,
    index: i32,
    context: Handle,
) -> Result<()> {
    let mut vm = Vm::new(context, arc);
    unsafe {
        lichenthrope_game::script_state::visit_synced(context, |slot, cell, id, width| {
            vm.arc.matches(owner as u32)?;
            vm.arc.matches(index as u32)?;
            vm.arc.matches(slot)?;
            vm.declaration(id)?;
            let start = vm.arc.bytes.len();
            vm.arc.matches(0)?;
            if width != 0 {
                vm.arc.field(cell, width)?;
            } else {
                vm.value(Value {
                    cell,
                    kind: id,
                    name: ptr::null(),
                })?;
            }
            let size = (vm.arc.bytes.len() - start - 4) as u32;
            vm.arc.bytes[start..start + 4].copy_from_slice(&size.to_le_bytes());
            Ok::<_, &'static str>(())
        })?;
    }
    vm.collector_order()
}

pub(super) unsafe fn lich_ck_vm(arc: &mut Archive, owner: i32, index: i32, context: Handle) {
    if arc.failure.is_some() {
        return;
    }
    let mut vm = Vm::new(context, arc);
    let result = vm.run(owner, index);
    if vm.arc.reading {
        if owner >= 0 && result.is_ok() {
            unsafe { lichenthrope_game::script_state::rebase_draw_clock(context, index == 1) };
        }
        unsafe { crate::script_vm::finish_reconstruction(lich_ck_engine(context).cast()) };
    }
    if let Err(e) = result.and_then(|_| vm.collector_order()) {
        arc.failure = Some(e)
    }
}

/// Save callbacks run between ticks, on the authoring computer alone. A
/// provider may adjust local flags or its next publication time to build
/// its persistence document. Keep these writes private to the callback.
#[unsafe(no_mangle)]
unsafe extern "C" fn lich_export_script(
    context: Handle,
    id: i32,
    run: unsafe extern "C" fn(Handle, i32) -> bool,
) -> bool {
    let mut archive = Archive::default();
    unsafe {
        lich_ck_vm(&mut archive, -1, 0, context);
    }
    if let Some(error) = archive.failure {
        eprintln!("Cannot isolate the mod save callback: {error}");
        return false;
    }
    let ok = unsafe { run(context, id) };
    archive.reading = true;
    archive.cursor = 0;
    crate::script_vm::reconstruct(|| unsafe {
        lich_ck_vm(&mut archive, -1, 0, context);
    });
    if archive.failure.is_some() || archive.cursor != archive.bytes.len() {
        let reason = archive.failure.unwrap_or("archive length changed");
        let message = format!("Could not restore script state after save: {reason}");
        eprintln!("{message}");
        super::super::with(|s| s.error = Some(message));
        return false;
    }
    ok
}

impl Archive {
    // UI assets can be used as gameplay state by script, e.g. which
    // selection is active. Keep the path and flags, never the GPU handle.
    unsafe fn texture(&mut self, object: Handle) -> Result<()> {
        use lichenthrope_game::script_state::{restore_texture, with_texture_key};
        if self.reading {
            let n = self.size(0, 2047)?;
            let key = if n == 0 {
                None
            } else {
                let flags = self.word(0)?;
                let range = self.range(n)?;
                Some((&self.bytes[range], flags))
            };
            if !unsafe { restore_texture(object, key) } {
                return Err("unable to restore script texture");
            }
        } else {
            unsafe {
                with_texture_key(object, |key| -> Result<()> {
                    let Some((name, flags)) = key else {
                        self.word(0)?;
                        return Ok(());
                    };
                    if name.is_empty() || name.contains(&0) {
                        return Err("invalid script texture key");
                    }
                    self.size(name.len(), 2047)?;
                    self.word(flags)?;
                    self.range(name.len())?;
                    self.bytes.extend_from_slice(name);
                    Ok(())
                })
            }?;
        }
        Ok(())
    }

    // FontSetup is a string, point size, four color channels, rotation and
    // one bool. The remaining seven bytes are padding. Never serialize them.
    unsafe fn font_setup(&mut self, object: Handle) -> Result<()> {
        unsafe {
            self.text(&mut *object.cast::<Text>())?;
            self.field(object.byte_add(32), 24)?;
            let shadowed = object.byte_add(56).cast::<u8>();
            let value = self.word(if self.reading {
                0
            } else {
                shadowed.read() as u32
            })?;
            if value > 1 {
                return Err("invalid font shadow flag");
            }
            if self.reading {
                shadowed.write(value as u8);
            }
        }
        Ok(())
    }
}
