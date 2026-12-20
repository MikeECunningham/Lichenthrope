//! Exercise the game implementation against GLM as included by Overgrowth.
#![allow(dead_code)]
type Ptr = *mut u8;
#[path = "../src/math/precision.rs"]
mod precision;
mod timeline {
    pub fn active() -> bool {
        std::env::var_os("LICH_GLM_PINNED").is_some()
    }
}
mod job {
    pub fn presenting() -> bool {
        false
    }
}
#[path = "../src/math/glm.rs"]
mod ops;

// Give the two sides the same deterministic transcendental functions.
// The other operations, including angle conversion, are evaluated separately.
#[unsafe(no_mangle)]
extern "C" fn __wrap_cosf(x: f32) -> f32 {
    libm::cos(x.into()) as f32
}
#[unsafe(no_mangle)]
extern "C" fn __wrap_sinf(x: f32) -> f32 {
    libm::sin(x.into()) as f32
}
#[unsafe(no_mangle)]
extern "C" fn __wrap_tanf(x: f32) -> f32 {
    libm::tan(x.into()) as f32
}
#[unsafe(no_mangle)]
unsafe extern "C" fn __wrap_sincosf(x: f32, s: *mut f32, c: *mut f32) {
    unsafe {
        s.write(__wrap_sinf(x));
        c.write(__wrap_cosf(x));
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn test_glm(kind: u32, out: Ptr, a: Ptr, b: Ptr, x: Ptr) {
    use ops::*;
    unsafe {
        let [r, s, t, u, v, w] = std::array::from_fn(|i| x.add(i * 4));
        match kind {
            0 => identity(out),
            1 => scalar(out, r),
            2 => multiply(out, a, b),
            3 => transform(out, a, b),
            4 => scale(out, a, b),
            5 => translate(out, a, b),
            6 => rotate(out, a, r, b),
            7 => ortho(out, r, s, t, u),
            8 => ortho_depth(out, r, s, t, u, v, w),
            9 => perspective(out, r, s, v, w),
            10 => reverse_z(out, a),
            11 => out.cast::<f32>().write(if different(a,b) { 1. } else { 0. }),
            12 => out.cast::<f32>().write(dot3(a, b)),
            13 => out.cast::<f32>().write(dot4(a, b)),
            14 => cross(out, a, b),
            15 => out.cast::<f32>().write(length(a)),
            16 => normalize(out, a),
            17 => subtract(out, a, b),
            18 => add(out, a, b),
            19 => {
                assign::<16>(out, a);
                add_assign(out, b);
            }
            20 => matrix(out, a),
            21 => xyzw(out, r, s, t, u),
            22 => zero(out),
            23 => xyz(out, r, s, t),
            _ => unreachable!(),
        }
    }
}
