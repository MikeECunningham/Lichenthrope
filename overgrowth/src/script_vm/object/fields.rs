//! Reflected script properties. Altered from AngelScript 2.32
//! as_scriptobject.cpp. Copyright (c) 2003–2017 Andreas Jonsson, see ../LICENSE.
use super::*;

use crate::as_scriptengine::as_c_script_engine_get_type_id_from_data_type as data_type_id;
use crate::as_string::address_const as name_of;
use crate::as_scriptengine::as_c_script_engine_gc_enum_callback as edge;
use crate::behavior::global;
use crate::behavior::global_arg as template;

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

pub(super) unsafe extern "C" fn len(obj: Ptr) -> u32 {
    unsafe { array(class(obj), FIELDS).1 }
}

unsafe fn descriptor(obj: Ptr, index: u32) -> Option<Ptr> {
    unsafe {
        let (data, n) = array(class(obj), FIELDS);
        (index < n).then(|| data.cast::<Ptr>().add(index as usize).read())
    }
}

pub(super) unsafe extern "C-unwind" fn property_type(obj: Ptr, index: u32) -> i32 {
    unsafe {
        descriptor(obj, index).map_or(-5, |raw| data_type_id(engine_of(obj), raw.add(FIELD_TYPE)))
    }
}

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

unsafe fn free_member(_obj: Ptr, data: Ptr, ty: Ptr, engine: Ptr) {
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

pub(crate) unsafe extern "C-unwind" fn enumerate(obj: Ptr, engine: Ptr) {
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

pub(crate) unsafe extern "C-unwind" fn unlink(obj: Ptr, engine: Ptr) {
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
