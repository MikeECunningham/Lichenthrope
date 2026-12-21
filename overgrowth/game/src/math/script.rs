//! AngelScript's global operators receive native vector references and return
//! small aggregates by value. Use C layout here (including for float3), never
//! the out pointer used by the engine's internal value operations.
//! Based on Wolfire Games' vec2math.h, ivec2math.h, vec3math.h and asfuncs.cpp.
//! Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
#![forbid(unsafe_code)]
#[path = "script/operand.rs"]
pub(crate) mod operand;
use crate::{Ptr, view::Components as V};
use operand::Arg;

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

type Vector<const N: usize> = Arg<V<N>>;
macro_rules! binary {
    ($op:ident,$assign:ident,$rhs:ty,$value:expr) => {
        pub(crate) extern "C" fn $op<const N: usize>(a: &Vector<N>, b: $rhs) -> V<N> {
            a.read().$op($value(b))
        }
        pub(crate) extern "C" fn $assign<const N: usize>(a: &Vector<N>, b: $rhs) -> Ptr {
            a.assign($op::<N>(a, b))
        }
    };
}
binary!(add, add_assign, &Vector<N>, Arg::read);
binary!(sub, sub_assign, &Vector<N>, Arg::read);
binary!(mul, mul_assign, f32, V::splat);
binary!(div, div_assign, f32, V::splat);

pub(crate) extern "C" fn equal<const N: usize>(a: &Vector<N>, b: &Vector<N>) -> bool {
    crate::abi_bool::canonical(a.read().0 == b.read().0)
}
pub(crate) extern "C" fn product(a: &Vector<3>, b: &Vector<3>) -> V<3> {
    a.read().mul(b.read())
}
pub(crate) extern "C" fn scale<const N: usize>(s: f32, a: &Vector<N>) -> V<N> {
    mul(a, s)
}
pub(crate) extern "C" fn length_squared<const N: usize>(a: &Vector<N>) -> f32 {
    a.read().length_squared()
}
pub(crate) extern "C" fn length<const N: usize>(a: &Vector<N>) -> f32 {
    length_squared(a).sqrt()
}
pub(crate) extern "C" fn dot<const N: usize>(a: &Vector<N>, b: &Vector<N>) -> f32 {
    a.read().dot(b.read())
}
pub(crate) extern "C" fn distance_squared<const N: usize>(a: &Vector<N>, b: &Vector<N>) -> f32 {
    sub(a, b).length_squared()
}
pub(crate) extern "C" fn distance<const N: usize>(a: &Vector<N>, b: &Vector<N>) -> f32 {
    distance_squared(a, b).sqrt()
}
pub(crate) extern "C" fn xz_distance_squared(a: &Vector<3>, b: &Vector<3>) -> f32 {
    sub(a, b).xz_length_squared()
}
pub(crate) extern "C" fn xz_distance(a: &Vector<3>, b: &Vector<3>) -> f32 {
    xz_distance_squared(a, b).sqrt()
}
pub(crate) extern "C" fn normalize<const N: usize>(a: &Vector<N>) -> V<N> {
    let v = a.read();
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
pub(crate) extern "C" fn cross(a: &Vector<3>, b: &Vector<3>) -> V<3> {
    a.read().cross(b.read())
}
pub(crate) extern "C" fn reflect<const N: usize>(a: &Vector<N>, normal: &Vector<N>) -> V<N> {
    let (v, n) = (a.read(), normal.read());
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
        pub(crate) extern "C" fn $op(a: &Arg<I2>, $b: $rhs) -> I2 {
            let x = a.read().0;
            let y = $components;
            I2([x[0].$method(y[0]), x[1].$method(y[1])])
        }
        pub(crate) extern "C" fn $assign(a: &Arg<I2>, b: $rhs) -> Ptr {
            a.assign($op(a, b))
        }
    };
}
integer!(iadd, iadd_assign, &Arg<I2>, b, b.read().0, wrapping_add);
integer!(isub, isub_assign, &Arg<I2>, b, b.read().0, wrapping_sub);
integer!(imul, imul_assign, i32, b, [b; 2], wrapping_mul);
integer!(
    idiv,
    idiv_assign,
    i32,
    b,
    {
        if b == 0 {
            // Match the VM's integer divide error without trapping the host.
            crate::scripting::angelscript::asfuncs::divide_by_zero();
            [1; 2]
        } else {
            [b; 2]
        }
    },
    wrapping_div
);
