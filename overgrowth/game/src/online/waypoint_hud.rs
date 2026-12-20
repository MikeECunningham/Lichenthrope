//! Online/waypoint_hud from Overdone. Modified and translated to Rust.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

#[rustfmt::skip]
#[path = "bindings/waypoint_hud.rs"]
mod ffi;
use crate::scripting::angelscript::callable::HostCall;
use crate::{Ptr, Storage, c_text, copy_bytes, view, zero_bytes};

const GLYPH_CENTER: usize = 8;
const IM_VEC2_X: usize = 0;
const GLYPH_SCALE: usize = 16;
const IM_VEC2_Y: usize = 4;
const GLYPH_DRAW: usize = 0;
const GLYPH_PAPER: usize = 20;
const GLYPH_DARK: usize = 24;
const RECT_TOP: usize = 12;
const RECT_BOTTOM: usize = 4;
const RECT_LEFT: usize = 0;
const RECT_RIGHT: usize = 8;
const PIN_SCREEN: usize = 4;
const PIN_R: usize = 16;
const PIN_CENTER: usize = 24;
const PIN_ICON: usize = 0;
const PIN_FOLLOW: usize = 8;
const PIN_NUMBER: usize = 12;
const PIN_PROGRESS: usize = 20;
const MOVEMENT_OBJECT_VISIBLE: usize = 1216;
const MOVEMENT_OBJECT_POSITION: usize = 1492;
const PLAYER_STATE_OBJECT_ID: usize = 56;
const PLAYER_STATE_TEAM: usize = 12;
const PLAYER_STATE_PLAYER_ID: usize = 0;
const PLAYER_STATE_IS_BOT: usize = 21;
const PLAYER_STATE_PLAYERNAME: usize = 24;
const FLAG: u32 = 0u32;
const FLAG_STAND: u32 = 1u32;
const FLAG_GOAL: u32 = 2u32;
const FLAG_RUNNER: u32 = 3u32;
const BASE: u32 = 4u32;
const BASE_GOAL: u32 = 5u32;
const BASE_PLANT: u32 = 10u32;
const DROP_OFF: u32 = 6u32;
const SWORD: u32 = 7u32;
const SWORD_RUNNER: u32 = 8u32;
const PLANT: u32 = 9u32;
const ARMING: u32 = 11u32;
const PLANTED: u32 = 12u32;
const HILL: u32 = 13u32;
const TERRITORY: u32 = 14u32;
const LOCKED: u32 = 15u32;
const CONTESTED: u32 = 16u32;
const DESTINATION: u32 = 17u32;
const CROWN: u32 = 18u32;
const WOLF: u32 = 19u32;
const BOT: u32 = 20u32;
const ICON_NAMES: [&std::ffi::CStr; 21] = [
    c"flag",
    c"flag_stand",
    c"flag_goal",
    c"flag_runner",
    c"base",
    c"base_goal",
    c"drop_off",
    c"sword",
    c"sword_runner",
    c"plant",
    c"base_plant",
    c"arming",
    c"planted",
    c"hill",
    c"territory",
    c"locked",
    c"contested",
    c"destination",
    c"crown",
    c"wolf",
    c"bot",
];
const COUNT: u32 = ICON_NAMES.len() as u32;
fn icon_name(index: u32) -> Ptr {
    c_text(ICON_NAMES.get(index as usize).copied().unwrap_or(c""))
}
const ARRAY_VALUE: u32 = 6u32;

// WaypointHUD::(anonymous namespace)::Ink
pub(crate) unsafe extern "C" fn waypoint_hud_anonymous_namespace_ink(
    color: Ptr,
    alpha: f32,
) -> u32 {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            ffi::im_gui_color_convert_float4_to_u32(tmp.create(|dst| {
                ffi::init_im_vec4(
                    dst,
                    *color.wrapping_add(0).cast::<f32>(),
                    *color.wrapping_add(4).cast::<f32>(),
                    *color.wrapping_add(8).cast::<f32>(),
                    alpha,
                );
            }))
        }
    }
}

// WaypointHUD::(anonymous namespace)::Glyph::at
pub(crate) unsafe extern "C" fn glyph_at(output: Ptr, this: Ptr, x: f32, y: f32) -> Ptr {
    unsafe {
        ffi::init_im_vec2(
            output,
            *this.add(GLYPH_CENTER).add(IM_VEC2_X).cast::<f32>()
                + (x * *this.add(GLYPH_SCALE).cast::<f32>()),
            *this.add(GLYPH_CENTER).add(IM_VEC2_Y).cast::<f32>()
                + (y * *this.add(GLYPH_SCALE).cast::<f32>()),
        );
        output
    }
}

// WaypointHUD::(anonymous namespace)::Glyph::line
pub(crate) unsafe extern "C" fn glyph_line(this: Ptr, x: f32, y: f32, u: f32, v: f32, width: f32) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_draw_list_add_line(
                *this.add(GLYPH_DRAW).cast::<Ptr>(),
                tmp.create(|dst| {
                    ffi::glyph_at(dst, this, x, y);
                }),
                tmp_2.create(|dst| {
                    ffi::glyph_at(dst, this, u, v);
                }),
                *this.add(GLYPH_PAPER).cast::<u32>(),
                width * *this.add(GLYPH_SCALE).cast::<f32>(),
            );
        }
    }
}

// WaypointHUD::(anonymous namespace)::Glyph::tri
pub(crate) unsafe extern "C" fn glyph_tri(
    this: Ptr,
    x: f32,
    y: f32,
    u: f32,
    v: f32,
    a: f32,
    b: f32,
    ink: u32,
) {
    unsafe {
        // ImGui extrudes its anti-alias fringe outward for clockwise vertices.
        let p_storage = std::pin::pin!(Storage::<8>::new(None));
        let p = p_storage.create(|dst| {
            ffi::glyph_at(dst, this, u, v);
        });
        let q_storage = std::pin::pin!(Storage::<8>::new(None));
        let q = q_storage.create(|dst| {
            ffi::glyph_at(dst, this, a, b);
        });
        if ((u - x) * (b - y)) < ((v - y) * (a - x)) {
            ffi::std_swap(p, q);
        }
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_draw_list_add_triangle_filled(
                *this.add(GLYPH_DRAW).cast::<Ptr>(),
                tmp.create(|dst| {
                    ffi::glyph_at(dst, this, x, y);
                }),
                p,
                q,
                if ink != 0u32 {
                    ink
                } else {
                    *this.add(GLYPH_PAPER).cast::<u32>()
                },
            );
        }
    }
}

// WaypointHUD::(anonymous namespace)::Glyph::rect
pub(crate) unsafe extern "C" fn glyph_rect(this: Ptr, l: f32, t: f32, r: f32, b: f32) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_draw_list_add_rect_filled(
                *this.add(GLYPH_DRAW).cast::<Ptr>(),
                tmp.create(|dst| {
                    ffi::glyph_at(dst, this, l, t);
                }),
                tmp_2.create(|dst| {
                    ffi::glyph_at(dst, this, r, b);
                }),
                *this.add(GLYPH_PAPER).cast::<u32>(),
            );
        }
    }
}

// WaypointHUD::(anonymous namespace)::Glyph::tray
pub(crate) unsafe extern "C" fn glyph_tray(this: Ptr) {
    unsafe {
        ffi::glyph_rect(this, 8i32.wrapping_neg() as f32, 6_f32, 8_f32, 8_f32);
        ffi::glyph_rect(
            this,
            8i32.wrapping_neg() as f32,
            3_f32,
            6i32.wrapping_neg() as f32,
            7_f32,
        );
        ffi::glyph_rect(this, 6_f32, 3_f32, 8_f32, 7_f32);
    }
}

// WaypointHUD::(anonymous namespace)::Glyph::person
pub(crate) unsafe extern "C" fn glyph_person(this: Ptr, x: f32, y: f32, s: f32) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_draw_list_add_circle_filled(
                *this.add(GLYPH_DRAW).cast::<Ptr>(),
                tmp.create(|dst| {
                    ffi::glyph_at(dst, this, x, y - (6.4_f32 * s));
                }),
                (2.6_f32 * s) * *this.add(GLYPH_SCALE).cast::<f32>(),
                *this.add(GLYPH_PAPER).cast::<u32>(),
                12i32,
            );
        }
        ffi::glyph_rect(
            this,
            x - (2_f32 * s),
            y - (3_f32 * s),
            x + (2_f32 * s),
            y + (3_f32 * s),
        );
        {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<16>::new(None));
            let range2: Ptr = tmp_3.create(|dst| {
                {
                    let items = tmp_2.create(|dst| {
                        {
                            zero_bytes(dst, 8);
                            *dst.add(0).cast::<i32>() = 1i32.wrapping_neg();
                            *dst.add(4).cast::<i32>() = 1i32;
                        };
                    });
                    *dst.cast::<Ptr>() = items;
                    *dst.add(8).cast::<usize>() = 2;
                };
            });
            let mut begin2: Ptr = ffi::initializer_list_begin(range2);
            let end2: Ptr = ffi::initializer_list_end(range2);
            while begin2 != end2 {
                {
                    let side: i32 = *begin2.cast::<i32>();
                    {
                        ffi::glyph_line(
                            this,
                            x,
                            y - (2_f32 * s),
                            x + ((side.wrapping_mul(6i32) as f32) * s),
                            y + s,
                            2.5f32 * s,
                        );
                        ffi::glyph_line(
                            this,
                            x + ((side as f32) * s),
                            y + (2_f32 * s),
                            x + (((side as f32) * 3.7_f32) * s),
                            y + (9_f32 * s),
                            2.7_f32 * s,
                        );
                    }
                }
                begin2 = begin2.wrapping_offset((1i32 as isize) * 4);
            }
        }
    }
}

// WaypointHUD::(anonymous namespace)::Glyph::sword
pub(crate) unsafe extern "C" fn glyph_sword(
    this: Ptr,
    mut x: f32,
    mut y: f32,
    mut dir: f32,
    mut s: f32,
) {
    unsafe {
        let p_storage = std::pin::pin!(Storage::<40>::new(None));
        let p = p_storage.create(|dst| {
            {
                zero_bytes(dst, 40);
                *dst.add(0).cast::<Ptr>() = this;
                *dst.add(8).cast::<Ptr>() = (&raw mut x).cast::<u8>();
                *dst.add(16).cast::<Ptr>() = (&raw mut dir).cast::<u8>();
                *dst.add(24).cast::<Ptr>() = (&raw mut s).cast::<u8>();
                *dst.add(32).cast::<Ptr>() = (&raw mut y).cast::<u8>();
            };
        });
        let blade_storage = std::pin::pin!(Storage::<40>::new(None));
        let blade = blade_storage.create(|dst| {
            {
                zero_bytes(dst, 40);
                glyph_sword_p(dst.add(0), p, 3i32.wrapping_neg() as f32, -0.5f32);
                glyph_sword_p(dst.add(8), p, 3.5f32, 7i32.wrapping_neg() as f32);
                glyph_sword_p(dst.add(16), p, 8.5f32, -8.5f32);
                glyph_sword_p(dst.add(24), p, 7_f32, -3.5f32);
                glyph_sword_p(dst.add(32), p, 0.5f32, 3_f32);
            };
        });
        if dir < (0i32 as f32) {
            ffi::std_reverse(
                blade,
                blade.wrapping_offset(((40u64.wrapping_div(8u64) as i32) as isize) * 8),
            );
        }
        ffi::im_draw_list_add_convex_poly_filled(
            *this.add(GLYPH_DRAW).cast::<Ptr>(),
            blade,
            40u64.wrapping_div(8u64) as i32,
            *this.add(GLYPH_PAPER).cast::<u32>(),
        );
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_draw_list_add_line(
                *this.add(GLYPH_DRAW).cast::<Ptr>(),
                tmp.create(|dst| {
                    glyph_sword_p(
                        dst,
                        p,
                        7i32.wrapping_neg() as f32,
                        1i32.wrapping_neg() as f32,
                    );
                }),
                tmp_2.create(|dst| {
                    glyph_sword_p(dst, p, 1_f32, 7_f32);
                }),
                *this.add(GLYPH_PAPER).cast::<u32>(),
                (2.4_f32 * s) * *this.add(GLYPH_SCALE).cast::<f32>(),
            );
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_draw_list_add_line(
                *this.add(GLYPH_DRAW).cast::<Ptr>(),
                tmp_3.create(|dst| {
                    glyph_sword_p(dst, p, 3i32.wrapping_neg() as f32, 3_f32);
                }),
                tmp_4.create(|dst| {
                    glyph_sword_p(dst, p, 8i32.wrapping_neg() as f32, 8_f32);
                }),
                *this.add(GLYPH_PAPER).cast::<u32>(),
                (2.8_f32 * s) * *this.add(GLYPH_SCALE).cast::<f32>(),
            );
        }
    }
}
pub(crate) unsafe extern "C" fn glyph_sword_p(
    output: Ptr,
    environment: Ptr,
    u: f32,
    v: f32,
) -> Ptr {
    unsafe {
        let this = *environment.add(0).cast::<Ptr>();
        let x = *environment.add(8).cast::<Ptr>();
        let dir = *environment.add(16).cast::<Ptr>();
        let s = *environment.add(24).cast::<Ptr>();
        let y = *environment.add(32).cast::<Ptr>();
        {
            ffi::glyph_at(
                output,
                this,
                *x.cast::<f32>() + ((*dir.cast::<f32>() * u) * *s.cast::<f32>()),
                *y.cast::<f32>() + (v * *s.cast::<f32>()),
            );
            output
        }
    }
}

// WaypointHUD::(anonymous namespace)::Glyph::drawIcon
pub(crate) unsafe extern "C" fn glyph_draw_icon(this: Ptr, icon: u32, number: i32) {
    unsafe {
        'choice_1: {
            match icon as i32 {
                key if key == (FLAG as i32)
                    || key == (FLAG_STAND as i32)
                    || key == (FLAG_GOAL as i32)
                    || key == (FLAG_RUNNER as i32) =>
                {
                    {
                        let stand: bool = ((icon as i32) == (FLAG_STAND as i32))
                            || ((icon as i32) == (FLAG_GOAL as i32));
                        let carried: bool = (icon as i32) == (FLAG_RUNNER as i32);
                        let x: f32 = (if carried { 0i32 } else { 6i32.wrapping_neg() }) as f32;
                        ffi::glyph_rect(
                            this,
                            x - 1_f32,
                            8i32.wrapping_neg() as f32,
                            x + 1_f32,
                            (if stand { 5i32 } else { 9i32 }) as f32,
                        );
                        // A forked pennant. The stand and scoring tray remain distinct.
                        let tip: f32 = (if carried { 9i32 } else { 8i32 }) as f32;
                        let hem: f32 = (if (icon as i32) == (FLAG_GOAL as i32) {
                            1i32.wrapping_neg()
                        } else {
                            1i32
                        }) as f32;
                        ffi::glyph_rect(this, x, 7i32.wrapping_neg() as f32, tip - 3_f32, hem);
                        ffi::glyph_tri(
                            this,
                            tip - 3_f32,
                            7i32.wrapping_neg() as f32,
                            tip,
                            7i32.wrapping_neg() as f32,
                            tip - 3_f32,
                            (hem - 7_f32) / 2_f32,
                        );
                        ffi::glyph_tri(
                            this,
                            tip - 3_f32,
                            hem,
                            tip - 3_f32,
                            (hem - 7_f32) / 2_f32,
                            tip,
                            hem,
                        );
                        if (icon as i32) == (FLAG_STAND as i32) {
                            ffi::glyph_rect(this, 9i32.wrapping_neg() as f32, 5_f32, 6_f32, 7_f32);
                        }
                        if (icon as i32) == (FLAG_GOAL as i32) {
                            ffi::glyph_tray(this);
                            ffi::glyph_tri(
                                this,
                                2i32.wrapping_neg() as f32,
                                1_f32,
                                5_f32,
                                1_f32,
                                1.5f32,
                                5_f32,
                            );
                        }
                        if carried {
                            ffi::glyph_person(this, 5i32.wrapping_neg() as f32, 2_f32, 0.72_f32);
                        }
                        break 'choice_1;
                    }
                    {
                        let mut y: f32 = (if (icon as i32) == (BASE as i32) {
                            6i32.wrapping_neg()
                        } else {
                            0i32
                        }) as f32;
                        ffi::glyph_rect(this, 7i32.wrapping_neg() as f32, y + 3_f32, 7_f32, 8_f32);
                        {
                            let tmp = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
                            let mut range4: Ptr = tmp_2.create(|dst| {
                                {
                                    let items = tmp.create(|dst| {
                                        {
                                            zero_bytes(dst, 12);
                                            *dst.add(0).cast::<i32>() = 6i32.wrapping_neg();
                                            *dst.add(4).cast::<i32>() = 0i32;
                                            *dst.add(8).cast::<i32>() = 6i32;
                                        };
                                    });
                                    *dst.cast::<Ptr>() = items;
                                    *dst.add(8).cast::<usize>() = 3;
                                };
                            });
                            let mut begin4: Ptr = ffi::initializer_list_begin(range4);
                            let mut end4: Ptr = ffi::initializer_list_end(range4);
                            while begin4 != end4 {
                                {
                                    let mut x_2: i32 = *begin4.cast::<i32>();
                                    {
                                        ffi::glyph_rect(
                                            this,
                                            (x_2 as f32) - 1.55_f32,
                                            y,
                                            (x_2 as f32) + 1.55_f32,
                                            y + 4_f32,
                                        );
                                    }
                                }
                                begin4 = begin4.wrapping_offset((1i32 as isize) * 4);
                            }
                        }
                        {
                            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::im_draw_list_add_rect_filled_2(
                                *this.add(GLYPH_DRAW).cast::<Ptr>(),
                                tmp_3.create(|dst| {
                                    ffi::glyph_at(dst, this, 2i32.wrapping_neg() as f32, 4_f32);
                                }),
                                tmp_4.create(|dst| {
                                    ffi::glyph_at(dst, this, 2_f32, 8_f32);
                                }),
                                *this.add(GLYPH_DARK).cast::<u32>(),
                                1.4_f32 * *this.add(GLYPH_SCALE).cast::<f32>(),
                            );
                        }
                        if (icon as i32) == (BASE_GOAL as i32) {
                            ffi::glyph_rect(
                                this,
                                -1.4_f32,
                                10i32.wrapping_neg() as f32,
                                1.4_f32,
                                6i32.wrapping_neg() as f32,
                            );
                            ffi::glyph_tri(
                                this,
                                5i32.wrapping_neg() as f32,
                                6i32.wrapping_neg() as f32,
                                5_f32,
                                6i32.wrapping_neg() as f32,
                                0i32 as f32,
                                1i32.wrapping_neg() as f32,
                            );
                        }
                        if (icon as i32) == (BASE_PLANT as i32) {
                            ffi::glyph_rect(
                                this,
                                1i32.wrapping_neg() as f32,
                                10i32.wrapping_neg() as f32,
                                1_f32,
                                5i32.wrapping_neg() as f32,
                            );
                            ffi::glyph_rect(
                                this,
                                4i32.wrapping_neg() as f32,
                                8i32.wrapping_neg() as f32,
                                4_f32,
                                6i32.wrapping_neg() as f32,
                            );
                            ffi::glyph_tri(
                                this,
                                -1.5f32,
                                6i32.wrapping_neg() as f32,
                                1.5f32,
                                6i32.wrapping_neg() as f32,
                                0i32 as f32,
                                0i32 as f32,
                            );
                        }
                        break 'choice_1;
                    }
                    ffi::glyph_rect(
                        this,
                        -1.7_f32,
                        9i32.wrapping_neg() as f32,
                        1.7_f32,
                        0i32 as f32,
                    );
                    ffi::glyph_tri(
                        this,
                        6i32.wrapping_neg() as f32,
                        2i32.wrapping_neg() as f32,
                        6_f32,
                        2i32.wrapping_neg() as f32,
                        0i32 as f32,
                        4_f32,
                    );
                    ffi::glyph_tray(this);
                }
                key if key == (BASE as i32)
                    || key == (BASE_GOAL as i32)
                    || key == (BASE_PLANT as i32) =>
                {
                    {
                        let y: f32 = (if (icon as i32) == (BASE as i32) {
                            6i32.wrapping_neg()
                        } else {
                            0i32
                        }) as f32;
                        ffi::glyph_rect(this, 7i32.wrapping_neg() as f32, y + 3_f32, 7_f32, 8_f32);
                        {
                            let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_6 = std::pin::pin!(Storage::<16>::new(None));
                            let range4: Ptr = tmp_6.create(|dst| {
                                {
                                    let items = tmp_5.create(|dst| {
                                        {
                                            zero_bytes(dst, 12);
                                            *dst.add(0).cast::<i32>() = 6i32.wrapping_neg();
                                            *dst.add(4).cast::<i32>() = 0i32;
                                            *dst.add(8).cast::<i32>() = 6i32;
                                        };
                                    });
                                    *dst.cast::<Ptr>() = items;
                                    *dst.add(8).cast::<usize>() = 3;
                                };
                            });
                            let mut begin4: Ptr = ffi::initializer_list_begin(range4);
                            let end4: Ptr = ffi::initializer_list_end(range4);
                            while begin4 != end4 {
                                {
                                    let x_2: i32 = *begin4.cast::<i32>();
                                    {
                                        ffi::glyph_rect(
                                            this,
                                            (x_2 as f32) - 1.55_f32,
                                            y,
                                            (x_2 as f32) + 1.55_f32,
                                            y + 4_f32,
                                        );
                                    }
                                }
                                begin4 = begin4.wrapping_offset((1i32 as isize) * 4);
                            }
                        }
                        {
                            let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::im_draw_list_add_rect_filled_2(
                                *this.add(GLYPH_DRAW).cast::<Ptr>(),
                                tmp_7.create(|dst| {
                                    ffi::glyph_at(dst, this, 2i32.wrapping_neg() as f32, 4_f32);
                                }),
                                tmp_8.create(|dst| {
                                    ffi::glyph_at(dst, this, 2_f32, 8_f32);
                                }),
                                *this.add(GLYPH_DARK).cast::<u32>(),
                                1.4_f32 * *this.add(GLYPH_SCALE).cast::<f32>(),
                            );
                        }
                        if (icon as i32) == (BASE_GOAL as i32) {
                            ffi::glyph_rect(
                                this,
                                -1.4_f32,
                                10i32.wrapping_neg() as f32,
                                1.4_f32,
                                6i32.wrapping_neg() as f32,
                            );
                            ffi::glyph_tri(
                                this,
                                5i32.wrapping_neg() as f32,
                                6i32.wrapping_neg() as f32,
                                5_f32,
                                6i32.wrapping_neg() as f32,
                                0i32 as f32,
                                1i32.wrapping_neg() as f32,
                            );
                        }
                        if (icon as i32) == (BASE_PLANT as i32) {
                            ffi::glyph_rect(
                                this,
                                1i32.wrapping_neg() as f32,
                                10i32.wrapping_neg() as f32,
                                1_f32,
                                5i32.wrapping_neg() as f32,
                            );
                            ffi::glyph_rect(
                                this,
                                4i32.wrapping_neg() as f32,
                                8i32.wrapping_neg() as f32,
                                4_f32,
                                6i32.wrapping_neg() as f32,
                            );
                            ffi::glyph_tri(
                                this,
                                -1.5f32,
                                6i32.wrapping_neg() as f32,
                                1.5f32,
                                6i32.wrapping_neg() as f32,
                                0i32 as f32,
                                0i32 as f32,
                            );
                        }
                        break 'choice_1;
                    }
                    ffi::glyph_rect(
                        this,
                        -1.7_f32,
                        9i32.wrapping_neg() as f32,
                        1.7_f32,
                        0i32 as f32,
                    );
                    ffi::glyph_tri(
                        this,
                        6i32.wrapping_neg() as f32,
                        2i32.wrapping_neg() as f32,
                        6_f32,
                        2i32.wrapping_neg() as f32,
                        0i32 as f32,
                        4_f32,
                    );
                    ffi::glyph_tray(this);
                }
                key if key == (DROP_OFF as i32) => {
                    ffi::glyph_rect(
                        this,
                        -1.7_f32,
                        9i32.wrapping_neg() as f32,
                        1.7_f32,
                        0i32 as f32,
                    );
                    ffi::glyph_tri(
                        this,
                        6i32.wrapping_neg() as f32,
                        2i32.wrapping_neg() as f32,
                        6_f32,
                        2i32.wrapping_neg() as f32,
                        0i32 as f32,
                        4_f32,
                    );
                    ffi::glyph_tray(this);
                }
                key if key == (SWORD as i32) => {
                    ffi::glyph_sword(this, 0i32 as f32, 0i32 as f32, 1_f32, 1_f32);
                }
                key if key == (SWORD_RUNNER as i32) => {
                    ffi::glyph_person(this, 4i32.wrapping_neg() as f32, 2_f32, 0.73_f32);
                    ffi::glyph_sword(this, 3_f32, 2i32.wrapping_neg() as f32, 1_f32, 0.8_f32);
                }
                key if key == (PLANT as i32)
                    || key == (ARMING as i32)
                    || key == (PLANTED as i32) =>
                {
                    ffi::glyph_rect(
                        this,
                        1i32.wrapping_neg() as f32,
                        10i32.wrapping_neg() as f32,
                        1_f32,
                        5i32.wrapping_neg() as f32,
                    );
                    ffi::glyph_rect(
                        this,
                        5i32.wrapping_neg() as f32,
                        6i32.wrapping_neg() as f32,
                        5_f32,
                        4i32.wrapping_neg() as f32,
                    );
                    ffi::glyph_rect(this, -1.6_f32, 4i32.wrapping_neg() as f32, 1.6_f32, 2_f32);
                    ffi::glyph_tri(this, -1.6_f32, 2_f32, 1.6_f32, 2_f32, 0i32 as f32, 5_f32);
                    ffi::glyph_tray(this);
                    if (icon as i32) == (PLANTED as i32) {
                        {
                            let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_10 = std::pin::pin!(Storage::<16>::new(None));
                            let range4_2: Ptr = tmp_10.create(|dst| {
                                {
                                    let items = tmp_9.create(|dst| {
                                        {
                                            zero_bytes(dst, 8);
                                            *dst.add(0).cast::<i32>() = 1i32.wrapping_neg();
                                            *dst.add(4).cast::<i32>() = 1i32;
                                        };
                                    });
                                    *dst.cast::<Ptr>() = items;
                                    *dst.add(8).cast::<usize>() = 2;
                                };
                            });
                            let mut begin4_2: Ptr = ffi::initializer_list_begin(range4_2);
                            let end4_2: Ptr = ffi::initializer_list_end(range4_2);
                            while begin4_2 != end4_2 {
                                {
                                    let s: i32 = *begin4_2.cast::<i32>();
                                    {
                                        ffi::glyph_line_2(
                                            this,
                                            4i32.wrapping_mul(s) as f32,
                                            1_f32,
                                            9i32.wrapping_mul(s) as f32,
                                            2i32.wrapping_neg() as f32,
                                        );
                                        ffi::glyph_line_2(
                                            this,
                                            5i32.wrapping_mul(s) as f32,
                                            2_f32,
                                            10i32.wrapping_mul(s) as f32,
                                            2_f32,
                                        );
                                    }
                                }
                                begin4_2 = begin4_2.wrapping_offset((1i32 as isize) * 4);
                            }
                        }
                    } else {
                        if (icon as i32) == (ARMING as i32) {
                            ffi::glyph_line_2(
                                this,
                                6i32.wrapping_neg() as f32,
                                2i32.wrapping_neg() as f32,
                                4i32.wrapping_neg() as f32,
                                1_f32,
                            );
                            ffi::glyph_line_2(
                                this,
                                6_f32,
                                2i32.wrapping_neg() as f32,
                                4_f32,
                                1_f32,
                            );
                        }
                    }
                }
                key if key == (HILL as i32) => {
                    ffi::glyph_tri(
                        this,
                        10i32.wrapping_neg() as f32,
                        6_f32,
                        1i32.wrapping_neg() as f32,
                        4i32.wrapping_neg() as f32,
                        7_f32,
                        6_f32,
                    );
                    ffi::glyph_tri(this, 0i32 as f32, 6_f32, 5_f32, 0i32 as f32, 10_f32, 6_f32);
                    ffi::glyph_rect(
                        this,
                        2i32.wrapping_neg() as f32,
                        9i32.wrapping_neg() as f32,
                        0i32 as f32,
                        2i32.wrapping_neg() as f32,
                    );
                    ffi::glyph_tri(
                        this,
                        0i32 as f32,
                        9i32.wrapping_neg() as f32,
                        6_f32,
                        7i32.wrapping_neg() as f32,
                        0i32 as f32,
                        5i32.wrapping_neg() as f32,
                    );
                }
                key if key == (TERRITORY as i32) || key == (LOCKED as i32) => {
                    if (icon as i32) == (LOCKED as i32) {
                        {
                            let tmp_11 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::im_draw_list_add_circle(
                                *this.add(GLYPH_DRAW).cast::<Ptr>(),
                                tmp_11.create(|dst| {
                                    ffi::glyph_at(
                                        dst,
                                        this,
                                        0i32 as f32,
                                        5i32.wrapping_neg() as f32,
                                    );
                                }),
                                4_f32 * *this.add(GLYPH_SCALE).cast::<f32>(),
                                *this.add(GLYPH_PAPER).cast::<u32>(),
                                16i32,
                                2_f32 * *this.add(GLYPH_SCALE).cast::<f32>(),
                            );
                        }
                        ffi::glyph_rect(
                            this,
                            7i32.wrapping_neg() as f32,
                            4i32.wrapping_neg() as f32,
                            7_f32,
                            7_f32,
                        );
                        {
                            let tmp_12 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::im_draw_list_add_circle_filled(
                                *this.add(GLYPH_DRAW).cast::<Ptr>(),
                                tmp_12.create(|dst| {
                                    ffi::glyph_at(dst, this, 0i32 as f32, 0i32 as f32);
                                }),
                                1.7_f32 * *this.add(GLYPH_SCALE).cast::<f32>(),
                                *this.add(GLYPH_DARK).cast::<u32>(),
                                10i32,
                            );
                        }
                        {
                            let tmp_13 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_14 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::im_draw_list_add_rect_filled(
                                *this.add(GLYPH_DRAW).cast::<Ptr>(),
                                tmp_13.create(|dst| {
                                    ffi::glyph_at(
                                        dst,
                                        this,
                                        1i32.wrapping_neg() as f32,
                                        0i32 as f32,
                                    );
                                }),
                                tmp_14.create(|dst| {
                                    ffi::glyph_at(dst, this, 1_f32, 4_f32);
                                }),
                                *this.add(GLYPH_DARK).cast::<u32>(),
                            );
                        }
                    } else {
                        ffi::glyph_rect(
                            this,
                            8i32.wrapping_neg() as f32,
                            7i32.wrapping_neg() as f32,
                            8_f32,
                            2_f32,
                        );
                        ffi::glyph_tri(
                            this,
                            8i32.wrapping_neg() as f32,
                            2_f32,
                            8_f32,
                            2_f32,
                            0i32 as f32,
                            10_f32,
                        );
                    }
                }
                key if key == (CONTESTED as i32) => {
                    ffi::glyph_sword(this, 0i32 as f32, 0i32 as f32, 1_f32, 0.94_f32);
                    ffi::glyph_sword(
                        this,
                        0i32 as f32,
                        0i32 as f32,
                        1i32.wrapping_neg() as f32,
                        0.94_f32,
                    );
                }
                key if key == (DESTINATION as i32) => {
                    {
                        let tmp_15 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::im_draw_list_add_circle(
                            *this.add(GLYPH_DRAW).cast::<Ptr>(),
                            tmp_15.create(|dst| {
                                ffi::glyph_at(dst, this, 0i32 as f32, 0i32 as f32);
                            }),
                            8_f32 * *this.add(GLYPH_SCALE).cast::<f32>(),
                            *this.add(GLYPH_PAPER).cast::<u32>(),
                            24i32,
                            2.5f32 * *this.add(GLYPH_SCALE).cast::<f32>(),
                        );
                    }
                    {
                        let tmp_16 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::im_draw_list_add_circle_filled(
                            *this.add(GLYPH_DRAW).cast::<Ptr>(),
                            tmp_16.create(|dst| {
                                ffi::glyph_at(dst, this, 0i32 as f32, 0i32 as f32);
                            }),
                            3_f32 * *this.add(GLYPH_SCALE).cast::<f32>(),
                            *this.add(GLYPH_PAPER).cast::<u32>(),
                            12i32,
                        );
                    }
                }
                key if key == (CROWN as i32) => {
                    ffi::glyph_tri(
                        this,
                        10i32.wrapping_neg() as f32,
                        6i32.wrapping_neg() as f32,
                        0i32 as f32,
                        4_f32,
                        7i32.wrapping_neg() as f32,
                        4_f32,
                    );
                    ffi::glyph_tri(
                        this,
                        0i32 as f32,
                        9i32.wrapping_neg() as f32,
                        7_f32,
                        4_f32,
                        7i32.wrapping_neg() as f32,
                        4_f32,
                    );
                    ffi::glyph_tri(
                        this,
                        10_f32,
                        6i32.wrapping_neg() as f32,
                        7_f32,
                        4_f32,
                        0i32 as f32,
                        4_f32,
                    );
                    ffi::glyph_rect(this, 6i32.wrapping_neg() as f32, 5_f32, 6_f32, 7.5f32);
                }
                key if key == (WOLF as i32) => {
                    {
                        let tmp_17 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_18 = std::pin::pin!(Storage::<16>::new(None));
                        let range3: Ptr = tmp_18.create(|dst| {
                            {
                                let items = tmp_17.create(|dst| {
                                    {
                                        zero_bytes(dst, 8);
                                        *dst.add(0).cast::<i32>() = 1i32.wrapping_neg();
                                        *dst.add(4).cast::<i32>() = 1i32;
                                    };
                                });
                                *dst.cast::<Ptr>() = items;
                                *dst.add(8).cast::<usize>() = 2;
                            };
                        });
                        let mut begin3: Ptr = ffi::initializer_list_begin(range3);
                        let end3: Ptr = ffi::initializer_list_end(range3);
                        while begin3 != end3 {
                            {
                                let s_2: i32 = *begin3.cast::<i32>();
                                {
                                    ffi::glyph_tri(
                                        this,
                                        s_2.wrapping_mul(9i32) as f32,
                                        9i32.wrapping_neg() as f32,
                                        s_2.wrapping_mul(7i32) as f32,
                                        2_f32,
                                        0i32 as f32,
                                        2i32.wrapping_neg() as f32,
                                    );
                                    ffi::glyph_tri(
                                        this,
                                        s_2.wrapping_mul(10i32) as f32,
                                        2_f32,
                                        0i32 as f32,
                                        9_f32,
                                        0i32 as f32,
                                        6i32.wrapping_neg() as f32,
                                    );
                                    ffi::glyph_tri_2(
                                        this,
                                        s_2.wrapping_mul(6i32) as f32,
                                        1i32.wrapping_neg() as f32,
                                        s_2.wrapping_mul(2i32) as f32,
                                        0i32 as f32,
                                        s_2 as f32,
                                        2.8_f32,
                                        *this.add(GLYPH_DARK).cast::<u32>(),
                                    );
                                }
                            }
                            begin3 = begin3.wrapping_offset((1i32 as isize) * 4);
                        }
                    }
                    ffi::glyph_tri_2(
                        this,
                        2i32.wrapping_neg() as f32,
                        5_f32,
                        2_f32,
                        5_f32,
                        0i32 as f32,
                        7_f32,
                        *this.add(GLYPH_DARK).cast::<u32>(),
                    );
                }
                key if key == (BOT as i32) => {
                    ffi::glyph_person(this, 0i32 as f32, 0i32 as f32, 1_f32);
                }
                _ => {}
            }
        }
        if number > 0i32 {
            // The number links a territory to its score card. Keep it even
            // when the crossed swords or padlock replace the shield.
            let badge: bool = (icon as i32) != (TERRITORY as i32);
            let loc_storage = std::pin::pin!(Storage::<8>::new(None));
            let loc = loc_storage.create(|dst| {
                (if badge {
                    ffi::glyph_at(dst, this, 9_f32, 9i32.wrapping_neg() as f32)
                } else {
                    ffi::glyph_at(dst, this, 0i32 as f32, -0.5f32)
                });
            });
            if badge {
                ffi::im_draw_list_add_circle_filled(
                    *this.add(GLYPH_DRAW).cast::<Ptr>(),
                    loc,
                    7_f32 * *this.add(GLYPH_SCALE).cast::<f32>(),
                    *this.add(GLYPH_PAPER).cast::<u32>(),
                    16i32,
                );
            }
            let label_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let label = label_storage.create(|dst| {
                ffi::std_to_string(dst, number);
            });
            let font: Ptr = ffi::im_gui_get_font();
            let size: f32 = ((if number < 10i32 { 15i32 } else { 11i32 }) as f32)
                * *this.add(GLYPH_SCALE).cast::<f32>();
            let dim_storage = std::pin::pin!(Storage::<8>::new(None));
            let dim = dim_storage.create(|dst| {
                ffi::im_font_calc_text_size_a(
                    dst,
                    font,
                    size,
                    1.0E+4f32,
                    0i32 as f32,
                    view::characters(label).first,
                );
            });
            {
                let tmp_19 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_draw_list_add_text(
                    *this.add(GLYPH_DRAW).cast::<Ptr>(),
                    font,
                    size,
                    tmp_19.create(|dst| {
                        ffi::init_im_vec2(
                            dst,
                            *loc.add(IM_VEC2_X).cast::<f32>()
                                - (*dim.add(IM_VEC2_X).cast::<f32>() * 0.5f32),
                            *loc.add(IM_VEC2_Y).cast::<f32>()
                                - (*dim.add(IM_VEC2_Y).cast::<f32>() * 0.5f32),
                        );
                    }),
                    *this.add(GLYPH_DARK).cast::<u32>(),
                    view::characters(label).first,
                );
            }
        }
    }
}

// WaypointHUD::(anonymous namespace)::Draw

// Use the same local camera projection as sight markers. Only actual
// objectives and explicitly tracked enemies may pin to a screen edge.
pub(crate) unsafe extern "C" fn waypoint_hud_anonymous_namespace_draw(
    mut screen: i32,
    point: Ptr,
    icon: u32,
    color: Ptr,
    progress: f32,
    follow: i32,
    number: i32,
    claimant: i32,
    emphasis: f32,
    tracked: bool,
    opacity: f32,
) {
    unsafe {
        if !crate::gui::controls::active() || (icon as i32) < 0 || (icon as i32) >= COUNT as i32 {
            return;
        }
        let views: i32 = ffi::engine_rendered_view_count(ffi::engine_instance()) as i32;
        if (screen < 1i32) || (screen > views) {
            return;
        }
        let viewport_storage = std::pin::pin!(Storage::<16>::new(None));
        let viewport = viewport_storage.create(|dst| {
            ffi::local_viewports_for_player(dst, screen.wrapping_sub(1i32), views);
        });
        let size_storage = std::pin::pin!(Storage::<8>::new(None));
        let size = size_storage.create(|dst| {
            dst.cast::<[f32; 2]>()
                .write(crate::gui::controls::display());
        });
        let bot: bool = (icon as i32) == (BOT as i32);
        let height: f32 = *size.add(IM_VEC2_Y).cast::<f32>()
            * (*viewport.add(RECT_TOP).cast::<f32>() - *viewport.add(RECT_BOTTOM).cast::<f32>());
        let unit: f32 = {
            crate::math::scalar::maximum::<f32>(
                0.76_f32,
                crate::math::scalar::minimum::<f32>(
                    2.5f32,
                    (height + *size.add(IM_VEC2_Y).cast::<f32>()) / 1440.0f32,
                ),
            )
        };
        let mut r: f32 = ((if bot { 10.0f32 } else { 17.0f32 }) * unit) * emphasis;
        let inset: f32 = (r * 1.55_f32) + 2_f32;
        let pixel_storage = std::pin::pin!(Storage::<8>::new(None));
        let pixel = pixel_storage.create(|dst| {
            (view::Components::<2>::splat(0.0)).store(dst);
        });
        let locator: bool = !bot || tracked;
        if !ffi::project_to_local_screen(screen, point, inset, pixel, !locator, locator) {
            return;
        }
        let mut left: f32 =
            (*viewport.add(RECT_LEFT).cast::<f32>() * *size.add(IM_VEC2_X).cast::<f32>()) + inset;
        let mut right: f32 =
            (*viewport.add(RECT_RIGHT).cast::<f32>() * *size.add(IM_VEC2_X).cast::<f32>()) - inset;
        let mut top: f32 = ((1_f32 - *viewport.add(RECT_TOP).cast::<f32>())
            * *size.add(IM_VEC2_Y).cast::<f32>())
            + inset;
        let mut bottom: f32 = ((1_f32 - *viewport.add(RECT_BOTTOM).cast::<f32>())
            * *size.add(IM_VEC2_Y).cast::<f32>())
            - inset;
        let mut ceiling: f32 = {
            let tmp_4 = std::pin::pin!(Storage::<4>::new(None));
            *(ffi::std_min(
                (&raw mut bottom).cast::<u8>(),
                ffi::std_max(
                    (&raw mut top).cast::<u8>(),
                    tmp_4.put(ffi::match_score_score_strip_height() + inset),
                ),
            ))
            .cast::<f32>()
        };
        let at_storage = std::pin::pin!(Storage::<8>::new(None));
        let at = at_storage.create(|dst| {
            ffi::init_im_vec2(
                dst,
                *pixel.wrapping_add(0).cast::<f32>(),
                *size.add(IM_VEC2_Y).cast::<f32>() - *pixel.wrapping_add(4).cast::<f32>(),
            );
        });
        let tip_storage = std::pin::pin!(Storage::<8>::new(None));
        let tip = tip_storage.create(|dst| {
            ffi::init_im_vec2(dst, 0i32 as f32, 1_f32);
        });
        if *at.add(IM_VEC2_X).cast::<f32>() <= (left + 0.1_f32) {
            {
                let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_vec2_assign(
                    tip,
                    tmp_5.create(|dst| {
                        ffi::init_im_vec2(dst, 1i32.wrapping_neg() as f32, 0i32 as f32);
                    }),
                );
            }
        } else {
            if *at.add(IM_VEC2_X).cast::<f32>() >= (right - 0.1_f32) {
                {
                    let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::im_vec2_assign(
                        tip,
                        tmp_6.create(|dst| {
                            ffi::init_im_vec2(dst, 1_f32, 0i32 as f32);
                        }),
                    );
                }
            } else {
                if *at.add(IM_VEC2_Y).cast::<f32>() <= (ceiling + 0.1_f32) {
                    {
                        let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::im_vec2_assign(
                            tip,
                            tmp_7.create(|dst| {
                                ffi::init_im_vec2(dst, 0i32 as f32, 1i32.wrapping_neg() as f32);
                            }),
                        );
                    }
                }
            }
        }
        if !locator && (*at.add(IM_VEC2_Y).cast::<f32>() < ceiling) {
            return;
        }
        // Reserve a line for the remote player's name below a carrier or role.
        // Leave edge pointers on the edge even if their target is behind us.
        if ((!bot && (follow >= 0i32)) && (*tip.add(IM_VEC2_Y).cast::<f32>() == 1_f32))
            && (*at.add(IM_VEC2_Y).cast::<f32>() < (bottom - 0.1_f32))
        {
            {
                let place = at.add(IM_VEC2_Y);
                *place.cast::<f32>() = *place.cast::<f32>() - ((r * 1.55_f32) + (9_f32 * unit));
            };
        }
        *at.add(IM_VEC2_Y).cast::<f32>() =
            crate::math::scalar::maximum::<f32>(ceiling, (at.add(IM_VEC2_Y)).cast::<f32>().read());
        // Same-direction objectives share an edge. Fan out along that edge
        // before moving inward. Never push a marker into the next player's view.
        let fits_storage = std::pin::pin!(Storage::<48>::new(None));
        let fits = fits_storage.create(|dst| {
            {
                zero_bytes(dst, 48);
                *dst.add(0).cast::<Ptr>() = (&raw mut left).cast::<u8>();
                *dst.add(8).cast::<Ptr>() = (&raw mut right).cast::<u8>();
                *dst.add(16).cast::<Ptr>() = (&raw mut ceiling).cast::<u8>();
                *dst.add(24).cast::<Ptr>() = (&raw mut bottom).cast::<u8>();
                *dst.add(32).cast::<Ptr>() = (&raw mut screen).cast::<u8>();
                *dst.add(40).cast::<Ptr>() = (&raw mut r).cast::<u8>();
            };
        });
        if {
            let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
            !(waypoint_hud_anonymous_namespace_draw_fits(
                fits,
                tmp_8.create(|dst| {
                    copy_bytes(at, dst, 8);
                }),
            ))
        } {
            if !locator {
                return;
            }
            let horizontal: bool = (*at.add(IM_VEC2_Y).cast::<f32>() <= (ceiling + 0.1_f32))
                || (*at.add(IM_VEC2_Y).cast::<f32>() >= (bottom - 0.1_f32));
            {
                let mut i: i32 = 0i32;
                'cycle_1: while i < 24i32 {
                    {
                        let distance: f32 = ((i.wrapping_div(4i32).wrapping_add(1i32) as f32)
                            * ((2.55_f32 * r) + 3_f32))
                            * ((if i.wrapping_rem(2i32) != 0i32 {
                                1i32.wrapping_neg()
                            } else {
                                1i32
                            }) as f32);
                        let q_storage = std::pin::pin!(Storage::<8>::new(None));
                        let q = q_storage.create(|dst| {
                            copy_bytes(at, dst, 8);
                        });
                        if ((i.wrapping_rem(4i32) < 2i32) as i32) == (horizontal as i32) {
                            {
                                let place = q.add(IM_VEC2_X);
                                *place.cast::<f32>() = *place.cast::<f32>() + distance;
                            };
                        } else {
                            {
                                let place = q.add(IM_VEC2_Y);
                                *place.cast::<f32>() = *place.cast::<f32>() + distance;
                            };
                        }
                        if {
                            let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
                            waypoint_hud_anonymous_namespace_draw_fits(
                                fits,
                                tmp_9.create(|dst| {
                                    copy_bytes(q, dst, 8);
                                }),
                            )
                        } {
                            ffi::im_vec2_assign_2(at, q);
                            break 'cycle_1;
                        }
                    }
                    i = i.wrapping_add(1i32);
                }
            }
        }
        {
            let tmp_10 = std::pin::pin!(Storage::<32>::new(None));
            ffi::vector_push_back(
                ffi::global_pins(),
                tmp_10.create(|dst| {
                    {
                        zero_bytes(dst, 32);
                        *dst.add(PIN_ICON).cast::<u32>() = icon;
                        *dst.add(PIN_SCREEN).cast::<i32>() = screen;
                        *dst.add(PIN_FOLLOW).cast::<i32>() = follow;
                        *dst.add(PIN_NUMBER).cast::<i32>() = number;
                        *dst.add(PIN_R).cast::<f32>() = r;
                        *dst.add(PIN_PROGRESS).cast::<f32>() = progress;
                        copy_bytes(at, dst.add(PIN_CENTER), 8);
                    };
                }),
            );
        }
        let mut draw: Ptr = ffi::im_gui_get_background_draw_list();
        let dark: u32 = (((((245_f32 * opacity) as i32) as u32).wrapping_shl(24i32 as u32)
            | (23i32 as u32).wrapping_shl(16i32 as u32))
            | (17i32 as u32).wrapping_shl(8i32 as u32))
            | (13i32 as u32).wrapping_shl(0i32 as u32);
        let paper: u32 = (((((255_f32 * opacity) as i32) as u32).wrapping_shl(24i32 as u32)
            | (228i32 as u32).wrapping_shl(16i32 as u32))
            | (250i32 as u32).wrapping_shl(8i32 as u32))
            | (255i32 as u32).wrapping_shl(0i32 as u32);
        let team: u32 = ffi::waypoint_hud_anonymous_namespace_ink(color, opacity);
        // A short pointer points down at a visible objective, or out of the
        // viewport when the actual point is behind or outside the camera.
        let pointer_storage = std::pin::pin!(Storage::<32>::new(None));
        let pointer = pointer_storage.create(|dst| {
            {
                zero_bytes(dst, 32);
                *dst.add(0).cast::<Ptr>() = (&raw mut draw).cast::<u8>();
                *dst.add(8).cast::<Ptr>() = at;
                *dst.add(16).cast::<Ptr>() = tip;
                *dst.add(24).cast::<Ptr>() = (&raw mut r).cast::<u8>();
            };
        });
        waypoint_hud_anonymous_namespace_draw_pointer(pointer, 0.62_f32, 1.53_f32, dark);
        ffi::im_draw_list_add_circle_filled(draw, at, r + 1.2_f32, dark, 28i32);
        waypoint_hud_anonymous_namespace_draw_pointer(pointer, 0.46_f32, 1.38f32, team);
        ffi::im_draw_list_add_circle_filled(draw, at, r, team, 28i32);
        ffi::im_draw_list_add_circle_filled(draw, at, r * 0.82_f32, dark, 28i32);
        {
            let tmp_11 = std::pin::pin!(Storage::<32>::new(None));
            ffi::glyph_draw_icon(
                tmp_11.create(|dst| {
                    {
                        zero_bytes(dst, 32);
                        *dst.add(GLYPH_DRAW).cast::<Ptr>() = draw;
                        copy_bytes(at, dst.add(GLYPH_CENTER), 8);
                        *dst.add(GLYPH_SCALE).cast::<f32>() =
                            r / (if bot { 12.0f32 } else { 13.8_f32 });
                        *dst.add(GLYPH_PAPER).cast::<u32>() = paper;
                        *dst.add(GLYPH_DARK).cast::<u32>() = dark;
                    };
                }),
                icon,
                number,
            );
        }
        if progress > (0i32 as f32) {
            let w: f32 = r * 1.18_f32;
            let y: f32 = *at.add(IM_VEC2_Y).cast::<f32>() + (r * 0.96_f32);
            {
                let tmp_12 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_13 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_draw_list_add_rect_filled_2(
                    draw,
                    tmp_12.create(|dst| {
                        ffi::init_im_vec2(
                            dst,
                            (*at.add(IM_VEC2_X).cast::<f32>() - w) - 1_f32,
                            y - 1_f32,
                        );
                    }),
                    tmp_13.create(|dst| {
                        ffi::init_im_vec2(
                            dst,
                            (*at.add(IM_VEC2_X).cast::<f32>() + w) + 1_f32,
                            (y + (r * 0.35_f32)) + 1_f32,
                        );
                    }),
                    dark,
                    2_f32,
                );
            }
            {
                let tmp_14 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_15 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_draw_list_add_rect_filled_2(
                    draw,
                    tmp_14.create(|dst| {
                        ffi::init_im_vec2(dst, *at.add(IM_VEC2_X).cast::<f32>() - w, y);
                    }),
                    tmp_15.create(|dst| {
                        ffi::init_im_vec2(
                            dst,
                            *at.add(IM_VEC2_X).cast::<f32>() + w,
                            y + (r * 0.35_f32),
                        );
                    }),
                    (((255i32 as u32).wrapping_shl(24i32 as u32)
                        | (75i32 as u32).wrapping_shl(16i32 as u32))
                        | (64i32 as u32).wrapping_shl(8i32 as u32))
                        | (58i32 as u32).wrapping_shl(0i32 as u32),
                    1_f32,
                );
            }
            let fill: u32 = {
                let tmp_16 = std::pin::pin!(Storage::<12>::new(None));
                if claimant > 0i32 {
                    ffi::waypoint_hud_anonymous_namespace_ink(
                        tmp_16.create(|dst| {
                            ffi::online_lobby_team_color(claimant).store(dst);
                        }),
                        1_f32,
                    )
                } else {
                    team
                }
            };
            {
                let tmp_17 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_19 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_draw_list_add_rect_filled_2(
                    draw,
                    tmp_17.create(|dst| {
                        ffi::init_im_vec2(dst, *at.add(IM_VEC2_X).cast::<f32>() - w, y);
                    }),
                    tmp_19.create(|dst| {
                        ffi::init_im_vec2(
                            dst,
                            (*at.add(IM_VEC2_X).cast::<f32>() - w)
                                + ((2_f32 * w)
                                    * crate::math::scalar::minimum::<f32>(1.0f32, progress)),
                            y + (r * 0.35_f32),
                        );
                    }),
                    fill,
                    1_f32,
                );
            }
        }
    }
}
pub(crate) unsafe extern "C" fn waypoint_hud_anonymous_namespace_draw_fits(
    environment: Ptr,
    p: Ptr,
) -> bool {
    unsafe {
        let left = *environment.add(0).cast::<Ptr>();
        let right = *environment.add(8).cast::<Ptr>();
        let ceiling = *environment.add(16).cast::<Ptr>();
        let bottom = *environment.add(24).cast::<Ptr>();
        let screen = *environment.add(32).cast::<Ptr>();
        let r = *environment.add(40).cast::<Ptr>();
        {
            if (((*p.add(IM_VEC2_X).cast::<f32>() < (*left.cast::<f32>() - 0.1_f32))
                || (*p.add(IM_VEC2_X).cast::<f32>() > (*right.cast::<f32>() + 0.1_f32)))
                || (*p.add(IM_VEC2_Y).cast::<f32>() < (*ceiling.cast::<f32>() - 0.1_f32)))
                || (*p.add(IM_VEC2_Y).cast::<f32>() > (*bottom.cast::<f32>() + 0.1_f32))
            {
                return false;
            }
            {
                let range3: Ptr = ffi::global_pins();
                let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin3 = begin3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<32>(range3).first);
                });
                let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                let end3 = end3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<32>(range3).last);
                });
                while view::cursor(begin3) != view::cursor(end3) {
                    'body_1: {
                        let other: Ptr = view::cursor(begin3);
                        {
                            if *other.add(PIN_SCREEN).cast::<i32>() != *screen.cast::<i32>() {
                                break 'body_1;
                            }
                            let gap: f32 = ((*other.add(PIN_R).cast::<f32>() + *r.cast::<f32>())
                                * 1.18_f32)
                                + 2_f32;
                            if (ffi::std_abs(
                                *p.add(IM_VEC2_X).cast::<f32>()
                                    - *other.add(PIN_CENTER).add(IM_VEC2_X).cast::<f32>(),
                            ) < gap)
                                && (ffi::std_abs(
                                    *p.add(IM_VEC2_Y).cast::<f32>()
                                        - *other.add(PIN_CENTER).add(IM_VEC2_Y).cast::<f32>(),
                                ) < gap)
                            {
                                return false;
                            }
                        }
                    }
                    view::advance_cursor(begin3, 32);
                }
            }
            true
        }
    }
}
pub(crate) unsafe extern "C" fn waypoint_hud_anonymous_namespace_draw_pointer(
    environment: Ptr,
    width: f32,
    length: f32,
    tint: u32,
) {
    unsafe {
        let draw = *environment.add(0).cast::<Ptr>();
        let at = *environment.add(8).cast::<Ptr>();
        let tip = *environment.add(16).cast::<Ptr>();
        let r = *environment.add(24).cast::<Ptr>();
        {
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_draw_list_add_triangle_filled(
                    *draw.cast::<Ptr>(),
                    tmp.create(|dst| {
                        ffi::init_im_vec2(
                            dst,
                            *at.add(IM_VEC2_X).cast::<f32>()
                                + (((*tip.add(IM_VEC2_X).cast::<f32>() * 0.75f32)
                                    - (*tip.add(IM_VEC2_Y).cast::<f32>() * width))
                                    * *r.cast::<f32>()),
                            *at.add(IM_VEC2_Y).cast::<f32>()
                                + (((*tip.add(IM_VEC2_Y).cast::<f32>() * 0.75f32)
                                    + (*tip.add(IM_VEC2_X).cast::<f32>() * width))
                                    * *r.cast::<f32>()),
                        );
                    }),
                    tmp_2.create(|dst| {
                        ffi::init_im_vec2(
                            dst,
                            *at.add(IM_VEC2_X).cast::<f32>()
                                + (((*tip.add(IM_VEC2_X).cast::<f32>() * 0.75f32)
                                    + (*tip.add(IM_VEC2_Y).cast::<f32>() * width))
                                    * *r.cast::<f32>()),
                            *at.add(IM_VEC2_Y).cast::<f32>()
                                + (((*tip.add(IM_VEC2_Y).cast::<f32>() * 0.75f32)
                                    - (*tip.add(IM_VEC2_X).cast::<f32>() * width))
                                    * *r.cast::<f32>()),
                        );
                    }),
                    tmp_3.create(|dst| {
                        ffi::init_im_vec2(
                            dst,
                            *at.add(IM_VEC2_X).cast::<f32>()
                                + ((*tip.add(IM_VEC2_X).cast::<f32>() * length) * *r.cast::<f32>()),
                            *at.add(IM_VEC2_Y).cast::<f32>()
                                + ((*tip.add(IM_VEC2_Y).cast::<f32>() * length) * *r.cast::<f32>()),
                        );
                    }),
                    tint,
                );
            }
        }
    }
}

// WaypointHUD::(anonymous namespace)::Objective
pub(crate) unsafe extern "C" fn waypoint_hud_anonymous_namespace_objective(
    screen: i32,
    point: Ptr,
    icon: u32,
    color: Ptr,
    progress: f32,
    follow: i32,
    number: i32,
    claimant: i32,
    emphasis: f32,
) {
    unsafe {
        {
            ffi::waypoint_hud_anonymous_namespace_draw(
                screen,
                point,
                icon,
                color,
                progress,
                follow,
                number,
                claimant,
                crate::math::scalar::maximum::<f32>(
                    0.75f32,
                    crate::math::scalar::minimum::<f32>(1.4_f32, emphasis),
                ),
                false,
                1_f32,
            );
        }
    }
}

// WaypointHUD::Attach
pub(crate) unsafe extern "C" fn waypoint_hud_attach(context: Ptr) {
    unsafe {
        ffi::as_context_register_enum(context, c_text(c"WaypointIcon"));
        {
            let mut i: i32 = 0i32;
            while i < (COUNT as i32) {
                {
                    {
                        let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_2 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::as_context_register_enum_value(
                            context,
                            c_text(c"WaypointIcon"),
                            view::characters(tmp_2.create(|dst| {
                                ffi::std_add(
                                    dst,
                                    tmp.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"wp_"));
                                    }),
                                    icon_name(i as u32),
                                );
                            }))
                            .first,
                            i,
                        );
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        HostCall::Cdecl(crate::online::waypoint_hud::waypoint_hud_anonymous_namespace_objective as *const ()).function(
            context,
            c"void Waypoint(int screen, const vec3 &in point, WaypointIcon icon, const vec3 &in color, float progress=0, int follow=-1, int number=0, int claimant=0, float emphasis=1)",
            None,
        );
    }
}

// WaypointHUD::BeginFrame
pub(crate) unsafe extern "C" fn waypoint_hud_begin_frame() {
    unsafe {
        ffi::vector_clear(ffi::global_pins());
    }
}

// WaypointHUD::Tracks

// A carrier or role marker already identifies this actor in this view.
pub(crate) unsafe extern "C" fn waypoint_hud_tracks(screen: i32, player_id: i32) -> bool {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_any_of(
                tmp.create(|dst| {
                    view::set_pointer(dst, view::elements::<32>(ffi::global_pins()).first);
                }),
                tmp_2.create(|dst| {
                    view::set_pointer(dst, view::elements::<32>(ffi::global_pins()).last);
                }),
                tmp_3.create(|dst| {
                    {
                        zero_bytes(dst, 8);
                        *dst.add(0).cast::<i32>() = screen;
                        *dst.add(4).cast::<i32>() = player_id;
                    };
                }),
            )
        }
    }
}
pub(crate) unsafe extern "C" fn waypoint_hud_tracks_callback(environment: Ptr, pin: Ptr) -> bool {
    unsafe {
        let screen = environment.add(0);
        let player_id = environment.add(4);
        {
            (*pin.add(PIN_SCREEN).cast::<i32>() == *screen.cast::<i32>())
                && (*pin.add(PIN_FOLLOW).cast::<i32>() == *player_id.cast::<i32>())
        }
    }
}

// WaypointHUD::DrawRosterTag
pub(crate) unsafe extern "C" fn waypoint_hud_draw_roster_tag(
    screen: i32,
    seat: Ptr,
    actor: Ptr,
    tracked: bool,
) {
    unsafe {
        if ((screen < 1i32) || (screen > ffi::active_cameras_num_cameras()))
            || (!tracked && !(*actor.add(MOVEMENT_OBJECT_VISIBLE).cast::<bool>()))
        {
            return;
        }
        // Keep the old close-range name tag fade. A bot waypoint must not
        // reveal an unseen opponent through terrain or across the map.
        let mut opacity: f32 = 1_f32;
        if !tracked {
            let range: f32 = {
                let tmp = std::pin::pin!(Storage::<12>::new(None));
                let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                ffi::length(tmp_2.create(|dst| {
                    view::Components::<3>::load(actor.add(MOVEMENT_OBJECT_POSITION))
                        .sub(view::Components::<3>::load(tmp.create(|dst| {
                            ffi::camera_get_pos(ffi::active_cameras_get_camera(
                                crate::timeline::views::camera(screen.wrapping_sub(1i32)),
                            ))
                            .store(dst);
                        })))
                        .store(dst);
                }))
            };
            if range >= 15_f32 {
                return;
            }
            {
                opacity = crate::math::scalar::minimum::<f32>(1.0f32, (15_f32 - range) * 0.2_f32);
            }
        }
        let net: Ptr = ffi::online_instance();
        let assigned: i32 =
            ffi::online_assigned_mode_team(net, *seat.add(PLAYER_STATE_OBJECT_ID).cast::<i32>());
        let mut team: i32 = if assigned > 0i32 {
            assigned
        } else {
            if ffi::online_uses_lobby_teams(net) {
                *seat.add(PLAYER_STATE_TEAM).cast::<i32>()
            } else {
                1i32
            }
        };
        if ffi::online_is_competitive(net) && ffi::online_is_free_for_all(net) {
            team = *seat.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() as i32;
        }
        let tint_storage = std::pin::pin!(Storage::<12>::new(None));
        let tint = tint_storage.create(|dst| {
            (if tracked {
                (view::Components::<3>([1_f32, 0.36_f32, 0.22_f32])).store(dst);
            } else {
                {
                    ffi::online_lobby_team_color(team).store(dst);
                }
            });
        });
        if !(*seat.add(PLAYER_STATE_IS_BOT).cast::<bool>()) {
            let name: Ptr = view::characters(seat.add(PLAYER_STATE_PLAYERNAME)).first;
            let size_storage = std::pin::pin!(Storage::<8>::new(None));
            let size = size_storage.create(|dst| {
                ffi::im_gui_calc_text_size(dst, name);
            });
            let pixel_storage = std::pin::pin!(Storage::<8>::new(None));
            let pixel = pixel_storage.create(|dst| {
                (view::Components::<2>::splat(0.0)).store(dst);
            });
            if {
                let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
                !(ffi::project_to_local_screen(
                    screen,
                    tmp_6.create(|dst| {
                        view::Components::<3>::load(actor.add(MOVEMENT_OBJECT_POSITION))
                            .add(view::Components::<3>::load(tmp_5.create(|dst| {
                                (view::Components::<3>([(0i32 as f32), 1_f32, (0i32 as f32)]))
                                    .store(dst);
                            })))
                            .store(dst);
                    }),
                    (*size.add(IM_VEC2_X).cast::<f32>() * 0.5f32) + 2_f32,
                    pixel,
                    true,
                    false,
                ))
            } {
                return;
            }
            let x: f32 = *pixel.wrapping_add(0).cast::<f32>()
                - (*size.add(IM_VEC2_X).cast::<f32>() * 0.5f32);
            let y: f32 = (crate::gui::controls::display()[1]
                - *pixel.wrapping_add(4).cast::<f32>())
                - *size.add(IM_VEC2_Y).cast::<f32>();
            let draw: Ptr = ffi::im_gui_get_background_draw_list();
            {
                let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_draw_list_add_text_2(
                    draw,
                    tmp_7.create(|dst| {
                        ffi::init_im_vec2(dst, x + 1_f32, y + 1_f32);
                    }),
                    (((((255_f32 * opacity) as i32) as u32).wrapping_shl(24i32 as u32)
                        | (0i32 as u32).wrapping_shl(16i32 as u32))
                        | (0i32 as u32).wrapping_shl(8i32 as u32))
                        | (0i32 as u32).wrapping_shl(0i32 as u32),
                    name,
                );
            }
            {
                let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_draw_list_add_text_2(
                    draw,
                    tmp_8.create(|dst| {
                        ffi::init_im_vec2(dst, x, y);
                    }),
                    ffi::waypoint_hud_anonymous_namespace_ink(tint, opacity),
                    name,
                );
            }
            return;
        }
        {
            let tmp_9 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_10 = std::pin::pin!(Storage::<12>::new(None));
            ffi::waypoint_hud_anonymous_namespace_draw(
                screen,
                tmp_10.create(|dst| {
                    view::Components::<3>::load(actor.add(MOVEMENT_OBJECT_POSITION))
                        .add(view::Components::<3>::load(tmp_9.create(|dst| {
                            (view::Components::<3>([(0i32 as f32), 1.3_f32, (0i32 as f32)]))
                                .store(dst);
                        })))
                        .store(dst);
                }),
                BOT,
                tint,
                0i32 as f32,
                *seat.add(PLAYER_STATE_PLAYER_ID).cast::<u32>() as i32,
                0i32,
                0i32,
                if tracked { 1.2_f32 } else { 1.0f32 },
                tracked,
                opacity,
            );
        }
    }
}

// WaypointHUD::Inspect
pub(crate) unsafe extern "C" fn waypoint_hud_inspect(output: Ptr) -> Ptr {
    unsafe {
        let out_value_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
        let out_value = out_value_storage.create(|dst| {
            ffi::init_value(dst, ARRAY_VALUE);
        });
        {
            let range1: Ptr = ffi::global_pins();
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<32>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<32>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let pin: Ptr = view::cursor(begin1);
                    {
                        let entry_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                        let entry = entry_storage.create(|dst| {
                            ffi::init_value_2(dst);
                        });
                        {
                            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at(entry, c_text(c"icon")),
                                tmp.create(|dst| {
                                    ffi::init_value_3(
                                        dst,
                                        icon_name(*pin.add(PIN_ICON).cast::<u32>()),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_2 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at(entry, c_text(c"screen")),
                                tmp_2.create(|dst| {
                                    ffi::init_value_4(dst, *pin.add(PIN_SCREEN).cast::<i32>());
                                }),
                            );
                        }
                        {
                            let tmp_3 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at(entry, c_text(c"follow")),
                                tmp_3.create(|dst| {
                                    ffi::init_value_4(dst, *pin.add(PIN_FOLLOW).cast::<i32>());
                                }),
                            );
                        }
                        {
                            let tmp_4 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at(entry, c_text(c"number")),
                                tmp_4.create(|dst| {
                                    ffi::init_value_4(dst, *pin.add(PIN_NUMBER).cast::<i32>());
                                }),
                            );
                        }
                        {
                            let tmp_5 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at(entry, c_text(c"progress")),
                                tmp_5.create(|dst| {
                                    ffi::init_value_5(
                                        dst,
                                        *pin.add(PIN_PROGRESS).cast::<f32>() as f64,
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_6 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at(entry, c_text(c"x")),
                                tmp_6.create(|dst| {
                                    ffi::init_value_5(
                                        dst,
                                        *pin.add(PIN_CENTER).add(IM_VEC2_X).cast::<f32>() as f64,
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_7 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at(entry, c_text(c"y")),
                                tmp_7.create(|dst| {
                                    ffi::init_value_5(
                                        dst,
                                        *pin.add(PIN_CENTER).add(IM_VEC2_Y).cast::<f32>() as f64,
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_8 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at(entry, c_text(c"radius")),
                                tmp_8.create(|dst| {
                                    ffi::init_value_5(dst, *pin.add(PIN_R).cast::<f32>() as f64);
                                }),
                            );
                        }
                        ffi::value_append(out_value, entry);
                    }
                }
                view::advance_cursor(begin1, 32);
            }
        }
        ffi::init_value_6(output, out_value);
        output
    }
}

pub(crate) unsafe fn stroke(this: Ptr, x: f32, y: f32, u: f32, v: f32) {
    unsafe { glyph_line(this, x, y, u, v, 2.0) }
}
