//-----------------------------------------------------------------------------
//           Name: im_tween.h
//      Developer: Wolfire Games LLC
//    Description: A collection of tweening functions
//        License: Read below
//-----------------------------------------------------------------------------
/*******
 *
 * Based on tween.lua by Enrique García Cota (https://github.com/kikito/tween.lua)
 *
 * Original license (for this file):
 *
 *  MIT LICENSE
 *
 *  Copyright (c) 2014 Enrique García Cota, Yuichi Tateno, Emmanuel Oga
 *
 *  Permission is hereby granted, free of charge, to any person obtaining a
 *  copy of this software and associated documentation files (the
 *  "Software"), to deal in the Software without restriction, including
 *  without limitation the rights to use, copy, modify, merge, publish,
 *  distribute, sublicense, and/or sell copies of the Software, and to
 *  permit persons to whom the Software is furnished to do so, subject to
 *  the following conditions:
 *
 *  The above copyright notice and this permission notice shall be included
 *  in all copies or substantial portions of the Software.
 *
 *  THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS
 *  OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
 *  MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.
 *  IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
 *  CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT,
 *  TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE
 *  SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
 *
 */

// Rust translation for Lichenthrope.
const LINEAR_TWEEN: u32 = 0u32;
const IN_QUAD_TWEEN: u32 = 1u32;
const OUT_QUAD_TWEEN: u32 = 2u32;
const IN_OUT_QUAD_TWEEN: u32 = 3u32;
const OUT_IN_QUAD_TWEEN: u32 = 4u32;
const IN_CUBIC_TWEEN: u32 = 5u32;
const OUT_CUBIC_TWEEN: u32 = 6u32;
const IN_OUT_CUBIC_TWEEN: u32 = 7u32;
const OUT_IN_CUBIC_TWEEN: u32 = 8u32;
const IN_QUART_TWEEN: u32 = 9u32;
const OUT_QUART_TWEEN: u32 = 10u32;
const IN_OUT_QUART_TWEEN: u32 = 11u32;
const OUT_IN_QUART_TWEEN: u32 = 12u32;
const IN_QUINT_TWEEN: u32 = 13u32;
const OUT_QUINT_TWEEN: u32 = 14u32;
const IN_OUT_QUINT_TWEEN: u32 = 15u32;
const OUT_IN_QUINT_TWEEN: u32 = 16u32;
const IN_SINE_TWEEN: u32 = 17u32;
const OUT_SINE_TWEEN: u32 = 18u32;
const IN_OUT_SINE_TWEEN: u32 = 19u32;
const OUT_IN_SINE_TWEEN: u32 = 20u32;
const IN_EXPO_TWEEN: u32 = 21u32;
const OUT_EXPO_TWEEN: u32 = 22u32;
const IN_OUT_EXPO_TWEEN: u32 = 23u32;
const OUT_IN_EXPO_TWEEN: u32 = 24u32;
const IN_CIRC_TWEEN: u32 = 25u32;
const OUT_CIRC_TWEEN: u32 = 26u32;
const IN_OUT_CIRC_TWEEN: u32 = 27u32;
const OUT_IN_CIRC_TWEEN: u32 = 28u32;
const OUT_BOUNCE_TWEEN: u32 = 29u32;
const IN_BOUNCE_TWEEN: u32 = 30u32;
const IN_OUT_BOUNCE_TWEEN: u32 = 31u32;
const OUT_IN_BOUNCE_TWEEN: u32 = 32u32;

// IMUI times and property values are f32. Calls through <cmath> in the
// Linux build promote some intermediate results to f64. Preserve both
// those promotions and the earlier f32 arithmetic, even at the endpoints.
use std::f32::consts::PI;

pub(super) const COUNT: u32 = 33;

fn bounce(t: f32, b: f32, c: f32, d: f32) -> f32 {
    let t = t / d;
    if t < 1.0 / 2.75 {
        return c * (7.5625 * t * t) + b;
    }
    let (u, height) = if t < 2.0 / 2.75 {
        (t - 1.5 / 2.75, 0.75)
    } else if t < 2.5 / 2.75 {
        (t - 2.25 / 2.75, 0.9375)
    } else {
        (t - 2.625 / 2.75, 0.984375)
    };
    c * (7.5625 * u * u + height) + b
}

#[unsafe(no_mangle)]
pub(super) extern "C" fn lich_im_ease(kind: u32, t: f32, b: f32, c: f32, d: f32) -> f32 {
    let base = f64::from(b);
    let change = f64::from(c);
    let half = f64::from(c / 2.0);
    let power = |x: f32, n| f64::from(x).powf(n);
    let exp = |x: f32| 2.0f64.powf(f64::from(x));
    match kind {
        LINEAR_TWEEN => c * t / d + b,
        IN_QUAD_TWEEN | IN_CUBIC_TWEEN | IN_QUART_TWEEN | IN_QUINT_TWEEN => {
            let n = ((kind - IN_QUAD_TWEEN) / 4) + 2;
            (change * power(t / d, n as f64) + base) as f32
        }
        OUT_QUAD_TWEEN => {
            let u = t / d;
            -c * u * (u - 2.0) + b
        }
        OUT_CUBIC_TWEEN => (change * (power(t / d - 1.0, 3.0) + 1.0) + base) as f32,
        OUT_QUART_TWEEN => (-change * (power(t / d - 1.0, 4.0) - 1.0) + base) as f32,
        OUT_QUINT_TWEEN => (change * (power(t / d - 1.0, 5.0) + 1.0) + base) as f32,
        IN_OUT_QUAD_TWEEN => {
            let u = t / d * 2.0;
            if u < 1.0 {
                (half * power(u, 2.0) + base) as f32
            } else {
                -c / 2.0 * ((u - 1.0) * (u - 3.0) - 1.0) + b
            }
        }
        IN_OUT_CUBIC_TWEEN => {
            let u = t / d * 2.0;
            if u < 1.0 {
                c / 2.0 * u * u * u + b
            } else {
                let v = u - 2.0;
                c / 2.0 * (v * v * v + 2.0) + b
            }
        }
        IN_OUT_QUART_TWEEN | IN_OUT_QUINT_TWEEN => {
            let u = t / d * 2.0;
            let n = if kind == IN_OUT_QUART_TWEEN { 4.0 } else { 5.0 };
            if u < 1.0 {
                (half * power(u, n) + base) as f32
            } else if kind == IN_OUT_QUART_TWEEN {
                (-half * (power(u - 2.0, n) - 2.0) + base) as f32
            } else {
                (half * (power(u - 2.0, n) + 2.0) + base) as f32
            }
        }
        IN_SINE_TWEEN => (-change * f64::from(t / d * (PI / 2.0)).cos() + change + base) as f32,
        OUT_SINE_TWEEN => (change * f64::from(t / d * (PI / 2.0)).sin() + base) as f32,
        IN_OUT_SINE_TWEEN => (-half * (f64::from(PI * t / d).cos() - 1.0) + base) as f32,
        IN_EXPO_TWEEN | IN_OUT_EXPO_TWEEN if t == 0.0 => b,
        OUT_EXPO_TWEEN | IN_OUT_EXPO_TWEEN if t == d => b + c,
        IN_EXPO_TWEEN => (change * exp(10.0 * (t / d - 1.0)) + base - change * 0.001) as f32,
        OUT_EXPO_TWEEN => (change * 1.001 * (-exp(-10.0 * t / d) + 1.0) + base) as f32,
        IN_OUT_EXPO_TWEEN => {
            let u = t / d * 2.0;
            if u < 1.0 {
                (half * exp(10.0 * (u - 1.0)) + base - change * 0.0005) as f32
            } else {
                (half * 1.0005 * (-exp(-10.0 * (u - 1.0)) + 2.0) + base) as f32
            }
        }
        IN_CIRC_TWEEN => (-change * ((1.0 - power(t / d, 2.0)).sqrt() - 1.0) + base) as f32,
        OUT_CIRC_TWEEN => (change * (1.0 - power(t / d - 1.0, 2.0)).sqrt() + base) as f32,
        IN_OUT_CIRC_TWEEN => {
            let u = t / d * 2.0;
            if u < 1.0 {
                (-half * (f64::from(1.0 - u * u).sqrt() - 1.0) + base) as f32
            } else {
                let v = u - 2.0;
                (half * (f64::from(1.0 - v * v).sqrt() + 1.0) + base) as f32
            }
        }
        OUT_BOUNCE_TWEEN => bounce(t, b, c, d),
        IN_BOUNCE_TWEEN => c - bounce(d - t, 0.0, c, d) + b,
        IN_OUT_BOUNCE_TWEEN => {
            if t < d / 2.0 {
                lich_im_ease(IN_BOUNCE_TWEEN, t * 2.0, 0.0, c, d) * 0.5 + b
            } else {
                bounce(t * 2.0 - d, 0.0, c, d) * 0.5 + c * 0.5 + b
            }
        }
        OUT_IN_QUAD_TWEEN | OUT_IN_CUBIC_TWEEN | OUT_IN_QUART_TWEEN | OUT_IN_QUINT_TWEEN
        | OUT_IN_SINE_TWEEN | OUT_IN_EXPO_TWEEN | OUT_IN_CIRC_TWEEN | OUT_IN_BOUNCE_TWEEN => {
            // Bounce is the only family with the two basic codes reversed.
            let (out, incoming) = if kind == OUT_IN_BOUNCE_TWEEN {
                (OUT_BOUNCE_TWEEN, IN_BOUNCE_TWEEN)
            } else {
                (kind - 2, kind - 3)
            };
            if t < d / 2.0 {
                lich_im_ease(out, t * 2.0, b, c / 2.0, d)
            } else {
                lich_im_ease(incoming, t * 2.0 - d, b + c / 2.0, c / 2.0, d)
            }
        }
        _ => b,
    }
}
