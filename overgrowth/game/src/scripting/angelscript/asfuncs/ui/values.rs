// SPDX-License-Identifier: Apache-2.0
//! Script registrations fix the type and width of each value. Keep the
//! scratch values on the stack and only write back an accepted edit.
#![forbid(unsafe_code)]
use super::label;
use crate::{
    gui::controls::with, math::script::operand::Arg, text::ScriptText as EngineText,
    view::Components,
};
use lichenthrope_interface::{Numeric, Vec2};

pub(in super::super) trait Scalar: Copy + Into<f64> {
    const INTEGER: bool;
    fn narrow(value: f64) -> Self;
}

impl Scalar for f32 {
    const INTEGER: bool = false;
    fn narrow(value: f64) -> Self {
        value as f32
    }
}
impl Scalar for i32 {
    const INTEGER: bool = true;
    fn narrow(value: f64) -> Self {
        value as i32
    }
}

fn edit<T: Scalar, const N: usize>(
    name: &EngineText,
    dst: &Arg<[T; N]>,
    action: Numeric,
    format: &str,
) -> bool {
    let mut scratch = dst.read().map(Into::into);
    if !with(|u| u.number(&label(name), &mut scratch, action, format, T::INTEGER)) {
        return false;
    }
    dst.assign(scratch.map(T::narrow));
    true
}

pub(in super::super) extern "C" fn drag_float<const N: usize>(
    name: &EngineText,
    dst: &Arg<[f32; N]>,
    speed: f32,
    min: f32,
    max: f32,
    format: &EngineText,
    _power: f32,
) -> bool {
    edit(name, dst, drag(speed, min, max), &label(format))
}
pub(in super::super) extern "C" fn drag_int<const N: usize>(
    name: &EngineText,
    dst: &Arg<[i32; N]>,
    speed: f32,
    min: i32,
    max: i32,
    format: &EngineText,
) -> bool {
    edit(name, dst, drag(speed, min, max), &label(format))
}

fn drag<T: Scalar>(speed: f32, min: T, max: T) -> Numeric {
    Numeric::Drag {
        speed: speed.into(),
        min: min.into(),
        max: max.into(),
    }
}

pub(in super::super) extern "C" fn range<T: Scalar>(
    name: &EngineText,
    low: &Arg<T>,
    high: &Arg<T>,
    speed: f32,
    min: T,
    max: T,
    format: &EngineText,
) -> bool {
    // Both ends may refer to the same script variable.
    let mut pair = [low.read().into(), high.read().into()];
    if !with(|u| {
        u.number(
            &label(name),
            &mut pair,
            drag(speed, min, max),
            &label(format),
            T::INTEGER,
        )
    }) {
        return false;
    }
    if pair[0] > pair[1] {
        pair.swap(0, 1);
    }
    low.assign(T::narrow(pair[0]));
    high.assign(T::narrow(pair[1]));
    true
}

// The original API accepted an extra format and a power curve. The
// current widget uses one format for both ends and a linear drag.
pub(in super::super) extern "C" fn float_pair(
    name: &EngineText,
    low: &Arg<f32>,
    high: &Arg<f32>,
    speed: f32,
    min: f32,
    max: f32,
    format: &EngineText,
    _second: &EngineText,
    _power: f32,
) -> bool {
    crate::logging::Line::new(super::WARNING, b"as", b"ui/values.rs", line!() as i32)
        .bytes(
            b"ImGui_DragFloatRange2 with a power argument is obsolete. Use the shorter overload.",
        )
        .newline();
    range(name, low, high, speed, min, max, format)
}
pub(in super::super) extern "C" fn int_pair(
    name: &EngineText,
    low: &Arg<i32>,
    high: &Arg<i32>,
    speed: f32,
    min: i32,
    max: i32,
    format: &EngineText,
    _second: &EngineText,
) -> bool {
    range(name, low, high, speed, min, max, format)
}

fn float_format(digits: i32) -> &'static str {
    const FORMATS: [&str; 10] = [
        "%.0f", "%.1f", "%.2f", "%.3f", "%.4f", "%.5f", "%.6f", "%.7f", "%.8f", "%.9f",
    ];
    FORMATS[if digits < 0 {
        3
    } else {
        digits.min(9) as usize
    }]
}
pub(in super::super) extern "C" fn input_float(
    name: &EngineText,
    value: &Arg<[f32; 1]>,
    step: f32,
    fast: f32,
    digits: i32,
    _flags: i32,
) -> bool {
    edit(
        name,
        value,
        Numeric::Input {
            step: step.into(),
            fast: fast.into(),
        },
        float_format(digits),
    )
}
pub(in super::super) extern "C" fn input_vector<const N: usize>(
    name: &EngineText,
    value: &Arg<[f32; N]>,
    digits: i32,
    _flags: i32,
) -> bool {
    edit(
        name,
        value,
        Numeric::Input { step: 0., fast: 0. },
        float_format(digits),
    )
}
pub(in super::super) extern "C" fn input_int(
    name: &EngineText,
    value: &Arg<[i32; 1]>,
    step: i32,
    fast: i32,
    _flags: i32,
) -> bool {
    edit(
        name,
        value,
        Numeric::Input {
            step: step.into(),
            fast: fast.into(),
        },
        "%d",
    )
}
pub(in super::super) extern "C" fn slider_float<const N: usize>(
    name: &EngineText,
    value: &Arg<[f32; N]>,
    min: f32,
    max: f32,
    format: &EngineText,
    _power: f32,
) -> bool {
    edit(
        name,
        value,
        Numeric::Slider {
            min: min.into(),
            max: max.into(),
        },
        &label(format),
    )
}
pub(in super::super) extern "C" fn slider_int<const N: usize>(
    name: &EngineText,
    value: &Arg<[i32; N]>,
    min: i32,
    max: i32,
    format: &EngineText,
) -> bool {
    edit(
        name,
        value,
        Numeric::Slider {
            min: min.into(),
            max: max.into(),
        },
        &label(format),
    )
}
pub(in super::super) extern "C" fn slider_angle(
    name: &EngineText,
    radians: &Arg<f32>,
    min: f32,
    max: f32,
) -> bool {
    let mut degrees = [radians.read().to_degrees() as f64];
    let action = Numeric::Slider {
        min: min.into(),
        max: max.into(),
    };
    if !with(|u| u.number(&label(name), &mut degrees, action, "%.0f deg", false)) {
        return false;
    }
    radians.assign((degrees[0] as f32).to_radians());
    true
}

pub(in super::super) extern "C" fn color_button(
    color: &Arg<[f32; 4]>,
    _small: bool,
    _border: bool,
) -> bool {
    with(|u| u.color_button("", color.read(), Vec2::ZERO))
}
pub(in super::super) extern "C" fn color_button_sized(
    name: &EngineText,
    color: &Arg<[f32; 4]>,
    _flags: i32,
    size: &Arg<[f32; 2]>,
) -> bool {
    with(|u| u.color_button(&label(name), color.read(), size.read().into()))
}
pub(in super::super) extern "C" fn color<const N: usize, const PICKER: bool>(
    name: &EngineText,
    value: &Arg<[f32; N]>,
    _flags: i32,
) -> bool {
    const {
        assert!(N == 3 || N == 4);
    }
    let mut rgba = [1.; 4];
    rgba[..N].copy_from_slice(&value.read());
    if !with(|u| u.color_edit(&label(name), &mut rgba, N == 4, PICKER)) {
        return false;
    }
    value.assign(std::array::from_fn(|i| rgba[i]));
    true
}
pub(in super::super) extern "C" fn color_edit_alpha(
    name: &EngineText,
    value: &Arg<[f32; 4]>,
    show_alpha: bool,
) -> bool {
    let mut rgba = value.read();
    if !with(|u| u.color_edit(&label(name), &mut rgba, show_alpha, false)) {
        return false;
    }
    value.assign(rgba);
    true
}
pub(in super::super) extern "C" fn color_reference(
    name: &EngineText,
    value: &Arg<[f32; 4]>,
    flags: i32,
    _reference: Components<4>,
) -> bool {
    color::<4, true>(name, value, flags)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn precision_is_limited_and_the_default_is_unchanged() {
        assert_eq!(float_format(i32::MIN), "%.3f");
        assert_eq!(float_format(0), "%.0f");
        assert_eq!(float_format(7), "%.7f");
        assert_eq!(float_format(i32::MAX), "%.9f");
    }
}
