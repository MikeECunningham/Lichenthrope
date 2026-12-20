//! Reflected script properties. Altered from AngelScript 2.32
//! as_scriptobject.cpp. Copyright (c) 2003–2017 Andreas Jonsson, see ../LICENSE.
use super::*;

unsafe extern "C-unwind" {
    #[link_name = "_ZNK15asCScriptEngine21GetTypeIdFromDataTypeERK11asCDataType"]
    fn data_type_id(engine: Ptr, data_type: Ptr) -> i32;
    #[link_name = "_ZNK9asCString9AddressOfEv"]
    fn name_of(name: Ptr) -> Ptr;
    #[link_name = "_ZN15asCScriptEngine14GCEnumCallbackEPv"]
    fn edge(engine: Ptr, object: Ptr);
    #[link_name = "_ZNK15asCScriptEngine24CallGlobalFunctionRetPtrEi"]
    fn global(engine: Ptr, id: i32) -> Ptr;
    #[link_name = "_ZNK15asCScriptEngine24CallGlobalFunctionRetPtrEiPv"]
    fn template(engine: Ptr, id: i32, arg: Ptr) -> Ptr;
}

#[derive(Clone, Copy)]
pub(super) struct Property {
    pub slot: Ptr,
    pub offset: usize,
    pub ty: Type,
}

impl Property {
    pub fn object(self) -> bool {
        self.ty.flags & (REF | VALUE | LIST) != 0 && !self.function()
    }
    pub fn function(self) -> bool {
        self.ty.flags & FUNCDEF != 0
    }
    pub fn indirect(self) -> bool {
        self.ty.reference || self.ty.flags & REF != 0
    }
    pub unsafe fn value(self) -> Ptr {
        if self.indirect() || self.function() {
            unsafe { self.slot.cast::<Ptr>().read_unaligned() }
        } else {
            self.slot
        }
    }
    unsafe fn release_function(self) {
        unsafe {
            let value = self.value();
            if !value.is_null() {
                lich_as_release_function(value);
                self.slot.cast::<Ptr>().write_unaligned(NULL);
            }
        }
    }
}

#[unsafe(export_name = "_ZNK15asCScriptObject16GetPropertyCountEv")]
pub(super) unsafe extern "C" fn len(obj: Ptr) -> u32 {
    unsafe { array(class(obj), FIELDS).1 }
}

unsafe fn descriptor(obj: Ptr, index: u32) -> Option<Ptr> {
    unsafe {
        let (data, n) = array(class(obj), FIELDS);
        (index < n).then(|| data.cast::<Ptr>().add(index as usize).read())
    }
}

#[unsafe(export_name = "_ZNK15asCScriptObject17GetPropertyTypeIdEj")]
pub(super) unsafe extern "C-unwind" fn property_type(obj: Ptr, index: u32) -> i32 {
    unsafe {
        descriptor(obj, index).map_or(-5, |raw| data_type_id(engine_of(obj), raw.add(FIELD_TYPE)))
    }
}

#[unsafe(export_name = "_ZNK15asCScriptObject15GetPropertyNameEj")]
pub(super) unsafe extern "C-unwind" fn property_name(obj: Ptr, index: u32) -> Ptr {
    unsafe { descriptor(obj, index).map_or(NULL, |raw| name_of(raw.add(FIELD_NAME))) }
}

pub(super) unsafe fn property(obj: Ptr, index: u32) -> Option<Property> {
    unsafe {
        let d = descriptor(obj, index)?;
        let offset = field::<i32>(d, FIELD_OFFSET) as usize;
        let ty = Type::read(d.add(FIELD_TYPE));
        Some(Property {
            slot: obj.add(offset),
            offset,
            ty,
        })
    }
}

#[unsafe(export_name = "_ZN15asCScriptObject20GetAddressOfPropertyEj")]
pub(super) unsafe extern "C" fn address(obj: Ptr, index: u32) -> Ptr {
    unsafe {
        let Some(p) = property(obj, index) else {
            return NULL;
        };
        if p.object() && !p.ty.handle {
            p.value()
        } else {
            p.slot
        }
    }
}

pub(super) unsafe fn initialize(obj: Ptr, engine: Ptr) {
    unsafe {
        for i in 0..len(obj) {
            let Some(p) = property(obj, i) else { break };
            if p.object() && !p.ty.handle && p.indirect() {
                let sub = allocate(obj, p.ty.info, engine);
                p.slot.cast::<Ptr>().write_unaligned(sub);
            }
        }
    }
}

#[unsafe(export_name = "_ZN15asCScriptObject27AllocateUninitializedObjectEP13asCObjectTypeP15asCScriptEngine")]
unsafe extern "C-unwind" fn allocate(_obj: Ptr, ty: Ptr, engine: Ptr) -> Ptr {
    unsafe {
        let flags = field::<u32>(ty, FLAGS);
        if flags & SCRIPT_OBJECT != 0 {
            let sub = alloc(engine, ty);
            if !sub.is_null() {
                uninitialized(ty, sub);
            }
            sub
        } else if flags & TEMPLATE != 0 {
            template(engine, field(ty, CTOR), ty)
        } else if flags & REF != 0 {
            global(engine, field(ty, FACTORY))
        } else {
            let sub = alloc(engine, ty);
            let id = field::<i32>(ty, CTOR);
            if id != 0 && !sub.is_null() {
                method(engine, sub, id);
            }
            sub
        }
    }
}

#[unsafe(export_name = "_ZN15asCScriptObject10FreeObjectEPvP13asCObjectTypeP15asCScriptEngine")]
unsafe extern "C-unwind" fn free_member(_obj: Ptr, data: Ptr, ty: Ptr, engine: Ptr) {
    unsafe {
        let by_ref = field::<u32>(ty, FLAGS) & REF != 0;
        let id = field::<i32>(ty, if by_ref { RELEASE } else { DESTRUCT });
        if id != 0 {
            method(engine, data, id);
        }
        if !by_ref {
            free(engine, data);
        }
    }
}

pub(super) unsafe fn destroy(obj: Ptr, engine: Ptr) {
    unsafe {
        // Release owned properties in reverse construction order.
        for i in (0..len(obj)).rev() {
            let Some(p) = property(obj, i) else { continue };
            if p.function() {
                p.release_function();
            } else if p.object() {
                if p.indirect() {
                    let data = p.value();
                    if !data.is_null() {
                        free_member(obj, data, p.ty.info, engine);
                        p.slot.cast::<Ptr>().write_unaligned(NULL);
                    }
                } else {
                    let id = field::<i32>(p.ty.info, DESTRUCT);
                    if id != 0 {
                        method(engine, p.slot, id);
                    }
                }
            }
        }
    }
}

#[unsafe(export_name = "_ZN15asCScriptObject14EnumReferencesEP15asIScriptEngine")]
unsafe extern "C-unwind" fn enumerate(obj: Ptr, engine: Ptr) {
    unsafe {
        for i in 0..len(obj) {
            let Some(p) = property(obj, i) else { break };
            if p.object() || p.function() {
                let target = p.value();
                if !target.is_null() {
                    edge(engine, target);
                }
            }
        }
    }
}

#[unsafe(export_name = "_ZN15asCScriptObject17ReleaseAllHandlesEP15asIScriptEngine")]
unsafe extern "C-unwind" fn unlink(obj: Ptr, engine: Ptr) {
    unsafe {
        for i in 0..len(obj) {
            let Some(p) = property(obj, i) else { break };
            if p.function() {
                p.release_function();
            } else if p.object() && p.ty.handle {
                let target = p.slot.cast::<Ptr>().read_unaligned();
                if !target.is_null() {
                    let id = field::<i32>(p.ty.info, RELEASE);
                    if id != 0 {
                        method(engine, target, id);
                    }
                    p.slot.cast::<Ptr>().write_unaligned(NULL);
                }
            }
        }
    }
}
