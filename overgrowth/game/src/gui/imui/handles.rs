//! Shared lifetime and script casts of GUI/IMUI/im_element.h behaviors.
//! Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
use crate::scripting::angelscript::{callable, registration};
use crate::{NULL, Ptr, Storage, c_text};
use std::ffi::CStr;

type Operation = unsafe extern "C" fn(Ptr);
type Factory = unsafe extern "C" fn() -> Ptr;
type Conversion = unsafe extern "C" fn(Ptr) -> Ptr;

#[derive(Clone, Copy)]
enum Family {
    Update,
    Over,
    Click,
}
use Family::*;

impl Family {
    fn name(self) -> &'static CStr {
        match self {
            Update => c"IMUpdateBehavior",
            Over => c"IMMouseOverBehavior",
            Click => c"IMMouseClickBehavior",
        }
    }
    fn factory(self) -> (&'static CStr, Factory) {
        match self {
            Update => (c"IMUpdateBehavior@ f()", new_update),
            Over => (c"IMMouseOverBehavior@ f()", new_over),
            Click => (c"IMMouseClickBehavior@ f()", new_click),
        }
    }

    fn ops(self) -> (Operation, Operation) {
        match self {
            Update => (retain_update, release_update),
            Over => (retain_over, release_over),
            Click => (retain_click, release_click),
        }
    }
}

pub(super) unsafe fn retain<const OFFSET: usize>(object: Ptr) {
    unsafe {
        let count = object.add(OFFSET).cast::<i32>();
        count.write(count.read().wrapping_add(1));
    }
}

pub(super) unsafe fn release<const OFFSET: usize>(object: Ptr, destroy: Operation) {
    unsafe {
        let count = object.add(OFFSET).cast::<i32>();
        let left = count.read().wrapping_sub(1);
        count.write(left);
        if left == 0 {
            destroy(object);
        }
    }
}

// Update and mouse classes place their reference counters and deleting
// destructors at different offsets. Use the actual family on both paths.
macro_rules! lifetime {
    ($make:ident, $kind:ident, $add:ident, $drop:ident, $delete:ident, $offset:expr) => {
        unsafe extern "C" fn $make() -> Ptr {
            unsafe {
                let ptr = super::style::allocate(16);
                super::behavior::$kind::init(ptr);
                ptr
            }
        }
        pub(crate) unsafe extern "C" fn $add(object: Ptr) {
            unsafe { retain::<$offset>(object) }
        }
        pub(crate) unsafe extern "C" fn $drop(object: Ptr) {
            unsafe { release::<$offset>(object, crate::view::delete::$delete) }
        }
    };
}
lifetime!(
    new_update,
    update,
    retain_update,
    release_update,
    im_update,
    12
);
lifetime!(new_over, over, retain_over, release_over, im_mouse, 8);
lifetime!(new_click, click, retain_click, release_click, im_mouse, 8);

struct Derived {
    family: Family,
    class: &'static CStr,
    explicit: &'static CStr,
    implicit: &'static CStr,
}

// Pair each class with its own checked conversion. In the original script
// binding, fixed messages mistakenly shared the show-border downcast.
const DERIVED: &[Derived] = &[
    Derived {
        family: Update,
        class: c"IMFadeIn",
        explicit: c"IMFadeIn@ opCast()",
        implicit: c"IMUpdateBehavior@ opImplCast()",
    },
    Derived {
        family: Update,
        class: c"IMMoveIn",
        explicit: c"IMMoveIn@ opCast()",
        implicit: c"IMUpdateBehavior@ opImplCast()",
    },
    Derived {
        family: Update,
        class: c"IMChangeTextFadeOutIn",
        explicit: c"IMChangeTextFadeOutIn@ opCast()",
        implicit: c"IMUpdateBehavior@ opImplCast()",
    },
    Derived {
        family: Update,
        class: c"IMChangeImageFadeOutIn",
        explicit: c"IMChangeImageFadeOutIn@ opCast()",
        implicit: c"IMUpdateBehavior@ opImplCast()",
    },
    Derived {
        family: Update,
        class: c"IMPulseAlpha",
        explicit: c"IMPulseAlpha@ opCast()",
        implicit: c"IMUpdateBehavior@ opImplCast()",
    },
    Derived {
        family: Update,
        class: c"IMPulseBorderAlpha",
        explicit: c"IMPulseBorderAlpha@ opCast()",
        implicit: c"IMUpdateBehavior@ opImplCast()",
    },
    Derived {
        family: Over,
        class: c"IMMouseOverScale",
        explicit: c"IMMouseOverScale@ opCast()",
        implicit: c"IMMouseOverBehavior@ opImplCast()",
    },
    Derived {
        family: Over,
        class: c"IMMouseOverMove",
        explicit: c"IMMouseOverMove@ opCast()",
        implicit: c"IMMouseOverBehavior@ opImplCast()",
    },
    Derived {
        family: Over,
        class: c"IMMouseOverShowBorder",
        explicit: c"IMMouseOverShowBorder@ opCast()",
        implicit: c"IMMouseOverBehavior@ opImplCast()",
    },
    Derived {
        family: Over,
        class: c"IMMouseOverPulseColor",
        explicit: c"IMMouseOverPulseColor@ opCast()",
        implicit: c"IMMouseOverBehavior@ opImplCast()",
    },
    Derived {
        family: Over,
        class: c"IMMouseOverPulseBorder",
        explicit: c"IMMouseOverPulseBorder@ opCast()",
        implicit: c"IMMouseOverBehavior@ opImplCast()",
    },
    Derived {
        family: Over,
        class: c"IMMouseOverPulseBorderAlpha",
        explicit: c"IMMouseOverPulseBorderAlpha@ opCast()",
        implicit: c"IMMouseOverBehavior@ opImplCast()",
    },
    Derived {
        family: Over,
        class: c"IMFixedMessageOnMouseOver",
        explicit: c"IMFixedMessageOnMouseOver@ opCast()",
        implicit: c"IMMouseOverBehavior@ opImplCast()",
    },
    Derived {
        family: Over,
        class: c"IMMouseOverFadeIn",
        explicit: c"IMMouseOverFadeIn@ opCast()",
        implicit: c"IMMouseOverBehavior@ opImplCast()",
    },
    Derived {
        family: Over,
        class: c"IMMouseOverSound",
        explicit: c"IMMouseOverSound@ opCast()",
        implicit: c"IMMouseOverBehavior@ opImplCast()",
    },
    Derived {
        family: Click,
        class: c"IMFixedMessageOnClick",
        explicit: c"IMFixedMessageOnClick@ opCast()",
        implicit: c"IMMouseClickBehavior@ opImplCast()",
    },
    Derived {
        family: Click,
        class: c"IMSoundOnClick",
        explicit: c"IMSoundOnClick@ opCast()",
        implicit: c"IMMouseClickBehavior@ opImplCast()",
    },
    Derived {
        family: Click,
        class: c"IMFuncOnClick",
        explicit: c"IMFuncOnClick@ opCast()",
        implicit: c"IMMouseClickBehavior@ opImplCast()",
    },
];

// The registered behaviors form three single-inheritance families. The
// base subobject is at offset zero and every concrete type is a leaf.
unsafe extern "C" fn cast<const I: usize, const DOWN: bool>(source: Ptr) -> Ptr {
    if source.is_null() {
        return NULL;
    }
    unsafe {
        if DOWN && source.cast::<*const ()>().read() != super::behavior::IDS[I] {
            return NULL;
        }
        let (add_ref, _) = DERIVED[I].family.ops();
        add_ref(source);
        source
    }
}

const THIS_CALL: u32 = 3;
const CDECL_OBJ_LAST: u32 = 4;
const ADDREF: u32 = 5;
const RELEASE: u32 = 6;

unsafe fn expose(ctx: Ptr, name: &'static CStr, family: Family) {
    let (add_ref, drop_ref) = family.ops();
    for (kind, method) in [(ADDREF, add_ref), (RELEASE, drop_ref)] {
        unsafe {
            let f = std::pin::pin!(Storage::<40>::new(None));
            let callback = f.create(|dst| callable::bound(dst, method as Ptr));
            registration::object_behaviour(
                ctx,
                c_text(name),
                kind,
                c_text(c"void f()"),
                callback,
                THIS_CALL,
            );
        }
    }
}

// Keep constructor, reference count offset and destructor in the same family.
// The legacy click factory returned an update object whose count is at +12,
// while both mouse types hold the count at +8.
pub(super) unsafe fn register_bases(ctx: Ptr) {
    const REF: u32 = 1;
    const FACTORY: u32 = 3;
    const CDECL: u32 = 0;
    for family in [Update, Over, Click] {
        let name = family.name();
        let (signature, make) = family.factory();
        unsafe {
            registration::object_type(ctx, c_text(name), 0, REF);
            let f = std::pin::pin!(Storage::<40>::new(None));
            let callback = f.create(|dst| callable::global(dst, make as Ptr));
            registration::object_behaviour(
                ctx,
                c_text(name),
                FACTORY,
                c_text(signature),
                callback,
                CDECL,
            );
            expose(ctx, name, family);
        }
    }
}

pub(super) fn behavior_handles() {
    unsafe {
        let counts = crate::globals::global_i_mref_count_tracker()
            .add(8)
            .cast::<i32>();
        let before = counts.read();
        let mut vtables = Vec::new();
        for family in [Update, Over, Click] {
            let object = (family.factory().1)();
            let vtable = object.cast::<Ptr>().read();
            assert!(!vtables.contains(&vtable));
            vtables.push(vtable);
            let offset = if matches!(family, Update) { 12 } else { 8 };
            let count = object.add(offset).cast::<i32>();
            assert_eq!(count.read(), 1);
            let (retain, release) = family.ops();
            retain(object);
            assert_eq!(count.read(), 2);
            release(object);
            release(object);
            assert_eq!(counts.read(), before);
        }
    }
}
pub(crate) unsafe fn derived<const I: usize>(ctx: Ptr) {
    unsafe {
        let row = &DERIVED[I];
        for (class, signature, function) in [
            (
                row.family.name(),
                row.explicit,
                cast::<I, true> as Conversion,
            ),
            (row.class, row.implicit, cast::<I, false> as Conversion),
        ] {
            let f = std::pin::pin!(Storage::<40>::new(None));
            let callback = f.create(|dst| callable::global(dst, function as Ptr));
            registration::object_method(
                ctx,
                c_text(class),
                c_text(signature),
                callback,
                CDECL_OBJ_LAST,
            );
        }
        expose(ctx, row.class, row.family);
    }
}

pub(super) fn cloned_buttons_own_their_messages() {
    use super::{factory, message};
    use crate::dispatch::widget::{im_mouse_click_behavior_clone, im_mouse_over_behavior_clone};
    unsafe {
        let counts = crate::globals::global_i_mref_count_tracker()
            .add(8)
            .cast::<i32>();
        let before = counts.read();
        let label = std::pin::pin!(Storage::<32>::new(Some(crate::text::destroy)));
        let name = label.create(|dst| crate::text::from_c(dst, c_text(c"confirm")));
        let button = factory::fixed_message_on_click_int(name, 17);
        let msg = button.add(16).cast::<Ptr>().read();
        assert_eq!(msg.add(104).cast::<i32>().read(), 1);
        // A successful downcast holds one reference. A different click type
        // must fail without modifying the source's reference count.
        assert_eq!(cast::<15, true>(button), button);
        assert!(cast::<16, true>(button).is_null());
        assert_eq!(button.add(8).cast::<i32>().read(), 2);
        release_click(button);
        let copy = im_mouse_click_behavior_clone(button);
        assert_ne!(copy, button);
        assert_eq!(msg.add(104).cast::<i32>().read(), 2);
        release_click(button);
        let remaining = copy.add(16).cast::<Ptr>().read();
        assert_eq!(remaining, msg);
        assert_eq!(message::get_int(remaining, 0), 17);
        release_click(copy);
        let enter = message::create(name);
        let hover = factory::fixed_message_on_mouse_over(enter, NULL, NULL);
        let other = im_mouse_over_behavior_clone(hover);
        let first = other.add(16).cast::<Ptr>().read();
        let last = other.add(32).cast::<Ptr>().read();
        assert_ne!(first, enter);
        assert_ne!(first, last);
        assert!(other.add(24).cast::<Ptr>().read().is_null());
        release_over(hover);
        assert_eq!(crate::text::bytes(first), b"confirm");
        assert_eq!(crate::text::bytes(last), b"confirm");
        release_over(other);
        assert_eq!(counts.read(), before);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    unsafe extern "C" fn destroy(object: Ptr) {
        unsafe { *object += 1 }
    }

    #[test]
    fn final_handle_destroys_once_without_touching_initialized() {
        let mut object = [0, 0, 1, 1i32];
        let p = object.as_mut_ptr().cast::<u8>();
        unsafe {
            retain::<12>(p);
            release::<12>(p, destroy);
            assert_eq!(object, [0, 0, 1, 1]);
            release::<12>(p, destroy);
            assert_eq!(object, [1, 0, 1, 0]);
        }
    }
}
