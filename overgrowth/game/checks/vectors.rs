//! Export the actual production callbacks without a Rust adapter.
//! The C++ fixture calls them through the SDK's reference/value signatures.
#[path = "../../src/abi_bool.rs"]
mod abi_bool;
type Ptr = *mut u8;
#[path = "../src/math/script.rs"]
mod script;
#[path = "../src/view/components.rs"]
mod view;

mod scripting {
    pub mod angelscript {
        pub mod asfuncs {
            pub(crate) fn divide_by_zero() {
                super::super::super::DIV_ZERO.store(true, std::sync::atomic::Ordering::Relaxed);
            }
        }
    }
}

static DIV_ZERO: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
#[unsafe(no_mangle)]
extern "C" fn divide_exception() -> bool {
    DIV_ZERO.swap(false, std::sync::atomic::Ordering::Relaxed)
}

use script::*;
macro_rules! callbacks {
    ($($f:expr),*) => {
        [$($f as *const () as Ptr),*]
    };
}

fn real<const N: usize>(slot: usize) -> Ptr {
    callbacks![
        add_assign::<N>,
        sub_assign::<N>,
        mul_assign::<N>,
        div_assign::<N>,
        equal::<N>,
        add::<N>,
        sub::<N>,
        mul::<N>,
        scale::<N>,
        div::<N>,
        length::<N>,
        length_squared::<N>,
        dot::<N>,
        distance::<N>,
        distance_squared::<N>,
        normalize::<N>,
        reflect::<N>,
        mix::<N>
    ][slot]
}

#[unsafe(no_mangle)]
extern "C" fn operation(group: i32, slot: usize) -> Ptr {
    macro_rules! constructors {
        ($t:ty, $n:literal, $init:ident) => {
            callbacks![
                operand::origin::<$t, $n>,
                operand::copy::<[$t; $n]>,
                operand::splat::<$t, $n>,
                operand::$init::<$t>
            ][slot]
        };
    }
    match group {
        1 => callbacks![floorf, ceilf, fabsf, sqrtf][slot],
        2 => real::<2>(slot),
        3 => real::<3>(slot),
        4 => callbacks![product, xz_distance, xz_distance_squared, cross, mix::<4>][slot],
        5 => constructors!(f32, 2, pair),
        6 => constructors!(f32, 3, triple),
        7 => constructors!(f32, 4, quad),
        8 => constructors!(i32, 2, pair),
        9 => constructors!(i32, 3, triple),
        10 => constructors!(i32, 4, quad),
        11 => operand::extend as *const () as Ptr,
        _ => callbacks![
            iadd_assign,
            isub_assign,
            imul_assign,
            idiv_assign,
            iadd,
            isub,
            imul,
            idiv
        ][slot],
    }
}
