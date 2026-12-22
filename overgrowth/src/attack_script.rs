// Copyright 2022 Wolfire Games LLC
// SPDX-License-Identifier: Apache-2.0
//! Game/attackscript.cpp. Actor scripts and animation share the asset held
//! by an AttackRef. Scripts retain the original path, including a mirror
//! suffix, while the asset manager resolves the unmirrored data.
use crate::movement::Vec3;
use crate::{EngineText as Text, Ptr};
use std::mem::{MaybeUninit, offset_of};

#[repr(C)]
struct Reference {
    vtable: *const (),
    data: *const Attack,
}
#[repr(C)]
pub(super) struct Getter {
    reference: Reference,
    mirror: bool,
    path: Text,
    refs: i32,
}
#[repr(C)]
struct Attack {
    base: [MaybeUninit<u8>; 56],
    special: Text,
    unblocked: Text,
    blocked: Text,
    throw: Text,
    thrown: Text,
    counter: Text,
    height: i32,
    direction: i32,
    swap: u8,
    blocked_swap: u8,
    unblockable: u8,
    flesh: u8,
    mobile: u8,
    layer: u8,
    alternate: Text,
    reaction: Text,
    impact: Vec3,
    sharp: [f32; 2],
    block: [f32; 2],
    damage: [f32; 2],
    force: [f32; 2],
    material: Text,
    cut: Vec3,
    has_cut: u8,
    cut_type: i32,
    has_stab: u8,
    stab: Vec3,
    stab_type: i32,
}
const _: () = {
    assert!(size_of::<Getter>() == 64 && offset_of!(Getter, path) == 24);
    assert!(
        size_of::<Attack>() == 448
            && offset_of!(Attack, material) == 376
            && offset_of!(Attack, stab_type) == 444
    );
};
impl Getter {
    fn asset(&self) -> Option<&Attack> {
        // The getter retains the asset for the lifetime of this borrow.
        unsafe { self.reference.data.as_ref() }
    }
}

/// The asset reference and short string must be constructed in their
/// final locations. Script and actor allocations use this same layout.
pub(super) unsafe fn init(out: Ptr) {
    let dst = out.cast::<Getter>();
    unsafe {
        super::reference((&raw mut (*dst).reference).cast());
        Text::create(&raw mut (*dst).path, b"");
        (*dst).mirror = false;
        (*dst).refs = 1;
    }
}

pub(super) unsafe fn clear(dst: Ptr) {
    let getter = dst.cast::<Getter>();
    unsafe {
        crate::text::destroy((&raw mut (*getter).path).cast());
        super::release_asset((&raw mut (*getter).reference).cast());
    }
}

/// The engine transfers the script count along with the asset and path.
pub(super) unsafe fn assign(dst: Ptr, src: Ptr) -> Ptr {
    if dst != src {
        unsafe {
            let src = &*src.cast::<Getter>();
            let dst = &mut *dst.cast::<Getter>();
            super::assign_asset(
                (&raw mut dst.reference).cast(),
                (&raw const src.reference).cast_mut().cast(),
            );
            dst.mirror = src.mirror;
            dst.path.set(src.path.bytes());
            dst.refs = src.refs;
        }
    }
    dst
}

pub(super) extern "C" fn retain(this: &mut Getter) {
    this.refs = this.refs.wrapping_add(1)
}
pub(super) unsafe extern "C" fn release(this: *mut Getter) {
    unsafe {
        (*this).refs -= 1;
        if (*this).refs == 0 {
            super::delete(this.cast())
        }
    }
}
pub(super) unsafe fn load(p: Ptr, name: &[u8]) -> bool {
    let this = unsafe { &mut *p.cast::<Getter>() };
    if name.is_empty() {
        return false;
    }
    this.path.set(name);
    let normal = name.strip_suffix(b" m");
    this.mirror = normal.is_some();
    let asset = normal.unwrap_or(name);
    unsafe { super::open((&raw mut this.reference).cast(), asset) }
    true
}

pub(super) unsafe extern "C" fn path(
    out: *mut crate::text::ScriptText,
    this: &Getter,
) -> *mut crate::text::ScriptText {
    unsafe { crate::text::ScriptText::create(out, this.path.bytes()) }
}
pub(super) unsafe extern "C" fn reaction(
    out: *mut crate::text::ScriptText,
    this: &Getter,
) -> *mut crate::text::ScriptText {
    let Some(asset) = this.asset() else {
        return unsafe { crate::text::ScriptText::create(out, b"") };
    };
    let s = asset.reaction.bytes();
    if this.mirror && asset.direction != 1 {
        unsafe { crate::text::ScriptText::create(out, &[s, b" m"].concat()) }
    } else {
        unsafe { crate::text::ScriptText::create(out, s) }
    }
}
pub(super) extern "C" fn impact(this: &Getter) -> Vec3 {
    let Some(a) = this.asset() else {
        return Vec3::default();
    };
    let mut d = a.impact;
    if this.mirror {
        d.0 = -d.0
    }
    d
}
pub(super) extern "C" fn is_throw(this: &Getter) -> i32 {
    i32::from(
        this.asset()
            .is_some_and(|a| !a.throw.bytes().is_empty() || !a.thrown.bytes().is_empty()),
    )
}
pub(super) extern "C" fn mirrored(this: &Getter) -> i32 {
    this.mirror.into()
}

macro_rules! field {
    ($name:ident, $kind:ty, $missing:expr) => {
        pub(super) extern "C" fn $name(this: &Getter) -> $kind {
            this.asset().map_or($missing, |a| a.$name.into())
        }
    };
}
macro_rules! text {
    ($name:ident) => {
        pub(super) unsafe extern "C" fn $name(
            out: *mut crate::text::ScriptText,
            this: &Getter,
        ) -> *mut crate::text::ScriptText {
            let value = this.asset().map_or(&[][..], |a| a.$name.bytes());
            unsafe { crate::text::ScriptText::create(out, value) }
        }
    };
}
macro_rules! sample {
    ($name:ident) => {
        pub(super) extern "C" fn $name(this: &Getter) -> f32 {
            let Some(a) = this.asset() else { return 0. };
            let [lo, hi] = a.$name;
            crate::random::attack_range(lo, hi)
        }
    };
}
text!(unblocked);
text!(blocked);
text!(throw);
text!(thrown);
text!(counter);
text!(special);
text!(alternate);
text!(material);
field!(height, i32, 1);
field!(direction, i32, 1);
field!(swap, i32, 0);
field!(blocked_swap, i32, 0);
field!(unblockable, i32, 0);
field!(flesh, i32, 0);
field!(mobile, i32, 0);
field!(layer, i32, 0);
field!(cut_type, i32, 0);
field!(stab_type, i32, 0);
field!(cut, Vec3, Vec3::default());
field!(stab, Vec3, Vec3::default());
pub(super) extern "C" fn has_cut(this: &Getter) -> bool {
    this.asset().is_some_and(|a| a.has_cut != 0)
}
pub(super) extern "C" fn has_stab(this: &Getter) -> bool {
    this.asset().is_some_and(|a| a.has_stab != 0)
}
sample!(block);
sample!(sharp);
sample!(damage);
sample!(force);

// Keep the exact script declaration order. The registration code handles
// member descriptors while each address comes from the actual Rust method.
pub(super) const METHODS: &[(&std::ffi::CStr, *const ())] = &[
    (c"string GetPath()", path as *const ()),
    (c"string GetSpecial()", special as *const ()),
    (c"string GetUnblockedAnimPath()", unblocked as *const ()),
    (c"string GetBlockedAnimPath()", blocked as *const ()),
    (c"string GetThrowAnimPath()", throw as *const ()),
    (c"string GetThrownAnimPath()", thrown as *const ()),
    (c"string GetThrownCounterAnimPath()", counter as *const ()),
    (c"int IsThrow()", is_throw as *const ()),
    (c"int GetHeight()", height as *const ()),
    (c"vec3 GetCutPlane()", cut as *const ()),
    (c"int GetCutPlaneType()", cut_type as *const ()),
    (c"bool HasCutPlane()", has_cut as *const ()),
    (c"vec3 GetStabDir()", stab as *const ()),
    (c"int GetStabDirType()", stab_type as *const ()),
    (c"bool HasStabDir()", has_stab as *const ()),
    (c"int GetDirection()", direction as *const ()),
    (c"int GetSwapStance()", swap as *const ()),
    (c"int GetSwapStanceBlocked()", blocked_swap as *const ()),
    (c"int GetUnblockable()", unblockable as *const ()),
    (c"int GetFleshUnblockable()", flesh as *const ()),
    (c"int GetAsLayer()", layer as *const ()),
    (c"string GetAlternate()", alternate as *const ()),
    (c"string GetReactionPath()", reaction as *const ()),
    (c"string GetMaterialEvent()", material as *const ()),
    (c"vec3 GetImpactDir()", impact as *const ()),
    (c"float GetBlockDamage()", block as *const ()),
    (c"float GetSharpDamage()", sharp as *const ()),
    (c"float GetDamage()", damage as *const ()),
    (c"float GetForce()", force as *const ()),
    (c"int GetMirrored()", mirrored as *const ()),
    (c"int GetMobile()", mobile as *const ()),
];
