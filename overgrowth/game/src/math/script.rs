//! AngelScript's global operators receive native vector references and return
//! small aggregates by value. Use C layout here (including for float3), never
//! the out pointer used by the engine's internal value operations.
//! Based on Wolfire Games' vec2math.h, ivec2math.h, vec3math.h and asfuncs.cpp.
//! Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
use crate::{Ptr, view::Components as V};

pub(crate) extern "C" fn sqrtf(value: f32) -> f32 {
    value.sqrt()
}

pub(crate) extern "C" fn ceilf(value: f32) -> f32 {
    value.ceil()
}

pub(crate) extern "C" fn fabsf(value: f32) -> f32 {
    value.abs()
}

pub(crate) extern "C" fn floorf(value: f32) -> f32 {
    value.floor()
}

macro_rules! binary {
    ($op:ident, $assign:ident, $rhs:ty, $value:expr) => {
        pub(crate) unsafe extern "C" fn $op<const N: usize>(a: Ptr, b: $rhs) -> V<N> {
            unsafe { V::<N>::load(a).$op($value(b)) }
        }
        pub(crate) unsafe extern "C" fn $assign<const N: usize>(a: Ptr, b: $rhs) -> Ptr {
            // a and b may be the same script object.
            unsafe { $op::<N>(a, b).store(a) }
        }
    };
}
binary!(add, add_assign, Ptr, V::load);
binary!(sub, sub_assign, Ptr, V::load);
binary!(mul, mul_assign, f32, V::splat);
binary!(div, div_assign, f32, V::splat);

pub(crate) unsafe extern "C" fn equal<const N: usize>(a: Ptr, b: Ptr) -> bool {
    crate::abi_bool::canonical(unsafe { V::<N>::load(a).0 == V::<N>::load(b).0 })
}
pub(crate) unsafe extern "C" fn product(a: Ptr, b: Ptr) -> V<3> {
    unsafe { V::<3>::load(a).mul(V::load(b)) }
}
pub(crate) unsafe extern "C" fn scale<const N: usize>(s: f32, a: Ptr) -> V<N> {
    unsafe { mul(a, s) }
}
pub(crate) unsafe extern "C" fn length_squared<const N: usize>(a: Ptr) -> f32 {
    unsafe { V::<N>::load(a).length_squared() }
}
pub(crate) unsafe extern "C" fn length<const N: usize>(a: Ptr) -> f32 {
    unsafe { length_squared::<N>(a).sqrt() }
}
pub(crate) unsafe extern "C" fn dot<const N: usize>(a: Ptr, b: Ptr) -> f32 {
    unsafe { V::<N>::load(a).dot(V::load(b)) }
}
pub(crate) unsafe extern "C" fn distance_squared<const N: usize>(a: Ptr, b: Ptr) -> f32 {
    unsafe { sub::<N>(a, b).length_squared() }
}
pub(crate) unsafe extern "C" fn distance<const N: usize>(a: Ptr, b: Ptr) -> f32 {
    unsafe { distance_squared::<N>(a, b).sqrt() }
}
pub(crate) unsafe extern "C" fn xz_distance_squared(a: Ptr, b: Ptr) -> f32 {
    unsafe { sub::<3>(a, b).xz_length_squared() }
}
pub(crate) unsafe extern "C" fn xz_distance(a: Ptr, b: Ptr) -> f32 {
    unsafe { xz_distance_squared(a, b).sqrt() }
}
pub(crate) unsafe extern "C" fn normalize<const N: usize>(a: Ptr) -> V<N> {
    let v = unsafe { V::<N>::load(a) };
    let sq = v.length_squared();
    // vec2's original zero check read a nonexistent third component.
    // Check both actual coordinates. vec3 instead tests the squared length.
    let zero = if N == 2 { v.0 == [0.; N] } else { sq == 0. };
    if zero {
        V::splat(0.)
    } else {
        v.div(V::splat(sq.sqrt()))
    }
}
pub(crate) unsafe extern "C" fn cross(a: Ptr, b: Ptr) -> V<3> {
    unsafe { V::<3>::load(a).cross(V::load(b)) }
}
pub(crate) unsafe extern "C" fn reflect<const N: usize>(a: Ptr, normal: Ptr) -> V<N> {
    let (v, n) = unsafe { (V::<N>::load(a), V::load(normal)) };
    v.sub(n.mul(V::splat(2. * v.dot(n))))
}
pub(crate) extern "C" fn mix<const N: usize>(a: V<N>, b: V<N>, t: f32) -> V<N> {
    // ASMix interpolates W as well, unlike spatial vec4 arithmetic.
    V(std::array::from_fn(|i| a.0[i] * (1. - t) + b.0[i] * t))
}

#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct I2([i32; 2]);

macro_rules! integer {
    ($op:ident, $assign:ident, $rhs:ty, $b:ident, $components:expr, $method:ident) => {
        pub(crate) unsafe extern "C" fn $op(a: Ptr, $b: $rhs) -> I2 {
            let x = unsafe { a.cast::<I2>().read_unaligned() }.0;
            let y = $components;
            I2([x[0].$method(y[0]), x[1].$method(y[1])])
        }
        pub(crate) unsafe extern "C" fn $assign(a: Ptr, b: $rhs) -> Ptr {
            unsafe { a.cast::<I2>().write_unaligned($op(a, b)) }
            a
        }
    };
}
integer!(
    iadd,
    iadd_assign,
    Ptr,
    b,
    unsafe { b.cast::<I2>().read_unaligned() }.0,
    wrapping_add
);
integer!(
    isub,
    isub_assign,
    Ptr,
    b,
    unsafe { b.cast::<I2>().read_unaligned() }.0,
    wrapping_sub
);
integer!(imul, imul_assign, i32, b, [b; 2], wrapping_mul);
integer!(
    idiv,
    idiv_assign,
    i32,
    b,
    {
        if b == 0 {
            // Match the VM's integer divide error without trapping the host.
            unsafe { crate::scripting::angelscript::asfuncs::divide_by_zero() };
            [1; 2]
        } else {
            [b; 2]
        }
    },
    wrapping_div
);
