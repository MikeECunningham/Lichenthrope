//! GUI/IMUI/{im_message,im_element}.h script messages and controller actions.
//! Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
use super::handles::{release, retain};
use crate::view::{elements, vector::Ops};
use crate::{Ptr, text};

const TEXT: usize = 32;
const INTS: usize = 56;
const FLOATS: usize = 80;
const WORD: Ops = Ops::plain(4);

const MESSAGE_SIZE: usize = 112;
const CONTROLLER_SIZE: usize = 56;
const ACTIONS: usize = 6;

pub(super) unsafe fn track(name: &'static std::ffi::CStr, add: bool) {
    use super::im_support as tracker;
    unsafe {
        let storage = std::pin::pin!(crate::Storage::<32>::new(Some(text::destroy)));
        let key = storage.create(|dst| text::from_c(dst, crate::c_text(name)));
        let counts = crate::globals::global_i_mref_count_tracker();
        if add {
            tracker::im_reference_count_tracker_add_ref_count_object(counts, key);
        } else {
            tracker::im_reference_count_tracker_remove_ref_count_object(counts, key);
        }
    }
}

// The script ABI exposes the fields, so the layout checks live beside the
// registrations. Objects start with a single reference owned by the caller.
pub(crate) unsafe extern "C" fn create(name: Ptr) -> Ptr {
    unsafe {
        let dst = super::style::allocate(MESSAGE_SIZE);
        text::copy(dst, name);
        for offset in [TEXT, INTS, FLOATS] {
            crate::view::owners::vector(dst.add(offset));
        }
        dst.add(104).cast::<i32>().write(1);
        track(c"Message", true);
        dst
    }
}
unsafe extern "C" fn delete(this: Ptr) {
    unsafe {
        track(c"Message", false);
        WORD.free(this.add(FLOATS));
        WORD.free(this.add(INTS));
        crate::view::records::TEXT.free(this.add(TEXT));
        text::destroy(this);
        super::style::delete(this, MESSAGE_SIZE);
    }
}

pub(super) unsafe extern "C" fn create_controller() -> Ptr {
    unsafe {
        let dst = super::style::allocate(CONTROLLER_SIZE);
        initialize_controller(dst);
        dst
    }
}
unsafe extern "C" fn delete_controller(this: Ptr) {
    unsafe {
        release_controller(this);
        super::style::delete(this, CONTROLLER_SIZE);
    }
}

pub(super) unsafe fn initialize_controller(dst: Ptr) {
    unsafe {
        dst.write_bytes(0, CONTROLLER_SIZE);
        dst.add(52).cast::<i32>().write(1);
        track(c"CItem", true);
    }
}

pub(super) unsafe fn release_controller(this: Ptr) {
    unsafe {
        track(c"CItem", false);
        for i in 0..ACTIONS {
            let action = this.cast::<Ptr>().add(i).read();
            if !action.is_null() {
                release_message(action);
            }
        }
    }
}

pub(crate) unsafe extern "C" fn add_ref(this: Ptr) {
    unsafe { retain::<104>(this) }
}
pub(crate) unsafe extern "C" fn release_message(this: Ptr) {
    unsafe { release::<104>(this, delete) }
}
pub(super) unsafe extern "C" fn controller_add_ref(this: Ptr) {
    unsafe { retain::<52>(this) }
}
pub(super) unsafe extern "C" fn controller_release(this: Ptr) {
    unsafe { release::<52>(this, delete_controller) }
}

pub(super) unsafe fn duplicate(this: Ptr) -> Ptr {
    // The name is the first member. The new owner has three empty vectors.
    unsafe {
        let out = create(this);
        crate::view::records::TEXT.init_copy(out.add(TEXT), this.add(TEXT));
        WORD.init_copy(out.add(INTS), this.add(INTS));
        WORD.init_copy(out.add(FLOATS), this.add(FLOATS));
        out
    }
}

macro_rules! parameter {
    ($ty:ty, $make:ident, $add:ident, $num:ident, $offset:ident, $size:literal, $insert:expr) => {
        pub(super) unsafe extern "C" fn $make(name: Ptr, value: $ty) -> Ptr {
            unsafe {
                let out = create(name);
                $add(out, value);
                out
            }
        }
        pub(super) unsafe extern "C" fn $add(this: Ptr, value: $ty) {
            unsafe { ($insert)(this.add($offset), value) }
        }
        pub(super) unsafe extern "C" fn $num(this: Ptr) -> i32 {
            unsafe { elements::<$size>(this.add($offset)).len() as i32 }
        }
    };
}
parameter!(i32, make_int, add_int, num_ints, INTS, 4, |v, value| WORD
    .construct(v, |dst| dst.cast::<i32>().write(value)));
parameter!(
    f32,
    make_float,
    add_float,
    num_floats,
    FLOATS,
    4,
    |v, value| WORD.construct(v, |dst| dst.cast::<f32>().write(value))
);
parameter!(
    Ptr,
    make_string,
    add_string,
    num_strings,
    TEXT,
    32,
    |v, value| crate::view::records::TEXT.push(v, value)
);

unsafe fn param<const STRIDE: usize>(owner: Ptr, index: i32) -> Option<Ptr> {
    let range = unsafe { elements::<STRIDE>(owner) };
    let i = u64::try_from(index).ok()?;
    (i < range.len()).then(|| range.get(i))
}
pub(super) unsafe extern "C" fn get_int(this: Ptr, index: i32) -> i32 {
    unsafe { param::<4>(this.add(INTS), index).map_or(0, |p| p.cast::<i32>().read()) }
}
pub(super) unsafe extern "C" fn get_float(this: Ptr, index: i32) -> f32 {
    unsafe { param::<4>(this.add(FLOATS), index).map_or(0., |p| p.cast::<f32>().read()) }
}
pub(super) unsafe extern "C" fn get_string(out: Ptr, this: Ptr, index: i32) -> Ptr {
    unsafe {
        match param::<32>(this.add(TEXT), index) {
            Some(p) => text::copy(out, p),
            None => text::empty(out),
        }
        out
    }
}

// Each slot owns one AngelScript handle. A caller transfers its reference
// even if the new message aliases an existing action in this item.
unsafe fn set(this: Ptr, index: usize, value: Ptr) {
    unsafe {
        let previous = this.cast::<Ptr>().add(index).replace(value);
        if !previous.is_null() {
            release_message(previous);
        }
    }
}
pub(super) unsafe extern "C" fn set_message(this: Ptr, message: Ptr) {
    unsafe { set(this, 0, message) }
}
pub(super) unsafe extern "C" fn set_message_on_select(this: Ptr, message: Ptr) {
    unsafe { set(this, 1, message) }
}
pub(super) unsafe extern "C" fn set_messages(
    this: Ptr,
    message: Ptr,
    select: Ptr,
    left: Ptr,
    right: Ptr,
    up: Ptr,
    down: Ptr,
) {
    for (index, incoming) in [message, select, left, right, up, down]
        .into_iter()
        .enumerate()
    {
        if !incoming.is_null() {
            unsafe { set(this, index, incoming) }
        }
    }
}
pub(super) unsafe extern "C" fn get_message<const SLOT: usize>(this: Ptr) -> Ptr {
    unsafe {
        let action = this.cast::<Ptr>().add(SLOT).read();
        if !action.is_null() {
            add_ref(action);
        }
        action
    }
}
pub(super) unsafe extern "C" fn is_active(this: Ptr) -> bool {
    (0..ACTIONS).any(|i| unsafe { !this.cast::<Ptr>().add(i).read().is_null() })
}

use super::handles::{behavior_handles, cloned_buttons_own_their_messages};
crate::diagnostics::suite!(
    "IMUI",
    controller_owns_each_action,
    behavior_handles,
    cloned_buttons_own_their_messages
);

fn controller_owns_each_action() {
    unsafe {
        let total = crate::globals::global_i_mref_count_tracker()
            .add(8)
            .cast::<i32>();
        let before = total.read();
        let storage = std::pin::pin!(crate::Storage::<32>::new(Some(text::destroy)));
        let name = storage
            .create(|dst| text::from_c(dst, crate::c_text(c"switch to next controller seat")));
        let msg = make_string(name, name);
        add_int(msg, -74);
        add_float(msg, 4.75);
        let copy = duplicate(msg);
        let item = create_controller();
        assert!(!is_active(item));
        for _ in 1..ACTIONS {
            add_ref(msg);
        }
        set_messages(item, msg, msg, msg, msg, msg, msg);
        assert!(is_active(item));
        let kept = get_message::<5>(item);
        set_message(item, copy);
        controller_release(item);
        assert_eq!(total.read(), before + 1);
        assert_eq!(get_int(kept, 0), -74);
        assert_eq!(get_float(kept, 0), 4.75);
        let value = std::pin::pin!(crate::Storage::<32>::new(Some(text::destroy)));
        let value = value.create(|out| {
            get_string(out, kept, 0);
        });
        release_message(kept);
        assert!(text::equal(name, value));
        assert_eq!(total.read(), before);
    }
}
