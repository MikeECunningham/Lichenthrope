// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
//! Lifetime and native method registration for the attack XML accessor.
//! The VM owns the getter through its reference count, independently of
//! whether there is an asset loaded in its handle.
use crate::{
    NULL, Ptr, Storage,
    asset::{assetmanager::sync::attack, assetref},
    c_text,
    globals::global_active_context_stack,
    internal::printing::fatal_s,
    main::engine::{engine_get_asset_manager, engine_instance},
    scripting::angelscript::{ascontext::*, callable},
    text, view,
};
use lichenthrope_storage::release as deallocate;
#[path = "../../../src/attack_script.rs"]
mod getter;
use assetref::{assign as assign_asset, release as release_asset};
use attack::init as reference;

pub(crate) unsafe fn init(p: Ptr) {
    unsafe { getter::init(p) }
}

unsafe extern "C" fn factory() -> Ptr {
    unsafe { crate::view::factory::attack_script_getter() }
}
pub(crate) unsafe extern "C" fn delete(getter: Ptr) {
    if !getter.is_null() {
        unsafe {
            destroy(getter);
            deallocate(getter, size_of::<getter::Getter>());
        }
    }
}
pub(crate) unsafe extern "C" fn destroy(getter: Ptr) {
    unsafe { getter::clear(getter) }
}

pub(crate) unsafe fn assign(dst: Ptr, src: Ptr) -> Ptr {
    unsafe { getter::assign(dst, src) }
}

pub(crate) unsafe fn load(object: Ptr, path: Ptr) -> bool {
    // AngelScript stacks are word-aligned. A path temporary need not have native pointer alignment.
    unsafe { getter::load(object, text::bytes(path)) }
}

unsafe fn open(reference: Ptr, data: &[u8]) {
    unsafe {
        let name = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
        let path =
            name.create(|dst| text::from_bytes(dst, data.as_ptr().cast_mut(), data.len() as u64));
        let group = std::pin::pin!(Storage::<16>::new(Some(assetref::release)));
        let asset =
            group.create(|p| attack::open(p, engine_get_asset_manager(engine_instance()), path));
        assetref::assign(reference, asset);
    }
}

unsafe extern "C" fn load_checked(getter: Ptr, path: Ptr) {
    unsafe {
        if load(getter, path) {
            return;
        }
        let stack = global_active_context_stack();
        let trace = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
        let message = if view::deque::empty(stack) {
            c_text(c"")
        } else {
            let top = view::deque_ops::objects_movementobject_stack_top(stack)
                .cast::<Ptr>()
                .read();
            let frames = trace.create(|dst| as_context_get_callstack(dst, top));
            view::characters(frames).first
        };
        fatal_s(
            c_text(c"Error"),
            c_text(c"Attempting to load attack with empty path\n Called from:\n%s"),
            message,
        );
    }
}

const OBJECT: &std::ffi::CStr = c"AttackScriptGetter";
const REFERENCE_TYPE: u32 = 1;
const FACTORY: u32 = 3;
const ADD_REF: u32 = 5;
const RELEASE: u32 = 6;
const CDECL: u32 = 0;
const THISCALL: u32 = 3;
const OBJECT_FIRST: u32 = 5;

unsafe fn method(ctx: Ptr, declaration: Ptr, function: Ptr) {
    unsafe {
        let slot = std::pin::pin!(Storage::<40>::new(None));
        let member = slot.create(|p| callable::bound(p, function));
        as_context_register_object_method(ctx, c_text(OBJECT), declaration, member, THISCALL, NULL);
    }
}

pub(crate) unsafe fn register(ctx: Ptr) {
    unsafe {
        let name = c_text(OBJECT);
        as_context_register_object_type(
            ctx,
            name,
            0,
            REFERENCE_TYPE,
            c_text(c"Used to query information from an attack xml file"),
        );
        for (kind, declaration, function) in [
            (FACTORY, c"AttackScriptGetter@ f()", factory as *const ()),
            (
                ADD_REF,
                c"void AttackScriptGetter()",
                getter::retain as *const (),
            ),
            (
                RELEASE,
                c"void AttackScriptGetter()",
                getter::release as *const (),
            ),
        ] {
            let slot = std::pin::pin!(Storage::<40>::new(None));
            let (callback, abi) = if kind == FACTORY {
                (slot.create(|p| callable::global(p, function as Ptr)), CDECL)
            } else {
                (
                    slot.create(|p| callable::bound(p, function as Ptr)),
                    THISCALL,
                )
            };
            as_context_register_object_behaviour(
                ctx,
                name,
                kind,
                c_text(declaration),
                callback,
                abi,
                NULL,
            );
        }
        let slot = std::pin::pin!(Storage::<40>::new(None));
        let callback = slot.create(|p| callable::global(p, load_checked as *const () as Ptr));
        as_context_register_object_method(
            ctx,
            name,
            c_text(c"void Load(const string &in path)"),
            callback,
            OBJECT_FIRST,
            c_text(c"Load an attack XML asset"),
        );
        for &(declaration, function) in getter::METHODS {
            method(ctx, c_text(declaration), function as Ptr);
        }
        as_context_docs_close_brace(ctx);

        // The script compiler stores the addresses. They have to outlive
        // every context, including later contexts created by level changes.
        static CONSTANTS: [i32; 6] = [0, 1, 2, 0, 1, 2];
        let names = [
            c"const int _high",
            c"const int _medium",
            c"const int _low",
            c"const int _right",
            c"const int _front",
            c"const int _left",
        ];
        for (name, value) in names.into_iter().zip(&CONSTANTS) {
            as_context_register_global_property(
                ctx,
                c_text(name),
                std::ptr::from_ref(value).cast_mut().cast(),
                NULL,
            );
        }
    }
}

pub(crate) unsafe fn load_checkpoint(getter: Ptr, key: &[u8]) -> bool {
    unsafe { getter::load(getter, key) }
}
