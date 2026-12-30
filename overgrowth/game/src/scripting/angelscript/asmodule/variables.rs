// Copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
//! Cross-context reads and writes. A compiled global owns the inline storage
//! of its primitive value. Restoring the game overwrites that value in place.
//! For arrays, vectors and other objects the VM may instead replace the value
//! itself. Always follow the declaration index for these types.
use super::*;
use crate::scripting::angelscript::ascontext::AS_CONTEXT_MODULE;
// Lookup only. Script order comes from declaration indices, never the
// storage addresses used as local cache keys here.
use bevy_platform::collections::HashMap;
use std::cell::RefCell;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Format {
    Int,
    Float,
    Bool,
    Array,
}

#[derive(Clone, Copy)]
struct Slot {
    symbol: Symbol,
    format: Format,
    constant: bool,
}

#[derive(Default)]
struct Cache {
    script: usize,
    slots: HashMap<Vec<u8>, Slot>,
}

thread_local! {
    static SLOTS:RefCell<HashMap<usize,Cache>>=const {RefCell::new(HashMap::new())};
}

pub(crate) fn forget(module: Ptr) {
    let _ = SLOTS.try_with(|cache| cache.borrow_mut().remove(&module.addr()));
}

impl Format {
    fn scalar(id: u32) -> Option<Self> {
        match id {
            AS_TYPEID_INT32 | AS_TYPEID_UINT32 => Some(Self::Int),
            AS_TYPEID_FLOAT => Some(Self::Float),
            AS_TYPEID_BOOL => Some(Self::Bool),
            _ => None,
        }
    }
    unsafe fn of(script: Ptr, id: i32) -> Option<Self> {
        if id < 0 || id as u32 & AS_TYPEID_OBJHANDLE != 0 {
            return None;
        }
        if let Some(ty) = Self::scalar(id as u32) {
            return Some(ty);
        }
        if id as u32 <= AS_TYPEID_DOUBLE {
            return None;
        }
        unsafe {
            // DeathHint and AIGoal, among other enums, are read through
            // GetIntVar by the stock combat and dialogue scripts.
            let engine = ffi::as_i_script_module_get_engine(script);
            let ty = ffi::as_i_script_engine_get_type_info_by_id(engine, id);
            if !ty.is_null() && ffi::as_i_type_info_get_flags(ty) & AS_OBJ_ENUM != 0 {
                return Some(Self::Int);
            }
            if crate::dispatch::script::module_get_type_id_by_decl(script, c_text(c"array<int>"))
                == id
            {
                return Some(Self::Array);
            }
        }
        None
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Symbol {
    slot: i32,
    ty: u32,
    scalar: Ptr,
}

impl Symbol {
    const MISSING: Self = Self {
        slot: -1,
        ty: 0,
        scalar: NULL,
    };

    pub(crate) unsafe fn find(module: Ptr, name: &std::ffi::CStr) -> Self {
        unsafe { Self::lookup(module, name.as_ptr().cast_mut().cast()) }
            .map_or(Self::MISSING, |(symbol, _)| symbol)
    }

    unsafe fn lookup(module: Ptr, name: Ptr) -> Option<(Self, bool)> {
        if module.is_null() {
            return None;
        }
        unsafe {
            let slot = ffi::as_i_script_module_get_global_var_index_by_name(module, name);
            let index = u32::try_from(slot).ok()?;
            let mut id = -1_i32;
            let mut constant = false;
            if ffi::as_i_script_module_get_global_var(
                module,
                index,
                NULL,
                NULL,
                (&raw mut id).cast(),
                (&raw mut constant).cast(),
            ) < 0
            {
                return None;
            }
            let ty = u32::try_from(id).ok()?;
            let scalar = if Format::scalar(ty).is_some() {
                ffi::as_i_script_module_get_address_of_global_var(module, index)
            } else {
                NULL
            };
            Some((Self { slot, ty, scalar }, constant))
        }
    }

    // Resolve only while the module is live, without callbacks.
    // ASModule calls forget_layout before recompiling, replacing or
    // releasing its globals, even if the replacement has the same length.
    #[inline]
    pub(crate) unsafe fn resolve(self, module: Ptr) -> Option<(u32, Ptr)> {
        if self.slot < 0 || module.is_null() {
            return None;
        }
        let current = || unsafe {
            ffi::as_i_script_module_get_address_of_global_var(module, self.slot as u32)
        };
        let p = if self.scalar.is_null() {
            current()
        } else {
            debug_assert_eq!(self.scalar, current());
            self.scalar
        };
        (!p.is_null()).then_some((self.ty, p))
    }
}

unsafe fn resolve(script: Ptr, name: Ptr) -> Option<Slot> {
    unsafe {
        let (symbol, constant) = Symbol::lookup(script, name)?;
        Some(Slot {
            symbol,
            format: Format::of(script, symbol.ty as i32)?,
            constant,
        })
    }
}

#[derive(Clone, Copy, Default)]
pub(crate) struct Variable(Option<(Slot, Ptr)>);

pub(crate) unsafe fn variable(context: Ptr, name: Ptr) -> Variable {
    if context.is_null() || name.is_null() {
        return Variable::default();
    }
    unsafe {
        let bytes = crate::text::bytes(name);
        if bytes.contains(&0) {
            return Variable::default();
        }
        cached(context, bytes, view::characters(name).first)
    }
}

/// Engine-owned names already have a terminator. Keep them in the same
/// per-module symbol cache as lookups from script without building an SDK string.
pub(crate) unsafe fn named(context: Ptr, name: &std::ffi::CStr) -> Variable {
    if context.is_null() {
        return Variable::default();
    }
    unsafe { cached(context, name.to_bytes(), name.as_ptr().cast_mut().cast()) }
}

#[inline]
unsafe fn cached(context: Ptr, bytes: &[u8], name: Ptr) -> Variable {
    unsafe {
        let module = context.add(AS_CONTEXT_MODULE);
        let script = *module.add(AS_MODULE_MODULE).cast::<Ptr>();
        if script.is_null() {
            return Variable::default();
        }
        let cached = SLOTS.with_borrow(|m| {
            m.get(&module.addr())
                .filter(|c| c.script == script.addr())
                .and_then(|c| c.slots.get(bytes).copied())
        });
        let slot = if let Some(slot) = cached {
            slot
        } else {
            // Keep misses out of the cache. A mod can synthesize names
            // indefinitely, but only a fixed number are actually globals.
            let Some(slot) = resolve(script, name) else {
                return Variable::default();
            };
            SLOTS.with_borrow_mut(|m| {
                let c = m.entry(module.addr()).or_default();
                if c.script != script.addr() {
                    c.script = script.addr();
                    c.slots.clear();
                }
                c.slots.insert(bytes.to_vec(), slot);
            });
            slot
        };
        Variable(
            slot.symbol
                .resolve(script)
                .map(|(_, address)| (slot, address)),
        )
    }
}

impl Variable {
    pub(crate) fn present(self) -> bool {
        self.0.is_some()
    }

    fn pointer(self, expected: Format, write: bool) -> Option<Ptr> {
        self.0.and_then(|(slot, p)| {
            (slot.format == expected && !(write && slot.constant)).then_some(p)
        })
    }

    unsafe fn array(self, index: i32, write: bool) -> Option<Ptr> {
        let array = self.pointer(Format::Array, write)?;
        let i = u32::try_from(index).ok()?;
        unsafe {
            if i >= ffi::c_script_array_get_size(array) {
                return None;
            }
            let p = ffi::c_script_array_at(array, i);
            (!p.is_null()).then_some(p)
        }
    }

    pub(crate) unsafe fn int(self) -> i32 {
        if let Some(p) = self.pointer(Format::Int, false) {
            unsafe { p.cast::<i32>().read() }
        } else {
            // The dialogue lethal check reads the Boolean no_kills_ as 0/1.
            i32::from(unsafe { self.boolean() })
        }
    }
    pub(crate) unsafe fn boolean(self) -> bool {
        self.pointer(Format::Bool, false)
            .is_some_and(|p| unsafe { p.read() != 0 })
    }
    pub(crate) unsafe fn float(self) -> f32 {
        self.pointer(Format::Float, false)
            .map_or(0., |p| unsafe { p.cast::<f32>().read() })
    }
    pub(crate) unsafe fn array_int(self, index: i32) -> i32 {
        unsafe {
            self.array(index, false)
                .map_or(0, |p| p.cast::<i32>().read())
        }
    }
    pub(crate) unsafe fn set_boolean(self, v: bool) {
        if let Some(p) = self.pointer(Format::Bool, true) {
            unsafe { p.write(u8::from(v)) }
        }
    }
    pub(crate) unsafe fn set_int(self, v: i32) {
        if let Some(p) = self.pointer(Format::Int, true) {
            unsafe { p.cast::<i32>().write(v) }
        }
    }
    pub(crate) unsafe fn set_float(self, v: f32) {
        if let Some(p) = self.pointer(Format::Float, true) {
            unsafe { p.cast::<f32>().write(v) }
        }
    }
    pub(crate) unsafe fn set_array_int(self, index: i32, v: i32) {
        unsafe {
            if let Some(p) = self.array(index, true) {
                p.cast::<i32>().write(v)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_declared_scalar_widths_are_accepted() {
        for id in 0..=12 {
            assert_eq!(Format::scalar(id) == Some(Format::Int), matches!(id, 4 | 8));
            assert_eq!(Format::scalar(id) == Some(Format::Float), id == 10);
            assert_eq!(Format::scalar(id) == Some(Format::Bool), id == 1);
        }
        assert_eq!(Format::scalar(0x40000004), None);
    }
    #[test]
    fn bool_read_as_integer_does_not_touch_its_neighbors() {
        let mut bytes = [1, 0xfa, 0xfb, 0xfc];
        let slot = Slot {
            symbol: Symbol::MISSING,
            constant: false,
            format: Format::Bool,
        };
        let var = Variable(Some((slot, bytes.as_mut_ptr())));
        unsafe {
            assert_eq!(var.int(), 1);
            var.set_boolean(false);
            var.set_float(9.5);
            var.set_int(1234);
            assert_eq!(var.int(), 0);
            Variable(Some((
                Slot {
                    constant: true,
                    ..slot
                },
                bytes.as_mut_ptr(),
            )))
            .set_boolean(true);
        }
        assert_eq!(bytes, [0, 0xfa, 0xfb, 0xfc]);
    }
}
