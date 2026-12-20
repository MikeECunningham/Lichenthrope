//! GUI/progression_ui from Overdone. Modified and translated to Rust.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

#[rustfmt::skip]
#[path = "bindings/progression_ui.rs"]
mod ffi;
pub(crate) mod panel;

struct Tier {
    surface: u32,
    accent: u32,
    name: &'static std::ffi::CStr,
}
impl Tier {
    const fn new([r, g, b]: [u8; 3], [x, y, z]: [u8; 3], name: &'static std::ffi::CStr) -> Self {
        Self {
            surface: u32::from_le_bytes([r, g, b, 255]),
            accent: u32::from_le_bytes([x, y, z, 255]),
            name,
        }
    }
}

fn rarity(index: i32) -> &'static Tier {
    const TIERS: [Tier; 5] = [
        Tier::new([56, 56, 56], [205, 205, 205], c"Common"),
        Tier::new([30, 74, 47], [136, 221, 146], c"Uncommon"),
        Tier::new([30, 59, 99], [144, 196, 255], c"Rare"),
        Tier::new([78, 44, 99], [224, 166, 255], c"Epic"),
        Tier::new([108, 54, 24], [255, 182, 112], c"Legendary"),
    ];
    &TIERS[index.clamp(0, 4) as usize]
}
use crate::{NULL, OnceValue, Ptr, Storage, array_element, c_text, copy_bytes, view, zero_bytes};

const BOX_X: usize = 0;
const BOX_Y: usize = 4;
const BOX_W: usize = 8;
const BOX_H: usize = 12;
const IM_VEC2_X: usize = 0;
const IM_VEC2_Y: usize = 4;
const RECT_LEFT: usize = 0;
const RECT_TOP: usize = 12;
const RECT_RIGHT: usize = 8;
const RECT_BOTTOM: usize = 4;
const GRAPHICS_WINDOW_DIMS: usize = 1748;
const WALLET_HELD: usize = 8;
const WALLET_WORLD_REMAINING: usize = 88;
const WALLET_POOL: usize = 16;
const WALLET_ENCOUNTER_EXPECTED: usize = 96;
const WALLET_STARTED: usize = 64;
const WALLET_DURATION: usize = 72;
const WALLET_HELD_FROM: usize = 24;
const WALLET_HELD_GOAL: usize = 40;
const WALLET_POOL_FROM: usize = 32;
const WALLET_POOL_GOAL: usize = 48;
const WALLET_SEEN: usize = 0;
const WALLET_COMMIT: usize = 56;
const WALLET_STRENGTH: usize = 80;
const SEAT_SOCKET_MENU: usize = 184;
const SEAT_FOCUS: usize = 120;
const SEAT_SCROLL: usize = 236;
const SEAT_DROPDOWN: usize = 105;
const SEAT_DRAG_COLUMN: usize = 244;
const ARTWORK_PATH: usize = 0;
const ARTWORK_ABBREVIATION: usize = 8;
const ARTWORK_MIRROR: usize = 16;
const ARTWORK_BLADE: usize = 17;
const ARTWORK_HORIZONTAL: usize = 18;
const CATEGORY_SKINS: usize = 112;
const SKIN_ARTWORK: usize = 64;
const CATEGORY_OFFHAND: usize = 101;
const CATEGORY_GRIP_HANDS: usize = 104;
const PAIR_FIRST: usize = 0;
const PAIR_SECOND: usize = 32;
const PAIR_FIRST_2: usize = 0;
const PAIR_SECOND_2: usize = 8;
const PLAYER_INPUT_ENABLED: usize = 0;
const PLAYER_INPUT_REMOTE_CONTROLLED: usize = 1;
const PLAYER_INPUT_KEY_DOWN: usize = 8;
const PAIR_SECOND_3: usize = 32;
const KEY_STATE_COUNT: usize = 0;
const KEY_STATE_DEPTH: usize = 8;
const PANEL_BOUNDS: usize = 0;
const PANEL_WALLET: usize = 16;
const PANEL_HEADING: usize = 32;
const PANEL_NOTE: usize = 48;
const PANEL_STATS: usize = 64;
const PANEL_LIST: usize = 80;
const ARRAY_M_ELEMS: usize = 0;
const PANEL_TOTAL: usize = 112;
const PANEL_COLUMNS: usize = 124;
const PANEL_COMPACT_CARDS: usize = 125;
const PANEL_BUTTONS: usize = 128;
const PANEL_SECTIONS: usize = 152;
const PANEL_EMPTY_UPGRADES: usize = 176;
const PANEL_EMPTY_TEXT: usize = 208;
const PANEL_EMPTY_FONT_SIZE: usize = 224;
const PANEL_SCALE: usize = 120;
const BUTTON_ID: usize = 0;
const BUTTON_TITLE: usize = 32;
const BUTTON_DETAIL: usize = 64;
const BUTTON_BADGE: usize = 96;
const BUTTON_ACTION: usize = 128;
const BUTTON_BOX: usize = 132;
const BUTTON_ACTIVE: usize = 148;
const BUTTON_IN_LIST: usize = 149;
const BUTTON_TARGET: usize = 152;
const BUTTON_RARITY: usize = 156;
const BUTTON_ARMOR_MATERIAL: usize = 160;
const BUTTON_COLUMN: usize = 164;
const BUTTON_UNAFFORDABLE: usize = 168;
const BUTTON_TIER_OWNED: usize = 172;
const BUTTON_TIER_TOTAL: usize = 176;
const SEAT_PAGE: usize = 108;
const SEAT_TARGET: usize = 112;
const PLAYER_STATE_PLAYERNAME: usize = 24;
const PLAYER_STATE_PLAYER_ID: usize = 0;
const HEADING_TITLE: usize = 0;
const HEADING_Y: usize = 8;
const CATEGORY_LABEL: usize = 32;
const CATEGORY_ID: usize = 0;
const SEAT_NOTICE: usize = 152;
const SEAT_NOTICE_UNTIL: usize = 216;
const KEYBOARD_KEYCODE_INPUT_BUFFER_SEQUENCE_COUNTER: usize = 316;
const KEYBOARD_KEYCODE_INPUT_BUFFER_COUNT: usize = 576;
const SEAT_NEXT_REWARD_KEY: usize = 284;
const KEYBOARD_KEYCODE_INPUT_BUFFER: usize = 320;
const KEYBOARD_PRESS_MOD: usize = 12;
const KEYBOARD_PRESS_SCANCODE: usize = 8;
const SEAT_NEXT_SHOP_KEY: usize = 286;
const SEAT_REWARD_GENERATION: usize = 280;
const PLAYER_STATE_LOCAL_INDEX: usize = 8;
const JOYSTICK_PRESS_S_ID: usize = 0;
const SEAT_NEXT_REWARD_PAD: usize = 288;
const JOYSTICK_PRESS_INPUT: usize = 4;
const PAIR_SECOND_4: usize = 8;
const JOYSTICK_STRUCT_PLAYER_INPUT: usize = 432;
const SEAT_DRAG_OFFSET: usize = 248;
const SEAT_STICK_LATCHED: usize = 260;
const SEAT_OLD_DX: usize = 252;
const SEAT_OLD_DY: usize = 256;
const SEAT_NEXT_MOVE: usize = 264;
const SEAT_SELL_FLOOR_DOWN: usize = 276;
const SEAT_ACCEPT_DOWN: usize = 272;
const SEAT_BACK_DOWN: usize = 273;
const SEAT_PURCHASE_SERIAL: usize = 232;
const SEAT_PURCHASE_UNTIL: usize = 224;
const SEAT_WALLET: usize = 0;
const SEAT_PREVIOUS_MOUSE: usize = 292;
const SEAT_HEAL_DOWN: usize = 274;
const SEAT_READY_DOWN: usize = 275;
const PAIR_FIRST_3: usize = 0;
const PAIR_SECOND_5: usize = 4;
const PAIR_SECOND_6: usize = 8;
const SCENE_GRAPH_LEVEL: usize = 40;
const LEVEL_SHOWING_RESULTS: usize = 48;
const PLAYER_STATE_IS_BOT: usize = 21;
const PLAYER_STATE_SCREEN: usize = 16;
const ENGINE_WAITING_FOR_INPUT: usize = 6648;
const ENGINE_PAUSED: usize = 47;
const SCENE_GRAPH_MAP_EDITOR: usize = 32;
const MAP_EDITOR_STATE: usize = 0;
const SEAT_SHOPPING: usize = 104;
const PAIR_FIRST_4: usize = 0;
const WOOD: u32 = 1u32;
const CHITIN: u32 = 2u32;
const GREY: u32 = 4u32;
const K_ANY_PATH: u32 = 31u32;
const PX_NOMIPMAP: u32 = 2u32;
const PX_NOCONVERT: u32 = 4u32;
const PX_NOREDUCE: u32 = 16u32;
const DOG: u32 = 3u32;
const READY: i32 = 11i32;
const FORCE_FINISH: i32 = 12i32;
const LOOP_VALUE: i32 = 13i32;
const SHOP: i32 = 0i32;
const LOADOUT: i32 = 1i32;
const TARGET_MENU: i32 = 0i32;
const HEAL: i32 = 5i32;
const PAGE_SHOP: i32 = 2i32;
const PAGE_LOADOUT: i32 = 3i32;
const TARGET: i32 = 1i32;
const BUY: i32 = 4i32;
const SELL_FLOOR: i32 = 10i32;
const SOCKET_MENU: i32 = 6i32;
const SELL: i32 = 9i32;
const EQUIP: i32 = 7i32;
const EQUIP_RACE: i32 = 8i32;
const KMOD_CTRL: u32 = 192u32;
const KMOD_SHIFT: u32 = 3u32;
const KMOD_ALT: u32 = 768u32;
const KMOD_GUI: u32 = 3072u32;
const SDL_SCANCODE_1: u32 = 30u32;
const SDL_SCANCODE_4: u32 = 33u32;
const SDL_SCANCODE_KP_1: u32 = 89u32;
const SDL_SCANCODE_KP_4: u32 = 92u32;
const SDL_SCANCODE_H: u32 = 11u32;
const SDL_SCANCODE_SPACE: u32 = 44u32;
const SDL_SCANCODE_E: u32 = 8u32;
const SDL_SCANCODE_F: u32 = 9u32;
const SDL_SCANCODE_UNKNOWN: u32 = 0u32;
const D_UP: u32 = 4u32;
const D_LEFT: u32 = 7u32;
const ARRAY_VALUE: u32 = 6u32;
const IM_GUI_MOUSE_BUTTON_LEFT: u32 = 0u32;
const SDL_SCANCODE_RETURN: u32 = 40u32;
const KIMF_ANY: u32 = 268435455u32;
const SDL_SCANCODE_KP_ENTER: u32 = 88u32;
const IM_GUI_MOUSE_BUTTON_RIGHT: u32 = 1u32;
const K_IN_GAME: u32 = 0u32;

// ArmorProtection::MaterialName
pub(crate) unsafe extern "C" fn armor_protection_material_name(m: i32) -> Ptr {
    unsafe { ffi::armor_protection_lich_material_name(m) }
}

// ProgressionUI::(anonymous namespace)::Box::min
pub(crate) unsafe extern "C" fn box_min(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        ffi::init_im_vec2(
            output,
            *this.add(BOX_X).cast::<f32>(),
            *this.add(BOX_Y).cast::<f32>(),
        );
        output
    }
}

// ProgressionUI::(anonymous namespace)::Box::max
pub(crate) unsafe extern "C" fn box_max(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        ffi::init_im_vec2(
            output,
            *this.add(BOX_X).cast::<f32>() + *this.add(BOX_W).cast::<f32>(),
            *this.add(BOX_Y).cast::<f32>() + *this.add(BOX_H).cast::<f32>(),
        );
        output
    }
}

// ProgressionUI::(anonymous namespace)::Box::contains
pub(crate) unsafe extern "C" fn box_contains(this: Ptr, p: Ptr) -> bool {
    unsafe {
        (((*p.add(IM_VEC2_X).cast::<f32>() >= *this.add(BOX_X).cast::<f32>())
            && (*p.add(IM_VEC2_X).cast::<f32>()
                < (*this.add(BOX_X).cast::<f32>() + *this.add(BOX_W).cast::<f32>())))
            && (*p.add(IM_VEC2_Y).cast::<f32>() >= *this.add(BOX_Y).cast::<f32>()))
            && (*p.add(IM_VEC2_Y).cast::<f32>()
                < (*this.add(BOX_Y).cast::<f32>() + *this.add(BOX_H).cast::<f32>()))
    }
}

// ProgressionUI::(anonymous namespace)::gameplay_scale
pub(crate) unsafe extern "C" fn progression_ui_anonymous_namespace_gameplay_scale(
    area: Ptr,
) -> f32 {
    unsafe {
        let scale: f32 = {
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<16>::new(None));
            crate::math::scalar::maximum::<f32>(
                0.55_f32,
                ffi::std_min(tmp_3.create(|dst| {
                    {
                        let items = tmp_2.create(|dst| {
                            {
                                zero_bytes(dst, 12);
                                *dst.add(0).cast::<f32>() = 1.16_f32;
                                *dst.add(4).cast::<f32>() =
                                    *area.add(BOX_W).cast::<f32>() / 420.0f32;
                                *dst.add(8).cast::<f32>() =
                                    *area.add(BOX_H).cast::<f32>() / 480.0f32;
                            };
                        });
                        *dst.cast::<Ptr>() = items;
                        *dst.add(8).cast::<usize>() = 3;
                    };
                })),
            )
        };
        // In very small split views, leave room below the centered stats for the XP bars.
        {
            let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_6 = std::pin::pin!(Storage::<16>::new(None));
            ffi::std_min(tmp_6.create(|dst| {
                {
                    let items = tmp_5.create(|dst| {
                        {
                            zero_bytes(dst, 12);
                            *dst.add(0).cast::<f32>() = scale;
                            *dst.add(4).cast::<f32>() =
                                *area.add(BOX_W).cast::<f32>() / (174.0f32 + 24.0f32);
                            *dst.add(8).cast::<f32>() =
                                *area.add(BOX_H).cast::<f32>() / (443.0f32 + (2_f32 * 58.0f32));
                        };
                    });
                    *dst.cast::<Ptr>() = items;
                    *dst.add(8).cast::<usize>() = 3;
                };
            }))
        }
    }
}

// ProgressionUI::(anonymous namespace)::gameplay_viewport
pub(crate) unsafe extern "C" fn progression_ui_anonymous_namespace_gameplay_viewport(
    output: Ptr,
    index: u32,
    count: u32,
    display: Ptr,
) -> Ptr {
    unsafe {
        let vp_storage = std::pin::pin!(Storage::<16>::new(None));
        let vp = vp_storage.create(|dst| {
            ffi::local_viewports_for_player(dst, index as i32, count as i32);
        });
        {
            zero_bytes(output, 16);
            *output.add(BOX_X).cast::<f32>() =
                *vp.add(RECT_LEFT).cast::<f32>() * *display.add(IM_VEC2_X).cast::<f32>();
            *output.add(BOX_Y).cast::<f32>() =
                (1_f32 - *vp.add(RECT_TOP).cast::<f32>()) * *display.add(IM_VEC2_Y).cast::<f32>();
            *output.add(BOX_W).cast::<f32>() = (*vp.add(RECT_RIGHT).cast::<f32>()
                - *vp.add(RECT_LEFT).cast::<f32>())
                * *display.add(IM_VEC2_X).cast::<f32>();
            *output.add(BOX_H).cast::<f32>() = (*vp.add(RECT_TOP).cast::<f32>()
                - *vp.add(RECT_BOTTOM).cast::<f32>())
                * *display.add(IM_VEC2_Y).cast::<f32>();
        };
        output
    }
}

// ProgressionUI::(anonymous namespace)::gameplay_wallet
pub(crate) unsafe extern "C" fn progression_ui_anonymous_namespace_gameplay_wallet(
    output: Ptr,
    area: Ptr,
    scale: f32,
) -> Ptr {
    unsafe {
        let width: f32 = {
            crate::math::scalar::minimum::<f32>(
                308_f32 * scale,
                crate::math::scalar::maximum::<f32>(
                    1.0f32,
                    *area.add(BOX_W).cast::<f32>() - (24_f32 * scale),
                ),
            )
        };
        {
            zero_bytes(output, 16);
            *output.add(BOX_X).cast::<f32>() =
                ((*area.add(BOX_X).cast::<f32>() + *area.add(BOX_W).cast::<f32>()) - width)
                    - (12_f32 * scale);
            *output.add(BOX_Y).cast::<f32>() = (*area.add(BOX_Y).cast::<f32>()
                + *area.add(BOX_H).cast::<f32>())
                - (46_f32 * scale);
            *output.add(BOX_W).cast::<f32>() = width;
            *output.add(BOX_H).cast::<f32>() = 34_f32 * scale;
        };
        output
    }
}

// ProgressionUI::(anonymous namespace)::stats_rows
pub(crate) unsafe extern "C" fn progression_ui_anonymous_namespace_stats_rows(stats: Ptr) -> i32 {
    unsafe {
        let mut rows: i32 =
            11i32.wrapping_add(ffi::value_is_member(stats, c_text(c"luck_rank")) as i32);
        if ffi::value_as_int(ffi::value_at(stats, c_text(c"armor_mode"))) == 2i32 {
            return rows.wrapping_add(5i32);
        }
        if ffi::value_as_bool(ffi::value_at(stats, c_text(c"armor_whole_body"))) {
            return rows.wrapping_add(5i32);
        }
        let mask: i32 = ffi::value_as_int(ffi::value_at(stats, c_text(c"armor_regions")));
        if !(mask != 0i32) {
            return rows.wrapping_add(1i32);
        }
        {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            let range2: Ptr = tmp_2.create(|dst| {
                {
                    let items = tmp.create(|dst| {
                        {
                            zero_bytes(dst, 16);
                            *dst.add(0).cast::<i32>() = 7i32;
                            *dst.add(4).cast::<i32>() = 24i32;
                            *dst.add(8).cast::<i32>() = 96i32;
                            *dst.add(12).cast::<i32>() = 384i32;
                        };
                    });
                    *dst.cast::<Ptr>() = items;
                    *dst.add(8).cast::<usize>() = 4;
                };
            });
            let mut begin2: Ptr = ffi::initializer_list_begin(range2);
            let end2: Ptr = ffi::initializer_list_end(range2);
            while begin2 != end2 {
                {
                    let group: i32 = *begin2.cast::<i32>();
                    {
                        rows = rows.wrapping_add(((mask & group) != 0i32) as i32);
                    }
                }
                begin2 = begin2.wrapping_offset((1i32 as isize) * 4);
            }
        }
        rows.wrapping_add(5i32)
    }
}

// ProgressionUI::(anonymous namespace)::gameplay_stats
pub(crate) unsafe extern "C" fn progression_ui_anonymous_namespace_gameplay_stats(
    output: Ptr,
    area: Ptr,
    scale: f32,
    rows: i32,
) -> Ptr {
    unsafe {
        let margin: f32 = 12.0f32 * scale;
        let height: f32 = (((rows as f32) * 22.0f32) + 25.0f32) * scale;
        {
            zero_bytes(output, 16);
            *output.add(BOX_X).cast::<f32>() = *area.add(BOX_X).cast::<f32>() + margin;
            *output.add(BOX_Y).cast::<f32>() = *area.add(BOX_Y).cast::<f32>()
                + ((*area.add(BOX_H).cast::<f32>() - height) * 0.5f32);
            *output.add(BOX_W).cast::<f32>() = 174.0f32 * scale;
            *output.add(BOX_H).cast::<f32>() = height;
        };
        output
    }
}

// ProgressionUI::(anonymous namespace)::arena_units
pub(crate) unsafe extern "C" fn progression_ui_anonymous_namespace_arena_units(output: Ptr) -> Ptr {
    unsafe {
        if !crate::gui::controls::initialized() {
            ffi::init_im_vec2(output, 0i32 as f32, 0i32 as f32);
            return output;
        }
        let display_storage = std::pin::pin!(Storage::<8>::new(None));
        let display = display_storage.create(|dst| {
            dst.cast::<[f32; 2]>()
                .write(crate::gui::controls::display());
        });
        let graphics: Ptr = ffi::graphics_instance();
        if (*graphics.add(GRAPHICS_WINDOW_DIMS).cast::<i32>() <= 0i32)
            || (*graphics
                .add(GRAPHICS_WINDOW_DIMS)
                .wrapping_add(4)
                .cast::<i32>()
                <= 0i32)
        {
            ffi::init_im_vec2(output, 0i32 as f32, 0i32 as f32);
            return output;
        }
        // Arena text uses framebuffer pixels and the player overlays use logical window pixels.
        ffi::init_im_vec2(
            output,
            *display.add(IM_VEC2_X).cast::<f32>()
                / (*graphics.add(GRAPHICS_WINDOW_DIMS).cast::<i32>() as f32),
            *display.add(IM_VEC2_Y).cast::<f32>()
                / (*graphics
                    .add(GRAPHICS_WINDOW_DIMS)
                    .wrapping_add(4)
                    .cast::<i32>() as f32),
        );
        output
    }
}

// ProgressionUI::(anonymous namespace)::Wallet::projected_held
pub(crate) unsafe extern "C" fn wallet_projected_held(this: Ptr) -> f64 {
    unsafe {
        *this.add(WALLET_HELD).cast::<f64>() + *this.add(WALLET_WORLD_REMAINING).cast::<f64>()
    }
}

// ProgressionUI::(anonymous namespace)::Wallet::held_fraction
pub(crate) unsafe extern "C" fn wallet_held_fraction(this: Ptr) -> f64 {
    unsafe {
        if *this.add(WALLET_HELD).cast::<f64>() > (0i32 as f64) {
            *this.add(WALLET_HELD).cast::<f64>() / ffi::wallet_projected_held(this)
        } else {
            0i32 as f64
        }
    }
}

// ProgressionUI::(anonymous namespace)::Wallet::pooled_fraction
pub(crate) unsafe extern "C" fn wallet_pooled_fraction(this: Ptr) -> f64 {
    unsafe {
        if *this.add(WALLET_POOL).cast::<f64>() > (0i32 as f64) {
            *this.add(WALLET_POOL).cast::<f64>()
                / crate::math::scalar::maximum::<f64>(
                    (this.add(WALLET_POOL)).cast::<f64>().read(),
                    (this.add(WALLET_ENCOUNTER_EXPECTED)).cast::<f64>().read(),
                )
        } else {
            0i32 as f64
        }
    }
}

// ProgressionUI::(anonymous namespace)::Wallet::update
pub(crate) unsafe extern "C" fn wallet_update(this: Ptr, view: Ptr, now: f64) {
    unsafe {
        *this.add(WALLET_WORLD_REMAINING).cast::<f64>() = ffi::value_as_double(ffi::value_at(
            ffi::value_at(view, c_text(c"xp_scale")),
            c_text(c"world_remaining"),
        ));
        *this.add(WALLET_ENCOUNTER_EXPECTED).cast::<f64>() = ffi::value_as_double(ffi::value_at(
            ffi::value_at(view, c_text(c"xp_scale")),
            c_text(c"encounter_expected"),
        ));
        let t: f64 = {
            crate::math::scalar::minimum::<f64>(
                1.0f64,
                crate::math::scalar::maximum::<f64>(
                    0.0f64,
                    (now - *this.add(WALLET_STARTED).cast::<f64>())
                        / *this.add(WALLET_DURATION).cast::<f64>(),
                ),
            )
        };
        let ease: f64 = (t * t) * (3_f64 - (2_f64 * t));
        *this.add(WALLET_HELD).cast::<f64>() = *this.add(WALLET_HELD_FROM).cast::<f64>()
            + ((*this.add(WALLET_HELD_GOAL).cast::<f64>()
                - *this.add(WALLET_HELD_FROM).cast::<f64>())
                * ease);
        *this.add(WALLET_POOL).cast::<f64>() = *this.add(WALLET_POOL_FROM).cast::<f64>()
            + ((*this.add(WALLET_POOL_GOAL).cast::<f64>()
                - *this.add(WALLET_POOL_FROM).cast::<f64>())
                * ease);
        let next_held: f64 = ffi::value_as_double(ffi::value_at(view, c_text(c"held")));
        let next_pool: f64 = ffi::value_as_double(ffi::value_at(view, c_text(c"pooled")));
        let next_commit: u32 = ffi::value_as_u_int(ffi::value_at(view, c_text(c"commit_serial")));
        if !(*this.add(WALLET_SEEN).cast::<bool>()) {
            *this.add(WALLET_SEEN).cast::<bool>() = true;
            *this.add(WALLET_HELD).cast::<f64>() = {
                let place = this.add(WALLET_HELD_FROM);
                *place.cast::<f64>() = {
                    let place = this.add(WALLET_HELD_GOAL);
                    *place.cast::<f64>() = next_held;
                    *place.cast::<f64>()
                };
                *place.cast::<f64>()
            };
            *this.add(WALLET_POOL).cast::<f64>() = {
                let place = this.add(WALLET_POOL_FROM);
                *place.cast::<f64>() = {
                    let place = this.add(WALLET_POOL_GOAL);
                    *place.cast::<f64>() = next_pool;
                    *place.cast::<f64>()
                };
                *place.cast::<f64>()
            };
            *this.add(WALLET_COMMIT).cast::<u32>() = next_commit;
            return;
        }
        if ((next_held == *this.add(WALLET_HELD_GOAL).cast::<f64>())
            && (next_pool == *this.add(WALLET_POOL_GOAL).cast::<f64>()))
            && (next_commit == *this.add(WALLET_COMMIT).cast::<u32>())
        {
            return;
        }
        let mut amount: f64 = {
            crate::math::scalar::maximum::<f64>(
                ffi::std_abs(next_held - *this.add(WALLET_HELD).cast::<f64>()),
                ffi::std_abs(next_pool - *this.add(WALLET_POOL).cast::<f64>()),
            )
        };
        let committed: f64 = ffi::value_as_double(ffi::value_at(view, c_text(c"commit_amount")));
        let transfer: bool =
            (next_commit != *this.add(WALLET_COMMIT).cast::<u32>()) && (committed > (0i32 as f64));
        if transfer {
            {
                *this.add(WALLET_HELD).cast::<f64>() =
                    crate::math::scalar::maximum::<f64>(0.0f64, next_held - committed);
            }
            *this.add(WALLET_POOL).cast::<f64>() = next_pool + committed;
            amount = committed;
        }
        *this.add(WALLET_HELD_FROM).cast::<f64>() = *this.add(WALLET_HELD).cast::<f64>();
        *this.add(WALLET_POOL_FROM).cast::<f64>() = *this.add(WALLET_POOL).cast::<f64>();
        *this.add(WALLET_HELD_GOAL).cast::<f64>() = next_held;
        *this.add(WALLET_POOL_GOAL).cast::<f64>() = next_pool;
        *this.add(WALLET_COMMIT).cast::<u32>() = next_commit;
        let magnitude: f64 =
            { crate::math::scalar::minimum::<f64>(1.0f64, ffi::log1p(amount) / 8.0f64) };
        *this.add(WALLET_DURATION).cast::<f64>() = if transfer {
            0.48_f64 + (0.9_f64 * magnitude)
        } else {
            0.18_f64 + (0.38f64 * magnitude)
        };
        *this.add(WALLET_STRENGTH).cast::<f64>() = 0.06_f64 + (0.18_f64 * magnitude);
        *this.add(WALLET_STARTED).cast::<f64>() = now;
    }
}

// ProgressionUI::(anonymous namespace)::Wallet::pulse
pub(crate) unsafe extern "C" fn wallet_pulse(this: Ptr, now: f64) -> f32 {
    unsafe {
        let t: f64 = {
            crate::math::scalar::minimum::<f64>(
                1.0f64,
                crate::math::scalar::maximum::<f64>(
                    0.0f64,
                    (now - *this.add(WALLET_STARTED).cast::<f64>())
                        / *this.add(WALLET_DURATION).cast::<f64>(),
                ),
            )
        };
        (1.0f64 + (ffi::sin(t * 3.141_592_65_f64) * *this.add(WALLET_STRENGTH).cast::<f64>()))
            as f32
    }
}

// ProgressionUI::(anonymous namespace)::Seat::reset_list
pub(crate) unsafe extern "C" fn seat_reset_list(this: Ptr) {
    unsafe {
        ffi::basic_string_clear(this.add(SEAT_SOCKET_MENU));
        ffi::basic_string_clear(this.add(SEAT_FOCUS));
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            crate::view::fixed::assign::<8>(
                this.add(SEAT_SCROLL),
                tmp.create(|dst| {
                    zero_bytes(dst, 8);
                }),
            );
        }
        *this.add(SEAT_DROPDOWN).cast::<bool>() = false;
        *this.add(SEAT_DRAG_COLUMN).cast::<i32>() = 1i32.wrapping_neg();
    }
}

// ProgressionUI::(anonymous namespace)::card_art
pub(crate) unsafe extern "C" fn progression_ui_anonymous_namespace_card_art(
    output: Ptr,
    id: Ptr,
    material: i32,
) -> Ptr {
    unsafe {
        if ffi::std_equal(id, c_text(c"health")) {
            {
                zero_bytes(output, 24);
                *output.add(ARTWORK_PATH).cast::<Ptr>() = NULL;
                *output.add(ARTWORK_ABBREVIATION).cast::<Ptr>() = c_text(c"VIT");
                *output.add(ARTWORK_MIRROR).cast::<bool>() = false;
                *output.add(ARTWORK_BLADE).cast::<bool>() = false;
                *output.add(ARTWORK_HORIZONTAL).cast::<bool>() = false;
            };
            return output;
        }
        if ffi::std_equal(id, c_text(c"restore_health")) {
            {
                zero_bytes(output, 24);
                *output.add(ARTWORK_PATH).cast::<Ptr>() = NULL;
                *output.add(ARTWORK_ABBREVIATION).cast::<Ptr>() = c_text(c"HEAL");
                *output.add(ARTWORK_MIRROR).cast::<bool>() = false;
                *output.add(ARTWORK_BLADE).cast::<bool>() = false;
                *output.add(ARTWORK_HORIZONTAL).cast::<bool>() = false;
            };
            return output;
        }
        if ffi::std_equal(id, c_text(c"damage")) {
            {
                zero_bytes(output, 24);
                *output.add(ARTWORK_PATH).cast::<Ptr>() = NULL;
                *output.add(ARTWORK_ABBREVIATION).cast::<Ptr>() = c_text(c"DMG");
                *output.add(ARTWORK_MIRROR).cast::<bool>() = false;
                *output.add(ARTWORK_BLADE).cast::<bool>() = false;
                *output.add(ARTWORK_HORIZONTAL).cast::<bool>() = false;
            };
            return output;
        }
        if ffi::std_equal(id, c_text(c"bone_health")) {
            {
                zero_bytes(output, 24);
                *output.add(ARTWORK_PATH).cast::<Ptr>() = NULL;
                *output.add(ARTWORK_ABBREVIATION).cast::<Ptr>() = c_text(c"BONE");
                *output.add(ARTWORK_MIRROR).cast::<bool>() = false;
                *output.add(ARTWORK_BLADE).cast::<bool>() = false;
                *output.add(ARTWORK_HORIZONTAL).cast::<bool>() = false;
            };
            return output;
        }
        if ffi::std_equal(id, c_text(c"flesh_health")) {
            {
                zero_bytes(output, 24);
                *output.add(ARTWORK_PATH).cast::<Ptr>() = NULL;
                *output.add(ARTWORK_ABBREVIATION).cast::<Ptr>() = c_text(c"FLESH");
                *output.add(ARTWORK_MIRROR).cast::<bool>() = false;
                *output.add(ARTWORK_BLADE).cast::<bool>() = false;
                *output.add(ARTWORK_HORIZONTAL).cast::<bool>() = false;
            };
            return output;
        }
        if ffi::std_equal(id, c_text(c"fall_resistance")) {
            {
                zero_bytes(output, 24);
                *output.add(ARTWORK_PATH).cast::<Ptr>() = NULL;
                *output.add(ARTWORK_ABBREVIATION).cast::<Ptr>() = c_text(c"FALL");
                *output.add(ARTWORK_MIRROR).cast::<bool>() = false;
                *output.add(ARTWORK_BLADE).cast::<bool>() = false;
                *output.add(ARTWORK_HORIZONTAL).cast::<bool>() = false;
            };
            return output;
        }
        if ffi::std_equal(id, c_text(c"throw_distance")) {
            {
                zero_bytes(output, 24);
                *output.add(ARTWORK_PATH).cast::<Ptr>() = NULL;
                *output.add(ARTWORK_ABBREVIATION).cast::<Ptr>() = c_text(c"RNG");
                *output.add(ARTWORK_MIRROR).cast::<bool>() = false;
                *output.add(ARTWORK_BLADE).cast::<bool>() = false;
                *output.add(ARTWORK_HORIZONTAL).cast::<bool>() = false;
            };
            return output;
        }
        if ffi::std_equal(id, c_text(c"throw_speed")) {
            {
                zero_bytes(output, 24);
                *output.add(ARTWORK_PATH).cast::<Ptr>() = NULL;
                *output.add(ARTWORK_ABBREVIATION).cast::<Ptr>() = c_text(c"VEL");
                *output.add(ARTWORK_MIRROR).cast::<bool>() = false;
                *output.add(ARTWORK_BLADE).cast::<bool>() = false;
                *output.add(ARTWORK_HORIZONTAL).cast::<bool>() = false;
            };
            return output;
        }
        if ffi::std_equal(id, c_text(c"speed")) {
            {
                zero_bytes(output, 24);
                *output.add(ARTWORK_PATH).cast::<Ptr>() = NULL;
                *output.add(ARTWORK_ABBREVIATION).cast::<Ptr>() = c_text(c"SPD");
                *output.add(ARTWORK_MIRROR).cast::<bool>() = false;
                *output.add(ARTWORK_BLADE).cast::<bool>() = false;
                *output.add(ARTWORK_HORIZONTAL).cast::<bool>() = false;
            };
            return output;
        }
        if ffi::std_equal(id, c_text(c"stealth_passive")) {
            {
                zero_bytes(output, 24);
                *output.add(ARTWORK_PATH).cast::<Ptr>() = NULL;
                *output.add(ARTWORK_ABBREVIATION).cast::<Ptr>() = c_text(c"STL");
                *output.add(ARTWORK_MIRROR).cast::<bool>() = false;
                *output.add(ARTWORK_BLADE).cast::<bool>() = false;
                *output.add(ARTWORK_HORIZONTAL).cast::<bool>() = false;
            };
            return output;
        }
        if ffi::std_equal(id, c_text(c"stealth_active")) {
            {
                zero_bytes(output, 24);
                *output.add(ARTWORK_PATH).cast::<Ptr>() = NULL;
                *output.add(ARTWORK_ABBREVIATION).cast::<Ptr>() = c_text(c"SNK");
                *output.add(ARTWORK_MIRROR).cast::<bool>() = false;
                *output.add(ARTWORK_BLADE).cast::<bool>() = false;
                *output.add(ARTWORK_HORIZONTAL).cast::<bool>() = false;
            };
            return output;
        }
        if ffi::std_equal(id, c_text(c"luck")) {
            {
                zero_bytes(output, 24);
                *output.add(ARTWORK_PATH).cast::<Ptr>() = NULL;
                *output.add(ARTWORK_ABBREVIATION).cast::<Ptr>() = c_text(c"LCK");
                *output.add(ARTWORK_MIRROR).cast::<bool>() = false;
                *output.add(ARTWORK_BLADE).cast::<bool>() = false;
                *output.add(ARTWORK_HORIZONTAL).cast::<bool>() = false;
            };
            return output;
        }
        // These are the same item and character previews as the stock editor.
        // Left/right pieces share a mesh, so mirror the preview on the right.
        if material == (WOOD as i32) {
            {
                zero_bytes(output, 24);
                *output.add(ARTWORK_PATH).cast::<Ptr>() = c_text(c"O2/large_wood_plate");
                *output.add(ARTWORK_ABBREVIATION).cast::<Ptr>() = c_text(c"WD");
                *output.add(ARTWORK_MIRROR).cast::<bool>() = false;
                *output.add(ARTWORK_BLADE).cast::<bool>() = false;
                *output.add(ARTWORK_HORIZONTAL).cast::<bool>() = false;
            };
            return output;
        }
        // The base game ships no editor thumbnails for these families. Name the
        // real material instead of showing a dog plate as a chitin/grey purchase.
        if material == (CHITIN as i32) {
            {
                zero_bytes(output, 24);
                *output.add(ARTWORK_PATH).cast::<Ptr>() = NULL;
                *output.add(ARTWORK_ABBREVIATION).cast::<Ptr>() = c_text(c"CHI");
                *output.add(ARTWORK_MIRROR).cast::<bool>() = false;
                *output.add(ARTWORK_BLADE).cast::<bool>() = false;
                *output.add(ARTWORK_HORIZONTAL).cast::<bool>() = false;
            };
            return output;
        }
        if material == (GREY as i32) {
            {
                zero_bytes(output, 24);
                *output.add(ARTWORK_PATH).cast::<Ptr>() = NULL;
                *output.add(ARTWORK_ABBREVIATION).cast::<Ptr>() = c_text(c"GRY");
                *output.add(ARTWORK_MIRROR).cast::<bool>() = false;
                *output.add(ARTWORK_BLADE).cast::<bool>() = false;
                *output.add(ARTWORK_HORIZONTAL).cast::<bool>() = false;
            };
            return output;
        }
        static ONCE_ARMOR: OnceValue<216> = OnceValue::new(None);
        let armor = ONCE_ARMOR.get(|dst| {
            {
                zero_bytes(dst, 216);
                {
                    zero_bytes(dst.add(0), 24);
                    *dst.add(0).add(ARTWORK_PATH).cast::<Ptr>() =
                        c_text(c"Object/dog_armor_breastplate");
                    *dst.add(0).add(ARTWORK_ABBREVIATION).cast::<Ptr>() = c_text(c"CHS");
                    *dst.add(0).add(ARTWORK_MIRROR).cast::<bool>() = false;
                    *dst.add(0).add(ARTWORK_BLADE).cast::<bool>() = false;
                    *dst.add(0).add(ARTWORK_HORIZONTAL).cast::<bool>() = false;
                };
                {
                    zero_bytes(dst.add(24), 24);
                    *dst.add(24).add(ARTWORK_PATH).cast::<Ptr>() =
                        c_text(c"Object/dog_armor_backplate");
                    *dst.add(24).add(ARTWORK_ABBREVIATION).cast::<Ptr>() = c_text(c"BCK");
                    *dst.add(24).add(ARTWORK_MIRROR).cast::<bool>() = false;
                    *dst.add(24).add(ARTWORK_BLADE).cast::<bool>() = false;
                    *dst.add(24).add(ARTWORK_HORIZONTAL).cast::<bool>() = false;
                };
                {
                    zero_bytes(dst.add(48), 24);
                    *dst.add(48).add(ARTWORK_PATH).cast::<Ptr>() =
                        c_text(c"Object/dog_armor_helmet");
                    *dst.add(48).add(ARTWORK_ABBREVIATION).cast::<Ptr>() = c_text(c"HLM");
                    *dst.add(48).add(ARTWORK_MIRROR).cast::<bool>() = false;
                    *dst.add(48).add(ARTWORK_BLADE).cast::<bool>() = false;
                    *dst.add(48).add(ARTWORK_HORIZONTAL).cast::<bool>() = false;
                };
                {
                    zero_bytes(dst.add(72), 24);
                    *dst.add(72).add(ARTWORK_PATH).cast::<Ptr>() =
                        c_text(c"Object/dog_armor_lower_arm");
                    *dst.add(72).add(ARTWORK_ABBREVIATION).cast::<Ptr>() = c_text(c"ARM");
                    *dst.add(72).add(ARTWORK_MIRROR).cast::<bool>() = false;
                    *dst.add(72).add(ARTWORK_BLADE).cast::<bool>() = false;
                    *dst.add(72).add(ARTWORK_HORIZONTAL).cast::<bool>() = false;
                };
                {
                    zero_bytes(dst.add(96), 24);
                    *dst.add(96).add(ARTWORK_PATH).cast::<Ptr>() =
                        c_text(c"Object/dog_armor_lower_arm");
                    *dst.add(96).add(ARTWORK_ABBREVIATION).cast::<Ptr>() = c_text(c"ARM");
                    *dst.add(96).add(ARTWORK_MIRROR).cast::<bool>() = true;
                    *dst.add(96).add(ARTWORK_BLADE).cast::<bool>() = false;
                    *dst.add(96).add(ARTWORK_HORIZONTAL).cast::<bool>() = false;
                };
                {
                    zero_bytes(dst.add(120), 24);
                    *dst.add(120).add(ARTWORK_PATH).cast::<Ptr>() =
                        c_text(c"Object/dog_armor_shoulder_b");
                    *dst.add(120).add(ARTWORK_ABBREVIATION).cast::<Ptr>() = c_text(c"SHL");
                    *dst.add(120).add(ARTWORK_MIRROR).cast::<bool>() = false;
                    *dst.add(120).add(ARTWORK_BLADE).cast::<bool>() = false;
                    *dst.add(120).add(ARTWORK_HORIZONTAL).cast::<bool>() = false;
                };
                {
                    zero_bytes(dst.add(144), 24);
                    *dst.add(144).add(ARTWORK_PATH).cast::<Ptr>() =
                        c_text(c"Object/dog_armor_shoulder_b");
                    *dst.add(144).add(ARTWORK_ABBREVIATION).cast::<Ptr>() = c_text(c"SHL");
                    *dst.add(144).add(ARTWORK_MIRROR).cast::<bool>() = true;
                    *dst.add(144).add(ARTWORK_BLADE).cast::<bool>() = false;
                    *dst.add(144).add(ARTWORK_HORIZONTAL).cast::<bool>() = false;
                };
                {
                    zero_bytes(dst.add(168), 24);
                    *dst.add(168).add(ARTWORK_PATH).cast::<Ptr>() =
                        c_text(c"Object/dog_armor_hip_plate");
                    *dst.add(168).add(ARTWORK_ABBREVIATION).cast::<Ptr>() = c_text(c"THG");
                    *dst.add(168).add(ARTWORK_MIRROR).cast::<bool>() = false;
                    *dst.add(168).add(ARTWORK_BLADE).cast::<bool>() = false;
                    *dst.add(168).add(ARTWORK_HORIZONTAL).cast::<bool>() = false;
                };
                {
                    zero_bytes(dst.add(192), 24);
                    *dst.add(192).add(ARTWORK_PATH).cast::<Ptr>() =
                        c_text(c"Object/dog_armor_hip_plate");
                    *dst.add(192).add(ARTWORK_ABBREVIATION).cast::<Ptr>() = c_text(c"THG");
                    *dst.add(192).add(ARTWORK_MIRROR).cast::<bool>() = true;
                    *dst.add(192).add(ARTWORK_BLADE).cast::<bool>() = false;
                    *dst.add(192).add(ARTWORK_HORIZONTAL).cast::<bool>() = false;
                };
            };
        });
        if (((view::characters(id).len() == (7i32 as u64))
            && (ffi::basic_string_compare(id, 0i32 as u64, 6i32 as u64, c_text(c"armor_"))
                == 0i32))
            && ((*(view::characters(id).get(6i32 as u64)).cast::<i8>() as i32) >= (48i8 as i32)))
            && ((*(view::characters(id).get(6i32 as u64)).cast::<i8>() as i32) <= (56i8 as i32))
        {
            copy_bytes(
                array_element::<24>(
                    armor,
                    (*(view::characters(id).get(6i32 as u64)).cast::<i8>() as i32)
                        .wrapping_sub(48i8 as i32) as isize,
                ),
                output,
                24,
            );
            return output;
        }
        {
            let weapon: Ptr = ffi::weapon_categories_find(id);
            if !weapon.is_null() {
                let art: Ptr =
                    (view::elements::<136>(weapon.add(CATEGORY_SKINS)).first).add(SKIN_ARTWORK);
                {
                    zero_bytes(output, 24);
                    (if view::characters(art).is_empty() {
                        *output.add(ARTWORK_PATH).cast::<Ptr>() = NULL
                    } else {
                        *output.add(ARTWORK_PATH).cast::<Ptr>() = view::characters(art).first
                    });
                    *output.add(ARTWORK_ABBREVIATION).cast::<Ptr>() =
                        if ffi::std_equal(id, c_text(c"dagger")) {
                            c_text(c"DGR")
                        } else {
                            if ffi::std_equal(id, c_text(c"sword")) {
                                c_text(c"SWD")
                            } else {
                                if *weapon.add(CATEGORY_OFFHAND).cast::<bool>() {
                                    c_text(c"KNF")
                                } else {
                                    if ffi::std_equal(id, c_text(c"spear")) {
                                        c_text(c"SPR")
                                    } else {
                                        if ffi::std_equal(id, c_text(c"staff")) {
                                            c_text(c"STF")
                                        } else {
                                            c_text(c"WPN")
                                        }
                                    }
                                }
                            }
                        };
                    *output.add(ARTWORK_MIRROR).cast::<bool>() = false;
                    *output.add(ARTWORK_BLADE).cast::<bool>() = true;
                    *output.add(ARTWORK_HORIZONTAL).cast::<bool>() =
                        ffi::std_equal(id, c_text(c"staff"));
                };
                return output;
            }
        }
        if let Some(path) = match crate::text::bytes(id) {
            b"race_rat" => Some(c"Character/rat_actor"),
            b"race_rabbit" => Some(c"Character/turner"),
            b"race_cat" => Some(c"Character/male_cat_actor"),
            b"race_dog" => Some(c"Character/dog"),
            b"race_wolf" => Some(c"Character/male_wolf_actor"),
            _ => None,
        } {
            {
                zero_bytes(output, 24);
                *output.add(ARTWORK_PATH).cast::<Ptr>() = c_text(path);
                *output.add(ARTWORK_ABBREVIATION).cast::<Ptr>() = c_text(c"RACE");
                *output.add(ARTWORK_MIRROR).cast::<bool>() = false;
                *output.add(ARTWORK_BLADE).cast::<bool>() = false;
                *output.add(ARTWORK_HORIZONTAL).cast::<bool>() = false;
            };
            return output;
        }
        if ffi::std_equal(id, c_text(c"recruit")) {
            {
                zero_bytes(output, 24);
                *output.add(ARTWORK_PATH).cast::<Ptr>() = c_text(c"Character/turner");
                *output.add(ARTWORK_ABBREVIATION).cast::<Ptr>() = c_text(c"BOT");
                *output.add(ARTWORK_MIRROR).cast::<bool>() = false;
                *output.add(ARTWORK_BLADE).cast::<bool>() = false;
                *output.add(ARTWORK_HORIZONTAL).cast::<bool>() = false;
            };
            return output;
        }
        {
            zero_bytes(output, 24);
            *output.add(ARTWORK_PATH).cast::<Ptr>() = c_text(c"Character/rabbitguard");
            *output.add(ARTWORK_ABBREVIATION).cast::<Ptr>() = c_text(c"AI");
            *output.add(ARTWORK_MIRROR).cast::<bool>() = false;
            *output.add(ARTWORK_BLADE).cast::<bool>() = false;
            *output.add(ARTWORK_HORIZONTAL).cast::<bool>() = false;
        };
        output
    }
}

// ProgressionUI::(anonymous namespace)::paint_heading
pub(crate) unsafe extern "C" fn progression_ui_anonymous_namespace_paint_heading(
    draw: Ptr,
    box_value: Ptr,
) {
    unsafe {
        if !(ffi::asset_ref_valid(ffi::global_brush())) {
            return;
        }
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_draw_list_add_image(
                draw,
                ffi::textures_im_gui_texture_id(ffi::textures_instance(), ffi::global_brush()),
                tmp.create(|dst| {
                    ffi::box_min(dst, box_value);
                }),
                tmp_2.create(|dst| {
                    ffi::box_max(dst, box_value);
                }),
                tmp_3.create(|dst| {
                    ffi::init_im_vec2(dst, 0i32 as f32, 0i32 as f32);
                }),
                tmp_4.create(|dst| {
                    ffi::init_im_vec2(dst, 1_f32, 1_f32);
                }),
                (((210i32 as u32).wrapping_shl(24i32 as u32)
                    | (255i32 as u32).wrapping_shl(16i32 as u32))
                    | (255i32 as u32).wrapping_shl(8i32 as u32))
                    | (255i32 as u32).wrapping_shl(0i32 as u32),
            );
        }
    }
}

// ProgressionUI::(anonymous namespace)::font
pub(crate) unsafe extern "C" fn progression_ui_anonymous_namespace_font(heading: bool) -> Ptr {
    unsafe {
        let f: Ptr = ffi::im_gui_impl_sdl_gl3_menu_font(heading);
        if !f.is_null() {
            f
        } else {
            ffi::im_gui_get_font()
        }
    }
}

// ProgressionUI::(anonymous namespace)::label
pub(crate) unsafe extern "C" fn progression_ui_anonymous_namespace_label(
    draw: Ptr,
    box_value: Ptr,
    s: Ptr,
    size: f32,
    color: u32,
    heading: bool,
    wrap: bool,
) {
    unsafe {
        if (*box_value.add(BOX_W).cast::<f32>() <= (0i32 as f32))
            || (*box_value.add(BOX_H).cast::<f32>() <= (0i32 as f32))
        {
            return;
        }
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_draw_list_push_clip_rect(
                draw,
                tmp.create(|dst| {
                    ffi::box_min(dst, box_value);
                }),
                tmp_2.create(|dst| {
                    ffi::box_max(dst, box_value);
                }),
                true,
            );
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_draw_list_add_text(
                draw,
                ffi::progression_ui_anonymous_namespace_font(heading),
                size,
                tmp_3.create(|dst| {
                    ffi::box_min(dst, box_value);
                }),
                color,
                view::characters(s).first,
                NULL,
                if wrap {
                    *box_value.add(BOX_W).cast::<f32>()
                } else {
                    0i32 as f32
                },
            );
        }
        ffi::im_draw_list_pop_clip_rect(draw);
    }
}

// ProgressionUI::(anonymous namespace)::draw_card_art
pub(crate) unsafe extern "C" fn progression_ui_anonymous_namespace_draw_card_art(
    draw: Ptr,
    area: Ptr,
    art: Ptr,
    accent: u32,
) {
    unsafe {
        if !(*art.add(ARTWORK_PATH).cast::<Ptr>()).is_null() {
            let item_storage = std::pin::pin!(Storage::<8>::new(None));
            let item = item_storage.create(|dst| {
                ffi::map_find(dst, ffi::global_thumbnails(), art.add(ARTWORK_PATH));
            });
            if {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_equal_2(
                    item,
                    tmp.create(|dst| {
                        ffi::map_end(dst, ffi::global_thumbnails());
                    }),
                )
            } {
                {
                    let tmp_2 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                    let tmp_3 = std::pin::pin!(Storage::<16>::new(None));
                    ffi::rb_tree_iterator_assign(
                        item,
                        (tmp_3.create(|dst| {
                            ffi::map_emplace(
                                dst,
                                ffi::global_thumbnails(),
                                art.add(ARTWORK_PATH),
                                tmp_2.create(|dst| {
                                    ffi::init_asset_ref(dst);
                                }),
                            );
                        }))
                        .add(PAIR_FIRST),
                    );
                }
                let path_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let path = {
                    let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    path_storage.create(|dst| {
                        (if ffi::basic_string_compare(
                            tmp_4.create(|dst| {
                                ffi::init_basic_string(dst, *art.add(ARTWORK_PATH).cast::<Ptr>());
                            }),
                            0i32 as u64,
                            5i32 as u64,
                            c_text(c"Data/"),
                        ) == 0i32
                        {
                            ffi::init_basic_string(dst, *art.add(ARTWORK_PATH).cast::<Ptr>())
                        } else {
                            ffi::std_add(
                                dst,
                                tmp_6.create(|dst| {
                                    ffi::std_add(
                                        dst,
                                        tmp_5.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                c_text(c"Data/UI/spawner/thumbs/"),
                                            );
                                        }),
                                        *art.add(ARTWORK_PATH).cast::<Ptr>(),
                                    );
                                }),
                                c_text(c".png"),
                            )
                        });
                    })
                };
                if {
                    let tmp_7 = std::pin::pin!(Storage::<4108>::new(None));
                    ffi::path_is_valid(tmp_7.create(|dst| {
                        ffi::find_file_path(
                            dst,
                            view::characters(path).first,
                            K_ANY_PATH as i32,
                            false,
                        );
                    }))
                } {
                    {
                        let tmp_8 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                        ffi::asset_ref_assign(
                            ffi::rb_tree_iterator_get(item).add(PAIR_SECOND),
                            tmp_8.create(|dst| {
                                ffi::asset_manager_load_sync(
                                    dst,
                                    ffi::engine_get_asset_manager(ffi::engine_instance()),
                                    path,
                                    (((PX_NOMIPMAP as i32) | (PX_NOCONVERT as i32))
                                        | (PX_NOREDUCE as i32))
                                        as u32,
                                    0i32 as u32,
                                );
                            }),
                        );
                    }
                }
            }
            let texture: Ptr = ffi::rb_tree_iterator_get(item).add(PAIR_SECOND);
            if ffi::asset_ref_valid(texture) {
                let image: Ptr = ffi::textures_im_gui_texture_id(ffi::textures_instance(), texture);
                if *art.add(ARTWORK_BLADE).cast::<bool>() {
                    // The spawner photographed each blade vertically with wide transparent
                    // gutters. A diagonal crop makes its point and hilt readable on a card.
                    let length: f32 = {
                        crate::math::scalar::minimum::<f32>(
                            *area.add(BOX_W).cast::<f32>() * 0.97_f32,
                            *area.add(BOX_H).cast::<f32>() * 1.58_f32,
                        )
                    };
                    let center_storage = std::pin::pin!(Storage::<8>::new(None));
                    let center = center_storage.create(|dst| {
                        ffi::init_im_vec2(
                            dst,
                            *area.add(BOX_X).cast::<f32>()
                                + (*area.add(BOX_W).cast::<f32>() / 2_f32),
                            *area.add(BOX_Y).cast::<f32>()
                                + (*area.add(BOX_H).cast::<f32>() / 2_f32),
                        );
                    });
                    let up_storage = std::pin::pin!(Storage::<8>::new(None));
                    let up = up_storage.create(|dst| {
                        ffi::init_im_vec2(dst, length * 0.455_f32, -length * 0.207_f32);
                    });
                    let side_storage = std::pin::pin!(Storage::<8>::new(None));
                    let side = side_storage.create(|dst| {
                        ffi::init_im_vec2(dst, length * 0.052_f32, length * 0.114f32);
                    });
                    let corner_storage = std::pin::pin!(Storage::<24>::new(None));
                    let corner = corner_storage.create(|dst| {
                        {
                            zero_bytes(dst, 24);
                            *dst.add(0).cast::<Ptr>() = center;
                            *dst.add(8).cast::<Ptr>() = up;
                            *dst.add(16).cast::<Ptr>() = side;
                        };
                    });
                    if *art.add(ARTWORK_HORIZONTAL).cast::<bool>() {
                        {
                            let tmp_11 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_12 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_13 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_14 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_15 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_16 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_17 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_18 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::im_draw_list_add_image_quad(
                                draw,
                                image,
                                tmp_11.create(|dst| {
                                    progression_ui_anonymous_namespace_draw_card_art_corner(
                                        dst,
                                        corner,
                                        1_f32,
                                        1i32.wrapping_neg() as f32,
                                    );
                                }),
                                tmp_12.create(|dst| {
                                    progression_ui_anonymous_namespace_draw_card_art_corner(
                                        dst, corner, 1_f32, 1_f32,
                                    );
                                }),
                                tmp_13.create(|dst| {
                                    progression_ui_anonymous_namespace_draw_card_art_corner(
                                        dst,
                                        corner,
                                        1i32.wrapping_neg() as f32,
                                        1_f32,
                                    );
                                }),
                                tmp_14.create(|dst| {
                                    progression_ui_anonymous_namespace_draw_card_art_corner(
                                        dst,
                                        corner,
                                        1i32.wrapping_neg() as f32,
                                        1i32.wrapping_neg() as f32,
                                    );
                                }),
                                tmp_15.create(|dst| {
                                    ffi::init_im_vec2(dst, 0i32 as f32, 0.45_f32);
                                }),
                                tmp_16.create(|dst| {
                                    ffi::init_im_vec2(dst, 0i32 as f32, 0.55_f32);
                                }),
                                tmp_17.create(|dst| {
                                    ffi::init_im_vec2(dst, 1_f32, 0.55_f32);
                                }),
                                tmp_18.create(|dst| {
                                    ffi::init_im_vec2(dst, 1_f32, 0.45_f32);
                                }),
                            );
                        }
                    } else {
                        {
                            let tmp_19 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_20 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_21 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_22 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_23 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_24 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_25 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_26 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::im_draw_list_add_image_quad(
                                draw,
                                image,
                                tmp_19.create(|dst| {
                                    progression_ui_anonymous_namespace_draw_card_art_corner(
                                        dst,
                                        corner,
                                        1_f32,
                                        1i32.wrapping_neg() as f32,
                                    );
                                }),
                                tmp_20.create(|dst| {
                                    progression_ui_anonymous_namespace_draw_card_art_corner(
                                        dst, corner, 1_f32, 1_f32,
                                    );
                                }),
                                tmp_21.create(|dst| {
                                    progression_ui_anonymous_namespace_draw_card_art_corner(
                                        dst,
                                        corner,
                                        1i32.wrapping_neg() as f32,
                                        1_f32,
                                    );
                                }),
                                tmp_22.create(|dst| {
                                    progression_ui_anonymous_namespace_draw_card_art_corner(
                                        dst,
                                        corner,
                                        1i32.wrapping_neg() as f32,
                                        1i32.wrapping_neg() as f32,
                                    );
                                }),
                                tmp_23.create(|dst| {
                                    ffi::init_im_vec2(dst, 0.375f32, 0i32 as f32);
                                }),
                                tmp_24.create(|dst| {
                                    ffi::init_im_vec2(dst, 0.625f32, 0i32 as f32);
                                }),
                                tmp_25.create(|dst| {
                                    ffi::init_im_vec2(dst, 0.625f32, 1_f32);
                                }),
                                tmp_26.create(|dst| {
                                    ffi::init_im_vec2(dst, 0.375f32, 1_f32);
                                }),
                            );
                        }
                    }
                    return;
                }
                let size: f32 = crate::math::scalar::minimum::<f32>(
                    (area.add(BOX_W)).cast::<f32>().read(),
                    (area.add(BOX_H)).cast::<f32>().read(),
                );
                let x: f32 = *area.add(BOX_X).cast::<f32>()
                    + ((*area.add(BOX_W).cast::<f32>() - size) / 2_f32);
                let y: f32 = *area.add(BOX_Y).cast::<f32>()
                    + ((*area.add(BOX_H).cast::<f32>() - size) / 2_f32);
                {
                    let tmp_27 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_28 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_29 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_30 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::im_draw_list_add_image_2(
                        draw,
                        image,
                        tmp_27.create(|dst| {
                            ffi::init_im_vec2(dst, x, y);
                        }),
                        tmp_28.create(|dst| {
                            ffi::init_im_vec2(dst, x + size, y + size);
                        }),
                        tmp_29.create(|dst| {
                            ffi::init_im_vec2(
                                dst,
                                if *art.add(ARTWORK_MIRROR).cast::<bool>() {
                                    1.0f32
                                } else {
                                    0.0f32
                                },
                                0i32 as f32,
                            );
                        }),
                        tmp_30.create(|dst| {
                            ffi::init_im_vec2(
                                dst,
                                if *art.add(ARTWORK_MIRROR).cast::<bool>() {
                                    0.0f32
                                } else {
                                    1.0f32
                                },
                                1_f32,
                            );
                        }),
                    );
                }
                return;
            }
        }
        let size_2: f32 = {
            crate::math::scalar::minimum::<f32>(
                *area.add(BOX_H).cast::<f32>() * 0.78_f32,
                *area.add(BOX_W).cast::<f32>() * 0.36_f32,
            )
        };
        let text_size_storage = std::pin::pin!(Storage::<8>::new(None));
        let text_size = text_size_storage.create(|dst| {
            ffi::im_font_calc_text_size_a(
                dst,
                ffi::progression_ui_anonymous_namespace_font(true),
                size_2,
                10000_f32,
                0i32 as f32,
                *art.add(ARTWORK_ABBREVIATION).cast::<Ptr>(),
            );
        });
        {
            let tmp_33 = std::pin::pin!(Storage::<16>::new(None));
            let tmp_34 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::progression_ui_anonymous_namespace_label(
                draw,
                tmp_33.create(|dst| {
                    {
                        zero_bytes(dst, 16);
                        *dst.add(BOX_X).cast::<f32>() = *area.add(BOX_X).cast::<f32>()
                            + ((*area.add(BOX_W).cast::<f32>()
                                - *text_size.add(IM_VEC2_X).cast::<f32>())
                                / 2_f32);
                        *dst.add(BOX_Y).cast::<f32>() = *area.add(BOX_Y).cast::<f32>()
                            + ((*area.add(BOX_H).cast::<f32>()
                                - *text_size.add(IM_VEC2_Y).cast::<f32>())
                                / 2_f32);
                        *dst.add(BOX_W).cast::<f32>() = *area.add(BOX_W).cast::<f32>();
                        *dst.add(BOX_H).cast::<f32>() = *area.add(BOX_H).cast::<f32>();
                    };
                }),
                tmp_34.create(|dst| {
                    ffi::init_basic_string(dst, *art.add(ARTWORK_ABBREVIATION).cast::<Ptr>());
                }),
                size_2,
                accent,
                true,
            );
        }
    }
}
pub(crate) unsafe extern "C" fn progression_ui_anonymous_namespace_draw_card_art_corner(
    output: Ptr,
    environment: Ptr,
    vertical: f32,
    horizontal: f32,
) -> Ptr {
    unsafe {
        let center = *environment.add(0).cast::<Ptr>();
        let up = *environment.add(8).cast::<Ptr>();
        let side = *environment.add(16).cast::<Ptr>();
        {
            ffi::init_im_vec2(
                output,
                (*center.add(IM_VEC2_X).cast::<f32>()
                    + (vertical * *up.add(IM_VEC2_X).cast::<f32>()))
                    + (horizontal * *side.add(IM_VEC2_X).cast::<f32>()),
                (*center.add(IM_VEC2_Y).cast::<f32>()
                    + (vertical * *up.add(IM_VEC2_Y).cast::<f32>()))
                    + (horizontal * *side.add(IM_VEC2_Y).cast::<f32>()),
            );
            output
        }
    }
}

// ProgressionUI::(anonymous namespace)::balance
pub(crate) unsafe extern "C" fn progression_ui_anonymous_namespace_balance(
    draw: Ptr,
    wallet: Ptr,
    box_value: Ptr,
    now: f64,
    scale: f32,
) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_draw_list_add_rect_filled(
                draw,
                tmp.create(|dst| {
                    ffi::box_min(dst, box_value);
                }),
                tmp_2.create(|dst| {
                    ffi::box_max(dst, box_value);
                }),
                (((225i32 as u32).wrapping_shl(24i32 as u32)
                    | (19i32 as u32).wrapping_shl(16i32 as u32))
                    | (21i32 as u32).wrapping_shl(8i32 as u32))
                    | (24i32 as u32).wrapping_shl(0i32 as u32),
                3_f32,
            );
        }
        let inset: f32 = 6_f32 * scale;
        let gap: f32 = 9_f32 * scale;
        let w: f32 = ((*box_value.add(BOX_W).cast::<f32>() - (2_f32 * inset)) - gap) * 0.5f32;
        let h: f32 = 3_f32 * scale;
        {
            let mut i: i32 = 0i32;
            while i < 2i32 {
                {
                    let x: f32 =
                        (*box_value.add(BOX_X).cast::<f32>() + inset) + ((i as f32) * (w + gap));
                    let y: f32 = ((*box_value.add(BOX_Y).cast::<f32>()
                        + *box_value.add(BOX_H).cast::<f32>())
                        - inset)
                        - h;
                    let amount: f64 = if i != 0i32 {
                        *wallet.add(WALLET_POOL).cast::<f64>()
                    } else {
                        *wallet.add(WALLET_HELD).cast::<f64>()
                    };
                    let fill: f64 = if i != 0i32 {
                        ffi::wallet_pooled_fraction(wallet)
                    } else {
                        ffi::wallet_held_fraction(wallet)
                    };
                    let color: u32 = if i != 0i32 {
                        4294352591u32
                    } else {
                        4287422853u32
                    };
                    let caption: Ptr = if i != 0i32 {
                        c_text(c"Pooled XP")
                    } else {
                        c_text(c"Held XP")
                    };
                    let total_storage =
                        std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let total = total_storage.create(|dst| {
                        ffi::std_to_string(dst, ffi::llround(amount));
                    });
                    let text_units: f32 = {
                        let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                        *((tmp_3.create(|dst| {
                            ffi::im_font_calc_text_size_a(
                                dst,
                                ffi::progression_ui_anonymous_namespace_font(false),
                                1_f32,
                                10000_f32,
                                0i32 as f32,
                                caption,
                            );
                        }))
                        .add(IM_VEC2_X))
                        .cast::<f32>()
                            + (*((tmp_4.create(|dst| {
                                ffi::im_font_calc_text_size_a(
                                    dst,
                                    ffi::progression_ui_anonymous_namespace_font(true),
                                    1_f32,
                                    10000_f32,
                                    0i32 as f32,
                                    view::characters(total).first,
                                );
                            }))
                            .add(IM_VEC2_X))
                            .cast::<f32>()
                                * ffi::wallet_pulse(wallet, now))
                    };
                    let text_size: f32 = {
                        let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_7 = std::pin::pin!(Storage::<16>::new(None));
                        ffi::std_min(tmp_7.create(|dst| {
                            {
                                let items = tmp_5.create(|dst| {
                                    {
                                        zero_bytes(dst, 12);
                                        *dst.add(0).cast::<f32>() = 18_f32 * scale;
                                        *dst.add(4).cast::<f32>() = w * 0.14_f32;
                                        *dst.add(8).cast::<f32>() = (w - (5_f32 * scale))
                                            / crate::math::scalar::maximum::<f32>(
                                                1.0f32, text_units,
                                            );
                                    };
                                });
                                *dst.cast::<Ptr>() = items;
                                *dst.add(8).cast::<usize>() = 3;
                            };
                        }))
                    };
                    {
                        let tmp_8 = std::pin::pin!(Storage::<16>::new(None));
                        let tmp_9 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::progression_ui_anonymous_namespace_label_2(
                            draw,
                            tmp_8.create(|dst| {
                                {
                                    zero_bytes(dst, 16);
                                    *dst.add(BOX_X).cast::<f32>() = x;
                                    *dst.add(BOX_Y).cast::<f32>() =
                                        *box_value.add(BOX_Y).cast::<f32>() + (2_f32 * scale);
                                    *dst.add(BOX_W).cast::<f32>() = w;
                                    *dst.add(BOX_H).cast::<f32>() =
                                        *box_value.add(BOX_H).cast::<f32>();
                                };
                            }),
                            tmp_9.create(|dst| {
                                ffi::init_basic_string(dst, caption);
                            }),
                            text_size,
                            color,
                        );
                    }
                    let prefix: f32 = {
                        let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
                        *((tmp_10.create(|dst| {
                            ffi::im_font_calc_text_size_a(
                                dst,
                                ffi::progression_ui_anonymous_namespace_font(false),
                                text_size,
                                10000_f32,
                                0i32 as f32,
                                caption,
                            );
                        }))
                        .add(IM_VEC2_X))
                        .cast::<f32>()
                            + (5_f32 * scale)
                    };
                    {
                        let tmp_11 = std::pin::pin!(Storage::<16>::new(None));
                        ffi::progression_ui_anonymous_namespace_label(
                            draw,
                            tmp_11.create(|dst| {
                                {
                                    zero_bytes(dst, 16);
                                    *dst.add(BOX_X).cast::<f32>() = x + prefix;
                                    *dst.add(BOX_Y).cast::<f32>() =
                                        *box_value.add(BOX_Y).cast::<f32>() + (2_f32 * scale);
                                    *dst.add(BOX_W).cast::<f32>() = w - prefix;
                                    *dst.add(BOX_H).cast::<f32>() =
                                        *box_value.add(BOX_H).cast::<f32>();
                                };
                            }),
                            total,
                            text_size * ffi::wallet_pulse(wallet, now),
                            color,
                            true,
                        );
                    }
                    {
                        let tmp_12 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_13 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::im_draw_list_add_rect_filled_2(
                            draw,
                            tmp_12.create(|dst| {
                                ffi::init_im_vec2(dst, x, y);
                            }),
                            tmp_13.create(|dst| {
                                ffi::init_im_vec2(dst, x + w, y + h);
                            }),
                            (((255i32 as u32).wrapping_shl(24i32 as u32)
                                | (77i32 as u32).wrapping_shl(16i32 as u32))
                                | (75i32 as u32).wrapping_shl(8i32 as u32))
                                | (83i32 as u32).wrapping_shl(0i32 as u32),
                        );
                    }
                    {
                        let tmp_14 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_15 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::im_draw_list_add_rect_filled_2(
                            draw,
                            tmp_14.create(|dst| {
                                ffi::init_im_vec2(dst, x, y);
                            }),
                            tmp_15.create(|dst| {
                                ffi::init_im_vec2(dst, x + (w * (fill as f32)), y + h);
                            }),
                            color,
                        );
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
    }
}

// ProgressionUI::(anonymous namespace)::draw_tier_bar
pub(crate) unsafe extern "C" fn progression_ui_anonymous_namespace_draw_tier_bar(
    draw: Ptr,
    track: Ptr,
    owned: i32,
    total: i32,
    accent: u32,
) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_draw_list_add_rect_filled_2(
                draw,
                tmp.create(|dst| {
                    ffi::box_min(dst, track);
                }),
                tmp_2.create(|dst| {
                    ffi::box_max(dst, track);
                }),
                (((255i32 as u32).wrapping_shl(24i32 as u32)
                    | (84i32 as u32).wrapping_shl(16i32 as u32))
                    | (93i32 as u32).wrapping_shl(8i32 as u32))
                    | (100i32 as u32).wrapping_shl(0i32 as u32),
            );
        }
        let step: f32 = *track.add(BOX_W).cast::<f32>() / (total as f32);
        if owned > 0i32 {
            {
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_draw_list_add_rect_filled_2(
                    draw,
                    tmp_3.create(|dst| {
                        ffi::box_min(dst, track);
                    }),
                    tmp_4.create(|dst| {
                        ffi::init_im_vec2(
                            dst,
                            *track.add(BOX_X).cast::<f32>() + ((owned as f32) * step),
                            *track.add(BOX_Y).cast::<f32>() + *track.add(BOX_H).cast::<f32>(),
                        );
                    }),
                    accent,
                );
            }
        }
        if step >= 5.0f32 {
            {
                let mut i: i32 = 1i32;
                while i < total {
                    {
                        let x: f32 = *track.add(BOX_X).cast::<f32>() + ((i as f32) * step);
                        {
                            let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::im_draw_list_add_line(
                                draw,
                                tmp_5.create(|dst| {
                                    ffi::init_im_vec2(dst, x, *track.add(BOX_Y).cast::<f32>());
                                }),
                                tmp_6.create(|dst| {
                                    ffi::init_im_vec2(
                                        dst,
                                        x,
                                        *track.add(BOX_Y).cast::<f32>()
                                            + *track.add(BOX_H).cast::<f32>(),
                                    );
                                }),
                                4178777368u32,
                            );
                        }
                    }
                    i = i.wrapping_add(1i32);
                }
            }
        }
    }
}

// ProgressionUI::(anonymous namespace)::number
unsafe fn progression_ui_anonymous_namespace_number(
    output: Ptr,
    value: f64,
    precision: i32,
) -> Ptr {
    unsafe {
        let text_storage = std::pin::pin!(Storage::<376>::new(Some(ffi::drop_basic_ostringstream)));
        let text = text_storage.create(|dst| {
            ffi::init_basic_ostringstream(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            ffi::basic_ostream_append_2(
                ffi::std_append(
                    ffi::basic_ostream_append(text, ffi::pointer_std_fixed()),
                    tmp.create(|dst| {
                        ffi::std_setprecision(dst, precision);
                    }),
                ),
                value,
            );
        }
        ffi::basic_ostringstream_str(output, text);
        output
    }
}

// ProgressionUI::(anonymous namespace)::stats_column
pub(crate) unsafe extern "C" fn progression_ui_anonymous_namespace_stats_column(
    mut draw: Ptr,
    box_value: Ptr,
    stats: Ptr,
    mut scale: f32,
    armor_details: bool,
) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_draw_list_add_rect_filled(
                draw,
                tmp.create(|dst| {
                    ffi::box_min(dst, box_value);
                }),
                tmp_2.create(|dst| {
                    ffi::box_max(dst, box_value);
                }),
                4178777368u32,
                3_f32 * scale,
            );
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_draw_list_add_line_2(
                draw,
                tmp_3.create(|dst| {
                    ffi::box_min(dst, box_value);
                }),
                tmp_4.create(|dst| {
                    ffi::init_im_vec2(
                        dst,
                        *box_value.add(BOX_X).cast::<f32>() + *box_value.add(BOX_W).cast::<f32>(),
                        *box_value.add(BOX_Y).cast::<f32>(),
                    );
                }),
                4285516281u32,
                crate::math::scalar::maximum::<f32>(1.0f32, scale),
            );
        }
        {
            let tmp_6 = std::pin::pin!(Storage::<4>::new(None));
            scale = *(ffi::std_min_2(
                (&raw mut scale).cast::<u8>(),
                tmp_6.put(
                    *box_value.add(BOX_H).cast::<f32>()
                        / (((ffi::progression_ui_anonymous_namespace_stats_rows(stats) as f32)
                            * 22.0f32)
                            + 25.0f32),
                ),
            ))
            .cast::<f32>();
        }
        let mut pad: f32 = 8_f32 * scale;
        let mut size: f32 = 15_f32 * scale;
        let mut line: f32 = 22.0f32 * scale;
        let mut y: f32 = *box_value.add(BOX_Y).cast::<f32>() + pad;
        {
            let tmp_7 = std::pin::pin!(Storage::<16>::new(None));
            let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::progression_ui_anonymous_namespace_label(
                draw,
                tmp_7.create(|dst| {
                    {
                        zero_bytes(dst, 16);
                        *dst.add(BOX_X).cast::<f32>() = *box_value.add(BOX_X).cast::<f32>() + pad;
                        *dst.add(BOX_Y).cast::<f32>() = y;
                        *dst.add(BOX_W).cast::<f32>() =
                            *box_value.add(BOX_W).cast::<f32>() - (2_f32 * pad);
                        *dst.add(BOX_H).cast::<f32>() = line;
                    };
                }),
                tmp_8.create(|dst| {
                    ffi::value_as_string(dst, ffi::value_at(stats, c_text(c"name")));
                }),
                18_f32 * scale,
                4292209908u32,
                true,
            );
        }
        y = y + (line + (4_f32 * scale));
        let row_storage = std::pin::pin!(Storage::<56>::new(None));
        let row = row_storage.create(|dst| {
            {
                zero_bytes(dst, 56);
                *dst.add(0).cast::<Ptr>() = (&raw mut size).cast::<u8>();
                *dst.add(8).cast::<Ptr>() = box_value;
                *dst.add(16).cast::<Ptr>() = (&raw mut pad).cast::<u8>();
                *dst.add(24).cast::<Ptr>() = (&raw mut scale).cast::<u8>();
                *dst.add(32).cast::<Ptr>() = (&raw mut draw).cast::<u8>();
                *dst.add(40).cast::<Ptr>() = (&raw mut y).cast::<u8>();
                *dst.add(48).cast::<Ptr>() = (&raw mut line).cast::<u8>();
            };
        });
        {
            let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            progression_ui_anonymous_namespace_stats_column_row(
                row,
                c_text(c"Damage"),
                tmp_10.create(|dst| {
                    ffi::std_add_2(
                        dst,
                        c_text(c"x"),
                        tmp_9.create(|dst| {
                            progression_ui_anonymous_namespace_default_number(
                                dst,
                                ffi::value_as_double(ffi::value_at(stats, c_text(c"damage"))),
                            );
                        }),
                    );
                }),
                4292209908u32,
            );
        }
        {
            let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            progression_ui_anonymous_namespace_stats_column_row(
                row,
                c_text(c"Bone health"),
                tmp_12.create(|dst| {
                    ffi::std_add_2(
                        dst,
                        c_text(c"x"),
                        tmp_11.create(|dst| {
                            progression_ui_anonymous_namespace_default_number(
                                dst,
                                ffi::value_as_double(ffi::value_at(stats, c_text(c"bone_health"))),
                            );
                        }),
                    );
                }),
                4292209908u32,
            );
        }
        {
            let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_14 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            progression_ui_anonymous_namespace_stats_column_row(
                row,
                c_text(c"Flesh health"),
                tmp_14.create(|dst| {
                    ffi::std_add_2(
                        dst,
                        c_text(c"x"),
                        tmp_13.create(|dst| {
                            progression_ui_anonymous_namespace_default_number(
                                dst,
                                ffi::value_as_double(ffi::value_at(stats, c_text(c"flesh_health"))),
                            );
                        }),
                    );
                }),
                4292209908u32,
            );
        }
        {
            let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            progression_ui_anonymous_namespace_stats_column_row(
                row,
                c_text(c"Fall resistance"),
                tmp_16.create(|dst| {
                    ffi::std_add(
                        dst,
                        tmp_15.create(|dst| {
                            progression_ui_anonymous_namespace_number(
                                dst,
                                ffi::value_as_double(ffi::value_at(
                                    stats,
                                    c_text(c"fall_resistance"),
                                )) * 100_f64,
                                1i32,
                            );
                        }),
                        c_text(c"%"),
                    );
                }),
                4292209908u32,
            );
        }
        {
            let tmp_17 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_18 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            progression_ui_anonymous_namespace_stats_column_row(
                row,
                c_text(c"Throw distance"),
                tmp_18.create(|dst| {
                    ffi::std_add_2(
                        dst,
                        c_text(c"x"),
                        tmp_17.create(|dst| {
                            progression_ui_anonymous_namespace_default_number(
                                dst,
                                ffi::value_as_double(ffi::value_at(
                                    stats,
                                    c_text(c"throw_distance"),
                                )),
                            );
                        }),
                    );
                }),
                4292209908u32,
            );
        }
        {
            let tmp_19 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_20 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            progression_ui_anonymous_namespace_stats_column_row(
                row,
                c_text(c"Throw speed"),
                tmp_20.create(|dst| {
                    ffi::std_add_2(
                        dst,
                        c_text(c"x"),
                        tmp_19.create(|dst| {
                            progression_ui_anonymous_namespace_default_number(
                                dst,
                                ffi::value_as_double(ffi::value_at(stats, c_text(c"throw_speed"))),
                            );
                        }),
                    );
                }),
                4292209908u32,
            );
        }
        {
            let tmp_21 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_22 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            progression_ui_anonymous_namespace_stats_column_row(
                row,
                c_text(c"Movement"),
                tmp_22.create(|dst| {
                    ffi::std_add_2(
                        dst,
                        c_text(c"x"),
                        tmp_21.create(|dst| {
                            progression_ui_anonymous_namespace_default_number(
                                dst,
                                ffi::value_as_double(ffi::value_at(stats, c_text(c"movement"))),
                            );
                        }),
                    );
                }),
                4292209908u32,
            );
        }
        {
            let tmp_23 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_24 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            progression_ui_anonymous_namespace_stats_column_row(
                row,
                c_text(c"Passive stealth"),
                tmp_24.create(|dst| {
                    ffi::std_add(
                        dst,
                        tmp_23.create(|dst| {
                            progression_ui_anonymous_namespace_default_number(
                                dst,
                                (1_f64
                                    - ffi::value_as_double(ffi::value_at(
                                        stats,
                                        c_text(c"passive_range"),
                                    )))
                                    * 100_f64,
                            );
                        }),
                        c_text(c"%"),
                    );
                }),
                4292209908u32,
            );
        }
        {
            let tmp_25 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_26 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            progression_ui_anonymous_namespace_stats_column_row(
                row,
                c_text(c"Active stealth"),
                tmp_26.create(|dst| {
                    ffi::std_add(
                        dst,
                        tmp_25.create(|dst| {
                            progression_ui_anonymous_namespace_default_number(
                                dst,
                                (1_f64
                                    - ffi::value_as_double(ffi::value_at(
                                        stats,
                                        c_text(c"active_range"),
                                    )))
                                    * 100_f64,
                            );
                        }),
                        c_text(c"%"),
                    );
                }),
                4292209908u32,
            );
        }
        if ffi::value_is_member(stats, c_text(c"luck_rank")) {
            let shared: bool = ffi::value_is_member(stats, c_text(c"shared_reward_chance"));
            let chance: f64 = ffi::value_as_double(ffi::value_at(
                stats,
                if shared {
                    c_text(c"shared_reward_chance")
                } else {
                    c_text(c"reward_chance")
                },
            ));
            {
                let tmp_27 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_28 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_29 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_30 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_31 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                progression_ui_anonymous_namespace_stats_column_row(
                    row,
                    c_text(c"Luck"),
                    tmp_31.create(|dst| {
                        ffi::std_add(
                            dst,
                            tmp_30.create(|dst| {
                                ffi::std_add_3(
                                    dst,
                                    tmp_28.create(|dst| {
                                        ffi::std_add(
                                            dst,
                                            tmp_27.create(|dst| {
                                                ffi::std_to_string_2(
                                                    dst,
                                                    ffi::value_as_int(ffi::value_at(
                                                        stats,
                                                        c_text(c"luck_rank"),
                                                    )),
                                                );
                                            }),
                                            c_text(c" ("),
                                        );
                                    }),
                                    tmp_29.create(|dst| {
                                        progression_ui_anonymous_namespace_number(
                                            dst,
                                            chance * 100_f64,
                                            1i32,
                                        );
                                    }),
                                );
                            }),
                            if shared {
                                c_text(c"% party)")
                            } else {
                                c_text(c"%)")
                            },
                        );
                    }),
                    4292209908u32,
                );
            }
        }
        y = y + (5_f32 * scale);
        let armor: Ptr = ffi::value_at(stats, c_text(c"armor"));
        let mut covered: i32 = 0i32;
        {
            let range2: Ptr = armor;
            let begin2_storage = std::pin::pin!(Storage::<16>::new(None));
            let begin2 = begin2_storage.create(|dst| {
                ffi::value_begin(dst, range2);
            });
            let end2_storage = std::pin::pin!(Storage::<16>::new(None));
            let end2 = end2_storage.create(|dst| {
                ffi::value_end(dst, range2);
            });
            while ffi::value_iterator_base_different(begin2, end2) {
                {
                    let tier: Ptr = ffi::value_const_iterator_star(begin2);
                    {
                        covered = covered.wrapping_add((ffi::value_as_int(tier) > 0i32) as i32);
                    }
                }
                ffi::value_const_iterator_next(begin2);
            }
        }
        let mode: i32 = ffi::value_as_int(ffi::value_at(stats, c_text(c"armor_mode")));
        let whole: bool = ffi::value_as_bool(ffi::value_at(stats, c_text(c"armor_whole_body")));
        let mut mask: i32 = ffi::value_as_int(ffi::value_at(stats, c_text(c"armor_regions")));
        {
            let tmp_32 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            progression_ui_anonymous_namespace_stats_column_row(
                row,
                c_text(c"Armor"),
                tmp_32.create(|dst| {
                    ffi::init_basic_string(
                        dst,
                        if mode == 2i32 {
                            c_text(c"Weighted")
                        } else {
                            if mode == 1i32 {
                                c_text(c"Localized")
                            } else {
                                c_text(c"Legacy")
                            }
                        },
                    );
                }),
                4285516281u32,
            );
        }
        if mode == 2i32 {
            {
                let tmp_33 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                progression_ui_anonymous_namespace_stats_column_row(
                    row,
                    c_text(c"Armor rating"),
                    tmp_33.create(|dst| {
                        progression_ui_anonymous_namespace_number(
                            dst,
                            ffi::value_as_double(ffi::value_at(stats, c_text(c"armor_rating"))),
                            4i32,
                        );
                    }),
                    4292209908u32,
                );
            }
            let reduction_storage =
                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let reduction = {
                let tmp_34 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                reduction_storage.create(|dst| {
                    ffi::std_add(
                        dst,
                        tmp_34.create(|dst| {
                            progression_ui_anonymous_namespace_number(
                                dst,
                                ffi::value_as_double(ffi::value_at(
                                    stats,
                                    c_text(c"armor_reduction"),
                                )) * 100_f64,
                                2i32,
                            );
                        }),
                        c_text(c"%"),
                    );
                })
            };
            {
                let tmp_35 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                progression_ui_anonymous_namespace_stats_column_row(
                    row,
                    c_text(c"Blunt hits"),
                    tmp_35.create(|dst| {
                        ffi::std_add_4(dst, c_text(c"-"), reduction);
                    }),
                    4285516281u32,
                );
            }
            {
                let tmp_36 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                progression_ui_anonymous_namespace_stats_column_row(
                    row,
                    c_text(c"Blood loss"),
                    tmp_36.create(|dst| {
                        ffi::std_add_4(dst, c_text(c"-"), reduction);
                    }),
                    4285516281u32,
                );
            }
            {
                let tmp_37 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                progression_ui_anonymous_namespace_stats_column_row(
                    row,
                    c_text(c"Coverage"),
                    tmp_37.create(|dst| {
                        ffi::init_basic_string(
                            dst,
                            if ffi::value_as_double(ffi::value_at(stats, c_text(c"armor_rating")))
                                > (0i32 as f64)
                            {
                                c_text(c"Whole body")
                            } else {
                                c_text(c"None")
                            },
                        );
                    }),
                    4292209908u32,
                );
            }
        } else {
            if whole || (mask != 0i32) {
                {
                    let tmp_38 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    progression_ui_anonymous_namespace_stats_column_row(
                        row,
                        c_text(c"Coverage"),
                        tmp_38.create(|dst| {
                            ffi::init_basic_string(
                                dst,
                                if whole {
                                    c_text(c"Whole body")
                                } else {
                                    c_text(c"Listed areas")
                                },
                            );
                        }),
                        4292209908u32,
                    );
                }
                if !whole {
                    let vital_storage =
                        std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let vital = vital_storage.create(|dst| {
                        ffi::init_basic_string_2(dst);
                    });
                    {
                        let tmp_39 = std::pin::pin!(Storage::<48>::new(None));
                        let tmp_40 = std::pin::pin!(Storage::<4>::new(None));
                        let tmp_41 = std::pin::pin!(Storage::<4>::new(None));
                        let tmp_42 = std::pin::pin!(Storage::<4>::new(None));
                        let tmp_43 = std::pin::pin!(Storage::<16>::new(None));
                        let range5: Ptr = tmp_43.create(|dst| {
                            {
                                let items = tmp_39.create(|dst| {
                                    {
                                        zero_bytes(dst, 48);
                                        ffi::init_pair(
                                            dst.add(0),
                                            tmp_40.put(1i32),
                                            c_text(c"Chest"),
                                        );
                                        ffi::init_pair_2(
                                            dst.add(16),
                                            tmp_41.put(2i32),
                                            c_text(c"Back"),
                                        );
                                        ffi::init_pair_2(
                                            dst.add(32),
                                            tmp_42.put(4i32),
                                            c_text(c"Head"),
                                        );
                                    };
                                });
                                *dst.cast::<Ptr>() = items;
                                *dst.add(8).cast::<usize>() = 3;
                            };
                        });
                        let mut begin5: Ptr = ffi::initializer_list_begin_2(range5);
                        let end5: Ptr = ffi::initializer_list_end_2(range5);
                        while begin5 != end5 {
                            {
                                let part: Ptr = begin5;
                                {
                                    if (mask & *part.add(PAIR_FIRST_2).cast::<i32>()) != 0i32 {
                                        {
                                            let tmp_44 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            let tmp_45 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            ffi::basic_string_add_assign(
                                                vital,
                                                tmp_45.create(|dst| {
                                                    ffi::std_add_2(
                                                        dst,
                                                        if view::characters(vital).is_empty() {
                                                            c_text(c"")
                                                        } else {
                                                            c_text(c", ")
                                                        },
                                                        tmp_44.create(|dst| {
                                                            ffi::init_basic_string(
                                                                dst,
                                                                *part
                                                                    .add(PAIR_SECOND_2)
                                                                    .cast::<Ptr>(),
                                                            );
                                                        }),
                                                    );
                                                }),
                                            );
                                        }
                                    }
                                }
                            }
                            begin5 = begin5.wrapping_offset((1i32 as isize) * 16);
                        }
                    }
                    if !view::characters(vital).is_empty() {
                        progression_ui_anonymous_namespace_stats_column_row(
                            row,
                            c_text(c"Vitals"),
                            vital,
                            4292209908u32,
                        );
                    }
                    let side_storage = std::pin::pin!(Storage::<16>::new(None));
                    let side = side_storage.create(|dst| {
                        {
                            zero_bytes(dst, 16);
                            *dst.add(0).cast::<Ptr>() = (&raw mut mask).cast::<u8>();
                            *dst.add(8).cast::<Ptr>() = row;
                        };
                    });
                    progression_ui_anonymous_namespace_stats_column_side(
                        side,
                        c_text(c"Forearms"),
                        8i32,
                        16i32,
                    );
                    progression_ui_anonymous_namespace_stats_column_side(
                        side,
                        c_text(c"Shoulders"),
                        32i32,
                        64i32,
                    );
                    progression_ui_anonymous_namespace_stats_column_side(
                        side,
                        c_text(c"Thighs"),
                        128i32,
                        256i32,
                    );
                }
                {
                    let tmp_46 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    progression_ui_anonymous_namespace_stats_column_row(
                        row,
                        c_text(c"Knife cuts"),
                        tmp_46.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"Half damage"));
                        }),
                        4292209908u32,
                    );
                }
                {
                    let tmp_47 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    progression_ui_anonymous_namespace_stats_column_row(
                        row,
                        c_text(c"Other cuts"),
                        tmp_47.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"0.30 base"));
                        }),
                        4292209908u32,
                    );
                }
                {
                    let tmp_48 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    progression_ui_anonymous_namespace_stats_column_row(
                        row,
                        c_text(c"Thrown blades"),
                        tmp_48.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"Deflects"));
                        }),
                        4292209908u32,
                    );
                }
                {
                    let tmp_49 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    progression_ui_anonymous_namespace_stats_column_row(
                        row,
                        c_text(c"Unarmed block"),
                        tmp_49.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"Possible"));
                        }),
                        4292209908u32,
                    );
                }
            } else {
                {
                    let tmp_50 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    progression_ui_anonymous_namespace_stats_column_row(
                        row,
                        c_text(c"Protection"),
                        tmp_50.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"None"));
                        }),
                        4292209908u32,
                    );
                }
            }
        }
        if armor_details
            && (((*box_value.add(BOX_Y).cast::<f32>() + *box_value.add(BOX_H).cast::<f32>()) - y)
                >= (9_f32 * line))
        {
            static ONCE_NAMES: OnceValue<72> = OnceValue::new(None);
            let names = ONCE_NAMES.get(|dst| {
                {
                    zero_bytes(dst, 72);
                    *dst.add(0).cast::<Ptr>() = c_text(c"Chest");
                    *dst.add(8).cast::<Ptr>() = c_text(c"Back");
                    *dst.add(16).cast::<Ptr>() = c_text(c"Head");
                    *dst.add(24).cast::<Ptr>() = c_text(c"L forearm");
                    *dst.add(32).cast::<Ptr>() = c_text(c"R forearm");
                    *dst.add(40).cast::<Ptr>() = c_text(c"L shoulder");
                    *dst.add(48).cast::<Ptr>() = c_text(c"R shoulder");
                    *dst.add(56).cast::<Ptr>() = c_text(c"L thigh");
                    *dst.add(64).cast::<Ptr>() = c_text(c"R thigh");
                };
            });
            {
                let mut region: u32 = 0i32 as u32;
                while region < (9i32 as u32) {
                    {
                        let material: i32 = if region < ffi::value_size(armor) {
                            ffi::value_as_int(ffi::value_at_2(armor, region))
                        } else {
                            0i32
                        };
                        {
                            let tmp_51 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            progression_ui_anonymous_namespace_stats_column_row(
                                row,
                                *(array_element::<8>(names, region as isize)).cast::<Ptr>(),
                                tmp_51.create(|dst| {
                                    ffi::init_basic_string(
                                        dst,
                                        if material == (GREY as i32) {
                                            c_text(c"Grey")
                                        } else {
                                            if material == (DOG as i32) {
                                                c_text(c"Dog armor")
                                            } else {
                                                if material != 0i32 {
                                                    ffi::armor_protection_material_name(material)
                                                } else {
                                                    c_text(c"None")
                                                }
                                            }
                                        },
                                    );
                                }),
                                if material != 0i32 {
                                    rarity(material).accent
                                } else {
                                    4288723140u32
                                },
                            );
                        }
                    }
                    region = region.wrapping_add(1u32);
                }
            }
        } else {
            if mode == 2i32 {
                {
                    let tmp_53 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_54 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    progression_ui_anonymous_namespace_stats_column_row(
                        row,
                        c_text(c"Armored slots"),
                        tmp_54.create(|dst| {
                            ffi::std_add(
                                dst,
                                tmp_53.create(|dst| {
                                    ffi::std_to_string_2(dst, covered);
                                }),
                                c_text(c" / 9"),
                            );
                        }),
                        4292209908u32,
                    );
                }
            }
        }
    }
}
pub(crate) unsafe extern "C" fn progression_ui_anonymous_namespace_stats_column_row(
    environment: Ptr,
    title: Ptr,
    value: Ptr,
    color: u32,
) {
    unsafe {
        let size = *environment.add(0).cast::<Ptr>();
        let box_value = *environment.add(8).cast::<Ptr>();
        let pad = *environment.add(16).cast::<Ptr>();
        let scale = *environment.add(24).cast::<Ptr>();
        let draw = *environment.add(32).cast::<Ptr>();
        let y = *environment.add(40).cast::<Ptr>();
        let line = *environment.add(48).cast::<Ptr>();
        {
            let value_width: f32 = {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                *((tmp.create(|dst| {
                    ffi::im_font_calc_text_size_a(
                        dst,
                        ffi::progression_ui_anonymous_namespace_font(false),
                        *size.cast::<f32>(),
                        10000_f32,
                        0i32 as f32,
                        view::characters(value).first,
                    );
                }))
                .add(IM_VEC2_X))
                .cast::<f32>()
            };
            let title_width: f32 = {
                crate::math::scalar::maximum::<f32>(
                    1.0f32,
                    ((*box_value.add(BOX_W).cast::<f32>() - (2_f32 * *pad.cast::<f32>()))
                        - value_width)
                        - (6_f32 * *scale.cast::<f32>()),
                )
            };
            let title_size: f32 = {
                let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_6 = std::pin::pin!(Storage::<4>::new(None));
                *(ffi::std_min_2(
                    size,
                    tmp_6.put(
                        title_width
                            / crate::math::scalar::maximum::<f32>(
                                1.0f32,
                                ((tmp_5.create(|dst| {
                                    ffi::im_font_calc_text_size_a(
                                        dst,
                                        ffi::progression_ui_anonymous_namespace_font(false),
                                        1_f32,
                                        10000_f32,
                                        0i32 as f32,
                                        title,
                                    );
                                }))
                                .add(IM_VEC2_X))
                                .cast::<f32>()
                                .read(),
                            ),
                    ),
                ))
                .cast::<f32>()
            };
            {
                let tmp_7 = std::pin::pin!(Storage::<16>::new(None));
                let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::progression_ui_anonymous_namespace_label_2(
                    *draw.cast::<Ptr>(),
                    tmp_7.create(|dst| {
                        {
                            zero_bytes(dst, 16);
                            *dst.add(BOX_X).cast::<f32>() =
                                *box_value.add(BOX_X).cast::<f32>() + *pad.cast::<f32>();
                            *dst.add(BOX_Y).cast::<f32>() = *y.cast::<f32>();
                            *dst.add(BOX_W).cast::<f32>() = title_width;
                            *dst.add(BOX_H).cast::<f32>() = *line.cast::<f32>();
                        };
                    }),
                    tmp_8.create(|dst| {
                        ffi::init_basic_string(dst, title);
                    }),
                    title_size,
                    4288723140u32,
                );
            }
            {
                let tmp_9 = std::pin::pin!(Storage::<16>::new(None));
                ffi::progression_ui_anonymous_namespace_label_2(
                    *draw.cast::<Ptr>(),
                    tmp_9.create(|dst| {
                        {
                            zero_bytes(dst, 16);
                            *dst.add(BOX_X).cast::<f32>() = ((*box_value.add(BOX_X).cast::<f32>()
                                + *box_value.add(BOX_W).cast::<f32>())
                                - *pad.cast::<f32>())
                                - value_width;
                            *dst.add(BOX_Y).cast::<f32>() = *y.cast::<f32>();
                            *dst.add(BOX_W).cast::<f32>() = value_width + 1_f32;
                            *dst.add(BOX_H).cast::<f32>() = *line.cast::<f32>();
                        };
                    }),
                    value,
                    *size.cast::<f32>(),
                    color,
                );
            }
            *y.cast::<f32>() = *y.cast::<f32>() + *line.cast::<f32>();
        }
    }
}
pub(crate) unsafe extern "C" fn progression_ui_anonymous_namespace_stats_column_side(
    environment: Ptr,
    name: Ptr,
    left: i32,
    right: i32,
) {
    unsafe {
        let mask = *environment.add(0).cast::<Ptr>();
        let row = *environment.add(8).cast::<Ptr>();
        {
            if (*mask.cast::<i32>() & (left | right)) != 0i32 {
                {
                    let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    progression_ui_anonymous_namespace_stats_column_row(
                        row,
                        name,
                        tmp.create(|dst| {
                            ffi::init_basic_string(
                                dst,
                                if ((*mask.cast::<i32>() & left) != 0i32)
                                    && ((*mask.cast::<i32>() & right) != 0i32)
                                {
                                    c_text(c"Both")
                                } else {
                                    if (*mask.cast::<i32>() & left) != 0i32 {
                                        c_text(c"Left")
                                    } else {
                                        c_text(c"Right")
                                    }
                                },
                            );
                        }),
                        4292209908u32,
                    );
                }
            }
        }
    }
}

// ProgressionUI::(anonymous namespace)::input_depth
pub(crate) unsafe extern "C" fn progression_ui_anonymous_namespace_input_depth(
    input: Ptr,
    key_value: Ptr,
) -> f32 {
    unsafe {
        if (input.is_null() || !(*input.add(PLAYER_INPUT_ENABLED).cast::<bool>()))
            || *input.add(PLAYER_INPUT_REMOTE_CONTROLLED).cast::<bool>()
        {
            return 0i32 as f32;
        }
        let it_storage = std::pin::pin!(Storage::<8>::new(None));
        let it = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            it_storage.create(|dst| {
                ffi::map_find_2(
                    dst,
                    input.add(PLAYER_INPUT_KEY_DOWN),
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, key_value);
                    }),
                );
            })
        };
        {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            if ffi::std_different(
                it,
                tmp_2.create(|dst| {
                    ffi::map_end_2(dst, input.add(PLAYER_INPUT_KEY_DOWN));
                }),
            ) && (*ffi::rb_tree_const_iterator_get(it)
                .add(PAIR_SECOND_3)
                .add(KEY_STATE_COUNT)
                .cast::<i32>()
                > 0i32)
            {
                *ffi::rb_tree_const_iterator_get(it)
                    .add(PAIR_SECOND_3)
                    .add(KEY_STATE_DEPTH)
                    .cast::<f32>()
            } else {
                0.0f32
            }
        }
    }
}

// ProgressionUI::(anonymous namespace)::target_name
unsafe fn progression_ui_anonymous_namespace_target_name(
    output: Ptr,
    rows: Ptr,
    id: u32,
    fallback: Ptr,
) -> Ptr {
    unsafe {
        {
            let range2: Ptr = rows;
            let begin2_storage = std::pin::pin!(Storage::<16>::new(None));
            let begin2 = begin2_storage.create(|dst| {
                ffi::value_begin(dst, range2);
            });
            let end2_storage = std::pin::pin!(Storage::<16>::new(None));
            let end2 = end2_storage.create(|dst| {
                ffi::value_end(dst, range2);
            });
            while ffi::value_iterator_base_different(begin2, end2) {
                {
                    let row: Ptr = ffi::value_const_iterator_star(begin2);
                    {
                        if ffi::value_as_u_int(ffi::value_at(row, c_text(c"id"))) == id {
                            ffi::value_as_string(output, ffi::value_at(row, c_text(c"name")));
                            return output;
                        }
                    }
                }
                ffi::value_const_iterator_next(begin2);
            }
        }
        ffi::init_basic_string_3(output, fallback);
        output
    }
}

// ProgressionUI::(anonymous namespace)::build_panel
unsafe fn progression_ui_anonymous_namespace_build_panel(
    output: Ptr,
    seat: Ptr,
    area: Ptr,
    player: Ptr,
    v: Ptr,
    keyboard_owner: bool,
) -> Ptr {
    unsafe {
        let mut bounds = area.cast::<[f32; 4]>().read_unaligned();
        let area = (&raw mut bounds).cast::<u8>();
        let p_storage = std::pin::pin!(Storage::<232>::new(Some(ffi::drop_panel)));
        let p = p_storage.create(|dst| {
            {
                zero_bytes(dst, 232);
                zero_bytes(dst.add(PANEL_BOUNDS), 16);
                zero_bytes(dst.add(PANEL_WALLET), 16);
                zero_bytes(dst.add(PANEL_HEADING), 16);
                zero_bytes(dst.add(PANEL_NOTE), 16);
                zero_bytes(dst.add(PANEL_STATS), 16);
                {
                    zero_bytes(dst.add(PANEL_LIST), 32);
                    zero_bytes(dst.add(PANEL_LIST).add(ARRAY_M_ELEMS), 32);
                };
                zero_bytes(dst.add(PANEL_TOTAL), 8);
                *dst.add(PANEL_COLUMNS).cast::<bool>() = false;
                *dst.add(PANEL_COMPACT_CARDS).cast::<bool>() = false;
                ffi::init_vector(dst.add(PANEL_BUTTONS));
                ffi::init_vector_2(dst.add(PANEL_SECTIONS));
                ffi::init_basic_string_2(dst.add(PANEL_EMPTY_UPGRADES));
                zero_bytes(dst.add(PANEL_EMPTY_TEXT), 16);
                *dst.add(PANEL_EMPTY_FONT_SIZE).cast::<f32>() = 0i32 as f32;
            };
        });
        ffi::box_assign(p.add(PANEL_BOUNDS), area);
        {
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<16>::new(None));
            *p.add(PANEL_SCALE).cast::<f32>() = crate::math::scalar::maximum::<f32>(
                0.48_f32,
                ffi::std_min(tmp_3.create(|dst| {
                    {
                        let items = tmp_2.create(|dst| {
                            {
                                zero_bytes(dst, 12);
                                *dst.add(0).cast::<f32>() = 1.22_f32;
                                *dst.add(4).cast::<f32>() =
                                    *area.add(BOX_W).cast::<f32>() / 490.0f32;
                                *dst.add(8).cast::<f32>() =
                                    *area.add(BOX_H).cast::<f32>() / 375.0f32;
                            };
                        });
                        *dst.cast::<Ptr>() = items;
                        *dst.add(8).cast::<usize>() = 3;
                    };
                })),
            );
        }
        let s: f32 = *p.add(PANEL_SCALE).cast::<f32>();
        let pad: f32 = 12_f32 * s;
        let mut gap: f32 = 6_f32 * s;
        let mut line: f32 = 36_f32 * s;
        let primary: f32 = { crate::math::scalar::maximum::<f32>(30.0f32, 48_f32 * s) };
        let sidebar: f32 = 174_f32 * s;
        {
            let tmp_7 = std::pin::pin!(Storage::<16>::new(None));
            ffi::box_assign_2(
                p.add(PANEL_STATS),
                tmp_7.create(|dst| {
                    {
                        zero_bytes(dst, 16);
                        *dst.add(BOX_X).cast::<f32>() = ((*area.add(BOX_X).cast::<f32>()
                            + *area.add(BOX_W).cast::<f32>())
                            - pad)
                            - sidebar;
                        *dst.add(BOX_Y).cast::<f32>() = *area.add(BOX_Y).cast::<f32>() + pad;
                        *dst.add(BOX_W).cast::<f32>() = sidebar;
                        *dst.add(BOX_H).cast::<f32>() =
                            *area.add(BOX_H).cast::<f32>() - (2_f32 * pad);
                    };
                }),
            );
        }
        let x: f32 = *area.add(BOX_X).cast::<f32>() + pad;
        let w: f32 = ((*area.add(BOX_W).cast::<f32>() - (2_f32 * pad)) - sidebar) - gap;
        let mut y: f32 = *area.add(BOX_Y).cast::<f32>() + pad;
        {
            let tmp_8 = std::pin::pin!(Storage::<16>::new(None));
            ffi::box_assign_2(
                p.add(PANEL_HEADING),
                tmp_8.create(|dst| {
                    {
                        zero_bytes(dst, 16);
                        *dst.add(BOX_X).cast::<f32>() = x;
                        *dst.add(BOX_Y).cast::<f32>() = y;
                        *dst.add(BOX_W).cast::<f32>() = w;
                        *dst.add(BOX_H).cast::<f32>() = 30_f32 * s;
                    };
                }),
            );
        }
        y = y + (*p.add(PANEL_HEADING).add(BOX_H).cast::<f32>() + gap);
        let bottom: f32 = (*area.add(BOX_Y).cast::<f32>() + *area.add(BOX_H).cast::<f32>()) - pad;
        {
            let tmp_9 = std::pin::pin!(Storage::<16>::new(None));
            ffi::box_assign_2(
                p.add(PANEL_WALLET),
                tmp_9.create(|dst| {
                    {
                        zero_bytes(dst, 16);
                        *dst.add(BOX_X).cast::<f32>() = x;
                        *dst.add(BOX_Y).cast::<f32>() = y;
                        *dst.add(BOX_W).cast::<f32>() = w;
                        *dst.add(BOX_H).cast::<f32>() = 33_f32 * s;
                    };
                }),
            );
        }
        y = y + (*p.add(PANEL_WALLET).add(BOX_H).cast::<f32>() + gap);
        let paid: bool = ffi::value_as_bool(ffi::value_at(v, c_text(c"shop_enabled")));
        let ready: bool = ffi::value_as_bool(ffi::value_at(v, c_text(c"ready")));
        let loop_value: bool = ffi::value_as_bool(ffi::value_at(v, c_text(c"can_loop")));
        let force_finish: bool = ffi::value_as_bool(ffi::value_at(v, c_text(c"can_force_finish")));
        let footer_count: i32 =
            (1i32.wrapping_add(loop_value as i32)).wrapping_add(force_finish as i32);
        let footer_width: f32 =
            (w - (gap * (footer_count.wrapping_sub(1i32) as f32))) / (footer_count as f32);
        let ready_x: f32 = if loop_value {
            (x + footer_width) + gap
        } else {
            x
        };
        let ready_label_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let ready_label = ready_label_storage.create(|dst| {
            ffi::init_basic_string(
                dst,
                if ready {
                    c_text(c"Ready  [x]")
                } else {
                    c_text(c"Ready")
                },
            );
        });
        ffi::basic_string_add_assign_2(
            ready_label,
            if keyboard_owner {
                c_text(c"   [Space]")
            } else {
                c_text(c"   [R2]")
            },
        );
        if !(ffi::value_as_bool(ffi::value_at(v, c_text(c"spectating")))) {
            {
                let tmp_10 = std::pin::pin!(Storage::<184>::new(Some(ffi::drop_button)));
                ffi::vector_push_back(
                    p.add(PANEL_BUTTONS),
                    tmp_10.create(|dst| {
                        {
                            zero_bytes(dst, 184);
                            ffi::init_basic_string(dst.add(BUTTON_ID), c_text(c"ready"));
                            ffi::init_basic_string_3(dst.add(BUTTON_TITLE), ready_label);
                            ffi::init_basic_string(dst.add(BUTTON_DETAIL), c_text(c""));
                            ffi::init_basic_string(dst.add(BUTTON_BADGE), c_text(c""));
                            *dst.add(BUTTON_ACTION).cast::<i32>() = READY;
                            {
                                zero_bytes(dst.add(BUTTON_BOX), 16);
                                *dst.add(BUTTON_BOX).add(BOX_X).cast::<f32>() = ready_x;
                                *dst.add(BUTTON_BOX).add(BOX_Y).cast::<f32>() = bottom - primary;
                                *dst.add(BUTTON_BOX).add(BOX_W).cast::<f32>() = footer_width;
                                *dst.add(BUTTON_BOX).add(BOX_H).cast::<f32>() = primary;
                            };
                            *dst.add(BUTTON_ACTIVE).cast::<bool>() = (paid || loop_value) || !ready;
                            *dst.add(BUTTON_IN_LIST).cast::<bool>() = false;
                            *dst.add(BUTTON_TARGET).cast::<u32>() = 4294967295u32;
                            *dst.add(BUTTON_RARITY).cast::<u32>() = 0i32 as u32;
                            *dst.add(BUTTON_ARMOR_MATERIAL).cast::<i32>() = 0i32;
                            *dst.add(BUTTON_COLUMN).cast::<u32>() = 0i32 as u32;
                            *dst.add(BUTTON_UNAFFORDABLE).cast::<bool>() = false;
                            *dst.add(BUTTON_TIER_OWNED).cast::<i32>() = 0i32;
                            *dst.add(BUTTON_TIER_TOTAL).cast::<i32>() = 0i32;
                        };
                    }),
                );
            }
        }
        if force_finish {
            {
                let tmp_11 = std::pin::pin!(Storage::<184>::new(Some(ffi::drop_button)));
                ffi::vector_push_back(
                    p.add(PANEL_BUTTONS),
                    tmp_11.create(|dst| {
                        {
                            zero_bytes(dst, 184);
                            ffi::init_basic_string(dst.add(BUTTON_ID), c_text(c"force_finish"));
                            ffi::init_basic_string(dst.add(BUTTON_TITLE), c_text(c"Force finish"));
                            ffi::init_basic_string(
                                dst.add(BUTTON_DETAIL),
                                c_text(c"Close the shop for everyone and continue."),
                            );
                            ffi::init_basic_string(dst.add(BUTTON_BADGE), c_text(c""));
                            *dst.add(BUTTON_ACTION).cast::<i32>() = FORCE_FINISH;
                            {
                                zero_bytes(dst.add(BUTTON_BOX), 16);
                                *dst.add(BUTTON_BOX).add(BOX_X).cast::<f32>() =
                                    (x + w) - footer_width;
                                *dst.add(BUTTON_BOX).add(BOX_Y).cast::<f32>() = bottom - primary;
                                *dst.add(BUTTON_BOX).add(BOX_W).cast::<f32>() = footer_width;
                                *dst.add(BUTTON_BOX).add(BOX_H).cast::<f32>() = primary;
                            };
                            *dst.add(BUTTON_ACTIVE).cast::<bool>() = true;
                            *dst.add(BUTTON_IN_LIST).cast::<bool>() = false;
                            *dst.add(BUTTON_TARGET).cast::<u32>() = 4294967295u32;
                            *dst.add(BUTTON_RARITY).cast::<u32>() = 0i32 as u32;
                            *dst.add(BUTTON_ARMOR_MATERIAL).cast::<i32>() = 0i32;
                            *dst.add(BUTTON_COLUMN).cast::<u32>() = 0i32 as u32;
                            *dst.add(BUTTON_UNAFFORDABLE).cast::<bool>() = false;
                            *dst.add(BUTTON_TIER_OWNED).cast::<i32>() = 0i32;
                            *dst.add(BUTTON_TIER_TOTAL).cast::<i32>() = 0i32;
                        };
                    }),
                );
            }
        }
        if loop_value {
            {
                let tmp_12 = std::pin::pin!(Storage::<184>::new(Some(ffi::drop_button)));
                ffi::vector_push_back(
                    p.add(PANEL_BUTTONS),
                    tmp_12.create(|dst| {
                        {
                            zero_bytes(dst, 184);
                            ffi::init_basic_string(dst.add(BUTTON_ID), c_text(c"loop"));
                            ffi::init_basic_string(
                                dst.add(BUTTON_TITLE),
                                if ffi::value_as_bool(ffi::value_at(v, c_text(c"loop"))) {
                                    c_text(c"Loop campaign  [x]")
                                } else {
                                    c_text(c"Loop campaign  [ ]")
                                },
                            );
                            ffi::init_basic_string(dst.add(BUTTON_DETAIL), c_text(c""));
                            ffi::init_basic_string(dst.add(BUTTON_BADGE), c_text(c""));
                            *dst.add(BUTTON_ACTION).cast::<i32>() = LOOP_VALUE;
                            {
                                zero_bytes(dst.add(BUTTON_BOX), 16);
                                *dst.add(BUTTON_BOX).add(BOX_X).cast::<f32>() = x;
                                *dst.add(BUTTON_BOX).add(BOX_Y).cast::<f32>() = bottom - primary;
                                *dst.add(BUTTON_BOX).add(BOX_W).cast::<f32>() = footer_width;
                                *dst.add(BUTTON_BOX).add(BOX_H).cast::<f32>() = primary;
                            };
                            *dst.add(BUTTON_ACTIVE).cast::<bool>() = true;
                            *dst.add(BUTTON_IN_LIST).cast::<bool>() = false;
                            *dst.add(BUTTON_TARGET).cast::<u32>() = 4294967295u32;
                            *dst.add(BUTTON_RARITY).cast::<u32>() = 0i32 as u32;
                            *dst.add(BUTTON_ARMOR_MATERIAL).cast::<i32>() = 0i32;
                            *dst.add(BUTTON_COLUMN).cast::<u32>() = 0i32 as u32;
                            *dst.add(BUTTON_UNAFFORDABLE).cast::<bool>() = false;
                            *dst.add(BUTTON_TIER_OWNED).cast::<i32>() = 0i32;
                            *dst.add(BUTTON_TIER_TOTAL).cast::<i32>() = 0i32;
                        };
                    }),
                );
            }
        }
        let note_height: f32 = ((if *area.add(BOX_H).cast::<f32>() < 430_f32 {
            24i32
        } else {
            35i32
        }) as f32)
            * s;
        {
            let tmp_13 = std::pin::pin!(Storage::<16>::new(None));
            ffi::box_assign_2(
                p.add(PANEL_NOTE),
                tmp_13.create(|dst| {
                    {
                        zero_bytes(dst, 16);
                        *dst.add(BOX_X).cast::<f32>() = x;
                        *dst.add(BOX_Y).cast::<f32>() = ((bottom - primary) - gap) - note_height;
                        *dst.add(BOX_W).cast::<f32>() = w;
                        *dst.add(BOX_H).cast::<f32>() = note_height;
                    };
                }),
            );
        }
        if !paid {
            ffi::init_panel(output, p);
            return output;
        }
        let can_buy: bool = ffi::value_as_bool(ffi::value_at(v, c_text(c"can_buy")));
        if !can_buy && (*seat.add(SEAT_PAGE).cast::<i32>() == SHOP) {
            *seat.add(SEAT_PAGE).cast::<i32>() = LOADOUT;
        }
        let targets: Ptr = ffi::value_at(v, c_text(c"targets"));
        let name_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let name = name_storage.create(|dst| {
            progression_ui_anonymous_namespace_target_name(
                dst,
                targets,
                *seat.add(SEAT_TARGET).cast::<u32>(),
                player.add(PLAYER_STATE_PLAYERNAME),
            );
        });
        let cards: Ptr = ffi::value_at(v, c_text(c"cards"));
        let healing: bool = ffi::value_is_member(v, c_text(c"heal_all_price"));
        let choose: bool = !(ffi::value_as_bool(ffi::value_at(v, c_text(c"shared"))))
            && (ffi::value_size(targets) > (1i32 as u32));
        let target_width: f32 = if healing && choose {
            (w - gap) * 0.5f32
        } else {
            w
        };
        if choose {
            {
                let tmp_14 = std::pin::pin!(Storage::<184>::new(Some(ffi::drop_button)));
                ffi::vector_push_back(
                    p.add(PANEL_BUTTONS),
                    tmp_14.create(|dst| {
                        {
                            zero_bytes(dst, 184);
                            ffi::init_basic_string(dst.add(BUTTON_ID), c_text(c"target"));
                            ffi::std_add_5(dst.add(BUTTON_TITLE), name, c_text(c"   v"));
                            ffi::init_basic_string(dst.add(BUTTON_DETAIL), c_text(c""));
                            ffi::init_basic_string(dst.add(BUTTON_BADGE), c_text(c""));
                            *dst.add(BUTTON_ACTION).cast::<i32>() = TARGET_MENU;
                            {
                                zero_bytes(dst.add(BUTTON_BOX), 16);
                                *dst.add(BUTTON_BOX).add(BOX_X).cast::<f32>() = x;
                                *dst.add(BUTTON_BOX).add(BOX_Y).cast::<f32>() = y;
                                *dst.add(BUTTON_BOX).add(BOX_W).cast::<f32>() = target_width;
                                *dst.add(BUTTON_BOX).add(BOX_H).cast::<f32>() = primary;
                            };
                            *dst.add(BUTTON_ACTIVE).cast::<bool>() = true;
                            *dst.add(BUTTON_IN_LIST).cast::<bool>() = false;
                            *dst.add(BUTTON_TARGET).cast::<u32>() = 4294967295u32;
                            *dst.add(BUTTON_RARITY).cast::<u32>() = 0i32 as u32;
                            *dst.add(BUTTON_ARMOR_MATERIAL).cast::<i32>() = 0i32;
                            *dst.add(BUTTON_COLUMN).cast::<u32>() = 0i32 as u32;
                            *dst.add(BUTTON_UNAFFORDABLE).cast::<bool>() = false;
                            *dst.add(BUTTON_TIER_OWNED).cast::<i32>() = 0i32;
                            *dst.add(BUTTON_TIER_TOTAL).cast::<i32>() = 0i32;
                        };
                    }),
                );
            }
        }
        if healing {
            let price: f64 = ffi::value_as_double(ffi::value_at(v, c_text(c"heal_all_price")));
            let offset: f32 = if choose {
                target_width + gap
            } else {
                0i32 as f32
            };
            {
                let tmp_15 = std::pin::pin!(Storage::<184>::new(Some(ffi::drop_button)));
                let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_17 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::vector_push_back(
                    p.add(PANEL_BUTTONS),
                    tmp_15.create(|dst| {
                        {
                            zero_bytes(dst, 184);
                            ffi::init_basic_string(dst.add(BUTTON_ID), c_text(c"heal_all"));
                            ffi::std_add(
                                dst.add(BUTTON_TITLE),
                                tmp_17.create(|dst| {
                                    ffi::std_add_2(
                                        dst,
                                        c_text(c"Heal All   "),
                                        tmp_16.create(|dst| {
                                            progression_ui_anonymous_namespace_number(
                                                dst,
                                                price,
                                                if price == f64::floor(price) {
                                                    0i32
                                                } else {
                                                    2i32
                                                },
                                            );
                                        }),
                                    );
                                }),
                                c_text(c" XP"),
                            );
                            ffi::init_basic_string(
                                dst.add(BUTTON_DETAIL),
                                c_text(c"Heal the most injured teammates first."),
                            );
                            ffi::init_basic_string(dst.add(BUTTON_BADGE), c_text(c""));
                            *dst.add(BUTTON_ACTION).cast::<i32>() = HEAL;
                            {
                                zero_bytes(dst.add(BUTTON_BOX), 16);
                                *dst.add(BUTTON_BOX).add(BOX_X).cast::<f32>() = x + offset;
                                *dst.add(BUTTON_BOX).add(BOX_Y).cast::<f32>() = y;
                                *dst.add(BUTTON_BOX).add(BOX_W).cast::<f32>() = w - offset;
                                *dst.add(BUTTON_BOX).add(BOX_H).cast::<f32>() = primary;
                            };
                            *dst.add(BUTTON_ACTIVE).cast::<bool>() = price > (0i32 as f64);
                            *dst.add(BUTTON_IN_LIST).cast::<bool>() = false;
                            *dst.add(BUTTON_TARGET).cast::<u32>() =
                                *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>();
                            *dst.add(BUTTON_RARITY).cast::<u32>() = 0i32 as u32;
                            *dst.add(BUTTON_ARMOR_MATERIAL).cast::<i32>() = 0i32;
                            *dst.add(BUTTON_COLUMN).cast::<u32>() = 0i32 as u32;
                            *dst.add(BUTTON_UNAFFORDABLE).cast::<bool>() = false;
                            *dst.add(BUTTON_TIER_OWNED).cast::<i32>() = 0i32;
                            *dst.add(BUTTON_TIER_TOTAL).cast::<i32>() = 0i32;
                        };
                    }),
                );
            }
        }
        if choose || healing {
            y = y + (primary + gap);
        }
        *p.add(PANEL_COLUMNS).cast::<bool>() = ((w >= (615_f32 * s))
            && (*area.add(BOX_H).cast::<f32>() >= 450_f32))
            && !(*seat.add(SEAT_DROPDOWN).cast::<bool>());
        if !(*p.add(PANEL_COLUMNS).cast::<bool>()) && !(*seat.add(SEAT_DROPDOWN).cast::<bool>()) {
            let tabs: i32 = (can_buy as i32).wrapping_add(1i32);
            let mut tw: f32 = (w - (gap * (tabs.wrapping_sub(1i32) as f32))) / (tabs as f32);
            let mut tx: f32 = x;
            let tab_storage = std::pin::pin!(Storage::<56>::new(None));
            let tab = tab_storage.create(|dst| {
                {
                    zero_bytes(dst, 56);
                    *dst.add(0).cast::<Ptr>() = p;
                    *dst.add(8).cast::<Ptr>() = seat;
                    *dst.add(16).cast::<Ptr>() = (&raw mut tx).cast::<u8>();
                    *dst.add(24).cast::<Ptr>() = (&raw mut y).cast::<u8>();
                    *dst.add(32).cast::<Ptr>() = (&raw mut tw).cast::<u8>();
                    *dst.add(40).cast::<Ptr>() = (&raw mut line).cast::<u8>();
                    *dst.add(48).cast::<Ptr>() = (&raw mut gap).cast::<u8>();
                };
            });
            if can_buy {
                progression_ui_anonymous_namespace_build_panel_tab(
                    tab,
                    PAGE_SHOP,
                    c_text(c"shop"),
                    c_text(c"Upgrades"),
                    SHOP,
                );
            }
            progression_ui_anonymous_namespace_build_panel_tab(
                tab,
                PAGE_LOADOUT,
                c_text(c"loadout"),
                c_text(c"Equipment"),
                LOADOUT,
            );
            y = y + (line + gap);
        } else {
            if *p.add(PANEL_COLUMNS).cast::<bool>() {
                y = y + (23_f32 * s);
            }
        }
        let lh: f32 = {
            crate::math::scalar::maximum::<f32>(
                1.0f32,
                (*p.add(PANEL_NOTE).add(BOX_Y).cast::<f32>() - gap) - y,
            )
        };
        let ew: f32 = {
            if *p.add(PANEL_COLUMNS).cast::<bool>() && can_buy {
                crate::math::scalar::minimum::<f32>(465_f32 * s, w * 0.46_f32)
            } else {
                w
            }
        };
        {
            let tmp_22 = std::pin::pin!(Storage::<16>::new(None));
            ffi::box_assign_2(
                p.add(PANEL_LIST)
                    .wrapping_add(((0i32 as u64) as usize).wrapping_mul(16)),
                tmp_22.create(|dst| {
                    {
                        zero_bytes(dst, 16);
                        *dst.add(BOX_X).cast::<f32>() = x;
                        *dst.add(BOX_Y).cast::<f32>() = y;
                        (if *p.add(PANEL_COLUMNS).cast::<bool>() && can_buy {
                            *dst.add(BOX_W).cast::<f32>() = (w - ew) - gap
                        } else {
                            *dst.add(BOX_W).cast::<f32>() = w
                        });
                        *dst.add(BOX_H).cast::<f32>() = lh;
                    };
                }),
            );
        }
        if *p.add(PANEL_COLUMNS).cast::<bool>() && can_buy {
            {
                let tmp_23 = std::pin::pin!(Storage::<16>::new(None));
                ffi::box_assign_2(
                    p.add(PANEL_LIST)
                        .wrapping_add(((1i32 as u64) as usize).wrapping_mul(16)),
                    tmp_23.create(|dst| {
                        {
                            zero_bytes(dst, 16);
                            *dst.add(BOX_X).cast::<f32>() = (x + w) - ew;
                            *dst.add(BOX_Y).cast::<f32>() = y;
                            *dst.add(BOX_W).cast::<f32>() = ew;
                            *dst.add(BOX_H).cast::<f32>() = lh;
                        };
                    }),
                );
            }
        }
        let mut rail: f32 = 11_f32 * s;
        let row_storage = std::pin::pin!(Storage::<32>::new(None));
        let row = row_storage.create(|dst| {
            {
                zero_bytes(dst, 32);
                *dst.add(0).cast::<Ptr>() = p;
                *dst.add(8).cast::<Ptr>() = (&raw mut rail).cast::<u8>();
                *dst.add(16).cast::<Ptr>() = (&raw mut line).cast::<u8>();
                *dst.add(24).cast::<Ptr>() = (&raw mut gap).cast::<u8>();
            };
        });
        if *seat.add(SEAT_DROPDOWN).cast::<bool>() {
            {
                let range3: Ptr = targets;
                let begin3_storage = std::pin::pin!(Storage::<16>::new(None));
                let begin3 = begin3_storage.create(|dst| {
                    ffi::value_begin(dst, range3);
                });
                let end3_storage = std::pin::pin!(Storage::<16>::new(None));
                let end3 = end3_storage.create(|dst| {
                    ffi::value_end(dst, range3);
                });
                while ffi::value_iterator_base_different(begin3, end3) {
                    {
                        let tgt: Ptr = ffi::value_const_iterator_star(begin3);
                        {
                            let id: u32 = ffi::value_as_u_int(ffi::value_at(tgt, c_text(c"id")));
                            {
                                let tmp_24 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_25 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_26 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_27 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_28 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                progression_ui_anonymous_namespace_build_panel_row(
                                    row,
                                    0i32 as u32,
                                    TARGET,
                                    tmp_25.create(|dst| {
                                        ffi::std_add_2(
                                            dst,
                                            c_text(c"target_"),
                                            tmp_24.create(|dst| {
                                                ffi::std_to_string_3(dst, id);
                                            }),
                                        );
                                    }),
                                    tmp_27.create(|dst| {
                                        ffi::std_add(
                                            dst,
                                            tmp_26.create(|dst| {
                                                ffi::value_as_string(
                                                    dst,
                                                    ffi::value_at(tgt, c_text(c"name")),
                                                );
                                            }),
                                            if ffi::value_as_bool(ffi::value_at(
                                                tgt,
                                                c_text(c"bot"),
                                            )) {
                                                c_text(c"  (bot)")
                                            } else {
                                                c_text(c"")
                                            },
                                        );
                                    }),
                                    true,
                                    id,
                                    tmp_28.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c""));
                                    }),
                                );
                            }
                        }
                    }
                    ffi::value_const_iterator_next(begin3);
                }
            }
            ffi::init_panel(output, p);
            return output;
        }
        if can_buy
            && (*p.add(PANEL_COLUMNS).cast::<bool>()
                || (*seat.add(SEAT_PAGE).cast::<i32>() == SHOP))
        {
            let list_storage = std::pin::pin!(Storage::<16>::new(None));
            let list = list_storage.create(|dst| {
                copy_bytes(
                    p.add(PANEL_LIST)
                        .wrapping_add(((0i32 as u64) as usize).wrapping_mul(16)),
                    dst,
                    16,
                );
            });
            let mut columns: i32 = {
                crate::math::scalar::maximum::<i32>(
                    1i32,
                    (((*list.add(BOX_W).cast::<f32>() - rail) + gap) / ((141_f32 * s) + gap))
                        as i32,
                )
            };
            *p.add(PANEL_COMPACT_CARDS).cast::<bool>() = *list.add(BOX_H).cast::<f32>()
                < ((25_f32 * s)
                    + (((*list.add(BOX_W).cast::<f32>() - rail)
                        - ((columns.wrapping_sub(1i32) as f32) * gap))
                        / (columns as f32)));
            if *p.add(PANEL_COMPACT_CARDS).cast::<bool>() {
                {
                    columns = crate::math::scalar::maximum::<i32>(
                        1i32,
                        (((*list.add(BOX_W).cast::<f32>() - rail) + gap) / ((220_f32 * s) + gap))
                            as i32,
                    );
                }
            }
            let size: f32 = ((*list.add(BOX_W).cast::<f32>() - rail)
                - ((columns.wrapping_sub(1i32) as f32) * gap))
                / (columns as f32);
            let height: f32 = {
                if *p.add(PANEL_COMPACT_CARDS).cast::<bool>() {
                    crate::math::scalar::maximum::<f32>(
                        42_f32 * s,
                        crate::math::scalar::minimum::<f32>(
                            68_f32 * s,
                            *list.add(BOX_H).cast::<f32>() - (25_f32 * s),
                        ),
                    )
                } else {
                    size
                }
            };
            static ONCE_TITLES: OnceValue<56> = OnceValue::new(None);
            let titles = ONCE_TITLES.get(|dst| {
                {
                    zero_bytes(dst, 56);
                    *dst.add(0).cast::<Ptr>() = c_text(c"Stats");
                    *dst.add(8).cast::<Ptr>() = c_text(c"Limb guards");
                    *dst.add(16).cast::<Ptr>() = c_text(c"Head armor");
                    *dst.add(24).cast::<Ptr>() = c_text(c"Torso armor");
                    *dst.add(32).cast::<Ptr>() = c_text(c"One-handed weapons");
                    *dst.add(40).cast::<Ptr>() = c_text(c"Two-handed weapons");
                    *dst.add(48).cast::<Ptr>() = c_text(c"Characters");
                };
            });
            let groups_storage = std::pin::pin!(Storage::<168>::new(Some(ffi::drop_array)));
            let groups = groups_storage.create(|dst| {
                ffi::init_array(dst);
            });
            {
                let range3_2: Ptr = cards;
                let begin3_2_storage = std::pin::pin!(Storage::<16>::new(None));
                let begin3_2 = begin3_2_storage.create(|dst| {
                    ffi::value_begin(dst, range3_2);
                });
                let end3_2_storage = std::pin::pin!(Storage::<16>::new(None));
                let end3_2 = end3_2_storage.create(|dst| {
                    ffi::value_end(dst, range3_2);
                });
                while ffi::value_iterator_base_different(begin3_2, end3_2) {
                    'body_2: {
                        let card: Ptr = ffi::value_const_iterator_star(begin3_2);
                        {
                            let id_2_storage =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let id_2 = id_2_storage.create(|dst| {
                                ffi::value_as_string(dst, ffi::value_at(card, c_text(c"id")));
                            });
                            if ffi::std_equal(id_2, c_text(c"restore_health")) {
                                break 'body_2;
                            }
                            let mut group: u64 = 0i32 as u64;
                            if ffi::value_as_int(ffi::value_at(card, c_text(c"armor_material")))
                                != 0i32
                            {
                                if ffi::std_equal(id_2, c_text(c"armor_0"))
                                    || ffi::std_equal(id_2, c_text(c"armor_1"))
                                {
                                    group = 3i32 as u64;
                                } else {
                                    group = (if ffi::std_equal(id_2, c_text(c"armor_2")) {
                                        2i32
                                    } else {
                                        1i32
                                    }) as u64;
                                }
                            } else {
                                {
                                    let weapon: Ptr = ffi::weapon_categories_find(id_2);
                                    if !weapon.is_null() {
                                        group = if *weapon.add(CATEGORY_GRIP_HANDS).cast::<i32>()
                                            == 2
                                        {
                                            5
                                        } else {
                                            4
                                        };
                                    } else {
                                        if (crate::text::bytes(id_2).starts_with(b"race_")
                                            || ffi::std_equal(id_2, c_text(c"recruit")))
                                            || ffi::std_equal(id_2, c_text(c"ai"))
                                        {
                                            group = 6i32 as u64;
                                        }
                                    }
                                }
                            }
                            {
                                let tmp_36 = std::pin::pin!(Storage::<8>::new(None));
                                ffi::vector_push_back_2(
                                    groups.wrapping_add((group as usize).wrapping_mul(24)),
                                    tmp_36.put(card),
                                );
                            }
                        }
                    }
                    ffi::value_const_iterator_next(begin3_2);
                }
            }
            {
                let mut group_2: u64 = 0i32 as u64;
                while group_2 < ffi::array_size(groups) {
                    'body_3: {
                        if view::elements::<8>(
                            groups.wrapping_add((group_2 as usize).wrapping_mul(24)),
                        )
                        .is_empty()
                        {
                            break 'body_3;
                        }
                        if matches!(group_2, 4 | 5) {
                            let group = view::elements::<8>(groups.add(group_2 as usize * 24));
                            let cards = std::slice::from_raw_parts_mut(
                                group.first.cast::<Ptr>(),
                                group.len() as usize,
                            );
                            cards.sort_by_key(|card| {
                                (*card.cast::<crate::json::jsoncpp::Value>()).field_int(b"cost")
                            });
                        }
                        {
                            let tmp_37 = std::pin::pin!(Storage::<16>::new(None));
                            ffi::vector_push_back_3(
                                p.add(PANEL_SECTIONS),
                                tmp_37.create(|dst| {
                                    {
                                        zero_bytes(dst, 16);
                                        *dst.add(HEADING_TITLE).cast::<Ptr>() =
                                            *(array_element::<8>(titles, group_2 as isize))
                                                .cast::<Ptr>();
                                        *dst.add(HEADING_Y).cast::<f32>() =
                                            *list.add(BOX_Y).cast::<f32>()
                                                + *(p.add(PANEL_TOTAL).wrapping_add(
                                                    ((0i32 as u64) as usize).wrapping_mul(4),
                                                ))
                                                .cast::<f32>();
                                    };
                                }),
                            );
                        }
                        {
                            let place = p
                                .add(PANEL_TOTAL)
                                .wrapping_add(((0i32 as u64) as usize).wrapping_mul(4));
                            *place.cast::<f32>() = *place.cast::<f32>() + (25_f32 * s);
                        };
                        let first_row: f32 = *list.add(BOX_Y).cast::<f32>()
                            + *(p
                                .add(PANEL_TOTAL)
                                .wrapping_add(((0i32 as u64) as usize).wrapping_mul(4)))
                            .cast::<f32>();
                        let mut index: i32 = 0i32;
                        {
                            let range4: Ptr =
                                groups.wrapping_add((group_2 as usize).wrapping_mul(24));
                            let begin4_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin4 = begin4_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<8>(range4).first);
                            });
                            let end4_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end4 = end4_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<8>(range4).last);
                            });
                            while view::cursor(begin4) != view::cursor(end4) {
                                {
                                    let entry: Ptr = *view::cursor(begin4).cast::<Ptr>();
                                    {
                                        let card_2: Ptr = entry;
                                        let col: i32 = index.wrapping_rem(columns);
                                        let r: i32 = index.wrapping_div(columns);
                                        {
                                            let tmp_38 = std::pin::pin!(Storage::<184>::new(Some(
                                                ffi::drop_button
                                            )));
                                            let tmp_39 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            ffi::vector_push_back(
                                                p.add(PANEL_BUTTONS),
                                                tmp_38.create(|dst| {
                                                    {
                                                        zero_bytes(dst, 184);
                                                        ffi::value_as_string(
                                                            dst.add(BUTTON_ID),
                                                            ffi::value_at(card_2, c_text(c"id")),
                                                        );
                                                        ffi::value_as_string(
                                                            dst.add(BUTTON_TITLE),
                                                            ffi::value_at(card_2, c_text(c"label")),
                                                        );
                                                        ffi::value_as_string(
                                                            dst.add(BUTTON_DETAIL),
                                                            ffi::value_at(
                                                                card_2,
                                                                c_text(c"description"),
                                                            ),
                                                        );
                                                        ffi::std_add(
                                                            dst.add(BUTTON_BADGE),
                                                            tmp_39.create(|dst| {
                                                                ffi::std_to_string_2(
                                                                    dst,
                                                                    ffi::value_as_int(
                                                                        ffi::value_at(
                                                                            card_2,
                                                                            c_text(c"cost"),
                                                                        ),
                                                                    ),
                                                                );
                                                            }),
                                                            c_text(c" XP"),
                                                        );
                                                        *dst.add(BUTTON_ACTION).cast::<i32>() = BUY;
                                                        {
                                                            zero_bytes(dst.add(BUTTON_BOX), 16);
                                                            *dst.add(BUTTON_BOX)
                                                                .add(BOX_X)
                                                                .cast::<f32>() =
                                                                *list.add(BOX_X).cast::<f32>()
                                                                    + ((col as f32) * (size + gap));
                                                            *dst.add(BUTTON_BOX)
                                                                .add(BOX_Y)
                                                                .cast::<f32>() = first_row
                                                                + ((r as f32) * (height + gap));
                                                            *dst.add(BUTTON_BOX)
                                                                .add(BOX_W)
                                                                .cast::<f32>() = size;
                                                            *dst.add(BUTTON_BOX)
                                                                .add(BOX_H)
                                                                .cast::<f32>() = height;
                                                        };
                                                        *dst.add(BUTTON_ACTIVE).cast::<bool>() =
                                                            ffi::value_as_bool(ffi::value_at(
                                                                card_2,
                                                                c_text(c"available"),
                                                            ));
                                                        *dst.add(BUTTON_IN_LIST).cast::<bool>() =
                                                            true;
                                                        *dst.add(BUTTON_TARGET).cast::<u32>() =
                                                            4294967295u32;
                                                        *dst.add(BUTTON_RARITY).cast::<u32>() =
                                                            crate::math::scalar::maximum::<i32>(
                                                                0i32,
                                                                crate::math::scalar::minimum::<i32>(
                                                                    4i32,
                                                                    ffi::value_as_int(
                                                                        ffi::value_at(
                                                                            card_2,
                                                                            c_text(c"rarity"),
                                                                        ),
                                                                    ),
                                                                ),
                                                            )
                                                                as u32;
                                                        *dst.add(BUTTON_ARMOR_MATERIAL)
                                                            .cast::<i32>() =
                                                            ffi::value_as_int(ffi::value_at(
                                                                card_2,
                                                                c_text(c"armor_material"),
                                                            ));
                                                        *dst.add(BUTTON_COLUMN).cast::<u32>() =
                                                            0i32 as u32;
                                                        *dst.add(BUTTON_UNAFFORDABLE)
                                                            .cast::<bool>() = false;
                                                        *dst.add(BUTTON_TIER_OWNED).cast::<i32>() =
                                                            0i32;
                                                        *dst.add(BUTTON_TIER_TOTAL).cast::<i32>() =
                                                            0i32;
                                                    };
                                                }),
                                            );
                                        }
                                        let button: Ptr =
                                            view::elements::<184>(p.add(PANEL_BUTTONS)).back();
                                        *button.add(BUTTON_TIER_OWNED).cast::<i32>() =
                                            ffi::value_as_int(ffi::value_at(
                                                card_2,
                                                c_text(c"tier_owned"),
                                            ));
                                        *button.add(BUTTON_TIER_TOTAL).cast::<i32>() =
                                            ffi::value_as_int(ffi::value_at(
                                                card_2,
                                                c_text(c"tier_total"),
                                            ));
                                        if *button.add(BUTTON_TIER_TOTAL).cast::<i32>() > 1i32 {
                                            {
                                                let tmp_43 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                let tmp_44 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                let tmp_45 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                let tmp_46 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                let tmp_47 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                let tmp_48 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                ffi::basic_string_add_assign(
                                                    button.add(BUTTON_DETAIL),
                                                     tmp_48.create(|dst|{
                                                        ffi::std_add(
                                                            dst,
                                                             tmp_47.create(|dst|{
                                                                ffi::std_add_3(
                                                                    dst,
                                                                     tmp_45.create(|dst|{
                                                                        ffi::std_add(
                                                                            dst,
                                                                             tmp_44.create(|dst|{
                                                                                ffi::std_add_2(
                                                                                    dst,
                                                                                     c_text(c"  "),
                                                                                     tmp_43.create(|dst|{
                                                                                        ffi::std_to_string_2(dst, *button.add(BUTTON_TIER_OWNED).cast::<i32>());
                                                                                    })
                                                                                );
                                                                            }),
                                                                             c_text(c"/")
                                                                        );
                                                                    }),
                                                                     tmp_46.create(|dst|{
                                                                        ffi::std_to_string_2(dst, *button.add(BUTTON_TIER_TOTAL).cast::<i32>());
                                                                    })
                                                                );
                                                            }),
                                                             c_text(c" have this upgrade.")
                                                        );
                                                    })
                                                );
                                            }
                                        }
                                        if ffi::value_is_member(card_2, c_text(c"shop_target")) {
                                            *((view::elements::<184>(p.add(PANEL_BUTTONS))
                                                .back())
                                            .add(BUTTON_TARGET))
                                            .cast::<u32>() = ffi::value_as_u_int(ffi::value_at(
                                                card_2,
                                                c_text(c"shop_target"),
                                            ));
                                            {
                                                let tmp_49 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                let tmp_50 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                ffi::basic_string_add_assign(
                                                    (view::elements::<184>(p.add(PANEL_BUTTONS))
                                                        .back())
                                                    .add(BUTTON_ID),
                                                    tmp_50.create(|dst| {
                                                        ffi::std_add_2(
                                                            dst,
                                                            c_text(c"@"),
                                                            tmp_49.create(|dst| {
                                                                ffi::std_to_string_3(
                                                                    dst,
                                                                    *((view::elements::<184>(
                                                                        p.add(PANEL_BUTTONS),
                                                                    )
                                                                    .back())
                                                                    .add(BUTTON_TARGET))
                                                                    .cast::<u32>(),
                                                                );
                                                            }),
                                                        );
                                                    }),
                                                );
                                            }
                                        }
                                        index = index.wrapping_add(1i32);
                                    }
                                }
                                view::advance_cursor(begin4, 8);
                            }
                        }
                        {
                            let place = p
                                .add(PANEL_TOTAL)
                                .wrapping_add(((0i32 as u64) as usize).wrapping_mul(4));
                            *place.cast::<f32>() = *place.cast::<f32>()
                                + (((index
                                    .wrapping_add(columns)
                                    .wrapping_sub(1i32)
                                    .wrapping_div(columns)
                                    as f32)
                                    * (height + gap))
                                    + gap);
                        };
                    }
                    group_2 = group_2.wrapping_add(1u64);
                }
            }
            if view::elements::<16>(p.add(PANEL_SECTIONS)).is_empty() {
                let profile_unlocks: bool = ffi::value_is_member(v, c_text(c"map_unlock_count"));
                if profile_unlocks
                    && (ffi::value_as_u_int(ffi::value_at(v, c_text(c"map_unlock_count")))
                        == (0i32 as u32))
                {
                    ffi::basic_string_assign(
                        p.add(PANEL_EMPTY_UPGRADES),
                        c_text(c"No upgrades unlocked for this map."),
                    );
                } else {
                    ffi::basic_string_assign(
                        p.add(PANEL_EMPTY_UPGRADES),
                        if healing {
                            c_text(c"Healing is available in Equipment.")
                        } else {
                            c_text(c"No upgrades available for this character on this map.")
                        },
                    );
                    if choose {
                        ffi::basic_string_add_assign_2(
                            p.add(PANEL_EMPTY_UPGRADES),
                            c_text(c" Select another character to check their upgrades."),
                        );
                    }
                }
                if profile_unlocks {
                    ffi::basic_string_add_assign_2(
                        p.add(PANEL_EMPTY_UPGRADES),
                         c_text(
                            c"\x0a\x0aEarn 1 token for 10 campaign clears, 10 Arena match wins, or 10 Survival batteries. Spend it on Roll upgrade in Settings > Profiles or your lobby entry. Everyone shares new unlocks on the next map."
                        )
                    );
                }
                let mut width: f32 = {
                    crate::math::scalar::maximum::<f32>(
                        1.0f32,
                        (*list.add(BOX_W).cast::<f32>() - rail) - (2_f32 * gap),
                    )
                };
                let measure_storage = std::pin::pin!(Storage::<16>::new(None));
                let measure = measure_storage.create(|dst| {
                    {
                        zero_bytes(dst, 16);
                        *dst.add(0).cast::<Ptr>() = (&raw mut width).cast::<u8>();
                        *dst.add(8).cast::<Ptr>() = p;
                    };
                });
                *p.add(PANEL_EMPTY_FONT_SIZE).cast::<f32>() = 17_f32 * s;
                let mut text_height: f32 = progression_ui_anonymous_namespace_build_panel_measure(
                    measure,
                    *p.add(PANEL_EMPTY_FONT_SIZE).cast::<f32>(),
                );
                if (text_height + (2_f32 * gap)) > *list.add(BOX_H).cast::<f32>() {
                    *p.add(PANEL_EMPTY_FONT_SIZE).cast::<f32>() = 15_f32 * s;
                    text_height = progression_ui_anonymous_namespace_build_panel_measure(
                        measure,
                        *p.add(PANEL_EMPTY_FONT_SIZE).cast::<f32>(),
                    );
                }
                {
                    let tmp_53 = std::pin::pin!(Storage::<16>::new(None));
                    ffi::box_assign_2(
                        p.add(PANEL_EMPTY_TEXT),
                        tmp_53.create(|dst| {
                            {
                                zero_bytes(dst, 16);
                                *dst.add(BOX_X).cast::<f32>() =
                                    *list.add(BOX_X).cast::<f32>() + gap;
                                *dst.add(BOX_Y).cast::<f32>() =
                                    *list.add(BOX_Y).cast::<f32>() + gap;
                                *dst.add(BOX_W).cast::<f32>() = width;
                                *dst.add(BOX_H).cast::<f32>() = text_height;
                            };
                        }),
                    );
                }
                *(p.add(PANEL_TOTAL)
                    .wrapping_add(((0i32 as u64) as usize).wrapping_mul(4)))
                .cast::<f32>() = text_height + (2_f32 * gap);
            }
        }
        let c: u32 = (if *p.add(PANEL_COLUMNS).cast::<bool>() && can_buy {
            1i32
        } else {
            0i32
        }) as u32;
        if *p.add(PANEL_COLUMNS).cast::<bool>() || (*seat.add(SEAT_PAGE).cast::<i32>() == LOADOUT) {
            if ffi::value_as_bool(ffi::value_at(v, c_text(c"can_sell_floor"))) {
                let price_2: f64 =
                    ffi::value_as_double(ffi::value_at(v, c_text(c"floor_sale_price")));
                {
                    let tmp_54 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_55 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_56 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_57 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_58 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_59 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    progression_ui_anonymous_namespace_build_panel_row(
                        row,
                         c,
                         SELL_FLOOR,
                         tmp_54.create(|dst|{ffi::init_basic_string(dst, c_text(c"sell_floor"));}),
                         tmp_58.create(|dst|{
                            ffi::std_add(
                                dst,
                                 tmp_57.create(|dst|{
                                    ffi::std_add(
                                        dst,
                                         tmp_56.create(|dst|{
                                            ffi::std_add_2(
                                                dst,
                                                 c_text(c"Sell floor trash   "),
                                                 tmp_55.create(|dst|{
                                                    progression_ui_anonymous_namespace_number(
                                                        dst,
                                                         price_2,
                                                         if price_2 == f64::floor(price_2) {0i32} else {1i32}
                                                    );
                                                })
                                            );
                                        }),
                                         c_text(c" XP")
                                    );
                                }),
                                 if keyboard_owner {c_text(c"   [F]")} else {c_text(c"   [Square / X]")}
                            );
                        }),
                         ffi::value_as_int(ffi::value_at(v, c_text(c"floor_sale_count"))) > 0i32,
                         4294967295u32,
                         tmp_59.create(|dst|{
                            ffi::init_basic_string(
                                dst,
                                 c_text(c"Sell loose weapons across the map for 10% of their base price.")
                            );
                        })
                    );
                }
            }
            {
                let range3_3: Ptr = ffi::value_at(v, c_text(c"equipment"));
                let begin3_3_storage = std::pin::pin!(Storage::<16>::new(None));
                let begin3_3 = begin3_3_storage.create(|dst| {
                    ffi::value_begin(dst, range3_3);
                });
                let end3_3_storage = std::pin::pin!(Storage::<16>::new(None));
                let end3_3 = end3_3_storage.create(|dst| {
                    ffi::value_end(dst, range3_3);
                });
                while ffi::value_iterator_base_different(begin3_3, end3_3) {
                    {
                        let member: Ptr = ffi::value_const_iterator_star(begin3_3);
                        {
                            let id_3: u32 =
                                ffi::value_as_u_int(ffi::value_at(member, c_text(c"equip_target")));
                            let edit: bool = can_buy
                                && ffi::value_as_bool(ffi::value_at(member, c_text(c"can_equip")));
                            {
                                let place = p
                                    .add(PANEL_TOTAL)
                                    .wrapping_add(((c as u64) as usize).wrapping_mul(4));
                                *place.cast::<f32>() = *place.cast::<f32>() + gap;
                            };
                            {
                                let tmp_60 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_61 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_62 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_63 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                progression_ui_anonymous_namespace_build_panel_row(
                                    row,
                                    c,
                                    TARGET,
                                    tmp_61.create(|dst| {
                                        ffi::std_add_2(
                                            dst,
                                            c_text(c"heading_"),
                                            tmp_60.create(|dst| {
                                                ffi::std_to_string_3(dst, id_3);
                                            }),
                                        );
                                    }),
                                    tmp_62.create(|dst| {
                                        ffi::value_as_string(
                                            dst,
                                            ffi::value_at(member, c_text(c"name")),
                                        );
                                    }),
                                    false,
                                    4294967295u32,
                                    tmp_63.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c""));
                                    }),
                                );
                            }
                            if ffi::value_is_member(member, c_text(c"heal_quote")) {
                                let width_2: f32 =
                                    *(((view::elements::<184>(p.add(PANEL_BUTTONS)).back())
                                        .add(BUTTON_BOX))
                                    .add(BOX_W))
                                    .cast::<f32>();
                                let name_width: f32 = width_2 * 0.5f32;
                                *(((view::elements::<184>(p.add(PANEL_BUTTONS)).back())
                                    .add(BUTTON_BOX))
                                .add(BOX_W))
                                .cast::<f32>() = name_width;
                                {
                                    let place = p
                                        .add(PANEL_TOTAL)
                                        .wrapping_add(((c as u64) as usize).wrapping_mul(4));
                                    *place.cast::<f32>() = *place.cast::<f32>() - (line + gap);
                                };
                                let quote: i32 =
                                    ffi::value_as_int(ffi::value_at(member, c_text(c"heal_quote")));
                                {
                                    let tmp_64 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_65 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_66 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_67 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_68 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_69 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_70 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_71 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    progression_ui_anonymous_namespace_build_panel_row(
                                        row,
                                        c,
                                        HEAL,
                                        tmp_64.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c"heal_member"));
                                        }),
                                        tmp_70.create(|dst| {
                                            ffi::std_add(
                                                dst,
                                                tmp_69.create(|dst| {
                                                    ffi::std_add_3(
                                                        dst,
                                                        tmp_67.create(|dst| {
                                                            ffi::std_add(
                                                                dst,
                                                                tmp_66.create(|dst| {
                                                                    ffi::std_add_2(
                                                                        dst,
                                                                        c_text(c"Heal   "),
                                                                        tmp_65.create(|dst| {
                                                                            ffi::std_to_string_2(
                                                                                dst, quote,
                                                                            );
                                                                        }),
                                                                    );
                                                                }),
                                                                c_text(c" / "),
                                                            );
                                                        }),
                                                        tmp_68.create(|dst| {
                                                            ffi::std_to_string_2(
                                                                dst,
                                                                ffi::value_as_int(ffi::value_at(
                                                                    member,
                                                                    c_text(c"heal_max"),
                                                                )),
                                                            );
                                                        }),
                                                    );
                                                }),
                                                c_text(c" XP"),
                                            );
                                        }),
                                        (can_buy && (quote > 0i32))
                                            && (ffi::value_as_double(ffi::value_at(
                                                member,
                                                c_text(c"heal_funds"),
                                            )) > (0i32 as f64)),
                                        id_3,
                                        tmp_71.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c""));
                                        }),
                                    );
                                }
                                {
                                    let place = ((view::elements::<184>(p.add(PANEL_BUTTONS))
                                        .back())
                                    .add(BUTTON_BOX))
                                    .add(BOX_X);
                                    *place.cast::<f32>() =
                                        *place.cast::<f32>() + (name_width + gap);
                                };
                                *(((view::elements::<184>(p.add(PANEL_BUTTONS)).back())
                                    .add(BUTTON_BOX))
                                .add(BOX_W))
                                .cast::<f32>() = (width_2 - name_width) - gap;
                            }
                            let first: u64 = view::elements::<184>(p.add(PANEL_BUTTONS)).len();
                            {
                                let mut slot_2: u32 = 0i32 as u32;
                                while slot_2
                                    < ffi::value_size(ffi::value_at(member, c_text(c"inventory")))
                                {
                                    {
                                        let item: Ptr = ffi::value_at_2(
                                            ffi::value_at(member, c_text(c"inventory")),
                                            slot_2,
                                        );
                                        let socket_storage = std::pin::pin!(Storage::<32>::new(
                                            Some(ffi::drop_basic_string)
                                        ));
                                        let socket = socket_storage.create(|dst| {
                                            ffi::std_to_string_3(dst, slot_2);
                                        });
                                        let button_2_storage = std::pin::pin!(Storage::<32>::new(
                                            Some(ffi::drop_basic_string)
                                        ));
                                        let button_2 = button_2_storage.create(|dst| {
                                            ffi::std_add_4(dst, c_text(c"socket_"), socket);
                                        });
                                        let assigned: Ptr = {
                                            let tmp_72 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            ffi::weapon_categories_find(tmp_72.create(|dst| {
                                                ffi::value_as_string(
                                                    dst,
                                                    ffi::value_at(item, c_text(c"assigned")),
                                                );
                                            }))
                                        };
                                        {
                                            let tmp_73 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            let tmp_74 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            let tmp_75 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            let tmp_76 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            let tmp_77 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            let tmp_78 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            let tmp_79 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            let tmp_80 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            progression_ui_anonymous_namespace_build_panel_row(
                                                row,
                                                 c,
                                                 SOCKET_MENU,
                                                 tmp_73.create(|dst|{ffi::init_basic_string_3(dst, button_2);}),
                                                 tmp_79.create(|dst|{
                                                    ffi::std_add(
                                                        dst,
                                                         tmp_78.create(|dst|{
                                                            ffi::std_add_6(
                                                                dst,
                                                                 tmp_75.create(|dst|{
                                                                    ffi::std_add(
                                                                        dst,
                                                                         tmp_74.create(|dst|{
                                                                            ffi::value_as_string(dst, ffi::value_at(item, c_text(c"slot")));
                                                                        }),
                                                                         c_text(c"  /  ")
                                                                    );
                                                                }),
                                                                 if !assigned.is_null() {
                                                                    tmp_76.create(|dst|{
                                                                        ffi::init_basic_string_3(dst, assigned.add(CATEGORY_LABEL));
                                                                    })
                                                                } else {
                                                                    tmp_77.create(|dst|{ffi::init_basic_string(dst, c_text(c"None"));})
                                                                }
                                                            );
                                                        }),
                                                         c_text(c"  v")
                                                    );
                                                }),
                                                 edit,
                                                 id_3,
                                                 tmp_80.create(|dst|{
                                                    ffi::init_basic_string(
                                                        dst,
                                                         c_text(c"Select an owned weapon. Right-click to clear this assignment.")
                                                    );
                                                })
                                            );
                                        }
                                        let width_3: f32 =
                                            *(((view::elements::<184>(p.add(PANEL_BUTTONS))
                                                .back())
                                            .add(BUTTON_BOX))
                                            .add(BOX_W))
                                            .cast::<f32>();
                                        let split: f32 = width_3 * 0.52_f32;
                                        *(((view::elements::<184>(p.add(PANEL_BUTTONS)).back())
                                            .add(BUTTON_BOX))
                                        .add(BOX_W))
                                        .cast::<f32>() = split;
                                        {
                                            let place = p.add(PANEL_TOTAL).wrapping_add(
                                                ((c as u64) as usize).wrapping_mul(4),
                                            );
                                            *place.cast::<f32>() =
                                                *place.cast::<f32>() - (line + gap);
                                        };
                                        let title_storage = std::pin::pin!(Storage::<32>::new(
                                            Some(ffi::drop_basic_string)
                                        ));
                                        let title = {
                                            let tmp_81 = std::pin::pin!(Storage::<24>::new(Some(
                                                ffi::drop_value
                                            )));
                                            let tmp_82 = std::pin::pin!(Storage::<24>::new(Some(
                                                ffi::drop_value
                                            )));
                                            title_storage.create(|dst| {
                                                ffi::value_as_string(
                                                    dst,
                                                    tmp_82.create(|dst| {
                                                        ffi::value_get(
                                                            dst,
                                                            item,
                                                            c_text(c"label"),
                                                            tmp_81.create(|dst| {
                                                                ffi::init_value(
                                                                    dst,
                                                                    c_text(c"Empty"),
                                                                );
                                                            }),
                                                        );
                                                    }),
                                                );
                                            })
                                        };
                                        if ffi::value_is_member(item, c_text(c"price")) {
                                            let price_3: f64 = ffi::value_as_double(ffi::value_at(
                                                item,
                                                c_text(c"price"),
                                            ));
                                            {
                                                let tmp_83 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                let tmp_84 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                let tmp_85 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                ffi::basic_string_add_assign(
                                                    title,
                                                     tmp_85.create(|dst|{
                                                        ffi::std_add(
                                                            dst,
                                                             tmp_84.create(|dst|{
                                                                ffi::std_add_2(
                                                                    dst,
                                                                     c_text(c"   "),
                                                                     tmp_83.create(|dst|{
                                                                        progression_ui_anonymous_namespace_number(
                                                                            dst,
                                                                             price_3,
                                                                             if price_3 == f64::floor(price_3) {0i32} else {1i32}
                                                                        );
                                                                    })
                                                                );
                                                            }),
                                                             c_text(c" XP")
                                                        );
                                                    })
                                                );
                                            }
                                        }
                                        {
                                            let row_data =
                                                &*item.cast::<crate::json::jsoncpp::Value>();
                                            let physical = row_data
                                                .field(b"support_item")
                                                .int()
                                                .unwrap_or_else(|| row_data.field_int(b"item"));
                                            let droppable = edit && physical != -1;
                                            let tmp_86 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            let tmp_87 = std::pin::pin!(Storage::<24>::new(Some(
                                                ffi::drop_value
                                            )));
                                            let tmp_88 = std::pin::pin!(Storage::<24>::new(Some(
                                                ffi::drop_value
                                            )));
                                            let tmp_89 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            let tmp_90 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            let tmp_91 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            progression_ui_anonymous_namespace_build_panel_row(
                                                row,
                                                 c,
                                                 SELL,
                                                 tmp_89.create(|dst|{
                                                    ffi::value_as_string(
                                                        dst,
                                                         tmp_88.create(|dst|{
                                                            ffi::value_get(
                                                                dst,
                                                                 item,
                                                                 c_text(c"sell_key"),
                                                                 tmp_87.create(|dst|{
                                                                    ffi::init_value_2(
                                                                        dst,
                                                                         tmp_86.create(|dst|{ffi::std_add_4(dst, c_text(c"carried_"), socket);})
                                                                    );
                                                                })
                                                            );
                                                        })
                                                    );
                                                }),
                                                 tmp_90.create(|dst|{ffi::init_basic_string_3(dst, title);}),
                                                 edit && ffi::value_is_member(item, c_text(c"sell_key")),
                                                 id_3,
                                                 tmp_91.create(|dst|{
                                                    ffi::init_basic_string(
                                                        dst,
                                                         if ffi::value_is_member(item, c_text(c"price")) {
                                                            c_text(c"Sell this carried weapon for 25% of its base price. Right-click to drop it.")
                                                        } else if droppable { c_text(c"Right-click to drop this weapon without changing its assignment.") } else {c_text(c"")}
                                                    );
                                                })
                                            );
                                            if droppable {
                                                let badge =
                                                    view::elements::<184>(p.add(PANEL_BUTTONS))
                                                        .back()
                                                        .add(BUTTON_BADGE);
                                                let key = format!("{slot_2}:{physical}");
                                                crate::text::assign_n(
                                                    badge,
                                                    key.as_ptr().cast_mut(),
                                                    key.len() as u64,
                                                );
                                            }
                                        }
                                        {
                                            let place =
                                                ((view::elements::<184>(p.add(PANEL_BUTTONS))
                                                    .back())
                                                .add(BUTTON_BOX))
                                                .add(BOX_X);
                                            *place.cast::<f32>() =
                                                *place.cast::<f32>() + (split + gap);
                                        };
                                        *(((view::elements::<184>(p.add(PANEL_BUTTONS)).back())
                                            .add(BUTTON_BOX))
                                        .add(BOX_W))
                                        .cast::<f32>() = (width_3 - split) - gap;
                                        if {
                                            let tmp_92 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            let tmp_93 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            let tmp_94 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            ffi::std_equal_3(
                                                seat.add(SEAT_SOCKET_MENU),
                                                tmp_94.create(|dst| {
                                                    ffi::std_add_3(
                                                        dst,
                                                        tmp_92.create(|dst| {
                                                            ffi::std_add_5(
                                                                dst,
                                                                button_2,
                                                                c_text(c"@"),
                                                            );
                                                        }),
                                                        tmp_93.create(|dst| {
                                                            ffi::std_to_string_3(dst, id_3);
                                                        }),
                                                    );
                                                }),
                                            )
                                        } {
                                            {
                                                let tmp_95 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                let tmp_96 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                let tmp_97 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                let tmp_98 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                progression_ui_anonymous_namespace_build_panel_row(
                                                    row,
                                                    c,
                                                    EQUIP,
                                                    tmp_96.create(|dst| {
                                                        ffi::std_add(
                                                            dst,
                                                            tmp_95.create(|dst| {
                                                                ffi::std_add_4(
                                                                    dst,
                                                                    c_text(c"equip_"),
                                                                    socket,
                                                                );
                                                            }),
                                                            c_text(c":none"),
                                                        );
                                                    }),
                                                    tmp_97.create(|dst| {
                                                        ffi::init_basic_string(
                                                            dst,
                                                            c_text(c"None"),
                                                        );
                                                    }),
                                                    edit,
                                                    id_3,
                                                    tmp_98.create(|dst| {
                                                        ffi::init_basic_string(dst, c_text(c""));
                                                    }),
                                                );
                                            }
                                            {
                                                let range6: Ptr =
                                                    ffi::value_at(item, c_text(c"choices"));
                                                let begin6_storage =
                                                    std::pin::pin!(Storage::<16>::new(None));
                                                let begin6 = begin6_storage.create(|dst| {
                                                    ffi::value_begin(dst, range6);
                                                });
                                                let end6_storage =
                                                    std::pin::pin!(Storage::<16>::new(None));
                                                let end6 = end6_storage.create(|dst| {
                                                    ffi::value_end(dst, range6);
                                                });
                                                while ffi::value_iterator_base_different(
                                                    begin6, end6,
                                                ) {
                                                    {
                                                        let choice: Ptr =
                                                            ffi::value_const_iterator_star(begin6);
                                                        {
                                                            let category: Ptr = {
                                                                let tmp_99 = std::pin::pin!(
                                                                    Storage::<32>::new(Some(
                                                                        ffi::drop_basic_string
                                                                    ),)
                                                                );
                                                                ffi::weapon_categories_find(
                                                                    tmp_99.create(|dst| {
                                                                        ffi::value_as_string(
                                                                            dst, choice,
                                                                        );
                                                                    }),
                                                                )
                                                            };
                                                            if !category.is_null() {
                                                                {
                                                                    let tmp_100 = std::pin::pin!(
                                                                        Storage::<32>::new(Some(
                                                                            ffi::drop_basic_string,
                                                                        ))
                                                                    );
                                                                    let tmp_101 = std::pin::pin!(
                                                                        Storage::<32>::new(Some(
                                                                            ffi::drop_basic_string,
                                                                        ))
                                                                    );
                                                                    let tmp_102 = std::pin::pin!(
                                                                        Storage::<32>::new(Some(
                                                                            ffi::drop_basic_string,
                                                                        ))
                                                                    );
                                                                    let tmp_103 = std::pin::pin!(
                                                                        Storage::<32>::new(Some(
                                                                            ffi::drop_basic_string,
                                                                        ))
                                                                    );
                                                                    let tmp_104 = std::pin::pin!(
                                                                        Storage::<32>::new(Some(
                                                                            ffi::drop_basic_string,
                                                                        ))
                                                                    );
                                                                    progression_ui_anonymous_namespace_build_panel_row(
                                                                        row,
                                                                         c,
                                                                         EQUIP,
                                                                         tmp_102.create(|dst|{
                                                                            ffi::std_add_6(
                                                                                dst,
                                                                                 tmp_101.create(|dst|{
                                                                                    ffi::std_add(
                                                                                        dst,
                                                                                         tmp_100.create(|dst|{ffi::std_add_4(dst, c_text(c"equip_"), socket);}),
                                                                                         c_text(c":")
                                                                                    );
                                                                                }),
                                                                                 category.add(CATEGORY_ID)
                                                                            );
                                                                        }),
                                                                         tmp_103.create(|dst|{
                                                                            ffi::init_basic_string_3(dst, category.add(CATEGORY_LABEL));
                                                                        }),
                                                                         edit,
                                                                         id_3,
                                                                         tmp_104.create(|dst|{ffi::init_basic_string(dst, c_text(c""));})
                                                                    );
                                                                }
                                                            }
                                                        }
                                                    }
                                                    ffi::value_const_iterator_next(begin6);
                                                }
                                            }
                                        }
                                    }
                                    slot_2 = slot_2.wrapping_add(1u32);
                                }
                            }
                            {
                                let place = p
                                    .add(PANEL_TOTAL)
                                    .wrapping_add(((c as u64) as usize).wrapping_mul(4));
                                *place.cast::<f32>() = *place.cast::<f32>() + gap;
                            };
                            {
                                let range4_2: Ptr = ffi::value_at(member, c_text(c"races"));
                                let begin4_2_storage = std::pin::pin!(Storage::<16>::new(None));
                                let begin4_2 = begin4_2_storage.create(|dst| {
                                    ffi::value_begin(dst, range4_2);
                                });
                                let end4_2_storage = std::pin::pin!(Storage::<16>::new(None));
                                let end4_2 = end4_2_storage.create(|dst| {
                                    ffi::value_end(dst, range4_2);
                                });
                                while ffi::value_iterator_base_different(begin4_2, end4_2) {
                                    {
                                        let race: Ptr = ffi::value_const_iterator_star(begin4_2);
                                        {
                                            let id_4_storage = std::pin::pin!(Storage::<32>::new(
                                                Some(ffi::drop_basic_string)
                                            ));
                                            let id_4 = id_4_storage.create(|dst| {
                                                ffi::value_as_string(
                                                    dst,
                                                    ffi::value_at(race, c_text(c"id")),
                                                );
                                            });
                                            let selected: bool = {
                                                let tmp_105 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                ffi::std_equal_3(
                                                    id_4,
                                                    tmp_105.create(|dst| {
                                                        ffi::value_as_string(
                                                            dst,
                                                            ffi::value_at(
                                                                member,
                                                                c_text(c"equipped_race"),
                                                            ),
                                                        );
                                                    }),
                                                )
                                            };
                                            {
                                                let tmp_106 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                let tmp_107 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                let tmp_108 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                let tmp_109 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                let tmp_110 = std::pin::pin!(Storage::<32>::new(
                                                    Some(ffi::drop_basic_string,)
                                                ));
                                                progression_ui_anonymous_namespace_build_panel_row(
                                                    row,
                                                    c,
                                                    EQUIP_RACE,
                                                    tmp_106.create(|dst| {
                                                        ffi::std_add_4(dst, c_text(c"race_"), id_4);
                                                    }),
                                                    tmp_109.create(|dst| {
                                                        ffi::std_add_3(
                                                            dst,
                                                            tmp_107.create(|dst| {
                                                                ffi::init_basic_string(
                                                                    dst,
                                                                    if selected {
                                                                        c_text(c"(*)  ")
                                                                    } else {
                                                                        c_text(c"( )  ")
                                                                    },
                                                                );
                                                            }),
                                                            tmp_108.create(|dst| {
                                                                ffi::value_as_string(
                                                                    dst,
                                                                    ffi::value_at(
                                                                        race,
                                                                        c_text(c"name"),
                                                                    ),
                                                                );
                                                            }),
                                                        );
                                                    }),
                                                    edit && !selected,
                                                    4294967295u32,
                                                    tmp_110.create(|dst| {
                                                        ffi::init_basic_string(
                                                            dst,
                                                            c_text(c"Equip this race."),
                                                        );
                                                    }),
                                                );
                                            }
                                        }
                                    }
                                    ffi::value_const_iterator_next(begin4_2);
                                }
                            }
                            {
                                let mut n: u64 = first;
                                while n < view::elements::<184>(p.add(PANEL_BUTTONS)).len() {
                                    {
                                        *((view::elements::<184>(p.add(PANEL_BUTTONS)).get(n))
                                            .add(BUTTON_TARGET))
                                        .cast::<u32>() = id_3;
                                    }
                                    n = n.wrapping_add(1u64);
                                }
                            }
                        }
                    }
                    ffi::value_const_iterator_next(begin3_3);
                }
            }
            // Focus IDs are unique across repeated equipment controls.
            {
                let range3_4: Ptr = p.add(PANEL_BUTTONS);
                let begin3_4_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin3_4 = begin3_4_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<184>(range3_4).first);
                });
                let end3_4_storage = std::pin::pin!(Storage::<8>::new(None));
                let end3_4 = end3_4_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<184>(range3_4).last);
                });
                while view::cursor(begin3_4) != view::cursor(end3_4) {
                    {
                        let button_3: Ptr = view::cursor(begin3_4);
                        {
                            if ((*button_3.add(BUTTON_TARGET).cast::<u32>() != 4294967295u32)
                                && *button_3.add(BUTTON_IN_LIST).cast::<bool>())
                                && (*button_3.add(BUTTON_ACTION).cast::<i32>() != BUY)
                            {
                                {
                                    let tmp_111 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_112 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::basic_string_add_assign(
                                        button_3.add(BUTTON_ID),
                                        tmp_112.create(|dst| {
                                            ffi::std_add_2(
                                                dst,
                                                c_text(c"@"),
                                                tmp_111.create(|dst| {
                                                    ffi::std_to_string_3(
                                                        dst,
                                                        *button_3.add(BUTTON_TARGET).cast::<u32>(),
                                                    );
                                                }),
                                            );
                                        }),
                                    );
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin3_4, 184);
                }
            }
        }
        ffi::init_panel(output, p);
        output
    }
}
pub(crate) unsafe extern "C" fn progression_ui_anonymous_namespace_build_panel_tab(
    environment: Ptr,
    action: i32,
    key_value: Ptr,
    title: Ptr,
    page: i32,
) {
    unsafe {
        let p = *environment.add(0).cast::<Ptr>();
        let seat = *environment.add(8).cast::<Ptr>();
        let tx = *environment.add(16).cast::<Ptr>();
        let y = *environment.add(24).cast::<Ptr>();
        let tw = *environment.add(32).cast::<Ptr>();
        let line = *environment.add(40).cast::<Ptr>();
        let gap = *environment.add(48).cast::<Ptr>();
        {
            {
                let tmp = std::pin::pin!(Storage::<184>::new(Some(ffi::drop_button)));
                ffi::vector_push_back(
                    p.add(PANEL_BUTTONS),
                    tmp.create(|dst| {
                        {
                            zero_bytes(dst, 184);
                            ffi::init_basic_string(dst.add(BUTTON_ID), key_value);
                            ffi::init_basic_string(dst.add(BUTTON_TITLE), title);
                            ffi::init_basic_string(dst.add(BUTTON_DETAIL), c_text(c""));
                            ffi::init_basic_string(
                                dst.add(BUTTON_BADGE),
                                if *seat.add(SEAT_PAGE).cast::<i32>() == page {
                                    c_text(c"selected")
                                } else {
                                    c_text(c"")
                                },
                            );
                            *dst.add(BUTTON_ACTION).cast::<i32>() = action;
                            {
                                zero_bytes(dst.add(BUTTON_BOX), 16);
                                *dst.add(BUTTON_BOX).add(BOX_X).cast::<f32>() = *tx.cast::<f32>();
                                *dst.add(BUTTON_BOX).add(BOX_Y).cast::<f32>() = *y.cast::<f32>();
                                *dst.add(BUTTON_BOX).add(BOX_W).cast::<f32>() = *tw.cast::<f32>();
                                *dst.add(BUTTON_BOX).add(BOX_H).cast::<f32>() = *line.cast::<f32>();
                            };
                            *dst.add(BUTTON_ACTIVE).cast::<bool>() = true;
                            *dst.add(BUTTON_IN_LIST).cast::<bool>() = false;
                            *dst.add(BUTTON_TARGET).cast::<u32>() = 4294967295u32;
                            *dst.add(BUTTON_RARITY).cast::<u32>() = 0i32 as u32;
                            *dst.add(BUTTON_ARMOR_MATERIAL).cast::<i32>() = 0i32;
                            *dst.add(BUTTON_COLUMN).cast::<u32>() = 0i32 as u32;
                            *dst.add(BUTTON_UNAFFORDABLE).cast::<bool>() = false;
                            *dst.add(BUTTON_TIER_OWNED).cast::<i32>() = 0i32;
                            *dst.add(BUTTON_TIER_TOTAL).cast::<i32>() = 0i32;
                        };
                    }),
                );
            }
            *tx.cast::<f32>() = *tx.cast::<f32>() + (*tw.cast::<f32>() + *gap.cast::<f32>());
        }
    }
}
pub(crate) unsafe extern "C" fn progression_ui_anonymous_namespace_build_panel_row(
    environment: Ptr,
    c: u32,
    action: i32,
    key_value: Ptr,
    title: Ptr,
    active: bool,
    target: u32,
    detail: Ptr,
) {
    unsafe {
        let p = *environment.add(0).cast::<Ptr>();
        let rail = *environment.add(8).cast::<Ptr>();
        let line = *environment.add(16).cast::<Ptr>();
        let gap = *environment.add(24).cast::<Ptr>();
        {
            let list: Ptr = p
                .add(PANEL_LIST)
                .wrapping_add(((c as u64) as usize).wrapping_mul(16));
            {
                let tmp = std::pin::pin!(Storage::<184>::new(Some(ffi::drop_button)));
                ffi::vector_push_back(
                    p.add(PANEL_BUTTONS),
                    tmp.create(|dst| {
                        {
                            zero_bytes(dst, 184);
                            ffi::init_basic_string_3(dst.add(BUTTON_ID), key_value);
                            ffi::init_basic_string_3(dst.add(BUTTON_TITLE), title);
                            ffi::init_basic_string_3(dst.add(BUTTON_DETAIL), detail);
                            ffi::init_basic_string(dst.add(BUTTON_BADGE), c_text(c""));
                            *dst.add(BUTTON_ACTION).cast::<i32>() = action;
                            {
                                zero_bytes(dst.add(BUTTON_BOX), 16);
                                *dst.add(BUTTON_BOX).add(BOX_X).cast::<f32>() =
                                    *list.add(BOX_X).cast::<f32>();
                                *dst.add(BUTTON_BOX).add(BOX_Y).cast::<f32>() =
                                    *list.add(BOX_Y).cast::<f32>()
                                        + *(p
                                            .add(PANEL_TOTAL)
                                            .wrapping_add(((c as u64) as usize).wrapping_mul(4)))
                                        .cast::<f32>();
                                *dst.add(BUTTON_BOX).add(BOX_W).cast::<f32>() =
                                    *list.add(BOX_W).cast::<f32>() - *rail.cast::<f32>();
                                *dst.add(BUTTON_BOX).add(BOX_H).cast::<f32>() = *line.cast::<f32>();
                            };
                            *dst.add(BUTTON_ACTIVE).cast::<bool>() = active;
                            *dst.add(BUTTON_IN_LIST).cast::<bool>() = true;
                            *dst.add(BUTTON_TARGET).cast::<u32>() = target;
                            *dst.add(BUTTON_RARITY).cast::<u32>() = 0i32 as u32;
                            *dst.add(BUTTON_ARMOR_MATERIAL).cast::<i32>() = 0i32;
                            *dst.add(BUTTON_COLUMN).cast::<u32>() = c;
                            *dst.add(BUTTON_UNAFFORDABLE).cast::<bool>() = false;
                            *dst.add(BUTTON_TIER_OWNED).cast::<i32>() = 0i32;
                            *dst.add(BUTTON_TIER_TOTAL).cast::<i32>() = 0i32;
                        };
                    }),
                );
            }
            {
                let place = p
                    .add(PANEL_TOTAL)
                    .wrapping_add(((c as u64) as usize).wrapping_mul(4));
                *place.cast::<f32>() =
                    *place.cast::<f32>() + (*line.cast::<f32>() + *gap.cast::<f32>());
            };
        }
    }
}
pub(crate) unsafe extern "C" fn progression_ui_anonymous_namespace_build_panel_measure(
    environment: Ptr,
    size: f32,
) -> f32 {
    unsafe {
        let width = *environment.add(0).cast::<Ptr>();
        let p = *environment.add(8).cast::<Ptr>();
        {
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                *((tmp.create(|dst| {
                    ffi::im_font_calc_text_size_a(
                        dst,
                        ffi::progression_ui_anonymous_namespace_font(false),
                        size,
                        f32::MAX,
                        *width.cast::<f32>(),
                        view::characters(p.add(PANEL_EMPTY_UPGRADES)).first,
                    );
                }))
                .add(IM_VEC2_Y))
                .cast::<f32>()
            }
        }
    }
}

// ProgressionUI::(anonymous namespace)::dispatch
pub(crate) unsafe extern "C" fn progression_ui_anonymous_namespace_dispatch(
    btn: Ptr,
    s: Ptr,
    actor: u32,
    v: Ptr,
    now: f64,
) {
    unsafe {
        if !(*btn.add(BUTTON_ACTIVE).cast::<bool>()) {
            return;
        }
        if *btn.add(BUTTON_ACTION).cast::<i32>() == SOCKET_MENU {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_assign_2(
                    s.add(SEAT_SOCKET_MENU),
                    if ffi::std_equal_3(s.add(SEAT_SOCKET_MENU), btn.add(BUTTON_ID)) {
                        tmp.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c""));
                        })
                    } else {
                        tmp_2.create(|dst| {
                            ffi::init_basic_string_3(dst, btn.add(BUTTON_ID));
                        })
                    },
                );
            }
            if !(view::characters(s.add(SEAT_SOCKET_MENU)).is_empty()) {
                {
                    let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::basic_string_assign_3(
                        s.add(SEAT_FOCUS),
                        tmp_7.create(|dst| {
                            ffi::std_add_3(
                                dst,
                                tmp_5.create(|dst| {
                                    ffi::std_add(
                                        dst,
                                        tmp_4.create(|dst| {
                                            ffi::std_add_2(
                                                dst,
                                                c_text(c"equip_"),
                                                tmp_3.create(|dst| {
                                                    ffi::basic_string_substr(
                                                        dst,
                                                        btn.add(BUTTON_ID),
                                                        7i32 as u64,
                                                        1i32 as u64,
                                                    );
                                                }),
                                            );
                                        }),
                                        c_text(c":none@"),
                                    );
                                }),
                                tmp_6.create(|dst| {
                                    ffi::std_to_string_3(
                                        dst,
                                        *btn.add(BUTTON_TARGET).cast::<u32>(),
                                    );
                                }),
                            );
                        }),
                    );
                }
            }
            return;
        }
        if *btn.add(BUTTON_ACTION).cast::<i32>() == TARGET_MENU {
            *s.add(SEAT_DROPDOWN).cast::<bool>() = !(*s.add(SEAT_DROPDOWN).cast::<bool>());
            {
                let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                crate::view::fixed::assign::<8>(
                    s.add(SEAT_SCROLL),
                    tmp_8.create(|dst| {
                        zero_bytes(dst, 8);
                    }),
                );
            }
            {
                let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_assign_3(
                    s.add(SEAT_FOCUS),
                    if *s.add(SEAT_DROPDOWN).cast::<bool>() {
                        tmp_10.create(|dst| {
                            ffi::std_add_2(
                                dst,
                                c_text(c"target_"),
                                tmp_9.create(|dst| {
                                    ffi::std_to_string_3(dst, *s.add(SEAT_TARGET).cast::<u32>());
                                }),
                            );
                        })
                    } else {
                        tmp_11.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"target"));
                        })
                    },
                );
            }
            return;
        }
        if *btn.add(BUTTON_ACTION).cast::<i32>() == TARGET {
            *s.add(SEAT_TARGET).cast::<u32>() = *btn.add(BUTTON_TARGET).cast::<u32>();
            ffi::seat_reset_list(s);
            ffi::basic_string_assign(s.add(SEAT_FOCUS), c_text(c"target"));
            return;
        }
        if (*btn.add(BUTTON_ACTION).cast::<i32>() == PAGE_SHOP)
            || (*btn.add(BUTTON_ACTION).cast::<i32>() == PAGE_LOADOUT)
        {
            *s.add(SEAT_PAGE).cast::<i32>() = if *btn.add(BUTTON_ACTION).cast::<i32>() == PAGE_SHOP
            {
                SHOP
            } else {
                LOADOUT
            };
            ffi::seat_reset_list(s);
            ffi::basic_string_assign_2(s.add(SEAT_FOCUS), btn.add(BUTTON_ID));
            return;
        }
        if ffi::value_as_bool(ffi::value_at(v, c_text(c"spectating"))) {
            return;
        }
        let action_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let action = action_storage.create(|dst| {
            ffi::init_basic_string_2(dst);
        });
        let key_value_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let key_value = key_value_storage.create(|dst| {
            ffi::init_basic_string_3(dst, btn.add(BUTTON_ID));
        });
        let mut target: u32 = if *btn.add(BUTTON_TARGET).cast::<u32>() == 4294967295u32 {
            if ffi::value_as_bool(ffi::value_at(v, c_text(c"shared"))) {
                actor
            } else {
                *s.add(SEAT_TARGET).cast::<u32>()
            }
        } else {
            *btn.add(BUTTON_TARGET).cast::<u32>()
        };
        {
            let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_assign_3(
                key_value,
                tmp_12.create(|dst| {
                    ffi::basic_string_substr(
                        dst,
                        key_value,
                        0i32 as u64,
                        ffi::basic_string_find(key_value, 64i8),
                    );
                }),
            );
        }
        {
            match *btn.add(BUTTON_ACTION).cast::<i32>() {
                key if key == (BUY) => {
                    ffi::basic_string_assign(action, c_text(c"buy"));
                }
                key if key == (HEAL) => {
                    let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_14 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::basic_string_assign_3(
                        action,
                        if ffi::std_equal(key_value, c_text(c"heal_member")) {
                            tmp_13.create(|dst| {
                                ffi::init_basic_string_3(dst, key_value);
                            })
                        } else {
                            tmp_14.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"buy"));
                            })
                        },
                    );
                }
                key if key == (SELL) => {
                    ffi::basic_string_assign(action, c_text(c"sell"));
                }
                key if key == (SELL_FLOOR) => {
                    ffi::basic_string_assign(action, c_text(c"sell_floor"));
                    target = actor;
                }
                key if key == (EQUIP) => {
                    ffi::basic_string_assign(action, c_text(c"equip_slot"));
                    {
                        let tmp_15 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::basic_string_assign_3(
                            key_value,
                            tmp_15.create(|dst| {
                                ffi::basic_string_substr_2(dst, key_value, 6i32 as u64);
                            }),
                        );
                    }
                    ffi::basic_string_assign_2(s.add(SEAT_FOCUS), s.add(SEAT_SOCKET_MENU));
                    ffi::basic_string_clear(s.add(SEAT_SOCKET_MENU));
                }
                key if key == (EQUIP_RACE) => {
                    ffi::basic_string_assign(action, c_text(c"equip_race"));
                    {
                        let tmp_16 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::basic_string_assign_3(
                            key_value,
                            tmp_16.create(|dst| {
                                ffi::basic_string_substr_2(dst, key_value, 5i32 as u64);
                            }),
                        );
                    }
                }
                key if key == (READY) => {
                    ffi::basic_string_assign(action, c_text(c"ready"));
                    ffi::basic_string_clear(key_value);
                }
                key if key == (FORCE_FINISH) => {
                    ffi::basic_string_assign(action, c_text(c"force_finish"));
                    ffi::basic_string_clear(key_value);
                }
                key if key == (LOOP_VALUE) => {
                    ffi::basic_string_assign(action, c_text(c"loop"));
                    ffi::basic_string_assign(
                        key_value,
                        if ffi::value_as_bool(ffi::value_at(v, c_text(c"loop"))) {
                            c_text(c"no")
                        } else {
                            c_text(c"yes")
                        },
                    );
                }
                _ => {
                    return;
                }
            }
        }
        if !ffi::friendly_progression_act(actor, target, action, key_value) {
            ffi::basic_string_assign(
                s.add(SEAT_NOTICE),
                if *btn.add(BUTTON_ACTION).cast::<i32>() == SELL_FLOOR {
                    c_text(c"No loose weapons to sell.")
                } else {
                    c_text(c"This choice is no longer available.")
                },
            );
            *s.add(SEAT_NOTICE_UNTIL).cast::<f64>() = now + 1.8f64;
        }
    }
}

// ProgressionUI::(anonymous namespace)::first_new_key

// The buffer contains physical presses, including a tap released between frames.
pub(crate) unsafe extern "C" fn progression_ui_anonymous_namespace_first_new_key(
    keys: Ptr,
    cursor: Ptr,
) -> u64 {
    unsafe {
        let unseen: u16 = (*keys
            .add(KEYBOARD_KEYCODE_INPUT_BUFFER_SEQUENCE_COUNTER)
            .cast::<u16>() as i32)
            .wrapping_sub(*cursor.cast::<u16>() as i32) as u16;
        *cursor.cast::<u16>() = *keys
            .add(KEYBOARD_KEYCODE_INPUT_BUFFER_SEQUENCE_COUNTER)
            .cast::<u16>();
        let count: u64 = {
            crate::math::scalar::minimum::<u64>(
                unseen as u64,
                (keys.add(KEYBOARD_KEYCODE_INPUT_BUFFER_COUNT))
                    .cast::<u64>()
                    .read(),
            )
        };
        (*keys.add(KEYBOARD_KEYCODE_INPUT_BUFFER_COUNT).cast::<u64>()).wrapping_sub(count)
    }
}

// ProgressionUI::(anonymous namespace)::reward_shortcut
pub(crate) unsafe extern "C" fn progression_ui_anonymous_namespace_reward_shortcut(
    seat: Ptr,
    keys: Ptr,
    accepting: bool,
) -> i32 {
    unsafe {
        let first: u64 = ffi::progression_ui_anonymous_namespace_first_new_key(
            keys,
            seat.add(SEAT_NEXT_REWARD_KEY),
        );
        if !accepting {
            return 1i32.wrapping_neg();
        }
        {
            let mut i: u64 = first;
            while i < *keys.add(KEYBOARD_KEYCODE_INPUT_BUFFER_COUNT).cast::<u64>() {
                'body_1: {
                    let key_value: Ptr =
                        array_element::<16>(keys.add(KEYBOARD_KEYCODE_INPUT_BUFFER), i as isize);
                    if ((*key_value.add(KEYBOARD_PRESS_MOD).cast::<u16>() as i32)
                        & ((((KMOD_CTRL as i32) | (KMOD_SHIFT as i32)) | (KMOD_ALT as i32))
                            | (KMOD_GUI as i32)))
                        != 0i32
                    {
                        break 'body_1;
                    }
                    if (*key_value.add(KEYBOARD_PRESS_SCANCODE).cast::<u32>() >= SDL_SCANCODE_1)
                        && (*key_value.add(KEYBOARD_PRESS_SCANCODE).cast::<u32>() <= SDL_SCANCODE_4)
                    {
                        return (*key_value.add(KEYBOARD_PRESS_SCANCODE).cast::<u32>())
                            .wrapping_sub(SDL_SCANCODE_1) as i32;
                    }
                    if (*key_value.add(KEYBOARD_PRESS_SCANCODE).cast::<u32>() >= SDL_SCANCODE_KP_1)
                        && (*key_value.add(KEYBOARD_PRESS_SCANCODE).cast::<u32>()
                            <= SDL_SCANCODE_KP_4)
                    {
                        return (*key_value.add(KEYBOARD_PRESS_SCANCODE).cast::<u32>())
                            .wrapping_sub(SDL_SCANCODE_KP_1) as i32;
                    }
                }
                i = i.wrapping_add(1u64);
            }
        }
        1i32.wrapping_neg()
    }
}

// ProgressionUI::(anonymous namespace)::shop_shortcut
pub(crate) unsafe extern "C" fn progression_ui_anonymous_namespace_shop_shortcut(
    seat: Ptr,
    keys: Ptr,
    accepting: bool,
) -> u32 {
    unsafe {
        let first: u64 = ffi::progression_ui_anonymous_namespace_first_new_key(
            keys,
            seat.add(SEAT_NEXT_SHOP_KEY),
        );
        if accepting {
            {
                let mut i: u64 = first;
                while i < *keys.add(KEYBOARD_KEYCODE_INPUT_BUFFER_COUNT).cast::<u64>() {
                    'body_1: {
                        let key_value: Ptr = array_element::<16>(
                            keys.add(KEYBOARD_KEYCODE_INPUT_BUFFER),
                            i as isize,
                        );
                        if ((*key_value.add(KEYBOARD_PRESS_MOD).cast::<u16>() as i32)
                            & ((((KMOD_CTRL as i32) | (KMOD_SHIFT as i32)) | (KMOD_ALT as i32))
                                | (KMOD_GUI as i32)))
                            != 0i32
                        {
                            break 'body_1;
                        }
                        let code: u32 = *key_value.add(KEYBOARD_PRESS_SCANCODE).cast::<u32>();
                        if ((((code as i32) == (SDL_SCANCODE_H as i32))
                            || ((code as i32) == (SDL_SCANCODE_SPACE as i32)))
                            || ((code as i32) == (SDL_SCANCODE_E as i32)))
                            || ((code as i32) == (SDL_SCANCODE_F as i32))
                        {
                            return code;
                        }
                    }
                    i = i.wrapping_add(1u64);
                }
            }
        }
        SDL_SCANCODE_UNKNOWN
    }
}

// ProgressionUI::(anonymous namespace)::checkpoint_reward
pub(crate) unsafe extern "C" fn progression_ui_anonymous_namespace_checkpoint_reward(
    draw: Ptr,
    viewport: Ptr,
    player: Ptr,
    seat: Ptr,
    view: Ptr,
    keyboard_owner: bool,
    audit: Ptr,
) {
    unsafe {
        let cards: Ptr = ffi::value_at(view, c_text(c"reward_cards"));
        let generation: u32 =
            ffi::value_as_u_int(ffi::value_at(view, c_text(c"reward_generation")));
        let already_shown: bool = generation == *seat.add(SEAT_REWARD_GENERATION).cast::<u32>();
        *seat.add(SEAT_REWARD_GENERATION).cast::<u32>() = generation;
        let devices: Ptr = ffi::input_instance();
        let mut choice: i32 = ffi::progression_ui_anonymous_namespace_reward_shortcut(
            seat,
            ffi::input_get_keyboard(devices),
            ((already_shown && keyboard_owner)
                && !(crate::gui::controls::with(|ui| ui.state.io.want_text_input)))
                && !(crate::gui::controls::with(|ui| ui.state.io.want_capture_keyboard)),
        );
        // Use the seat's physical D-pad. Movement, jump and item use keep their
        // regular gameplay bindings while a choice is on screen.
        let pad_events_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let pad_events = pad_events_storage.create(|dst| {
            ffi::input_get_joystick_inputs(
                dst,
                devices,
                *player.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>() as i32,
            );
        });
        {
            let range2: Ptr = pad_events;
            let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2 = begin2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<12>(range2).first);
            });
            let end2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2 = end2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<12>(range2).last);
            });
            while view::cursor(begin2) != view::cursor(end2) {
                {
                    let press: Ptr = view::cursor(begin2);
                    {
                        if (((already_shown && (choice < 0i32))
                            && (((*press.add(JOYSTICK_PRESS_S_ID).cast::<u32>())
                                .wrapping_sub(*seat.add(SEAT_NEXT_REWARD_PAD).cast::<u32>())
                                as i32)
                                >= 0i32))
                            && ((*press.add(JOYSTICK_PRESS_INPUT).cast::<u32>() as i32)
                                >= (D_UP as i32)))
                            && ((*press.add(JOYSTICK_PRESS_INPUT).cast::<u32>() as i32)
                                <= (D_LEFT as i32))
                        {
                            choice = (*press.add(JOYSTICK_PRESS_INPUT).cast::<u32>() as i32)
                                .wrapping_sub(D_UP as i32);
                        }
                    }
                }
                view::advance_cursor(begin2, 12);
            }
        }
        let pads: Ptr = ffi::input_get_open_joysticks(devices);
        let mut input_id: i32 = ffi::input_get_local_player_input_id(
            devices,
            *player.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>(),
        );
        let has_pad: bool = {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_any_of(
                tmp.create(|dst| {
                    ffi::map_begin(dst, pads);
                }),
                tmp_2.create(|dst| {
                    ffi::map_end_3(dst, pads);
                }),
                tmp_3.create(|dst| {
                    {
                        zero_bytes(dst, 8);
                        *dst.add(0).cast::<Ptr>() = (&raw mut input_id).cast::<u8>();
                    };
                }),
            )
        };
        if !(view::elements::<12>(pad_events).is_empty()) {
            *seat.add(SEAT_NEXT_REWARD_PAD).cast::<u32>() =
                (*((view::elements::<12>(pad_events).back()).add(JOYSTICK_PRESS_S_ID))
                    .cast::<u32>())
                .wrapping_add(1i32 as u32);
        }
        let cols: i32 = if ffi::value_size(cards) == 1
            || *viewport.add(BOX_H).cast::<f32>() > (1.4_f32 * *viewport.add(BOX_W).cast::<f32>())
        {
            1i32
        } else {
            2i32
        };
        let rows: i32 = (((ffi::value_size(cards) as i32).wrapping_add(cols)).wrapping_sub(1i32))
            .wrapping_div(cols);
        let panel_width: f32 = if cols == 1i32 { 300.0f32 } else { 510.0f32 };
        let panel_height: f32 = 28.0f32 + ((rows as f32) * (88.0f32 + 5.0f32));
        // Give larger views larger type, while keeping every choice inside its seat.
        let scale: f32 = {
            let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_7 = std::pin::pin!(Storage::<16>::new(None));
            ffi::std_min(tmp_7.create(|dst| {
                {
                    let items = tmp_4.create(|dst| {
                        {
                            zero_bytes(dst, 12);
                            *dst.add(0).cast::<f32>() = 0.7_f32
                                + crate::math::scalar::minimum::<f32>(
                                    *viewport.add(BOX_W).cast::<f32>() / 1200.0f32,
                                    *viewport.add(BOX_H).cast::<f32>() / 600.0f32,
                                );
                            *dst.add(4).cast::<f32>() =
                                *viewport.add(BOX_W).cast::<f32>() / (panel_width + 20.0f32);
                            *dst.add(8).cast::<f32>() =
                                *viewport.add(BOX_H).cast::<f32>() / (panel_height + 20.0f32);
                        };
                    });
                    *dst.cast::<Ptr>() = items;
                    *dst.add(8).cast::<usize>() = 3;
                };
            }))
        };
        let gap: f32 = 5_f32 * scale;
        let pad: f32 = 7_f32 * scale;
        let heading: f32 = 28_f32 * scale;
        let width: f32 = panel_width * scale;
        let cell_w: f32 = (width - ((cols.wrapping_sub(1i32) as f32) * gap)) / (cols as f32);
        let cell_h: f32 = 88_f32 * scale;
        let top: f32 = *viewport.add(BOX_Y).cast::<f32>()
            + ((*viewport.add(BOX_H).cast::<f32>() - (panel_height * scale)) * 0.5f32);
        let left: f32 = *viewport.add(BOX_X).cast::<f32>()
            + ((*viewport.add(BOX_W).cast::<f32>() - width) * 0.5f32);
        let right: f32 = left + width;
        {
            let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_draw_list_add_rect_filled(
                draw,
                tmp_8.create(|dst| {
                    ffi::init_im_vec2(dst, left, top);
                }),
                tmp_9.create(|dst| {
                    ffi::init_im_vec2(dst, right, top + heading);
                }),
                4178777368u32,
                3_f32 * scale,
            );
        }
        {
            let tmp_10 = std::pin::pin!(Storage::<16>::new(None));
            let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::progression_ui_anonymous_namespace_label(
                draw,
                tmp_10.create(|dst| {
                    {
                        zero_bytes(dst, 16);
                        *dst.add(BOX_X).cast::<f32>() = left + pad;
                        *dst.add(BOX_Y).cast::<f32>() = top + scale;
                        *dst.add(BOX_W).cast::<f32>() = width - (2_f32 * pad);
                        *dst.add(BOX_H).cast::<f32>() = heading;
                    };
                }),
                tmp_11.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Choose a free upgrade"));
                }),
                17_f32 * scale,
                4292209908u32,
                true,
            );
        }
        let show_pad: bool = has_pad || !keyboard_owner;
        if show_pad {
            let hint_w: f32 = {
                let tmp_12 = std::pin::pin!(Storage::<8>::new(None));
                *((tmp_12.create(|dst| {
                    ffi::im_font_calc_text_size_a(
                        dst,
                        ffi::progression_ui_anonymous_namespace_font(true),
                        16_f32 * scale,
                        10000_f32,
                        0i32 as f32,
                        c_text(c"D-PAD"),
                    );
                }))
                .add(IM_VEC2_X))
                .cast::<f32>()
                    + pad
            };
            {
                let tmp_13 = std::pin::pin!(Storage::<16>::new(None));
                let tmp_14 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::progression_ui_anonymous_namespace_label(
                    draw,
                    tmp_13.create(|dst| {
                        {
                            zero_bytes(dst, 16);
                            *dst.add(BOX_X).cast::<f32>() = right - hint_w;
                            *dst.add(BOX_Y).cast::<f32>() = top + (3_f32 * scale);
                            *dst.add(BOX_W).cast::<f32>() = hint_w;
                            *dst.add(BOX_H).cast::<f32>() = heading;
                        };
                    }),
                    tmp_14.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"D-PAD"));
                    }),
                    16_f32 * scale,
                    4285516281u32,
                    true,
                );
            }
        }
        static ONCE_DIRECTIONS: OnceValue<32> = OnceValue::new(None);
        let directions = ONCE_DIRECTIONS.get(|dst| {
            {
                zero_bytes(dst, 32);
                *dst.add(0).cast::<Ptr>() = c_text(c"UP");
                *dst.add(8).cast::<Ptr>() = c_text(c"RIGHT");
                *dst.add(16).cast::<Ptr>() = c_text(c"DOWN");
                *dst.add(24).cast::<Ptr>() = c_text(c"LEFT");
            };
        });
        {
            let tmp_15 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_3(audit, c_text(c"page")),
                tmp_15.create(|dst| {
                    ffi::init_value(dst, c_text(c"reward"));
                }),
            );
        }
        {
            let tmp_16 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_3(audit, c_text(c"visible_cards")),
                tmp_16.create(|dst| {
                    ffi::init_value_3(dst, ARRAY_VALUE);
                }),
            );
        }
        {
            let mut i: u32 = 0i32 as u32;
            while (i < ffi::value_size(cards)) && (i < (4i32 as u32)) {
                {
                    let card: Ptr = ffi::value_at_2(cards, i);
                    let tier = rarity(ffi::value_as_int(ffi::value_at(card, c_text(c"rarity"))));
                    let centered =
                        cols == 2 && i + 1 == ffi::value_size(cards) && i.is_multiple_of(2);
                    let column = if centered {
                        0.5
                    } else {
                        (i % cols as u32) as f32
                    };
                    let x: f32 = left + column * (cell_w + gap);
                    let y: f32 = ((top + heading) + gap)
                        + ((i.wrapping_div(cols as u32) as f32) * (cell_h + gap));
                    let key_value_storage =
                        std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let key_value = key_value_storage.create(|dst| {
                        (if keyboard_owner {
                            ffi::std_to_string_3(dst, i.wrapping_add(1i32 as u32))
                        } else {
                            ffi::init_basic_string(dst, c_text(c""))
                        });
                    });
                    if show_pad {
                        {
                            let tmp_20 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_21 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_22 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::basic_string_add_assign(
                                key_value,
                                tmp_22.create(|dst| {
                                    ffi::std_add(
                                        dst,
                                        if view::characters(key_value).is_empty() {
                                            tmp_20.create(|dst| {
                                                ffi::init_basic_string_2(dst);
                                            })
                                        } else {
                                            tmp_21.create(|dst| {
                                                ffi::init_basic_string(dst, c_text(c" / "));
                                            })
                                        },
                                        *(array_element::<8>(directions, i as isize)).cast::<Ptr>(),
                                    );
                                }),
                            );
                        }
                    }
                    let arrow_w: f32 = if show_pad {
                        14_f32 * scale
                    } else {
                        0i32 as f32
                    };
                    let key_w: f32 = {
                        let tmp_23 = std::pin::pin!(Storage::<8>::new(None));
                        (*((tmp_23.create(|dst| {
                            ffi::im_font_calc_text_size_a(
                                dst,
                                ffi::progression_ui_anonymous_namespace_font(true),
                                17_f32 * scale,
                                10000_f32,
                                0i32 as f32,
                                view::characters(key_value).first,
                            );
                        }))
                        .add(IM_VEC2_X))
                        .cast::<f32>()
                            + (2_f32 * pad))
                            + arrow_w
                    };
                    {
                        let tmp_24 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_25 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::im_draw_list_add_rect_filled(
                            draw,
                            tmp_24.create(|dst| {
                                ffi::init_im_vec2(dst, x, y);
                            }),
                            tmp_25.create(|dst| {
                                ffi::init_im_vec2(dst, x + cell_w, y + cell_h);
                            }),
                            tier.surface,
                            3_f32 * scale,
                        );
                    }
                    {
                        let tmp_26 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_27 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::im_draw_list_add_rect_filled(
                            draw,
                            tmp_26.create(|dst| {
                                ffi::init_im_vec2(dst, x, y);
                            }),
                            tmp_27.create(|dst| {
                                ffi::init_im_vec2(dst, x + key_w, y + cell_h);
                            }),
                            4178777368u32,
                            3_f32 * scale,
                        );
                    }
                    {
                        let tmp_28 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_29 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::im_draw_list_add_line(
                            draw,
                            tmp_28.create(|dst| {
                                ffi::init_im_vec2(dst, x + key_w, y);
                            }),
                            tmp_29.create(|dst| {
                                ffi::init_im_vec2(dst, x + key_w, y + cell_h);
                            }),
                            tier.accent,
                        );
                    }
                    if show_pad {
                        static ONCE_DIRECTION: OnceValue<32> = OnceValue::new(None);
                        let direction = ONCE_DIRECTION.get(|dst| {
                            {
                                zero_bytes(dst, 32);
                                ffi::init_im_vec2(
                                    dst.add(0),
                                    0i32 as f32,
                                    1i32.wrapping_neg() as f32,
                                );
                                ffi::init_im_vec2(dst.add(8), 1_f32, 0i32 as f32);
                                ffi::init_im_vec2(dst.add(16), 0i32 as f32, 1_f32);
                                ffi::init_im_vec2(
                                    dst.add(24),
                                    1i32.wrapping_neg() as f32,
                                    0i32 as f32,
                                );
                            };
                        });
                        let d_storage = std::pin::pin!(Storage::<8>::new(None));
                        let d = d_storage.create(|dst| {
                            copy_bytes(array_element::<8>(direction, i as isize), dst, 8);
                        });
                        let cx: f32 = (x + pad) + (arrow_w * 0.5f32);
                        let cy: f32 = y + (cell_h * 0.5f32);
                        let r: f32 = 6_f32 * scale;
                        {
                            let tmp_30 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_31 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_32 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::im_draw_list_add_triangle_filled(
                                draw,
                                tmp_30.create(|dst| {
                                    ffi::init_im_vec2(
                                        dst,
                                        cx + (r * *d.add(IM_VEC2_X).cast::<f32>()),
                                        cy + (r * *d.add(IM_VEC2_Y).cast::<f32>()),
                                    );
                                }),
                                tmp_31.create(|dst| {
                                    ffi::init_im_vec2(
                                        dst,
                                        cx - (r
                                            * (*d.add(IM_VEC2_X).cast::<f32>()
                                                + *d.add(IM_VEC2_Y).cast::<f32>())),
                                        cy - (r
                                            * (*d.add(IM_VEC2_Y).cast::<f32>()
                                                - *d.add(IM_VEC2_X).cast::<f32>())),
                                    );
                                }),
                                tmp_32.create(|dst| {
                                    ffi::init_im_vec2(
                                        dst,
                                        cx - (r
                                            * (*d.add(IM_VEC2_X).cast::<f32>()
                                                - *d.add(IM_VEC2_Y).cast::<f32>())),
                                        cy - (r
                                            * (*d.add(IM_VEC2_Y).cast::<f32>()
                                                + *d.add(IM_VEC2_X).cast::<f32>())),
                                    );
                                }),
                                4285516281u32,
                            );
                        }
                    }
                    {
                        let tmp_33 = std::pin::pin!(Storage::<16>::new(None));
                        ffi::progression_ui_anonymous_namespace_label(
                            draw,
                            tmp_33.create(|dst| {
                                {
                                    zero_bytes(dst, 16);
                                    *dst.add(BOX_X).cast::<f32>() = (x + pad) + arrow_w;
                                    *dst.add(BOX_Y).cast::<f32>() =
                                        y + ((cell_h - (19_f32 * scale)) / 2_f32);
                                    *dst.add(BOX_W).cast::<f32>() = key_w - arrow_w;
                                    *dst.add(BOX_H).cast::<f32>() = 20_f32 * scale;
                                };
                            }),
                            key_value,
                            17_f32 * scale,
                            tier.accent,
                            true,
                        );
                    }
                    let text_x: f32 = (x + key_w) + pad;
                    let text_w: f32 = {
                        crate::math::scalar::maximum::<f32>(
                            1.0f32,
                            (cell_w - key_w) - (2_f32 * pad),
                        )
                    };
                    let total: i32 = ffi::value_as_int(ffi::value_at(card, c_text(c"tier_total")));
                    let text_bottom: f32 = (y + cell_h)
                        - (if total > 1i32 {
                            8_f32 * scale
                        } else {
                            0i32 as f32
                        });
                    if total > 1i32 {
                        {
                            let tmp_36 = std::pin::pin!(Storage::<16>::new(None));
                            ffi::progression_ui_anonymous_namespace_draw_tier_bar(
                                draw,
                                tmp_36.create(|dst| {
                                    {
                                        zero_bytes(dst, 16);
                                        *dst.add(BOX_X).cast::<f32>() = text_x;
                                        *dst.add(BOX_Y).cast::<f32>() =
                                            text_bottom + (2_f32 * scale);
                                        *dst.add(BOX_W).cast::<f32>() = text_w;
                                        *dst.add(BOX_H).cast::<f32>() = 4_f32 * scale;
                                    };
                                }),
                                ffi::value_as_int(ffi::value_at(card, c_text(c"tier_owned"))),
                                total,
                                tier.accent,
                            );
                        }
                    }
                    let title_storage =
                        std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let title = title_storage.create(|dst| {
                        ffi::value_as_string(dst, ffi::value_at(card, c_text(c"label")));
                    });
                    let name_size: f32 = 16_f32 * scale;
                    let name_h: f32 = {
                        let tmp_37 = std::pin::pin!(Storage::<8>::new(None));
                        *((tmp_37.create(|dst| {
                            ffi::im_font_calc_text_size_a(
                                dst,
                                ffi::progression_ui_anonymous_namespace_font(true),
                                name_size,
                                10000_f32,
                                text_w,
                                view::characters(title).first,
                            );
                        }))
                        .add(IM_VEC2_Y))
                        .cast::<f32>()
                    };
                    let text_y: f32 = y + pad;
                    {
                        let tmp_38 = std::pin::pin!(Storage::<16>::new(None));
                        ffi::progression_ui_anonymous_namespace_label_3(
                            draw,
                            tmp_38.create(|dst| {
                                {
                                    zero_bytes(dst, 16);
                                    *dst.add(BOX_X).cast::<f32>() = text_x;
                                    *dst.add(BOX_Y).cast::<f32>() = text_y;
                                    *dst.add(BOX_W).cast::<f32>() = text_w;
                                    *dst.add(BOX_H).cast::<f32>() = text_bottom - text_y;
                                };
                            }),
                            title,
                            name_size,
                            4292209908u32,
                            true,
                            true,
                        );
                    }
                    let detail_y: f32 = (text_y + name_h) + (2_f32 * scale);
                    let detail_storage =
                        std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let detail = detail_storage.create(|dst| {
                        ffi::value_as_string(dst, ffi::value_at(card, c_text(c"description")));
                    });
                    let available: f32 = text_bottom - detail_y;
                    if {
                        let tmp_39 = std::pin::pin!(Storage::<8>::new(None));
                        *((tmp_39.create(|dst| {
                            ffi::im_font_calc_text_size_a(
                                dst,
                                ffi::progression_ui_anonymous_namespace_font(false),
                                15_f32 * scale,
                                10000_f32,
                                text_w,
                                view::characters(detail).first,
                            );
                        }))
                        .add(IM_VEC2_Y))
                        .cast::<f32>()
                            <= available
                    } {
                        {
                            let tmp_40 = std::pin::pin!(Storage::<16>::new(None));
                            ffi::progression_ui_anonymous_namespace_label_3(
                                draw,
                                tmp_40.create(|dst| {
                                    {
                                        zero_bytes(dst, 16);
                                        *dst.add(BOX_X).cast::<f32>() = text_x;
                                        *dst.add(BOX_Y).cast::<f32>() = detail_y;
                                        *dst.add(BOX_W).cast::<f32>() = text_w;
                                        *dst.add(BOX_H).cast::<f32>() = available;
                                    };
                                }),
                                detail,
                                15_f32 * scale,
                                4288723140u32,
                                false,
                                true,
                            );
                        }
                    }
                    ffi::value_append(
                        ffi::value_at_3(audit, c_text(c"visible_cards")),
                        ffi::value_at(card, c_text(c"id")),
                    );
                }
                i = i.wrapping_add(1u32);
            }
        }
        if (choice >= 0i32) && ((choice as u32) < ffi::value_size(cards)) {
            {
                let tmp_41 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_42 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::friendly_progression_act_2(
                    *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                    *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                    tmp_41.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"reward"));
                    }),
                    tmp_42.create(|dst| {
                        ffi::value_as_string(
                            dst,
                            ffi::value_at(ffi::value_at_4(cards, choice), c_text(c"id")),
                        );
                    }),
                    generation,
                );
            }
        }
    }
}
pub(crate) unsafe extern "C" fn progression_ui_anonymous_namespace_checkpoint_reward_callback(
    environment: Ptr,
    p: Ptr,
) -> bool {
    unsafe {
        let input_id = *environment.add(0).cast::<Ptr>();
        {
            *((ffi::reference_counter_get(p.add(PAIR_SECOND_4))).add(JOYSTICK_STRUCT_PLAYER_INPUT))
                .cast::<i32>()
                == *input_id.cast::<i32>()
        }
    }
}

// ProgressionUI::(anonymous namespace)::screen_box

// Only list items scroll. Navigation through a row can reach partially visible
// cards without ever moving the focus belonging to another local player.
pub(crate) unsafe extern "C" fn progression_ui_anonymous_namespace_screen_box(
    output: Ptr,
    b: Ptr,
    seat: Ptr,
) -> Ptr {
    unsafe {
        let rect_storage = std::pin::pin!(Storage::<16>::new(None));
        let rect = rect_storage.create(|dst| {
            copy_bytes(b.add(BUTTON_BOX), dst, 16);
        });
        if *b.add(BUTTON_IN_LIST).cast::<bool>() {
            {
                let place = rect.add(BOX_Y);
                *place.cast::<f32>() = *place.cast::<f32>()
                    - *(seat.add(SEAT_SCROLL).wrapping_add(
                        ((*b.add(BUTTON_COLUMN).cast::<u32>() as u64) as usize).wrapping_mul(4),
                    ))
                    .cast::<f32>();
            };
        }
        copy_bytes(rect, output, 16);
        output
    }
}

// ProgressionUI::(anonymous namespace)::visible
pub(crate) unsafe extern "C" fn progression_ui_anonymous_namespace_visible(
    b: Ptr,
    p: Ptr,
    seat: Ptr,
) -> bool {
    unsafe {
        if !(*b.add(BUTTON_IN_LIST).cast::<bool>()) {
            return true;
        }
        let box_value_storage = std::pin::pin!(Storage::<16>::new(None));
        let box_value = box_value_storage.create(|dst| {
            ffi::progression_ui_anonymous_namespace_screen_box(dst, b, seat);
        });
        let list: Ptr = p
            .add(PANEL_LIST)
            .wrapping_add(((*b.add(BUTTON_COLUMN).cast::<u32>() as u64) as usize).wrapping_mul(16));
        let top = *box_value.add(BOX_Y).cast::<f32>();
        let start = *list.add(BOX_Y).cast::<f32>();
        crate::abi_bool::canonical(
            top < start + *list.add(BOX_H).cast::<f32>()
                && top + *box_value.add(BOX_H).cast::<f32>() > start,
        )
    }
}

// ProgressionUI::(anonymous namespace)::selected
pub(crate) unsafe extern "C" fn progression_ui_anonymous_namespace_selected(
    p: Ptr,
    id: Ptr,
) -> Ptr {
    unsafe {
        {
            let range2: Ptr = p.add(PANEL_BUTTONS);
            let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2 = begin2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<184>(range2).first);
            });
            let end2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2 = end2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<184>(range2).last);
            });
            while view::cursor(begin2) != view::cursor(end2) {
                {
                    let b: Ptr = view::cursor(begin2);
                    {
                        if ffi::std_equal_3(b.add(BUTTON_ID), id) {
                            return b;
                        }
                    }
                }
                view::advance_cursor(begin2, 184);
            }
        }
        NULL
    }
}

// ProgressionUI::(anonymous namespace)::navigate
pub(crate) unsafe extern "C" fn progression_ui_anonymous_namespace_navigate(
    p: Ptr,
    seat: Ptr,
    dx: i32,
    dy: i32,
) {
    unsafe {
        let current: Ptr =
            ffi::progression_ui_anonymous_namespace_selected(p, seat.add(SEAT_FOCUS));
        if current.is_null() {
            return;
        }
        let from_storage = std::pin::pin!(Storage::<16>::new(None));
        let from = from_storage.create(|dst| {
            ffi::progression_ui_anonymous_namespace_screen_box(dst, current, seat);
        });
        let mut best: Ptr = NULL;
        let mut best_cost: f32 = f32::MAX;
        let mut best_leaves_list: bool = false;
        {
            let range2: Ptr = p.add(PANEL_BUTTONS);
            let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2 = begin2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<184>(range2).first);
            });
            let end2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2 = end2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<184>(range2).last);
            });
            while view::cursor(begin2) != view::cursor(end2) {
                'body_1: {
                    let b: Ptr = view::cursor(begin2);
                    {
                        if (b == current)
                            || (ffi::basic_string_compare(
                                b.add(BUTTON_ID),
                                0i32 as u64,
                                8i32 as u64,
                                c_text(c"heading_"),
                            ) == 0i32)
                        {
                            break 'body_1;
                        }
                        let r_storage = std::pin::pin!(Storage::<16>::new(None));
                        let r = r_storage.create(|dst| {
                            ffi::progression_ui_anonymous_namespace_screen_box(dst, b, seat);
                        });
                        // Treat the clipped list as a single region when entering from a tab
                        // or footer. Once inside, allow movement through the entire list.
                        if (!(*current.add(BUTTON_IN_LIST).cast::<bool>())
                            || (*current.add(BUTTON_COLUMN).cast::<u32>()
                                != *b.add(BUTTON_COLUMN).cast::<u32>()))
                            && !ffi::progression_ui_anonymous_namespace_visible(b, p, seat)
                        {
                            break 'body_1;
                        }
                        let x: f32 = (*r.add(BOX_X).cast::<f32>()
                            + (*r.add(BOX_W).cast::<f32>() / 2_f32))
                            - (*from.add(BOX_X).cast::<f32>()
                                + (*from.add(BOX_W).cast::<f32>() / 2_f32));
                        let y: f32 = (*r.add(BOX_Y).cast::<f32>()
                            + (*r.add(BOX_H).cast::<f32>() / 2_f32))
                            - (*from.add(BOX_Y).cast::<f32>()
                                + (*from.add(BOX_H).cast::<f32>() / 2_f32));
                        let along: f32 = if dx != 0i32 {
                            (dx as f32) * x
                        } else {
                            (dy as f32) * y
                        };
                        let across: f32 = ffi::std_fabs(if dx != 0i32 { y } else { x });
                        if along < 1_f32 {
                            break 'body_1;
                        }
                        let cost: f32 = along + (across * 2.25f32);
                        if *current.add(BUTTON_IN_LIST).cast::<bool>()
                            && *b.add(BUTTON_IN_LIST).cast::<bool>()
                        {
                            if (dy != 0i32)
                                && (*b.add(BUTTON_COLUMN).cast::<u32>()
                                    != *current.add(BUTTON_COLUMN).cast::<u32>())
                            {
                                break 'body_1;
                            }
                            if ((dx != 0i32)
                                && (*b.add(BUTTON_COLUMN).cast::<u32>()
                                    == *current.add(BUTTON_COLUMN).cast::<u32>()))
                                && (ffi::std_abs_2(
                                    *b.add(BUTTON_BOX).add(BOX_Y).cast::<f32>()
                                        - *current.add(BUTTON_BOX).add(BOX_Y).cast::<f32>(),
                                ) > 1_f32)
                            {
                                break 'body_1;
                            }
                        } else {
                            if *current.add(BUTTON_IN_LIST).cast::<bool>() {
                                if ((dx != 0i32)
                                    || ((dy > 0i32)
                                        && ffi::std_different_2(
                                            b.add(BUTTON_ID),
                                            c_text(c"ready"),
                                        )))
                                    || ((dy < 0i32)
                                        && (*b.add(BUTTON_BOX).add(BOX_Y).cast::<f32>()
                                            >= *((p.add(PANEL_LIST).wrapping_add(
                                                ((*current.add(BUTTON_COLUMN).cast::<u32>() as u64)
                                                    as usize)
                                                    .wrapping_mul(16),
                                            ))
                                            .add(BOX_Y))
                                            .cast::<f32>()))
                                {
                                    break 'body_1;
                                }
                            } else {
                                if across > (along * 3.5f32) {
                                    break 'body_1;
                                }
                            }
                        }
                        // Finish traversing this column before leaving it for a fixed control.
                        let leaves_list: bool = *current.add(BUTTON_IN_LIST).cast::<bool>()
                            && !(*b.add(BUTTON_IN_LIST).cast::<bool>());
                        if (best.is_null() || ((leaves_list as i32) < (best_leaves_list as i32)))
                            || (((leaves_list as i32) == (best_leaves_list as i32))
                                && (cost < best_cost))
                        {
                            best = b;
                            best_cost = cost;
                            best_leaves_list = leaves_list;
                        }
                    }
                }
                view::advance_cursor(begin2, 184);
            }
        }
        if best.is_null() {
            return;
        }
        ffi::basic_string_assign_2(seat.add(SEAT_FOCUS), best.add(BUTTON_ID));
        if *best.add(BUTTON_IN_LIST).cast::<bool>() {
            let list: Ptr = p.add(PANEL_LIST).wrapping_add(
                ((*best.add(BUTTON_COLUMN).cast::<u32>() as u64) as usize).wrapping_mul(16),
            );
            let scroll: Ptr = seat.add(SEAT_SCROLL).wrapping_add(
                ((*best.add(BUTTON_COLUMN).cast::<u32>() as u64) as usize).wrapping_mul(4),
            );
            let top: f32 =
                *best.add(BUTTON_BOX).add(BOX_Y).cast::<f32>() - *list.add(BOX_Y).cast::<f32>();
            let bottom: f32 = top + *best.add(BUTTON_BOX).add(BOX_H).cast::<f32>();
            if top < *scroll.cast::<f32>() {
                *scroll.cast::<f32>() = top;
            } else {
                if bottom > (*scroll.cast::<f32>() + *list.add(BOX_H).cast::<f32>()) {
                    {
                        *scroll.cast::<f32>() = crate::math::scalar::maximum::<f32>(
                            top,
                            bottom - *list.add(BOX_H).cast::<f32>(),
                        );
                    }
                }
            }
        }
    }
}

// ProgressionUI::(anonymous namespace)::shop
pub(crate) unsafe extern "C" fn progression_ui_anonymous_namespace_shop(
    draw: Ptr,
    player: Ptr,
    view: Ptr,
    area: Ptr,
    seat: Ptr,
    input: Ptr,
    mouse_owner: bool,
    now: f64,
    audit: Ptr,
) {
    unsafe {
        let p_storage = std::pin::pin!(Storage::<232>::new(Some(ffi::drop_panel)));
        let p = {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            p_storage.create(|dst| {
                progression_ui_anonymous_namespace_build_panel(
                    dst,
                    seat,
                    tmp.create(|dst| {
                        copy_bytes(area, dst, 16);
                    }),
                    player,
                    view,
                    mouse_owner,
                );
            })
        };
        let s: f32 = *p.add(PANEL_SCALE).cast::<f32>();
        if (ffi::progression_ui_anonymous_namespace_selected(p, seat.add(SEAT_FOCUS))).is_null() {
            ffi::basic_string_assign(seat.add(SEAT_FOCUS), c_text(c"ready"));
            {
                let range3: Ptr = p.add(PANEL_BUTTONS);
                let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin3 = begin3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<184>(range3).first);
                });
                let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                let end3 = end3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<184>(range3).last);
                });
                'cycle_1: while view::cursor(begin3) != view::cursor(end3) {
                    {
                        let b: Ptr = view::cursor(begin3);
                        {
                            if *b.add(BUTTON_IN_LIST).cast::<bool>()
                                && (ffi::basic_string_compare(
                                    b.add(BUTTON_ID),
                                    0i32 as u64,
                                    8i32 as u64,
                                    c_text(c"heading_"),
                                ) != 0i32)
                            {
                                ffi::basic_string_assign_2(seat.add(SEAT_FOCUS), b.add(BUTTON_ID));
                                break 'cycle_1;
                            }
                        }
                    }
                    view::advance_cursor(begin3, 184);
                }
            }
        }
        let hover_mouse: bool = {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            mouse_owner
                && ffi::box_contains(
                    area,
                    tmp_2.create(|dst| {
                        dst.cast::<[f32; 2]>()
                            .write(crate::gui::controls::pointer());
                    }),
                )
        };
        let old_focus: Ptr =
            ffi::progression_ui_anonymous_namespace_selected(p, seat.add(SEAT_FOCUS));
        let focused_column: u32 =
            if !old_focus.is_null() && *old_focus.add(BUTTON_IN_LIST).cast::<bool>() {
                *old_focus.add(BUTTON_COLUMN).cast::<u32>()
            } else {
                0i32 as u32
            };
        let previous_scroll: f32 = *(seat
            .add(SEAT_SCROLL)
            .wrapping_add(((focused_column as u64) as usize).wrapping_mul(4)))
        .cast::<f32>();
        let scroll_axis: f32 =
            ffi::progression_ui_anonymous_namespace_input_depth(input, c_text(c"menu_scroll_down"))
                - ffi::progression_ui_anonymous_namespace_input_depth(
                    input,
                    c_text(c"menu_scroll_up"),
                );
        {
            {
                let place = seat
                    .add(SEAT_SCROLL)
                    .wrapping_add(((focused_column as u64) as usize).wrapping_mul(4));
                *place.cast::<f32>() = *place.cast::<f32>()
                    + (((scroll_axis
                        * crate::math::scalar::minimum::<f32>(
                            crate::gui::controls::with(|ui| ui.state.io.delta_time),
                            0.1_f32,
                        ))
                        * 600_f32)
                        * s);
            };
        }
        if !(ffi::im_gui_is_mouse_down(IM_GUI_MOUSE_BUTTON_LEFT as i32)) {
            *seat.add(SEAT_DRAG_COLUMN).cast::<i32>() = 1i32.wrapping_neg();
        }
        {
            let mut c: u32 = 0i32 as u32;
            while (c as u64) < ffi::array_size_2(p.add(PANEL_LIST)) {
                {
                    let list: Ptr = p
                        .add(PANEL_LIST)
                        .wrapping_add(((c as u64) as usize).wrapping_mul(16));
                    let limit: f32 = {
                        crate::math::scalar::maximum::<f32>(
                            0.0f32,
                            *(p.add(PANEL_TOTAL)
                                .wrapping_add(((c as u64) as usize).wrapping_mul(4)))
                            .cast::<f32>()
                                - *list.add(BOX_H).cast::<f32>(),
                        )
                    };
                    if (limit > (0i32 as f32)) && (*list.add(BOX_H).cast::<f32>() > (0i32 as f32)) {
                        let thumb: f32 = {
                            crate::math::scalar::minimum::<f32>(
                                (list.add(BOX_H)).cast::<f32>().read(),
                                crate::math::scalar::maximum::<f32>(
                                    14_f32 * s,
                                    (*list.add(BOX_H).cast::<f32>()
                                        * *list.add(BOX_H).cast::<f32>())
                                        / *(p
                                            .add(PANEL_TOTAL)
                                            .wrapping_add(((c as u64) as usize).wrapping_mul(4)))
                                        .cast::<f32>(),
                                ),
                            )
                        };
                        let travel: f32 = *list.add(BOX_H).cast::<f32>() - thumb;
                        let thumb_y: f32 = *list.add(BOX_Y).cast::<f32>()
                            + ((*(seat
                                .add(SEAT_SCROLL)
                                .wrapping_add(((c as u64) as usize).wrapping_mul(4)))
                            .cast::<f32>()
                                / limit)
                                * travel);
                        let rail_storage = std::pin::pin!(Storage::<16>::new(None));
                        let rail = rail_storage.create(|dst| {
                            {
                                zero_bytes(dst, 16);
                                *dst.add(BOX_X).cast::<f32>() = (*list.add(BOX_X).cast::<f32>()
                                    + *list.add(BOX_W).cast::<f32>())
                                    - (10_f32 * s);
                                *dst.add(BOX_Y).cast::<f32>() = *list.add(BOX_Y).cast::<f32>();
                                *dst.add(BOX_W).cast::<f32>() = 10_f32 * s;
                                *dst.add(BOX_H).cast::<f32>() = *list.add(BOX_H).cast::<f32>();
                            };
                        });
                        if {
                            let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                            hover_mouse
                                && ffi::box_contains(
                                    list,
                                    tmp_8.create(|dst| {
                                        dst.cast::<[f32; 2]>()
                                            .write(crate::gui::controls::pointer());
                                    }),
                                )
                        } {
                            {
                                let place = seat
                                    .add(SEAT_SCROLL)
                                    .wrapping_add(((c as u64) as usize).wrapping_mul(4));
                                *place.cast::<f32>() = *place.cast::<f32>()
                                    - ((crate::gui::controls::with(|ui| ui.input.wheel) * 60_f32)
                                        * s);
                            };
                            if {
                                let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
                                ffi::box_contains(
                                    rail,
                                    tmp_9.create(|dst| {
                                        dst.cast::<[f32; 2]>()
                                            .write(crate::gui::controls::pointer());
                                    }),
                                ) && ffi::im_gui_is_mouse_clicked(IM_GUI_MOUSE_BUTTON_LEFT as i32)
                            } {
                                *seat.add(SEAT_DRAG_COLUMN).cast::<i32>() = c as i32;
                                *seat.add(SEAT_DRAG_OFFSET).cast::<f32>() =
                                    if (crate::gui::controls::pointer()[1] >= thumb_y)
                                        && (crate::gui::controls::pointer()[1] < (thumb_y + thumb))
                                    {
                                        crate::gui::controls::pointer()[1] - thumb_y
                                    } else {
                                        thumb * 0.5f32
                                    };
                            }
                        }
                        if (*seat.add(SEAT_DRAG_COLUMN).cast::<i32>() == (c as i32))
                            && (travel > (0i32 as f32))
                        {
                            *(seat
                                .add(SEAT_SCROLL)
                                .wrapping_add(((c as u64) as usize).wrapping_mul(4)))
                            .cast::<f32>() = (limit
                                * ((crate::gui::controls::pointer()[1]
                                    - *list.add(BOX_Y).cast::<f32>())
                                    - *seat.add(SEAT_DRAG_OFFSET).cast::<f32>()))
                                / travel;
                        }
                    }
                    {
                        *(seat
                            .add(SEAT_SCROLL)
                            .wrapping_add(((c as u64) as usize).wrapping_mul(4)))
                        .cast::<f32>() = crate::math::scalar::maximum::<f32>(
                            0.0f32,
                            crate::math::scalar::minimum::<f32>(
                                limit,
                                (seat
                                    .add(SEAT_SCROLL)
                                    .wrapping_add(((c as u64) as usize).wrapping_mul(4)))
                                .cast::<f32>()
                                .read(),
                            ),
                        );
                    }
                }
                c = c.wrapping_add(1u32);
            }
        }
        let active_list: Ptr = p
            .add(PANEL_LIST)
            .wrapping_add(((focused_column as u64) as usize).wrapping_mul(16));
        let readable_storage = std::pin::pin!(Storage::<16>::new(None));
        let readable = readable_storage.create(|dst| {
            {
                zero_bytes(dst, 16);
                *dst.add(0).cast::<Ptr>() = seat;
                *dst.add(8).cast::<Ptr>() = active_list;
            };
        });
        if (((*(seat
            .add(SEAT_SCROLL)
            .wrapping_add(((focused_column as u64) as usize).wrapping_mul(4)))
        .cast::<f32>()
            != previous_scroll)
            && !old_focus.is_null())
            && *old_focus.add(BUTTON_IN_LIST).cast::<bool>())
            && !progression_ui_anonymous_namespace_shop_readable(readable, old_focus)
        {
            let anchor: f32 = if *(seat
                .add(SEAT_SCROLL)
                .wrapping_add(((focused_column as u64) as usize).wrapping_mul(4)))
            .cast::<f32>()
                > previous_scroll
            {
                *active_list.add(BOX_Y).cast::<f32>()
            } else {
                *active_list.add(BOX_Y).cast::<f32>() + *active_list.add(BOX_H).cast::<f32>()
            };
            let mut distance: f32 = f32::MAX;
            {
                let range3_2: Ptr = p.add(PANEL_BUTTONS);
                let begin3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin3_2 = begin3_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<184>(range3_2).first);
                });
                let end3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end3_2 = end3_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<184>(range3_2).last);
                });
                while view::cursor(begin3_2) != view::cursor(end3_2) {
                    'body_3: {
                        let b_2: Ptr = view::cursor(begin3_2);
                        {
                            if ((!(*b_2.add(BUTTON_IN_LIST).cast::<bool>())
                                || (ffi::basic_string_compare(
                                    b_2.add(BUTTON_ID),
                                    0i32 as u64,
                                    8i32 as u64,
                                    c_text(c"heading_"),
                                ) == 0i32))
                                || (*b_2.add(BUTTON_COLUMN).cast::<u32>() != focused_column))
                                || !progression_ui_anonymous_namespace_shop_readable(readable, b_2)
                            {
                                break 'body_3;
                            }
                            let r_storage = std::pin::pin!(Storage::<16>::new(None));
                            let r = r_storage.create(|dst| {
                                ffi::progression_ui_anonymous_namespace_screen_box(dst, b_2, seat);
                            });
                            let d: f32 = ffi::std_abs_2(
                                (*r.add(BOX_Y).cast::<f32>()
                                    + (*r.add(BOX_H).cast::<f32>() / 2_f32))
                                    - anchor,
                            ) + (ffi::std_abs_2(
                                *r.add(BOX_X).cast::<f32>()
                                    - *old_focus.add(BUTTON_BOX).add(BOX_X).cast::<f32>(),
                            ) * 2_f32);
                            if d < distance {
                                distance = d;
                                ffi::basic_string_assign_2(
                                    seat.add(SEAT_FOCUS),
                                    b_2.add(BUTTON_ID),
                                );
                            }
                        }
                    }
                    view::advance_cursor(begin3_2, 184);
                }
            }
        }
        let stick_x: f32 =
            ffi::progression_ui_anonymous_namespace_input_depth(input, c_text(c"right"))
                - ffi::progression_ui_anonymous_namespace_input_depth(input, c_text(c"left"));
        let stick_y: f32 =
            ffi::progression_ui_anonymous_namespace_input_depth(input, c_text(c"down"))
                - ffi::progression_ui_anonymous_namespace_input_depth(input, c_text(c"up"));
        let tilt: f32 = {
            crate::math::scalar::maximum::<f32>(ffi::std_abs_2(stick_x), ffi::std_abs_2(stick_y))
        };
        if tilt < 0.3_f32 {
            *seat.add(SEAT_STICK_LATCHED).cast::<bool>() = false;
        }
        let mut dx: i32 =
            ((ffi::progression_ui_anonymous_namespace_input_depth(input, c_text(c"menu_right"))
                > 0.5f32) as i32)
                .wrapping_sub(
                    (ffi::progression_ui_anonymous_namespace_input_depth(
                        input,
                        c_text(c"menu_left"),
                    ) > 0.5f32) as i32,
                );
        let dy: i32 =
            ((ffi::progression_ui_anonymous_namespace_input_depth(input, c_text(c"menu_down"))
                > 0.5f32) as i32)
                .wrapping_sub(
                    (ffi::progression_ui_anonymous_namespace_input_depth(input, c_text(c"menu_up"))
                        > 0.5f32) as i32,
                );
        if dy != 0i32 {
            dx = 0i32;
        }
        if (dx != 0i32) || (dy != 0i32) {
            if (!(*seat.add(SEAT_OLD_DX).cast::<i32>() != 0i32)
                && !(*seat.add(SEAT_OLD_DY).cast::<i32>() != 0i32))
                || (now >= *seat.add(SEAT_NEXT_MOVE).cast::<f64>())
            {
                ffi::progression_ui_anonymous_namespace_navigate(p, seat, dx, dy);
                *seat.add(SEAT_NEXT_MOVE).cast::<f64>() = now
                    + (if (*seat.add(SEAT_OLD_DX).cast::<i32>() == dx)
                        && (*seat.add(SEAT_OLD_DY).cast::<i32>() == dy)
                    {
                        0.28_f64
                    } else {
                        0.65_f64
                    });
            }
        } else {
            if (tilt >= 0.6_f32) && !(*seat.add(SEAT_STICK_LATCHED).cast::<bool>()) {
                if ffi::std_abs_2(stick_x) > ffi::std_abs_2(stick_y) {
                    ffi::progression_ui_anonymous_namespace_navigate(
                        p,
                        seat,
                        if stick_x > (0i32 as f32) {
                            1i32
                        } else {
                            1i32.wrapping_neg()
                        },
                        0i32,
                    );
                } else {
                    ffi::progression_ui_anonymous_namespace_navigate(
                        p,
                        seat,
                        0i32,
                        if stick_y > (0i32 as f32) {
                            1i32
                        } else {
                            1i32.wrapping_neg()
                        },
                    );
                }
                *seat.add(SEAT_STICK_LATCHED).cast::<bool>() = true;
            }
        }
        *seat.add(SEAT_OLD_DX).cast::<i32>() = dx;
        *seat.add(SEAT_OLD_DY).cast::<i32>() = dy;
        let accept: bool =
            ffi::progression_ui_anonymous_namespace_input_depth(input, c_text(c"menu_return"))
                > 0.5f32;
        let back: bool =
            ffi::progression_ui_anonymous_namespace_input_depth(input, c_text(c"menu_cancel"))
                > 0.5f32;
        let keys: Ptr = ffi::input_get_keyboard(ffi::input_instance());
        let typing: bool = (ffi::is_writing_online_chat()
            || crate::gui::controls::with(|ui| ui.state.io.want_text_input))
            || (mouse_owner && ffi::keyboard_is_scancode_down(keys, SDL_SCANCODE_RETURN, KIMF_ANY));
        let shortcut: u32 = ffi::progression_ui_anonymous_namespace_shop_shortcut(
            seat,
            keys,
            mouse_owner && !typing,
        );
        let sell_floor: bool = ffi::progression_ui_anonymous_namespace_input_depth(
            input,
            c_text(c"menu_shop_sell_floor"),
        ) > 0.5f32;
        let sell_pressed: bool = !typing
            && (((shortcut as i32) == (SDL_SCANCODE_F as i32))
                || (sell_floor && !(*seat.add(SEAT_SELL_FLOOR_DOWN).cast::<bool>())));
        *seat.add(SEAT_SELL_FLOOR_DOWN).cast::<bool>() = sell_floor;
        let reserved: bool = mouse_owner
            && ((ffi::keyboard_is_scancode_down(keys, SDL_SCANCODE_RETURN, KIMF_ANY)
                || ffi::keyboard_is_scancode_down(keys, SDL_SCANCODE_KP_ENTER, KIMF_ANY))
                || ffi::keyboard_is_scancode_down(keys, SDL_SCANCODE_SPACE, KIMF_ANY));
        let accept_press: bool = (!typing && !sell_pressed)
            && (((shortcut as i32) == (SDL_SCANCODE_E as i32))
                || (((accept && !(*seat.add(SEAT_ACCEPT_DOWN).cast::<bool>())) && !reserved)
                    && ((shortcut as i32) == (SDL_SCANCODE_UNKNOWN as i32))));
        if back && !(*seat.add(SEAT_BACK_DOWN).cast::<bool>()) {
            if !(view::characters(seat.add(SEAT_SOCKET_MENU)).is_empty()) {
                ffi::basic_string_assign_2(seat.add(SEAT_FOCUS), seat.add(SEAT_SOCKET_MENU));
                ffi::basic_string_clear(seat.add(SEAT_SOCKET_MENU));
            } else {
                if *seat.add(SEAT_DROPDOWN).cast::<bool>() {
                    ffi::seat_reset_list(seat);
                    ffi::basic_string_assign(seat.add(SEAT_FOCUS), c_text(c"target"));
                } else {
                    ffi::basic_string_assign(seat.add(SEAT_FOCUS), c_text(c"ready"));
                }
            }
        }
        *seat.add(SEAT_ACCEPT_DOWN).cast::<bool>() = accept;
        *seat.add(SEAT_BACK_DOWN).cast::<bool>() = back;
        {
            let tmp_13 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_14 = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_draw_list_add_rect_filled_2(
                draw,
                tmp_13.create(|dst| {
                    ffi::box_min(dst, area);
                }),
                tmp_14.create(|dst| {
                    ffi::box_max(dst, area);
                }),
                4178777368u32,
            );
        }
        {
            let tmp_15 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_16 = std::pin::pin!(Storage::<8>::new(None));
            ffi::im_draw_list_add_line_2(
                draw,
                tmp_15.create(|dst| {
                    ffi::box_min(dst, area);
                }),
                tmp_16.create(|dst| {
                    ffi::init_im_vec2(
                        dst,
                        *area.add(BOX_X).cast::<f32>() + *area.add(BOX_W).cast::<f32>(),
                        *area.add(BOX_Y).cast::<f32>(),
                    );
                }),
                4285516281u32,
                crate::math::scalar::maximum::<f32>(1.0f32, s),
            );
        }
        let title_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let title = title_storage.create(|dst| {
            ffi::init_basic_string(dst, c_text(c"Upgrade shop"));
        });
        if !(ffi::value_as_bool(ffi::value_at(view, c_text(c"shop_enabled")))) {
            ffi::basic_string_assign(
                title,
                if ffi::value_as_bool(ffi::value_at(view, c_text(c"can_loop"))) {
                    c_text(c"Campaign complete")
                } else {
                    c_text(c"Waiting for players")
                },
            );
        }
        let purchase: u32 = ffi::value_as_u_int(ffi::value_at(view, c_text(c"purchase_serial")));
        if purchase != *seat.add(SEAT_PURCHASE_SERIAL).cast::<u32>() {
            *seat.add(SEAT_PURCHASE_SERIAL).cast::<u32>() = purchase;
            *seat.add(SEAT_PURCHASE_UNTIL).cast::<f64>() = if purchase != 0u32 {
                now + 2.5f64
            } else {
                0i32 as f64
            };
        }
        ffi::progression_ui_anonymous_namespace_paint_heading(draw, p.add(PANEL_HEADING));
        let seconds: i32 = ffi::value_as_int(ffi::value_at(view, c_text(c"seconds_left")));
        let clock_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let clock = {
            let tmp_18 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            clock_storage.create(|dst| {
                (if seconds >= 0i32 {
                    ffi::std_add(
                        dst,
                        tmp_18.create(|dst| {
                            ffi::std_to_string_2(dst, seconds);
                        }),
                        c_text(c"s"),
                    )
                } else {
                    ffi::init_basic_string(dst, c_text(c""))
                });
            })
        };
        {
            let tmp_19 = std::pin::pin!(Storage::<16>::new(None));
            let tmp_20 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_21 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_22 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::progression_ui_anonymous_namespace_label(
                draw,
                tmp_19.create(|dst| {
                    {
                        zero_bytes(dst, 16);
                        *dst.add(BOX_X).cast::<f32>() =
                            *p.add(PANEL_HEADING).add(BOX_X).cast::<f32>();
                        *dst.add(BOX_Y).cast::<f32>() =
                            *p.add(PANEL_HEADING).add(BOX_Y).cast::<f32>();
                        *dst.add(BOX_W).cast::<f32>() =
                            *p.add(PANEL_HEADING).add(BOX_W).cast::<f32>()
                                - (if view::characters(clock).is_empty() {
                                    0i32 as f32
                                } else {
                                    52_f32 * s
                                });
                        *dst.add(BOX_H).cast::<f32>() =
                            *p.add(PANEL_HEADING).add(BOX_H).cast::<f32>();
                    };
                }),
                if ffi::value_as_bool(ffi::value_at(view, c_text(c"spectating"))) {
                    tmp_20.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Shared shop  /  Host is shopping"));
                    })
                } else {
                    tmp_22.create(|dst| {
                        ffi::std_add_6(
                            dst,
                            tmp_21.create(|dst| {
                                ffi::std_add_5(dst, title, c_text(c"  /  "));
                            }),
                            player.add(PLAYER_STATE_PLAYERNAME),
                        );
                    })
                },
                25_f32 * s,
                4292209908u32,
                true,
            );
        }
        if !view::characters(clock).is_empty() {
            {
                let tmp_23 = std::pin::pin!(Storage::<16>::new(None));
                ffi::progression_ui_anonymous_namespace_label(
                    draw,
                    tmp_23.create(|dst| {
                        {
                            zero_bytes(dst, 16);
                            *dst.add(BOX_X).cast::<f32>() =
                                (*p.add(PANEL_HEADING).add(BOX_X).cast::<f32>()
                                    + *p.add(PANEL_HEADING).add(BOX_W).cast::<f32>())
                                    - (49_f32 * s);
                            *dst.add(BOX_Y).cast::<f32>() =
                                *p.add(PANEL_HEADING).add(BOX_Y).cast::<f32>();
                            *dst.add(BOX_W).cast::<f32>() = 49_f32 * s;
                            *dst.add(BOX_H).cast::<f32>() =
                                *p.add(PANEL_HEADING).add(BOX_H).cast::<f32>();
                        };
                    }),
                    clock,
                    22_f32 * s,
                    4285516281u32,
                    true,
                );
            }
        }
        if *p.add(PANEL_WALLET).add(BOX_W).cast::<f32>() != 0.0f32 {
            {
                let tmp_24 = std::pin::pin!(Storage::<16>::new(None));
                ffi::progression_ui_anonymous_namespace_balance(
                    draw,
                    seat.add(SEAT_WALLET),
                    tmp_24.create(|dst| {
                        copy_bytes(p.add(PANEL_WALLET), dst, 16);
                    }),
                    now,
                    s,
                );
            }
            {
                let tmp_25 = std::pin::pin!(Storage::<16>::new(None));
                ffi::progression_ui_anonymous_namespace_stats_column(
                    draw,
                    tmp_25.create(|dst| {
                        copy_bytes(p.add(PANEL_STATS), dst, 16);
                    }),
                    ffi::value_at(view, c_text(c"stats")),
                    s,
                );
            }
        }
        if *p.add(PANEL_COLUMNS).cast::<bool>() {
            let can_buy: bool = ffi::value_as_bool(ffi::value_at(view, c_text(c"can_buy")));
            {
                let mut c_2: i32 = 0i32;
                while c_2 <= (can_buy as i32) {
                    {
                        let list_2: Ptr = p
                            .add(PANEL_LIST)
                            .wrapping_add(((c_2 as u64) as usize).wrapping_mul(16));
                        {
                            let tmp_26 = std::pin::pin!(Storage::<16>::new(None));
                            let tmp_27 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::progression_ui_anonymous_namespace_label(
                                draw,
                                tmp_26.create(|dst| {
                                    {
                                        zero_bytes(dst, 16);
                                        *dst.add(BOX_X).cast::<f32>() =
                                            *list_2.add(BOX_X).cast::<f32>();
                                        *dst.add(BOX_Y).cast::<f32>() =
                                            *list_2.add(BOX_Y).cast::<f32>() - (23_f32 * s);
                                        *dst.add(BOX_W).cast::<f32>() =
                                            *list_2.add(BOX_W).cast::<f32>();
                                        *dst.add(BOX_H).cast::<f32>() = 23_f32 * s;
                                    };
                                }),
                                tmp_27.create(|dst| {
                                    ffi::init_basic_string(
                                        dst,
                                        if can_buy && (c_2 == 0i32) {
                                            c_text(c"Upgrades")
                                        } else {
                                            c_text(c"Equipment")
                                        },
                                    );
                                }),
                                18_f32 * s,
                                4292209908u32,
                                true,
                            );
                        }
                    }
                    c_2 = c_2.wrapping_add(1i32);
                }
            }
        }
        let mouse_delta: bool = (crate::gui::controls::pointer()[0]
            != *seat.add(SEAT_PREVIOUS_MOUSE).add(IM_VEC2_X).cast::<f32>())
            || (crate::gui::controls::pointer()[1]
                != *seat.add(SEAT_PREVIOUS_MOUSE).add(IM_VEC2_Y).cast::<f32>());
        seat.add(SEAT_PREVIOUS_MOUSE)
            .cast::<[f32; 2]>()
            .write(crate::gui::controls::pointer());
        let clicked: bool =
            mouse_owner && ffi::im_gui_is_mouse_clicked(IM_GUI_MOUSE_BUTTON_LEFT as i32);
        let mut chosen: Ptr = NULL;
        {
            let tmp_28 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_3(audit, c_text(c"visible_cards")),
                tmp_28.create(|dst| {
                    ffi::init_value_3(dst, ARRAY_VALUE);
                }),
            );
        }
        let grid: Ptr = p
            .add(PANEL_LIST)
            .wrapping_add(((0i32 as u64) as usize).wrapping_mul(16));
        if !(view::characters(p.add(PANEL_EMPTY_UPGRADES)).is_empty()) {
            let text_storage = std::pin::pin!(Storage::<16>::new(None));
            let text = text_storage.create(|dst| {
                copy_bytes(p.add(PANEL_EMPTY_TEXT), dst, 16);
            });
            {
                let place = text.add(BOX_Y);
                *place.cast::<f32>() = *place.cast::<f32>()
                    - *(seat
                        .add(SEAT_SCROLL)
                        .wrapping_add(((0i32 as u64) as usize).wrapping_mul(4)))
                    .cast::<f32>();
            };
            {
                let tmp_29 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_30 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_draw_list_push_clip_rect(
                    draw,
                    tmp_29.create(|dst| {
                        ffi::box_min(dst, grid);
                    }),
                    tmp_30.create(|dst| {
                        ffi::box_max(dst, grid);
                    }),
                    true,
                );
            }
            ffi::progression_ui_anonymous_namespace_label_3(
                draw,
                text,
                p.add(PANEL_EMPTY_UPGRADES),
                *p.add(PANEL_EMPTY_FONT_SIZE).cast::<f32>(),
                4288723140u32,
                false,
                true,
            );
            ffi::im_draw_list_pop_clip_rect(draw);
            {
                let tmp_31 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                ffi::value_assign(
                    ffi::value_at_3(audit, c_text(c"empty_upgrades")),
                    tmp_31.create(|dst| {
                        ffi::init_value_2(dst, p.add(PANEL_EMPTY_UPGRADES));
                    }),
                );
            }
        }
        if !(view::elements::<16>(p.add(PANEL_SECTIONS)).is_empty()) {
            {
                let tmp_32 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_33 = std::pin::pin!(Storage::<8>::new(None));
                ffi::im_draw_list_push_clip_rect(
                    draw,
                    tmp_32.create(|dst| {
                        ffi::box_min(dst, grid);
                    }),
                    tmp_33.create(|dst| {
                        ffi::box_max(dst, grid);
                    }),
                    true,
                );
            }
            {
                let range3_3: Ptr = p.add(PANEL_SECTIONS);
                let begin3_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin3_3 = begin3_3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<16>(range3_3).first);
                });
                let end3_3_storage = std::pin::pin!(Storage::<8>::new(None));
                let end3_3 = end3_3_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<16>(range3_3).last);
                });
                while view::cursor(begin3_3) != view::cursor(end3_3) {
                    'body_5: {
                        let section: Ptr = view::cursor(begin3_3);
                        {
                            let sy: f32 = *section.add(HEADING_Y).cast::<f32>()
                                - *(seat
                                    .add(SEAT_SCROLL)
                                    .wrapping_add(((0i32 as u64) as usize).wrapping_mul(4)))
                                .cast::<f32>();
                            {
                                let tmp_34 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_append(
                                    ffi::value_at_3(audit, c_text(c"sections")),
                                    tmp_34.create(|dst| {
                                        ffi::init_value(
                                            dst,
                                            *section.add(HEADING_TITLE).cast::<Ptr>(),
                                        );
                                    }),
                                );
                            }
                            if ((sy + (25_f32 * s)) <= *grid.add(BOX_Y).cast::<f32>())
                                || (sy
                                    >= (*grid.add(BOX_Y).cast::<f32>()
                                        + *grid.add(BOX_H).cast::<f32>()))
                            {
                                break 'body_5;
                            }
                            {
                                let tmp_35 = std::pin::pin!(Storage::<16>::new(None));
                                let tmp_36 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::progression_ui_anonymous_namespace_label(
                                    draw,
                                    tmp_35.create(|dst| {
                                        {
                                            zero_bytes(dst, 16);
                                            *dst.add(BOX_X).cast::<f32>() =
                                                *grid.add(BOX_X).cast::<f32>();
                                            *dst.add(BOX_Y).cast::<f32>() = sy;
                                            *dst.add(BOX_W).cast::<f32>() =
                                                *grid.add(BOX_W).cast::<f32>() - (12_f32 * s);
                                            *dst.add(BOX_H).cast::<f32>() = 24_f32 * s;
                                        };
                                    }),
                                    tmp_36.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            *section.add(HEADING_TITLE).cast::<Ptr>(),
                                        );
                                    }),
                                    17_f32 * s,
                                    4292209908u32,
                                    true,
                                );
                            }
                            let left: f32 = {
                                let tmp_37 = std::pin::pin!(Storage::<8>::new(None));
                                (*grid.add(BOX_X).cast::<f32>()
                                    + *((tmp_37.create(|dst| {
                                        ffi::im_font_calc_text_size_a(
                                            dst,
                                            ffi::progression_ui_anonymous_namespace_font(true),
                                            17_f32 * s,
                                            10000_f32,
                                            0i32 as f32,
                                            *section.add(HEADING_TITLE).cast::<Ptr>(),
                                        );
                                    }))
                                    .add(IM_VEC2_X))
                                    .cast::<f32>())
                                    + (8_f32 * s)
                            };
                            {
                                let tmp_38 = std::pin::pin!(Storage::<8>::new(None));
                                let tmp_39 = std::pin::pin!(Storage::<8>::new(None));
                                ffi::im_draw_list_add_line_2(
                                    draw,
                                    tmp_38.create(|dst| {
                                        ffi::init_im_vec2(dst, left, sy + (11_f32 * s));
                                    }),
                                    tmp_39.create(|dst| {
                                        ffi::init_im_vec2(
                                            dst,
                                            (*grid.add(BOX_X).cast::<f32>()
                                                + *grid.add(BOX_W).cast::<f32>())
                                                - (12_f32 * s),
                                            sy + (11_f32 * s),
                                        );
                                    }),
                                    (((255i32 as u32).wrapping_shl(24i32 as u32)
                                        | (92i32 as u32).wrapping_shl(16i32 as u32))
                                        | (119i32 as u32).wrapping_shl(8i32 as u32))
                                        | (137i32 as u32).wrapping_shl(0i32 as u32),
                                    s,
                                );
                            }
                        }
                    }
                    view::advance_cursor(begin3_3, 16);
                }
            }
            ffi::im_draw_list_pop_clip_rect(draw);
        }
        {
            let range2: Ptr = p.add(PANEL_BUTTONS);
            let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2 = begin2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<184>(range2).first);
            });
            let end2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2 = end2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<184>(range2).last);
            });
            while view::cursor(begin2) != view::cursor(end2) {
                'body_6: {
                    let b_3: Ptr = view::cursor(begin2);
                    {
                        if !ffi::progression_ui_anonymous_namespace_visible(b_3, p, seat) {
                            break 'body_6;
                        }
                        let box_value_storage = std::pin::pin!(Storage::<16>::new(None));
                        let box_value = box_value_storage.create(|dst| {
                            ffi::progression_ui_anonymous_namespace_screen_box(dst, b_3, seat);
                        });
                        if ((*b_3.add(BUTTON_ACTION).cast::<i32>() == HEAL)
                            || (*b_3.add(BUTTON_ACTION).cast::<i32>() == READY))
                            || (*b_3.add(BUTTON_ACTION).cast::<i32>() == FORCE_FINISH)
                        {
                            {
                                let tmp_40 = std::pin::pin!(Storage::<16>::new(None));
                                let tmp_41 = std::pin::pin!(Storage::<16>::new(None));
                                let range4: Ptr = tmp_41.create(|dst| {
                                    {
                                        let items = tmp_40.create(|dst| {
                                            {
                                                zero_bytes(dst, 16);
                                                *dst.add(0).cast::<f32>() =
                                                    *box_value.add(BOX_X).cast::<f32>();
                                                *dst.add(4).cast::<f32>() =
                                                    *box_value.add(BOX_Y).cast::<f32>();
                                                *dst.add(8).cast::<f32>() =
                                                    *box_value.add(BOX_X).cast::<f32>()
                                                        + *box_value.add(BOX_W).cast::<f32>();
                                                *dst.add(12).cast::<f32>() =
                                                    *box_value.add(BOX_Y).cast::<f32>()
                                                        + *box_value.add(BOX_H).cast::<f32>();
                                            };
                                        });
                                        *dst.cast::<Ptr>() = items;
                                        *dst.add(8).cast::<usize>() = 4;
                                    };
                                });
                                let mut begin4: Ptr = ffi::initializer_list_begin_3(range4);
                                let end4: Ptr = ffi::initializer_list_end_3(range4);
                                while begin4 != end4 {
                                    {
                                        let edge: f32 = *begin4.cast::<f32>();
                                        {
                                            {
                                                let tmp_42 = std::pin::pin!(Storage::<24>::new(
                                                    Some(ffi::drop_value)
                                                ));
                                                ffi::value_append(
                                                    ffi::value_at_5(
                                                        ffi::value_at_3(
                                                            audit,
                                                            c_text(c"action_rects"),
                                                        ),
                                                        b_3.add(BUTTON_ID),
                                                    ),
                                                    tmp_42.create(|dst| {
                                                        ffi::init_value_4(dst, edge as f64);
                                                    }),
                                                );
                                            }
                                        }
                                    }
                                    begin4 = begin4.wrapping_offset((1i32 as isize) * 4);
                                }
                            }
                        }
                        if ((*b_3.add(BUTTON_ACTION).cast::<i32>() == SOCKET_MENU)
                            || (*b_3.add(BUTTON_ACTION).cast::<i32>() == EQUIP))
                            || (*b_3.add(BUTTON_ACTION).cast::<i32>() == SELL)
                        {
                            {
                                let tmp_43 = std::pin::pin!(Storage::<16>::new(None));
                                let tmp_44 = std::pin::pin!(Storage::<16>::new(None));
                                let range4_2: Ptr = tmp_44.create(|dst| {
                                    {
                                        let items = tmp_43.create(|dst| {
                                            {
                                                zero_bytes(dst, 16);
                                                *dst.add(0).cast::<f32>() =
                                                    *box_value.add(BOX_X).cast::<f32>();
                                                *dst.add(4).cast::<f32>() =
                                                    *box_value.add(BOX_Y).cast::<f32>();
                                                *dst.add(8).cast::<f32>() =
                                                    *box_value.add(BOX_X).cast::<f32>()
                                                        + *box_value.add(BOX_W).cast::<f32>();
                                                *dst.add(12).cast::<f32>() =
                                                    *box_value.add(BOX_Y).cast::<f32>()
                                                        + *box_value.add(BOX_H).cast::<f32>();
                                            };
                                        });
                                        *dst.cast::<Ptr>() = items;
                                        *dst.add(8).cast::<usize>() = 4;
                                    };
                                });
                                let mut begin4_2: Ptr = ffi::initializer_list_begin_3(range4_2);
                                let end4_2: Ptr = ffi::initializer_list_end_3(range4_2);
                                while begin4_2 != end4_2 {
                                    {
                                        let edge_2: f32 = *begin4_2.cast::<f32>();
                                        {
                                            {
                                                let tmp_45 = std::pin::pin!(Storage::<24>::new(
                                                    Some(ffi::drop_value)
                                                ));
                                                ffi::value_append(
                                                    ffi::value_at_5(
                                                        ffi::value_at_3(
                                                            audit,
                                                            c_text(c"weapon_rects"),
                                                        ),
                                                        b_3.add(BUTTON_ID),
                                                    ),
                                                    tmp_45.create(|dst| {
                                                        ffi::init_value_4(dst, edge_2 as f64);
                                                    }),
                                                );
                                            }
                                        }
                                    }
                                    begin4_2 = begin4_2.wrapping_offset((1i32 as isize) * 4);
                                }
                            }
                        }
                        if *b_3.add(BUTTON_ACTION).cast::<i32>() == EQUIP_RACE {
                            {
                                let tmp_46 = std::pin::pin!(Storage::<16>::new(None));
                                let tmp_47 = std::pin::pin!(Storage::<16>::new(None));
                                let range4_3: Ptr = tmp_47.create(|dst| {
                                    {
                                        let items = tmp_46.create(|dst| {
                                            {
                                                zero_bytes(dst, 16);
                                                *dst.add(0).cast::<f32>() =
                                                    *box_value.add(BOX_X).cast::<f32>();
                                                *dst.add(4).cast::<f32>() =
                                                    *box_value.add(BOX_Y).cast::<f32>();
                                                *dst.add(8).cast::<f32>() =
                                                    *box_value.add(BOX_X).cast::<f32>()
                                                        + *box_value.add(BOX_W).cast::<f32>();
                                                *dst.add(12).cast::<f32>() =
                                                    *box_value.add(BOX_Y).cast::<f32>()
                                                        + *box_value.add(BOX_H).cast::<f32>();
                                            };
                                        });
                                        *dst.cast::<Ptr>() = items;
                                        *dst.add(8).cast::<usize>() = 4;
                                    };
                                });
                                let mut begin4_3: Ptr = ffi::initializer_list_begin_3(range4_3);
                                let end4_3: Ptr = ffi::initializer_list_end_3(range4_3);
                                while begin4_3 != end4_3 {
                                    {
                                        let edge_3: f32 = *begin4_3.cast::<f32>();
                                        {
                                            {
                                                let tmp_48 = std::pin::pin!(Storage::<24>::new(
                                                    Some(ffi::drop_value)
                                                ));
                                                ffi::value_append(
                                                    ffi::value_at_5(
                                                        ffi::value_at_3(
                                                            audit,
                                                            c_text(c"race_rects"),
                                                        ),
                                                        b_3.add(BUTTON_ID),
                                                    ),
                                                    tmp_48.create(|dst| {
                                                        ffi::init_value_4(dst, edge_3 as f64);
                                                    }),
                                                );
                                            }
                                        }
                                    }
                                    begin4_3 = begin4_3.wrapping_offset((1i32 as isize) * 4);
                                }
                            }
                        }
                        let list_3: Ptr = p.add(PANEL_LIST).wrapping_add(
                            ((*b_3.add(BUTTON_COLUMN).cast::<u32>() as u64) as usize)
                                .wrapping_mul(16),
                        );
                        if *b_3.add(BUTTON_IN_LIST).cast::<bool>() {
                            {
                                let tmp_49 = std::pin::pin!(Storage::<8>::new(None));
                                let tmp_50 = std::pin::pin!(Storage::<8>::new(None));
                                ffi::im_draw_list_push_clip_rect(
                                    draw,
                                    tmp_49.create(|dst| {
                                        ffi::box_min(dst, list_3);
                                    }),
                                    tmp_50.create(|dst| {
                                        ffi::box_max(dst, list_3);
                                    }),
                                    true,
                                );
                            }
                        }
                        if ffi::basic_string_compare(
                            b_3.add(BUTTON_ID),
                            0i32 as u64,
                            8i32 as u64,
                            c_text(c"heading_"),
                        ) == 0i32
                        {
                            ffi::progression_ui_anonymous_namespace_label(
                                draw,
                                box_value,
                                b_3.add(BUTTON_TITLE),
                                17_f32 * s,
                                4292209908u32,
                                true,
                            );
                            {
                                let tmp_51 = std::pin::pin!(Storage::<8>::new(None));
                                let tmp_52 = std::pin::pin!(Storage::<8>::new(None));
                                ffi::im_draw_list_add_line_2(
                                    draw,
                                    tmp_51.create(|dst| {
                                        ffi::init_im_vec2(
                                            dst,
                                            *box_value.add(BOX_X).cast::<f32>(),
                                            (*box_value.add(BOX_Y).cast::<f32>()
                                                + *box_value.add(BOX_H).cast::<f32>())
                                                - (2_f32 * s),
                                        );
                                    }),
                                    tmp_52.create(|dst| {
                                        ffi::init_im_vec2(
                                            dst,
                                            *box_value.add(BOX_X).cast::<f32>()
                                                + *box_value.add(BOX_W).cast::<f32>(),
                                            (*box_value.add(BOX_Y).cast::<f32>()
                                                + *box_value.add(BOX_H).cast::<f32>())
                                                - (2_f32 * s),
                                        );
                                    }),
                                    4285516281u32,
                                    s,
                                );
                            }
                            ffi::im_draw_list_pop_clip_rect(draw);
                            break 'body_6;
                        }
                        let hovered: bool = {
                            let tmp_53 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_54 = std::pin::pin!(Storage::<8>::new(None));
                            (hover_mouse
                                && ffi::box_contains(
                                    box_value,
                                    tmp_53.create(|dst| {
                                        dst.cast::<[f32; 2]>()
                                            .write(crate::gui::controls::pointer());
                                    }),
                                ))
                                && (!(*b_3.add(BUTTON_IN_LIST).cast::<bool>())
                                    || ffi::box_contains(
                                        list_3,
                                        tmp_54.create(|dst| {
                                            dst.cast::<[f32; 2]>()
                                                .write(crate::gui::controls::pointer());
                                        }),
                                    ))
                        };
                        if hovered
                            && mouse_owner
                            && *b_3.add(BUTTON_ACTION).cast::<i32>() == SELL
                            && !view::characters(b_3.add(BUTTON_BADGE)).is_empty()
                            && ffi::im_gui_is_mouse_clicked(IM_GUI_MOUSE_BUTTON_RIGHT as i32)
                        {
                            let command =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::friendly_progression_act(
                                *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                                *b_3.add(BUTTON_TARGET).cast::<u32>(),
                                command.create(|dst| ffi::init_basic_string(dst, c_text(c"drop"))),
                                b_3.add(BUTTON_BADGE),
                            );
                            ffi::basic_string_clear(seat.add(SEAT_SOCKET_MENU));
                            ffi::basic_string_assign_2(seat.add(SEAT_FOCUS), b_3.add(BUTTON_ID));
                        }
                        if (((hovered && mouse_owner) && *b_3.add(BUTTON_ACTIVE).cast::<bool>())
                            && (*b_3.add(BUTTON_ACTION).cast::<i32>() == SOCKET_MENU))
                            && ffi::im_gui_is_mouse_clicked(IM_GUI_MOUSE_BUTTON_RIGHT as i32)
                        {
                            {
                                let tmp_55 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_56 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_57 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::friendly_progression_act(
                                    *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                                    *b_3.add(BUTTON_TARGET).cast::<u32>(),
                                    tmp_55.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"equip_slot"));
                                    }),
                                    tmp_57.create(|dst| {
                                        ffi::std_add(
                                            dst,
                                            tmp_56.create(|dst| {
                                                ffi::basic_string_substr(
                                                    dst,
                                                    b_3.add(BUTTON_ID),
                                                    7i32 as u64,
                                                    1i32 as u64,
                                                );
                                            }),
                                            c_text(c":none"),
                                        );
                                    }),
                                );
                            }
                            ffi::basic_string_clear(seat.add(SEAT_SOCKET_MENU));
                            ffi::basic_string_assign_2(seat.add(SEAT_FOCUS), b_3.add(BUTTON_ID));
                        }
                        if hovered && (mouse_delta || clicked) {
                            ffi::basic_string_assign_2(seat.add(SEAT_FOCUS), b_3.add(BUTTON_ID));
                        }
                        let focused: bool =
                            ffi::std_equal_3(seat.add(SEAT_FOCUS), b_3.add(BUTTON_ID));
                        let card: bool = *b_3.add(BUTTON_ACTION).cast::<i32>() == BUY;
                        if card || (*b_3.add(BUTTON_ACTION).cast::<i32>() == HEAL) {
                            {
                                let tmp_58 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_append(
                                    ffi::value_at_3(audit, c_text(c"visible_cards")),
                                    tmp_58.create(|dst| {
                                        ffi::init_value_2(dst, b_3.add(BUTTON_ID));
                                    }),
                                );
                            }
                        }
                        let tier = rarity(*b_3.add(BUTTON_RARITY).cast::<u32>() as i32);
                        let mut surface: u32 = if card {
                            tier.surface
                        } else {
                            if focused {
                                (((255i32 as u32).wrapping_shl(24i32 as u32)
                                    | (40i32 as u32).wrapping_shl(16i32 as u32))
                                    | (67i32 as u32).wrapping_shl(8i32 as u32))
                                    | (86i32 as u32).wrapping_shl(0i32 as u32)
                            } else {
                                (((255i32 as u32).wrapping_shl(24i32 as u32)
                                    | (34i32 as u32).wrapping_shl(16i32 as u32))
                                    | (41i32 as u32).wrapping_shl(8i32 as u32))
                                    | (47i32 as u32).wrapping_shl(0i32 as u32)
                            }
                        };
                        let mut border: u32 = if focused
                            || ffi::std_equal(b_3.add(BUTTON_BADGE), c_text(c"selected"))
                        {
                            4285516281u32
                        } else {
                            if card {
                                tier.accent
                            } else {
                                (((255i32 as u32).wrapping_shl(24i32 as u32)
                                    | (65i32 as u32).wrapping_shl(16i32 as u32))
                                    | (83i32 as u32).wrapping_shl(8i32 as u32))
                                    | (97i32 as u32).wrapping_shl(0i32 as u32)
                            }
                        };
                        if *b_3.add(BUTTON_ACTION).cast::<i32>() == HEAL {
                            surface = (((255i32 as u32).wrapping_shl(24i32 as u32)
                                | (57i32 as u32).wrapping_shl(16i32 as u32))
                                | (69i32 as u32).wrapping_shl(8i32 as u32))
                                | (40i32 as u32).wrapping_shl(0i32 as u32);
                            border = if focused {
                                4285516281u32
                            } else {
                                4287422853u32
                            };
                        }
                        if {
                            let tmp_59 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            (now < *seat.add(SEAT_PURCHASE_UNTIL).cast::<f64>())
                                && ffi::std_equal_3(
                                    b_3.add(BUTTON_ID),
                                    tmp_59.create(|dst| {
                                        ffi::value_as_string(
                                            dst,
                                            ffi::value_at(view, c_text(c"purchase_key")),
                                        );
                                    }),
                                )
                        } {
                            surface = (((255i32 as u32).wrapping_shl(24i32 as u32)
                                | (40i32 as u32).wrapping_shl(16i32 as u32))
                                | (79i32 as u32).wrapping_shl(8i32 as u32))
                                | (86i32 as u32).wrapping_shl(0i32 as u32);
                            border = 4285516281u32;
                        }
                        {
                            let tmp_60 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_61 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::im_draw_list_add_rect_filled(
                                draw,
                                tmp_60.create(|dst| {
                                    ffi::box_min(dst, box_value);
                                }),
                                tmp_61.create(|dst| {
                                    ffi::box_max(dst, box_value);
                                }),
                                surface,
                                3_f32 * s,
                            );
                        }
                        {
                            let tmp_62 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_63 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::im_draw_list_add_rect(
                                draw,
                                tmp_62.create(|dst| {
                                    ffi::box_min(dst, box_value);
                                }),
                                tmp_63.create(|dst| {
                                    ffi::box_max(dst, box_value);
                                }),
                                border,
                                3_f32 * s,
                                0i32,
                                if focused { 3_f32 * s } else { s },
                            );
                        }
                        if *b_3.add(BUTTON_TIER_TOTAL).cast::<i32>() > 1i32 {
                            {
                                let tmp_64 = std::pin::pin!(Storage::<16>::new(None));
                                ffi::progression_ui_anonymous_namespace_draw_tier_bar(
                                    draw,
                                    tmp_64.create(|dst| {
                                        {
                                            zero_bytes(dst, 16);
                                            *dst.add(BOX_X).cast::<f32>() =
                                                *box_value.add(BOX_X).cast::<f32>() + (6_f32 * s);
                                            *dst.add(BOX_Y).cast::<f32>() =
                                                (*box_value.add(BOX_Y).cast::<f32>()
                                                    + *box_value.add(BOX_H).cast::<f32>())
                                                    - (7_f32 * s);
                                            *dst.add(BOX_W).cast::<f32>() =
                                                *box_value.add(BOX_W).cast::<f32>() - (12_f32 * s);
                                            *dst.add(BOX_H).cast::<f32>() = 4_f32 * s;
                                        };
                                    }),
                                    *b_3.add(BUTTON_TIER_OWNED).cast::<i32>(),
                                    *b_3.add(BUTTON_TIER_TOTAL).cast::<i32>(),
                                    tier.accent,
                                );
                            }
                            {
                                let place = box_value.add(BOX_H);
                                *place.cast::<f32>() = *place.cast::<f32>() - (8_f32 * s);
                            };
                        }
                        let item_text: u32 = if *b_3.add(BUTTON_ACTIVE).cast::<bool>() {
                            4292209908u32
                        } else {
                            (((255i32 as u32).wrapping_shl(24i32 as u32)
                                | (108i32 as u32).wrapping_shl(16i32 as u32))
                                | (115i32 as u32).wrapping_shl(8i32 as u32))
                                | (255i32 as u32).wrapping_shl(0i32 as u32)
                        };
                        if card && *p.add(PANEL_COMPACT_CARDS).cast::<bool>() {
                            let edge_4: f32 = 5_f32 * s;
                            let icon: f32 = {
                                crate::math::scalar::minimum::<f32>(
                                    *box_value.add(BOX_H).cast::<f32>() - (2_f32 * edge_4),
                                    *box_value.add(BOX_W).cast::<f32>() * 0.25f32,
                                )
                            };
                            {
                                let tmp_67 = std::pin::pin!(Storage::<16>::new(None));
                                let tmp_68 = std::pin::pin!(Storage::<24>::new(None));
                                ffi::progression_ui_anonymous_namespace_draw_card_art(
                                    draw,
                                    tmp_67.create(|dst| {
                                        {
                                            zero_bytes(dst, 16);
                                            *dst.add(BOX_X).cast::<f32>() =
                                                *box_value.add(BOX_X).cast::<f32>() + edge_4;
                                            *dst.add(BOX_Y).cast::<f32>() =
                                                *box_value.add(BOX_Y).cast::<f32>() + edge_4;
                                            *dst.add(BOX_W).cast::<f32>() = icon;
                                            *dst.add(BOX_H).cast::<f32>() =
                                                *box_value.add(BOX_H).cast::<f32>()
                                                    - (2_f32 * edge_4);
                                        };
                                    }),
                                    tmp_68.create(|dst| {
                                        ffi::progression_ui_anonymous_namespace_card_art(
                                            dst,
                                            b_3.add(BUTTON_ID),
                                            *b_3.add(BUTTON_ARMOR_MATERIAL).cast::<i32>(),
                                        );
                                    }),
                                    tier.accent,
                                );
                            }
                            let tx: f32 =
                                (*box_value.add(BOX_X).cast::<f32>() + icon) + (2_f32 * edge_4);
                            let width: f32 =
                                (*box_value.add(BOX_W).cast::<f32>() - icon) - (3_f32 * edge_4);
                            let badge_h: f32 = 16_f32 * s;
                            let title_h: f32 =
                                (*box_value.add(BOX_H).cast::<f32>() - (2_f32 * edge_4)) - badge_h;
                            let mut title_size: f32 = 16_f32 * s;
                            while {
                                let tmp_69 = std::pin::pin!(Storage::<8>::new(None));
                                (title_size > (12_f32 * s))
                                    && (*((tmp_69.create(|dst| {
                                        ffi::im_font_calc_text_size_a(
                                            dst,
                                            ffi::progression_ui_anonymous_namespace_font(true),
                                            title_size,
                                            10000_f32,
                                            width,
                                            view::characters(b_3.add(BUTTON_TITLE)).first,
                                        );
                                    }))
                                    .add(IM_VEC2_Y))
                                    .cast::<f32>()
                                        > title_h)
                            } {
                                title_size = title_size - s;
                            }
                            {
                                let tmp_70 = std::pin::pin!(Storage::<16>::new(None));
                                ffi::progression_ui_anonymous_namespace_label_3(
                                    draw,
                                    tmp_70.create(|dst| {
                                        {
                                            zero_bytes(dst, 16);
                                            *dst.add(BOX_X).cast::<f32>() = tx;
                                            *dst.add(BOX_Y).cast::<f32>() =
                                                *box_value.add(BOX_Y).cast::<f32>() + edge_4;
                                            *dst.add(BOX_W).cast::<f32>() = width;
                                            *dst.add(BOX_H).cast::<f32>() = title_h;
                                        };
                                    }),
                                    b_3.add(BUTTON_TITLE),
                                    title_size,
                                    item_text,
                                    true,
                                    true,
                                );
                            }
                            {
                                let tmp_71 = std::pin::pin!(Storage::<16>::new(None));
                                let tmp_72 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_73 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::progression_ui_anonymous_namespace_label_2(
                                    draw,
                                    tmp_71.create(|dst| {
                                        {
                                            zero_bytes(dst, 16);
                                            *dst.add(BOX_X).cast::<f32>() = tx;
                                            *dst.add(BOX_Y).cast::<f32>() =
                                                ((*box_value.add(BOX_Y).cast::<f32>()
                                                    + *box_value.add(BOX_H).cast::<f32>())
                                                    - edge_4)
                                                    - badge_h;
                                            *dst.add(BOX_W).cast::<f32>() = width;
                                            *dst.add(BOX_H).cast::<f32>() = badge_h;
                                        };
                                    }),
                                    tmp_73.create(|dst| {
                                        ffi::std_add(
                                            dst,
                                            tmp_72.create(|dst| {
                                                ffi::std_add_5(
                                                    dst,
                                                    b_3.add(BUTTON_BADGE),
                                                    c_text(c"   "),
                                                );
                                            }),
                                            c_text(tier.name),
                                        );
                                    }),
                                    13_f32 * s,
                                    if *b_3.add(BUTTON_ACTIVE).cast::<bool>() {
                                        tier.accent
                                    } else {
                                        item_text
                                    },
                                );
                            }
                        } else {
                            if card {
                                let edge_5: f32 = 9_f32 * s;
                                let content: f32 =
                                    *box_value.add(BOX_W).cast::<f32>() - (2_f32 * edge_5);
                                let art_h: f32 = *box_value.add(BOX_H).cast::<f32>() * 0.44_f32;
                                {
                                    let tmp_74 = std::pin::pin!(Storage::<16>::new(None));
                                    let tmp_75 = std::pin::pin!(Storage::<24>::new(None));
                                    ffi::progression_ui_anonymous_namespace_draw_card_art(
                                        draw,
                                        tmp_74.create(|dst| {
                                            {
                                                zero_bytes(dst, 16);
                                                *dst.add(BOX_X).cast::<f32>() =
                                                    *box_value.add(BOX_X).cast::<f32>() + edge_5;
                                                *dst.add(BOX_Y).cast::<f32>() =
                                                    *box_value.add(BOX_Y).cast::<f32>() + edge_5;
                                                *dst.add(BOX_W).cast::<f32>() = content;
                                                *dst.add(BOX_H).cast::<f32>() = art_h;
                                            };
                                        }),
                                        tmp_75.create(|dst| {
                                            ffi::progression_ui_anonymous_namespace_card_art(
                                                dst,
                                                b_3.add(BUTTON_ID),
                                                *b_3.add(BUTTON_ARMOR_MATERIAL).cast::<i32>(),
                                            );
                                        }),
                                        tier.accent,
                                    );
                                }
                                let title_y: f32 = ((*box_value.add(BOX_Y).cast::<f32>() + edge_5)
                                    + art_h)
                                    + (4_f32 * s);
                                let footer_y: f32 = (*box_value.add(BOX_Y).cast::<f32>()
                                    + *box_value.add(BOX_H).cast::<f32>())
                                    - (32_f32 * s);
                                {
                                    let tmp_76 = std::pin::pin!(Storage::<16>::new(None));
                                    ffi::progression_ui_anonymous_namespace_label_3(
                                        draw,
                                        tmp_76.create(|dst| {
                                            {
                                                zero_bytes(dst, 16);
                                                *dst.add(BOX_X).cast::<f32>() =
                                                    *box_value.add(BOX_X).cast::<f32>() + edge_5;
                                                *dst.add(BOX_Y).cast::<f32>() = title_y;
                                                *dst.add(BOX_W).cast::<f32>() = content;
                                                *dst.add(BOX_H).cast::<f32>() = footer_y - title_y;
                                            };
                                        }),
                                        b_3.add(BUTTON_TITLE),
                                        21_f32 * s,
                                        item_text,
                                        true,
                                        true,
                                    );
                                }
                                {
                                    let tmp_77 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_78 = std::pin::pin!(Storage::<8>::new(None));
                                    ffi::im_draw_list_add_line(
                                        draw,
                                        tmp_77.create(|dst| {
                                            ffi::init_im_vec2(
                                                dst,
                                                *box_value.add(BOX_X).cast::<f32>() + edge_5,
                                                footer_y,
                                            );
                                        }),
                                        tmp_78.create(|dst| {
                                            ffi::init_im_vec2(
                                                dst,
                                                (*box_value.add(BOX_X).cast::<f32>()
                                                    + *box_value.add(BOX_W).cast::<f32>())
                                                    - edge_5,
                                                footer_y,
                                            );
                                        }),
                                        tier.accent,
                                    );
                                }
                                let badge_size: f32 = {
                                    let tmp_81 = std::pin::pin!(Storage::<8>::new(None));
                                    crate::math::scalar::minimum::<f32>(16_f32 * s, content / crate::math::scalar::maximum::<f32>(1.0f32, ((tmp_81.create(|dst|{
                                                ffi::im_font_calc_text_size_a(
                                                    dst,
                                                     ffi::progression_ui_anonymous_namespace_font(true),
                                                     1_f32,
                                                     10000_f32,
                                                     0i32 as f32,
                                                     view::characters(b_3.add(BUTTON_BADGE)).first
                                                );
                                            })).add(IM_VEC2_X)).cast::<f32>().read()))
                                };
                                let cost_w: f32 = {
                                    let tmp_83 = std::pin::pin!(Storage::<8>::new(None));
                                    *((tmp_83.create(|dst| {
                                        ffi::im_font_calc_text_size_a(
                                            dst,
                                            ffi::progression_ui_anonymous_namespace_font(true),
                                            badge_size,
                                            10000_f32,
                                            0i32 as f32,
                                            view::characters(b_3.add(BUTTON_BADGE)).first,
                                        );
                                    }))
                                    .add(IM_VEC2_X))
                                    .cast::<f32>()
                                };
                                {
                                    let tmp_84 = std::pin::pin!(Storage::<16>::new(None));
                                    ffi::progression_ui_anonymous_namespace_label(
                                        draw,
                                        tmp_84.create(|dst| {
                                            {
                                                zero_bytes(dst, 16);
                                                *dst.add(BOX_X).cast::<f32>() =
                                                    *box_value.add(BOX_X).cast::<f32>() + edge_5;
                                                *dst.add(BOX_Y).cast::<f32>() =
                                                    footer_y + (5_f32 * s);
                                                *dst.add(BOX_W).cast::<f32>() = content;
                                                *dst.add(BOX_H).cast::<f32>() = 24_f32 * s;
                                            };
                                        }),
                                        b_3.add(BUTTON_BADGE),
                                        badge_size,
                                        if *b_3.add(BUTTON_ACTIVE).cast::<bool>() {
                                            (((255i32 as u32).wrapping_shl(24i32 as u32)
                                                | (174i32 as u32).wrapping_shl(16i32 as u32))
                                                | (255i32 as u32).wrapping_shl(8i32 as u32))
                                                | (208i32 as u32).wrapping_shl(0i32 as u32)
                                        } else {
                                            item_text
                                        },
                                        true,
                                    );
                                }
                                let tier_size: f32 = {
                                    let tmp_87 = std::pin::pin!(Storage::<8>::new(None));
                                    crate::math::scalar::minimum::<f32>(13_f32 * s, ((content - cost_w) - (4_f32 * s)) / crate::math::scalar::maximum::<f32>(1.0f32, ((tmp_87.create(|dst|{
                                                ffi::im_font_calc_text_size_a(
                                                    dst,
                                                     ffi::progression_ui_anonymous_namespace_font(false),
                                                     1_f32,
                                                     10000_f32,
                                                     0i32 as f32,
                                                     c_text(tier.name)
                                                );
                                            })).add(IM_VEC2_X)).cast::<f32>().read()))
                                };
                                let tier_w: f32 = {
                                    let tmp_89 = std::pin::pin!(Storage::<8>::new(None));
                                    *((tmp_89.create(|dst| {
                                        ffi::im_font_calc_text_size_a(
                                            dst,
                                            ffi::progression_ui_anonymous_namespace_font(false),
                                            tier_size,
                                            10000_f32,
                                            0i32 as f32,
                                            c_text(tier.name),
                                        );
                                    }))
                                    .add(IM_VEC2_X))
                                    .cast::<f32>()
                                };
                                if tier_size >= (10_f32 * s) {
                                    {
                                        let tmp_90 = std::pin::pin!(Storage::<16>::new(None));
                                        let tmp_91 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::progression_ui_anonymous_namespace_label_2(
                                            draw,
                                            tmp_90.create(|dst| {
                                                {
                                                    zero_bytes(dst, 16);
                                                    *dst.add(BOX_X).cast::<f32>() =
                                                        ((*box_value.add(BOX_X).cast::<f32>()
                                                            + *box_value.add(BOX_W).cast::<f32>())
                                                            - edge_5)
                                                            - tier_w;
                                                    *dst.add(BOX_Y).cast::<f32>() =
                                                        footer_y + (6_f32 * s);
                                                    *dst.add(BOX_W).cast::<f32>() = tier_w + 1_f32;
                                                    *dst.add(BOX_H).cast::<f32>() = 24_f32 * s;
                                                };
                                            }),
                                            tmp_91.create(|dst| {
                                                ffi::init_basic_string(dst, c_text(tier.name));
                                            }),
                                            tier_size,
                                            tier.accent,
                                        );
                                    }
                                }
                            } else {
                                let edge_6: f32 = 6_f32 * s;
                                let size: f32 = {
                                    let tmp_94 = std::pin::pin!(Storage::<8>::new(None));
                                    crate::math::scalar::minimum::<f32>(18_f32 * s, (*box_value.add(BOX_W).cast::<f32>() - (2_f32 * edge_6)) / crate::math::scalar::maximum::<f32>(1.0f32, ((tmp_94.create(|dst|{
                                                ffi::im_font_calc_text_size_a(
                                                    dst,
                                                     ffi::progression_ui_anonymous_namespace_font(false),
                                                     1_f32,
                                                     10000_f32,
                                                     0i32 as f32,
                                                     view::characters(b_3.add(BUTTON_TITLE)).first
                                                );
                                            })).add(IM_VEC2_X)).cast::<f32>().read()))
                                };
                                {
                                    let tmp_96 = std::pin::pin!(Storage::<16>::new(None));
                                    ffi::progression_ui_anonymous_namespace_label_2(
                                        draw,
                                        tmp_96.create(|dst| {
                                            {
                                                zero_bytes(dst, 16);
                                                *dst.add(BOX_X).cast::<f32>() =
                                                    *box_value.add(BOX_X).cast::<f32>() + edge_6;
                                                *dst.add(BOX_Y).cast::<f32>() =
                                                    *box_value.add(BOX_Y).cast::<f32>()
                                                        + ((*box_value.add(BOX_H).cast::<f32>()
                                                            - size)
                                                            * 0.5f32);
                                                *dst.add(BOX_W).cast::<f32>() =
                                                    *box_value.add(BOX_W).cast::<f32>()
                                                        - (2_f32 * edge_6);
                                                *dst.add(BOX_H).cast::<f32>() =
                                                    *box_value.add(BOX_H).cast::<f32>();
                                            };
                                        }),
                                        b_3.add(BUTTON_TITLE),
                                        size,
                                        if *b_3.add(BUTTON_UNAFFORDABLE).cast::<bool>() {
                                            item_text
                                        } else {
                                            if *b_3.add(BUTTON_ACTIVE).cast::<bool>() {
                                                4292209908u32
                                            } else {
                                                4288723140u32
                                            }
                                        },
                                    );
                                }
                            }
                        }
                        if *b_3.add(BUTTON_IN_LIST).cast::<bool>() {
                            ffi::im_draw_list_pop_clip_rect(draw);
                        }
                        if *b_3.add(BUTTON_ACTIVE).cast::<bool>()
                            && ((clicked && hovered) || (accept_press && focused))
                        {
                            chosen = b_3;
                        }
                    }
                }
                view::advance_cursor(begin2, 184);
            }
        }
        {
            let mut c_3: u32 = 0i32 as u32;
            while (c_3 as u64) < ffi::array_size_2(p.add(PANEL_LIST)) {
                'body_11: {
                    let list_4: Ptr = p
                        .add(PANEL_LIST)
                        .wrapping_add(((c_3 as u64) as usize).wrapping_mul(16));
                    if (*list_4.add(BOX_H).cast::<f32>() <= (0i32 as f32))
                        || (*(p
                            .add(PANEL_TOTAL)
                            .wrapping_add(((c_3 as u64) as usize).wrapping_mul(4)))
                        .cast::<f32>()
                            <= *list_4.add(BOX_H).cast::<f32>())
                    {
                        break 'body_11;
                    }
                    let thumb_2: f32 = {
                        crate::math::scalar::minimum::<f32>(
                            (list_4.add(BOX_H)).cast::<f32>().read(),
                            crate::math::scalar::maximum::<f32>(
                                14_f32 * s,
                                (*list_4.add(BOX_H).cast::<f32>()
                                    * *list_4.add(BOX_H).cast::<f32>())
                                    / *(p
                                        .add(PANEL_TOTAL)
                                        .wrapping_add(((c_3 as u64) as usize).wrapping_mul(4)))
                                    .cast::<f32>(),
                            ),
                        )
                    };
                    let y: f32 = *list_4.add(BOX_Y).cast::<f32>()
                        + ((*(seat
                            .add(SEAT_SCROLL)
                            .wrapping_add(((c_3 as u64) as usize).wrapping_mul(4)))
                        .cast::<f32>()
                            / (*(p
                                .add(PANEL_TOTAL)
                                .wrapping_add(((c_3 as u64) as usize).wrapping_mul(4)))
                            .cast::<f32>()
                                - *list_4.add(BOX_H).cast::<f32>()))
                            * (*list_4.add(BOX_H).cast::<f32>() - thumb_2));
                    {
                        let tmp_99 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_100 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::im_draw_list_add_rect_filled(
                            draw,
                            tmp_99.create(|dst| {
                                ffi::init_im_vec2(
                                    dst,
                                    (*list_4.add(BOX_X).cast::<f32>()
                                        + *list_4.add(BOX_W).cast::<f32>())
                                        - (8_f32 * s),
                                    *list_4.add(BOX_Y).cast::<f32>(),
                                );
                            }),
                            tmp_100.create(|dst| {
                                ffi::box_max(dst, list_4);
                            }),
                            (((255i32 as u32).wrapping_shl(24i32 as u32)
                                | (45i32 as u32).wrapping_shl(16i32 as u32))
                                | (50i32 as u32).wrapping_shl(8i32 as u32))
                                | (55i32 as u32).wrapping_shl(0i32 as u32),
                            3_f32 * s,
                        );
                    }
                    {
                        let tmp_101 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_102 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::im_draw_list_add_rect_filled(
                            draw,
                            tmp_101.create(|dst| {
                                ffi::init_im_vec2(
                                    dst,
                                    (*list_4.add(BOX_X).cast::<f32>()
                                        + *list_4.add(BOX_W).cast::<f32>())
                                        - (8_f32 * s),
                                    y,
                                );
                            }),
                            tmp_102.create(|dst| {
                                ffi::init_im_vec2(
                                    dst,
                                    *list_4.add(BOX_X).cast::<f32>()
                                        + *list_4.add(BOX_W).cast::<f32>(),
                                    y + thumb_2,
                                );
                            }),
                            4285516281u32,
                            3_f32 * s,
                        );
                    }
                }
                c_3 = c_3.wrapping_add(1u32);
            }
        }
        let focus: Ptr = ffi::progression_ui_anonymous_namespace_selected(p, seat.add(SEAT_FOCUS));
        if now < *seat.add(SEAT_PURCHASE_UNTIL).cast::<f64>() {
            ffi::value_assign(
                ffi::value_at_3(audit, c_text(c"highlight_purchase")),
                ffi::value_at(view, c_text(c"purchase_key")),
            );
        }
        let note_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let note = {
            let tmp_103 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            note_storage.create(|dst| {
                (if now < *seat.add(SEAT_PURCHASE_UNTIL).cast::<f64>() {
                    ffi::std_add_2(
                        dst,
                        c_text(c"Purchased  /  "),
                        tmp_103.create(|dst| {
                            ffi::value_as_string(
                                dst,
                                ffi::value_at(view, c_text(c"purchase_label")),
                            );
                        }),
                    )
                } else {
                    if *seat.add(SEAT_NOTICE_UNTIL).cast::<f64>() > now {
                        ffi::init_basic_string_3(dst, seat.add(SEAT_NOTICE))
                    } else {
                        if !focus.is_null() {
                            ffi::init_basic_string_3(dst, focus.add(BUTTON_DETAIL))
                        } else {
                            ffi::init_basic_string(dst, c_text(c""))
                        }
                    }
                });
            })
        };
        ffi::progression_ui_anonymous_namespace_label_3(
            draw,
            p.add(PANEL_NOTE),
            note,
            16_f32 * s,
            4288723140u32,
            false,
            true,
        );
        {
            let tmp_104 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_3(audit, c_text(c"focus")),
                tmp_104.create(|dst| {
                    ffi::init_value_2(dst, seat.add(SEAT_FOCUS));
                }),
            );
        }
        {
            let tmp_105 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_3(audit, c_text(c"target")),
                tmp_105.create(|dst| {
                    ffi::init_value_5(dst, *seat.add(SEAT_TARGET).cast::<u32>());
                }),
            );
        }
        {
            let tmp_106 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_3(audit, c_text(c"scroll")),
                tmp_106.create(|dst| {
                    ffi::init_value_4(
                        dst,
                        *(seat
                            .add(SEAT_SCROLL)
                            .wrapping_add(((0i32 as u64) as usize).wrapping_mul(4)))
                        .cast::<f32>() as f64,
                    );
                }),
            );
        }
        {
            let tmp_107 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_3(audit, c_text(c"equipment_scroll")),
                tmp_107.create(|dst| {
                    ffi::init_value_4(
                        dst,
                        *(seat
                            .add(SEAT_SCROLL)
                            .wrapping_add(((1i32 as u64) as usize).wrapping_mul(4)))
                        .cast::<f32>() as f64,
                    );
                }),
            );
        }
        {
            let tmp_108 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_3(audit, c_text(c"columns")),
                tmp_108.create(|dst| {
                    ffi::init_value_6(dst, *p.add(PANEL_COLUMNS).cast::<bool>());
                }),
            );
        }
        {
            let tmp_109 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_3(audit, c_text(c"page")),
                tmp_109.create(|dst| {
                    ffi::init_value(
                        dst,
                        if !(ffi::value_as_bool(ffi::value_at(view, c_text(c"shop_enabled")))) {
                            c_text(c"ready")
                        } else {
                            if *seat.add(SEAT_PAGE).cast::<i32>() == SHOP {
                                c_text(c"shop")
                            } else {
                                if *seat.add(SEAT_PAGE).cast::<i32>() == LOADOUT {
                                    c_text(c"equipment")
                                } else {
                                    c_text(c"team")
                                }
                            }
                        },
                    );
                }),
            );
        }
        {
            let tmp_110 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::value_at_3(audit, c_text(c"stats_drawn")),
                tmp_110.create(|dst| {
                    ffi::init_value_6(
                        dst,
                        *p.add(PANEL_WALLET).add(BOX_W).cast::<f32>() > (0i32 as f32),
                    );
                }),
            );
        }
        let heal: bool =
            ffi::progression_ui_anonymous_namespace_input_depth(input, c_text(c"menu_shop_heal"))
                > 0.5f32;
        let ready: bool =
            ffi::progression_ui_anonymous_namespace_input_depth(input, c_text(c"menu_shop_ready"))
                > 0.5f32;
        if ((shortcut as i32) == (SDL_SCANCODE_H as i32))
            || ((heal && !(*seat.add(SEAT_HEAL_DOWN).cast::<bool>())) && !typing)
        {
            if ffi::value_as_bool(ffi::value_at(view, c_text(c"shared"))) {
                {
                    let tmp_111 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    chosen = ffi::progression_ui_anonymous_namespace_selected(
                        p,
                        tmp_111.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"heal_all"));
                        }),
                    );
                }
            } else {
                if !(ffi::value_as_bool(ffi::value_at(view, c_text(c"spectating")))) {
                    {
                        let tmp_112 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_113 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::friendly_progression_act(
                            *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                            *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                            tmp_112.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"heal_member"));
                            }),
                            tmp_113.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c""));
                            }),
                        );
                    }
                }
            }
        }
        if ((shortcut as i32) == (SDL_SCANCODE_SPACE as i32))
            || ((ready && !(*seat.add(SEAT_READY_DOWN).cast::<bool>())) && !typing)
        {
            {
                let tmp_114 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                chosen = ffi::progression_ui_anonymous_namespace_selected(
                    p,
                    tmp_114.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"ready"));
                    }),
                );
            }
        }
        *seat.add(SEAT_HEAL_DOWN).cast::<bool>() = heal;
        *seat.add(SEAT_READY_DOWN).cast::<bool>() = ready;
        if ((sell_pressed && ffi::value_as_bool(ffi::value_at(view, c_text(c"can_sell_floor"))))
            && (ffi::value_as_int(ffi::value_at(view, c_text(c"floor_sale_count"))) > 0i32))
            && !(ffi::value_as_bool(ffi::value_at(view, c_text(c"spectating"))))
        {
            {
                let tmp_115 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_116 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::friendly_progression_act(
                    *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                    *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                    tmp_115.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"sell_floor"));
                    }),
                    tmp_116.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c""));
                    }),
                );
            }
        } else {
            if !chosen.is_null() {
                ffi::progression_ui_anonymous_namespace_dispatch(
                    chosen,
                    seat,
                    *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                    view,
                    now,
                );
            }
        }
    }
}
pub(crate) unsafe extern "C" fn progression_ui_anonymous_namespace_shop_readable(
    environment: Ptr,
    button: Ptr,
) -> bool {
    unsafe {
        let seat = *environment.add(0).cast::<Ptr>();
        let active_list = *environment.add(8).cast::<Ptr>();
        {
            let r_storage = std::pin::pin!(Storage::<16>::new(None));
            let r = r_storage.create(|dst| {
                ffi::progression_ui_anonymous_namespace_screen_box(dst, button, seat);
            });
            let exposed: f32 = {
                crate::math::scalar::minimum::<f32>(
                    *r.add(BOX_Y).cast::<f32>() + *r.add(BOX_H).cast::<f32>(),
                    *active_list.add(BOX_Y).cast::<f32>() + *active_list.add(BOX_H).cast::<f32>(),
                ) - crate::math::scalar::maximum::<f32>(
                    (r.add(BOX_Y)).cast::<f32>().read(),
                    (active_list.add(BOX_Y)).cast::<f32>().read(),
                )
            };
            exposed
                >= (crate::math::scalar::minimum::<f32>(
                    (r.add(BOX_H)).cast::<f32>().read(),
                    (active_list.add(BOX_H)).cast::<f32>().read(),
                ) * 0.5f32)
        }
    }
}

// ProgressionUI::Clear
pub(crate) unsafe extern "C" fn progression_ui_clear() {
    unsafe {
        ffi::map_clear(ffi::global_seats());
        ffi::asset_ref_clear(ffi::global_brush());
        ffi::map_clear_2(ffi::global_thumbnails());
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::global_layout(),
                tmp.create(|dst| {
                    ffi::init_value_3(dst, ARRAY_VALUE);
                }),
            );
        }
    }
}

// All coordinates are in logical window pixels. Both Survival and Arena
// pass their actual score rectangles through LayoutArenaScore.
pub(crate) unsafe fn performance_hud_position(line_height: f32) -> [f32; 2] {
    unsafe {
        let [w, h] = crate::gui::controls::display();
        let margin = 10.0;
        let width = 26.0 * line_height;
        // DrawImGui starts the frame before the level scripts draw.
        let published = *ffi::global_arena_score_frame().cast::<i32>();
        if published >= 0 && published == ffi::im_gui_get_frame_count() - 1 {
            let [x, y, sw, sh] = ffi::global_arena_score().cast::<[f32; 4]>().read();
            if x < margin + width {
                let right = x + sw + margin;
                let below = y + sh + margin;
                let stats = ffi::friendly_progression_enabled()
                    && crate::internal::config::lookup::boolean("show_stats_readout");
                let height = 3.0 * line_height + 24.0;
                // Reserve the top right for the optional scaling panel.
                let clear = if crate::internal::config::lookup::boolean("show_difficulty_readout") {
                    0.65 * w
                } else {
                    w
                };
                if right + width + margin <= clear && (below + height > h * 0.40 || stats) {
                    return [right, y];
                }
                if stats || below + height + margin > h {
                    return [
                        margin.max((w - width) * 0.5),
                        margin.max(h - height - margin),
                    ];
                }
                return [margin, below];
            }
        }
        // Leave the PvP score strip visible in narrow windows.
        [margin, if w < 2.0 * width + 600.0 { 48.0 } else { 30.0 }]
    }
}

// ProgressionUI::LayoutArenaScore
pub(crate) unsafe extern "C" fn progression_ui_layout_arena_score(
    left: f32,
    top: f32,
    width: f32,
    height: f32,
) -> crate::view::Components<2> {
    unsafe {
        let units_storage = std::pin::pin!(Storage::<8>::new(None));
        let units = units_storage.create(|dst| {
            ffi::progression_ui_anonymous_namespace_arena_units(dst);
        });
        if (((*units.add(IM_VEC2_X).cast::<f32>() <= (0i32 as f32))
            || (*units.add(IM_VEC2_Y).cast::<f32>() <= (0i32 as f32)))
            || (width <= (0i32 as f32)))
            || (height <= (0i32 as f32))
        {
            return view::Components::<2>([left, 1.0f32]);
        }
        if !ffi::friendly_progression_enabled() {
            let [sx, sy] = units.cast::<[f32; 2]>().read();
            ffi::global_arena_score().cast::<[f32; 4]>().write([
                left * sx,
                top * sy,
                width * sx,
                height * sy,
            ]);
            *ffi::global_arena_score_frame().cast::<i32>() = ffi::im_gui_get_frame_count();
            return view::Components([left, 1.0]);
        }
        let screens: u32 = {
            crate::math::scalar::maximum::<u32>(
                1u32,
                ffi::online_local_lobby_player_count(ffi::online_instance()),
            )
        };
        let area_storage = std::pin::pin!(Storage::<16>::new(None));
        let area = {
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            area_storage.create(|dst| {
                ffi::progression_ui_anonymous_namespace_gameplay_viewport(
                    dst,
                    0i32 as u32,
                    screens,
                    tmp_3.create(|dst| {
                        dst.cast::<[f32; 2]>()
                            .write(crate::gui::controls::display());
                    }),
                );
            })
        };
        let ui_scale: f32 = ffi::progression_ui_anonymous_namespace_gameplay_scale(area);
        let stats_storage = std::pin::pin!(Storage::<16>::new(None));
        let stats = stats_storage.create(|dst| {
            ffi::progression_ui_anonymous_namespace_gameplay_stats(dst, area, ui_scale);
        });
        let margin: f32 = 12.0f32 * ui_scale;
        let score_storage = std::pin::pin!(Storage::<16>::new(None));
        let score = score_storage.create(|dst| {
            {
                zero_bytes(dst, 16);
                *dst.add(BOX_X).cast::<f32>() = left * *units.add(IM_VEC2_X).cast::<f32>();
                *dst.add(BOX_Y).cast::<f32>() = top * *units.add(IM_VEC2_Y).cast::<f32>();
                *dst.add(BOX_W).cast::<f32>() = width * *units.add(IM_VEC2_X).cast::<f32>();
                *dst.add(BOX_H).cast::<f32>() = height * *units.add(IM_VEC2_Y).cast::<f32>();
            };
        });
        let mut scale: f32 = {
            let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_6 = std::pin::pin!(Storage::<16>::new(None));
            let tmp_7 = std::pin::pin!(Storage::<16>::new(None));
            ffi::std_min(tmp_7.create(|dst| {
                {
                    let items = tmp_4.create(|dst| {
                        {
                            zero_bytes(dst, 12);
                            *dst.add(0).cast::<f32>() = 1.0f32;
                            *dst.add(4).cast::<f32>() = ((*area.add(BOX_W).cast::<f32>() - margin)
                                - *score.add(BOX_X).cast::<f32>())
                                / *score.add(BOX_W).cast::<f32>();
                            *dst.add(8).cast::<f32>() =
                                (((if crate::internal::config::lookup::boolean("show_stats_readout")
                                {
                                    *stats.add(BOX_Y).cast::<f32>()
                                } else {
                                    *((tmp_6.create(|dst| {
                                        ffi::progression_ui_anonymous_namespace_gameplay_wallet(
                                            dst, area, ui_scale,
                                        );
                                    }))
                                    .add(BOX_Y))
                                    .cast::<f32>()
                                }) - margin)
                                    - *score.add(BOX_Y).cast::<f32>())
                                    / *score.add(BOX_H).cast::<f32>();
                        };
                    });
                    *dst.cast::<Ptr>() = items;
                    *dst.add(8).cast::<usize>() = 3;
                };
            }))
        };
        // In a very short split viewport, put a tall roster alongside the stats
        // before shrinking its 36px type below 13px. Keep the upper-left anchor otherwise.
        if crate::internal::config::lookup::boolean("show_stats_readout") && (scale < 0.36_f32) {
            let beside: f32 =
                (*stats.add(BOX_X).cast::<f32>() + *stats.add(BOX_W).cast::<f32>()) + margin;
            let beside_scale: f32 = {
                let tmp_9 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_10 = std::pin::pin!(Storage::<16>::new(None));
                let tmp_11 = std::pin::pin!(Storage::<16>::new(None));
                ffi::std_min(tmp_11.create(|dst| {
                    {
                        let items = tmp_9.create(|dst| {
                            {
                                zero_bytes(dst, 12);
                                *dst.add(0).cast::<f32>() = 1.0f32;
                                *dst.add(4).cast::<f32>() =
                                    ((*area.add(BOX_W).cast::<f32>() - margin) - beside)
                                        / *score.add(BOX_W).cast::<f32>();
                                *dst.add(8).cast::<f32>() = ((*((tmp_10.create(|dst| {
                                    ffi::progression_ui_anonymous_namespace_gameplay_wallet(
                                        dst, area, ui_scale,
                                    );
                                }))
                                .add(BOX_Y))
                                .cast::<f32>()
                                    - margin)
                                    - *score.add(BOX_Y).cast::<f32>())
                                    / *score.add(BOX_H).cast::<f32>();
                            };
                        });
                        *dst.cast::<Ptr>() = items;
                        *dst.add(8).cast::<usize>() = 3;
                    };
                }))
            };
            if beside_scale > scale {
                *score.add(BOX_X).cast::<f32>() = beside;
                scale = beside_scale;
            }
        }
        {
            scale = crate::math::scalar::maximum::<f32>(0.0f32, scale);
        }
        {
            let tmp_13 = std::pin::pin!(Storage::<16>::new(None));
            ffi::box_assign_2(
                ffi::global_arena_score(),
                tmp_13.create(|dst| {
                    {
                        zero_bytes(dst, 16);
                        *dst.add(BOX_X).cast::<f32>() = *score.add(BOX_X).cast::<f32>();
                        *dst.add(BOX_Y).cast::<f32>() = *score.add(BOX_Y).cast::<f32>();
                        *dst.add(BOX_W).cast::<f32>() = *score.add(BOX_W).cast::<f32>() * scale;
                        *dst.add(BOX_H).cast::<f32>() = *score.add(BOX_H).cast::<f32>() * scale;
                    };
                }),
            );
        }
        *ffi::global_arena_score_frame().cast::<i32>() = ffi::im_gui_get_frame_count();
        view::Components::<2>([
            (*score.add(BOX_X).cast::<f32>() / *units.add(IM_VEC2_X).cast::<f32>()),
            scale,
        ])
    }
}

// ProgressionUI::LayoutArenaAnnouncement
pub(crate) unsafe extern "C" fn progression_ui_layout_arena_announcement(
    top: f32,
    width: f32,
    height: f32,
) -> crate::view::Components<2> {
    unsafe {
        if !ffi::friendly_progression_enabled() {
            return view::Components([top, 1.0]);
        }
        let units_storage = std::pin::pin!(Storage::<8>::new(None));
        let units = units_storage.create(|dst| {
            ffi::progression_ui_anonymous_namespace_arena_units(dst);
        });
        if (((*units.add(IM_VEC2_X).cast::<f32>() <= (0i32 as f32))
            || (*units.add(IM_VEC2_Y).cast::<f32>() <= (0i32 as f32)))
            || (width <= (0i32 as f32)))
            || (height <= (0i32 as f32))
        {
            return view::Components::<2>([top, 1.0f32]);
        }
        let display_storage = std::pin::pin!(Storage::<8>::new(None));
        let display = display_storage.create(|dst| {
            dst.cast::<[f32; 2]>()
                .write(crate::gui::controls::display());
        });
        let mut w: f32 = width * *units.add(IM_VEC2_X).cast::<f32>();
        let h: f32 = height * *units.add(IM_VEC2_Y).cast::<f32>();
        let desired_y: f32 = top * *units.add(IM_VEC2_Y).cast::<f32>();
        let mut left: f32 = (*display.add(IM_VEC2_X).cast::<f32>() - w) / 2.0f32;
        let occupied_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
        let occupied = occupied_storage.create(|dst| {
            ffi::init_vector_3(dst);
        });
        let reserve_storage = std::pin::pin!(Storage::<24>::new(None));
        let reserve = reserve_storage.create(|dst| {
            {
                zero_bytes(dst, 24);
                *dst.add(0).cast::<Ptr>() = (&raw mut left).cast::<u8>();
                *dst.add(8).cast::<Ptr>() = (&raw mut w).cast::<u8>();
                *dst.add(16).cast::<Ptr>() = occupied;
            };
        });
        if *ffi::global_arena_score_frame().cast::<i32>() == ffi::im_gui_get_frame_count() {
            progression_ui_layout_arena_announcement_reserve(
                reserve,
                ffi::global_arena_score(),
                4.0f32,
            );
        }
        let screens: u32 = {
            crate::math::scalar::maximum::<u32>(
                1u32,
                ffi::online_local_lobby_player_count(ffi::online_instance()),
            )
        };
        {
            let mut i: u32 = 0i32 as u32;
            while i < screens {
                {
                    let area_storage = std::pin::pin!(Storage::<16>::new(None));
                    let area = {
                        let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                        area_storage.create(|dst| {
                            ffi::progression_ui_anonymous_namespace_gameplay_viewport(
                                dst,
                                i,
                                screens,
                                tmp_3.create(|dst| {
                                    copy_bytes(display, dst, 8);
                                }),
                            );
                        })
                    };
                    let scale: f32 = ffi::progression_ui_anonymous_namespace_gameplay_scale(area);
                    if crate::internal::config::lookup::boolean("show_stats_readout") {
                        {
                            let tmp_5 = std::pin::pin!(Storage::<16>::new(None));
                            progression_ui_layout_arena_announcement_reserve(
                                reserve,
                                tmp_5.create(|dst| {
                                    ffi::progression_ui_anonymous_namespace_gameplay_stats(
                                        dst, area, scale,
                                    );
                                }),
                                6_f32 * scale,
                            );
                        }
                    }
                    {
                        let tmp_6 = std::pin::pin!(Storage::<16>::new(None));
                        progression_ui_layout_arena_announcement_reserve(
                            reserve,
                            tmp_6.create(|dst| {
                                ffi::progression_ui_anonymous_namespace_gameplay_wallet(
                                    dst, area, scale,
                                );
                            }),
                            6_f32 * scale,
                        );
                    }
                }
                i = i.wrapping_add(1u32);
            }
        }
        // Fit the measured lines into the nearest free vertical interval. Prefer
        // their original size and baseline whenever there is room.
        ffi::vector_emplace_back_2(occupied, display.add(IM_VEC2_Y), display.add(IM_VEC2_Y));
        {
            let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_sort(
                tmp_7.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(occupied).first);
                }),
                tmp_8.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(occupied).last);
                }),
            );
        }
        let mut available_top: f32 = 0.0f32;
        let mut best_y: f32 = desired_y;
        let mut best_scale: f32 = 0.0f32;
        {
            let range1: Ptr = occupied;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let interval: Ptr = view::cursor(begin1);
                    {
                        let end: f32 = crate::math::scalar::minimum::<f32>(
                            (interval.add(PAIR_FIRST_3)).cast::<f32>().read(),
                            (display.add(IM_VEC2_Y)).cast::<f32>().read(),
                        );
                        if end > available_top {
                            let scale_2: f32 = {
                                crate::math::scalar::minimum::<f32>(
                                    1.0f32,
                                    (end - available_top) / h,
                                )
                            };
                            let y: f32 = {
                                crate::math::scalar::maximum::<f32>(
                                    available_top,
                                    crate::math::scalar::minimum::<f32>(
                                        desired_y,
                                        end - (h * scale_2),
                                    ),
                                )
                            };
                            if (scale_2 > best_scale)
                                || ((scale_2 == best_scale)
                                    && (ffi::std_abs_2(y - desired_y)
                                        < ffi::std_abs_2(best_y - desired_y)))
                            {
                                best_scale = scale_2;
                                best_y = y;
                            }
                        }
                        available_top = crate::math::scalar::maximum::<f32>(
                            available_top,
                            (interval.add(PAIR_SECOND_5)).cast::<f32>().read(),
                        );
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        {
            let tmp_12 = std::pin::pin!(Storage::<16>::new(None));
            ffi::box_assign_2(
                ffi::global_arena_announcement(),
                tmp_12.create(|dst| {
                    {
                        zero_bytes(dst, 16);
                        *dst.add(BOX_X).cast::<f32>() =
                            (*display.add(IM_VEC2_X).cast::<f32>() - (w * best_scale)) / 2_f32;
                        *dst.add(BOX_Y).cast::<f32>() = best_y;
                        *dst.add(BOX_W).cast::<f32>() = w * best_scale;
                        *dst.add(BOX_H).cast::<f32>() = h * best_scale;
                    };
                }),
            );
        }
        *ffi::global_arena_announcement_frame().cast::<i32>() = ffi::im_gui_get_frame_count();
        view::Components::<2>([(best_y / *units.add(IM_VEC2_Y).cast::<f32>()), best_scale])
    }
}
pub(crate) unsafe extern "C" fn progression_ui_layout_arena_announcement_reserve(
    environment: Ptr,
    box_value: Ptr,
    gap: f32,
) {
    unsafe {
        let left = *environment.add(0).cast::<Ptr>();
        let w = *environment.add(8).cast::<Ptr>();
        let occupied = *environment.add(16).cast::<Ptr>();
        {
            if (*box_value.add(BOX_X).cast::<f32>() < (*left.cast::<f32>() + *w.cast::<f32>()))
                && ((*box_value.add(BOX_X).cast::<f32>() + *box_value.add(BOX_W).cast::<f32>())
                    > *left.cast::<f32>())
            {
                {
                    let tmp = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
                    ffi::vector_emplace_back(
                        occupied,
                        tmp.put(*box_value.add(BOX_Y).cast::<f32>() - gap),
                        tmp_2.put(
                            (*box_value.add(BOX_Y).cast::<f32>()
                                + *box_value.add(BOX_H).cast::<f32>())
                                + gap,
                        ),
                    );
                }
            }
        }
    }
}

// ProgressionUI::Inspect
pub(crate) unsafe extern "C" fn progression_ui_inspect() -> Ptr {
    unsafe { ffi::global_layout() }
}

// ProgressionUI::Draw
pub(crate) unsafe extern "C" fn progression_ui_draw(engine: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
            ffi::value_assign(
                ffi::global_layout(),
                tmp.create(|dst| {
                    ffi::init_value_3(dst, ARRAY_VALUE);
                }),
            );
        }
        let online: Ptr = ffi::online_instance();
        if (!ffi::friendly_progression_enabled() || !ffi::online_is_active(online))
            || ffi::online_lobby_waiting(online)
        {
            ffi::progression_ui_clear();
            return;
        }
        if (!ffi::engine_is_level_loaded(engine) || !crate::gui::controls::initialized())
            || ffi::graphics_media_mode(ffi::graphics_instance())
        {
            {
                let range2: Ptr = ffi::global_seats();
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    ffi::map_begin_2(dst, range2);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    ffi::map_end_4(dst, range2);
                });
                while ffi::std_different_3(begin2, end2) {
                    {
                        let entry: Ptr = ffi::rb_tree_iterator_star(begin2);
                        {
                            *entry
                                .add(PAIR_SECOND_6)
                                .add(SEAT_REWARD_GENERATION)
                                .cast::<u32>() = 0i32 as u32;
                        }
                    }
                    ffi::rb_tree_iterator_next(begin2);
                }
            }
            return;
        }
        let scene: Ptr = ffi::engine_get_scene_graph(engine);
        if *((*scene.add(SCENE_GRAPH_LEVEL).cast::<Ptr>()).add(LEVEL_SHOWING_RESULTS))
            .cast::<bool>()
        {
            return;
        }
        if ffi::friendly_progression_shop_open() {
            if {
                let tmp_2 = std::pin::pin!(Storage::<4108>::new(None));
                !(ffi::asset_ref_valid(ffi::global_brush()))
                    && ffi::path_is_valid(tmp_2.create(|dst| {
                        ffi::find_file_path(
                            dst,
                            c_text(c"Data/Textures/ui/menus/main/brushStroke.png"),
                            K_ANY_PATH as i32,
                            false,
                        );
                    }))
            } {
                {
                    let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_4 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                    ffi::asset_ref_assign(
                        ffi::global_brush(),
                        tmp_4.create(|dst| {
                            ffi::asset_manager_load_sync(
                                dst,
                                ffi::engine_get_asset_manager(engine),
                                tmp_3.create(|dst| {
                                    ffi::init_basic_string(
                                        dst,
                                        c_text(c"Data/Textures/ui/menus/main/brushStroke.png"),
                                    );
                                }),
                                (((PX_NOMIPMAP as i32) | (PX_NOCONVERT as i32))
                                    | (PX_NOREDUCE as i32)) as u32,
                                0i32 as u32,
                            );
                        }),
                    );
                }
            }
            if ffi::asset_ref_valid(ffi::global_brush()) {
                ffi::textures_ensure_in_vram(ffi::textures_instance(), ffi::global_brush());
            }
        }
        let display_storage = std::pin::pin!(Storage::<8>::new(None));
        let display = display_storage.create(|dst| {
            dst.cast::<[f32; 2]>()
                .write(crate::gui::controls::display());
        });
        let draw: Ptr = ffi::im_gui_get_foreground_draw_list();
        let now: f64 = ffi::im_gui_get_time();
        let devices: Ptr = ffi::input_instance();
        let count: u32 = {
            crate::math::scalar::maximum::<u32>(1u32, ffi::online_local_lobby_player_count(online))
        };
        let present_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set)));
        let present = present_storage.create(|dst| {
            ffi::init_set(dst);
        });
        {
            let tmp_7 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
            let range1: Ptr = tmp_7.create(|dst| {
                ffi::online_get_local_player_states(dst, online);
            });
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<72>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                'body_2: {
                    let player: Ptr = view::cursor(begin1);
                    {
                        if *player.add(PLAYER_STATE_IS_BOT).cast::<bool>() {
                            break 'body_2;
                        }
                        if {
                            let tmp_8 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_9 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            (((ffi::online_is_hosting(online)
                                && crate::timeline::access() != crate::timeline::Access::Guest
                                && ffi::friendly_progression_shop_open())
                                && (ffi::online_mode_setting(
                                    online,
                                    tmp_8.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"progression_shared"));
                                    }),
                                ) != 0i32))
                                && (ffi::online_mode_setting(
                                    online,
                                    tmp_9.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"progression_shop"));
                                    }),
                                ) != 0i32))
                                && !(ffi::online_is_lobby_host(
                                    online,
                                    *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                                ))
                        } {
                            break 'body_2;
                        }
                        {
                            let tmp_10 = std::pin::pin!(Storage::<16>::new(None));
                            tmp_10.create(|dst| {
                                ffi::set_insert(dst, present, player.add(PLAYER_STATE_PLAYER_ID));
                            });
                        }
                        let seat: Ptr =
                            ffi::map_at(ffi::global_seats(), player.add(PLAYER_STATE_PLAYER_ID));
                        if *seat.add(SEAT_TARGET).cast::<u32>() == 4294967295u32 {
                            *seat.add(SEAT_TARGET).cast::<u32>() =
                                *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>();
                        }
                        let view_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                        let view = {
                            let tmp_11 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            view_storage.create(|dst| {
                                ffi::friendly_progression_view(
                                    dst,
                                    *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                                    if ffi::online_mode_setting(
                                        online,
                                        tmp_11.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                c_text(c"progression_shared"),
                                            );
                                        }),
                                    ) != 0i32
                                    {
                                        *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>()
                                    } else {
                                        *seat.add(SEAT_TARGET).cast::<u32>()
                                    },
                                );
                            })
                        };
                        if !(ffi::value_as_bool(ffi::value_at_3(view, c_text(c"enabled")))) {
                            break 'body_2;
                        }
                        // A command guest runs an authoritative local copy but
                        // watches the host's shop in shared upgrade mode.
                        let spectator: bool = ((((ffi::online_is_client(online)
                            || crate::timeline::access() == crate::timeline::Access::Guest)
                            && ffi::friendly_progression_shop_open())
                            && ffi::value_as_bool(ffi::value_at_3(view, c_text(c"shared"))))
                            && ffi::value_as_bool(ffi::value_at_3(view, c_text(c"shop_enabled"))))
                            && !(ffi::value_as_bool(ffi::value_at_3(
                                view,
                                c_text(c"reward_pending"),
                            )));
                        if spectator {
                            {
                                let tmp_12 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_assign(
                                    view,
                                    tmp_12.create(|dst| {
                                        ffi::friendly_progression_view(
                                            dst,
                                            ffi::online_lobby_host_player_id(online),
                                            ffi::online_lobby_host_player_id(online),
                                        );
                                    }),
                                );
                            }
                            {
                                let tmp_13 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_assign(
                                    ffi::value_at_3(view, c_text(c"spectating")),
                                    tmp_13.create(|dst| {
                                        ffi::init_value_6(dst, true);
                                    }),
                                );
                            }
                            {
                                let tmp_14 =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                ffi::value_assign(
                                    ffi::value_at_3(view, c_text(c"can_force_finish")),
                                    ffi::value_assign(
                                        ffi::value_at_3(view, c_text(c"can_loop")),
                                        ffi::value_assign(
                                            ffi::value_at_3(view, c_text(c"reward_pending")),
                                            tmp_14.create(|dst| {
                                                ffi::init_value_6(dst, false);
                                            }),
                                        ),
                                    ),
                                );
                            }
                        }
                        // A Survival battery's reward hand is the first part of that seat's intermission.
                        let battery_reward: bool =
                            (ffi::value_as_bool(ffi::value_at_3(view, c_text(c"shop_open")))
                                && ffi::online_is_survival_mode(online))
                                && ffi::value_as_bool(ffi::value_at_3(
                                    view,
                                    c_text(c"reward_pending"),
                                ));
                        let open: bool =
                            ffi::value_as_bool(ffi::value_at_3(view, c_text(c"shop_open")))
                                && !battery_reward;
                        let full_shop: bool = ((open && (!spectator || (count == (1i32 as u32))))
                            && ffi::value_as_bool(ffi::value_at_3(view, c_text(c"shared"))))
                            && ffi::value_as_bool(ffi::value_at_3(view, c_text(c"shop_enabled")));
                        let area_storage = std::pin::pin!(Storage::<16>::new(None));
                        let area = {
                            let tmp_17 = std::pin::pin!(Storage::<8>::new(None));
                            area_storage.create(|dst| {
                                (if full_shop {
                                    {
                                        zero_bytes(dst, 16);
                                        *dst.add(BOX_X).cast::<f32>() = 0i32 as f32;
                                        *dst.add(BOX_Y).cast::<f32>() = 0i32 as f32;
                                        *dst.add(BOX_W).cast::<f32>() =
                                            *display.add(IM_VEC2_X).cast::<f32>();
                                        *dst.add(BOX_H).cast::<f32>() =
                                            *display.add(IM_VEC2_Y).cast::<f32>();
                                    }
                                } else {
                                    ffi::progression_ui_anonymous_namespace_gameplay_viewport(
                                        dst,
                                        crate::math::scalar::maximum::<i32>(
                                            0i32,
                                            (*player.add(PLAYER_STATE_SCREEN).cast::<i32>())
                                                .wrapping_sub(1i32),
                                        ) as u32,
                                        count,
                                        tmp_17.create(|dst| {
                                            copy_bytes(display, dst, 8);
                                        }),
                                    )
                                });
                            })
                        };
                        let inset_storage = std::pin::pin!(Storage::<8>::new(None));
                        let inset = inset_storage.create(|dst| {
                            ffi::difficulty_hud_shop_inset(
                                *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                            )
                            .store(dst);
                        });
                        if !full_shop {
                            {
                                let place = area.add(BOX_W);
                                *place.cast::<f32>() =
                                    *place.cast::<f32>() - *inset.wrapping_add(0).cast::<f32>();
                            };
                        }
                        if !full_shop {
                            {
                                let place = area.add(BOX_H);
                                *place.cast::<f32>() =
                                    *place.cast::<f32>() - *inset.wrapping_add(4).cast::<f32>();
                            };
                        }
                        if (*area.add(BOX_W).cast::<f32>() < 1_f32)
                            || (*area.add(BOX_H).cast::<f32>() < 1_f32)
                        {
                            break 'body_2;
                        }
                        let actual: i32 = ffi::input_get_local_player_input_id(
                            devices,
                            *player.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>(),
                        );
                        let input: Ptr = ffi::input_get_controller(devices, actual);
                        let keyboard_owner: bool =
                            (*player.add(PLAYER_STATE_LOCAL_INDEX).cast::<u32>() as i32)
                                == ffi::input_local_keyboard_player_index(devices);
                        let personal_menu: bool =
                            !battery_reward && ffi::engine_player_has_menu(engine, actual);
                        let display_reward: bool = (((((((((!open
                            && ffi::value_as_bool(ffi::value_at_3(
                                view,
                                c_text(c"reward_pending"),
                            )))
                            && !(*engine.add(ENGINE_WAITING_FOR_INPUT).cast::<bool>()))
                            && !(*engine.add(ENGINE_PAUSED).cast::<bool>()))
                            && !personal_menu)
                            && !ffi::online_time_frozen(online))
                            && !ffi::online_coop_cutscene(online))
                            && !ffi::online_remote_cutscene_active(online))
                            && ((*((*scene.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>())
                                .add(MAP_EDITOR_STATE))
                            .cast::<u32>() as i32)
                                == (K_IN_GAME as i32)))
                            && !(ffi::level_has_script_focus(
                                *scene.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                            )))
                            && !(ffi::level_dialogue_camera_control(
                                *scene.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                            ));
                        if !display_reward {
                            *seat.add(SEAT_REWARD_GENERATION).cast::<u32>() = 0i32 as u32;
                        }
                        ffi::wallet_update(seat.add(SEAT_WALLET), view, now);
                        if open && !(*seat.add(SEAT_SHOPPING).cast::<bool>()) {
                            *seat.add(SEAT_PURCHASE_SERIAL).cast::<u32>() = 0i32 as u32;
                            *seat.add(SEAT_PURCHASE_UNTIL).cast::<f64>() = 0i32 as f64;
                            *seat.add(SEAT_NEXT_SHOP_KEY).cast::<u16>() =
                                *ffi::input_get_keyboard(devices)
                                    .add(KEYBOARD_KEYCODE_INPUT_BUFFER_SEQUENCE_COUNTER)
                                    .cast::<u16>();
                            *seat.add(SEAT_TARGET).cast::<u32>() =
                                *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>();
                            *seat.add(SEAT_PAGE).cast::<i32>() =
                                if ffi::value_as_bool(ffi::value_at_3(view, c_text(c"can_buy"))) {
                                    SHOP
                                } else {
                                    LOADOUT
                                };
                            ffi::seat_reset_list(seat);
                            *seat.add(SEAT_ACCEPT_DOWN).cast::<bool>() =
                                ffi::progression_ui_anonymous_namespace_input_depth(
                                    input,
                                    c_text(c"menu_return"),
                                ) > 0.5f32;
                            *seat.add(SEAT_HEAL_DOWN).cast::<bool>() =
                                ffi::progression_ui_anonymous_namespace_input_depth(
                                    input,
                                    c_text(c"menu_shop_heal"),
                                ) > 0.5f32;
                            *seat.add(SEAT_READY_DOWN).cast::<bool>() =
                                ffi::progression_ui_anonymous_namespace_input_depth(
                                    input,
                                    c_text(c"menu_shop_ready"),
                                ) > 0.5f32;
                            *seat.add(SEAT_SELL_FLOOR_DOWN).cast::<bool>() =
                                ffi::progression_ui_anonymous_namespace_input_depth(
                                    input,
                                    c_text(c"menu_shop_sell_floor"),
                                ) > 0.5f32;
                            *seat.add(SEAT_BACK_DOWN).cast::<bool>() =
                                ffi::progression_ui_anonymous_namespace_input_depth(
                                    input,
                                    c_text(c"menu_cancel"),
                                ) > 0.5f32;
                        }
                        *seat.add(SEAT_SHOPPING).cast::<bool>() = open;
                        let audit_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                        let audit = audit_storage.create(|dst| {
                            ffi::init_value_7(dst);
                        });
                        {
                            let tmp_18 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_3(audit, c_text(c"actor")),
                                tmp_18.create(|dst| {
                                    ffi::init_value_5(
                                        dst,
                                        *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>(),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_19 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_3(audit, c_text(c"screen")),
                                tmp_19.create(|dst| {
                                    ffi::init_value_8(
                                        dst,
                                        *player.add(PLAYER_STATE_SCREEN).cast::<i32>(),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_20 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_3(audit, c_text(c"shop")),
                                tmp_20.create(|dst| {
                                    ffi::init_value_6(dst, open);
                                }),
                            );
                        }
                        {
                            let tmp_21 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_3(audit, c_text(c"spectating")),
                                tmp_21.create(|dst| {
                                    ffi::init_value_6(dst, spectator);
                                }),
                            );
                        }
                        {
                            let tmp_22 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_3(audit, c_text(c"display_held")),
                                tmp_22.create(|dst| {
                                    ffi::init_value_4(
                                        dst,
                                        *seat.add(SEAT_WALLET).add(WALLET_HELD).cast::<f64>(),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_23 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_3(audit, c_text(c"display_pooled")),
                                tmp_23.create(|dst| {
                                    ffi::init_value_4(
                                        dst,
                                        *seat.add(SEAT_WALLET).add(WALLET_POOL).cast::<f64>(),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_24 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_3(audit, c_text(c"green_max")),
                                tmp_24.create(|dst| {
                                    ffi::init_value_4(
                                        dst,
                                        ffi::wallet_projected_held(seat.add(SEAT_WALLET)),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_25 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_3(audit, c_text(c"purple_max")),
                                tmp_25.create(|dst| {
                                    ffi::init_value_4(
                                        dst,
                                        *seat
                                            .add(SEAT_WALLET)
                                            .add(WALLET_ENCOUNTER_EXPECTED)
                                            .cast::<f64>(),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_26 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_3(audit, c_text(c"green_fraction")),
                                tmp_26.create(|dst| {
                                    ffi::init_value_4(
                                        dst,
                                        ffi::wallet_held_fraction(seat.add(SEAT_WALLET)),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_27 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                            ffi::value_assign(
                                ffi::value_at_3(audit, c_text(c"purple_fraction")),
                                tmp_27.create(|dst| {
                                    ffi::init_value_4(
                                        dst,
                                        ffi::wallet_pooled_fraction(seat.add(SEAT_WALLET)),
                                    );
                                }),
                            );
                        }
                        ffi::value_assign(
                            ffi::value_at_3(audit, c_text(c"stats")),
                            ffi::value_at_3(view, c_text(c"stats")),
                        );
                        if open {
                            let mut valid: bool = false;
                            {
                                let range3: Ptr = ffi::value_at_3(view, c_text(c"targets"));
                                let begin3_storage = std::pin::pin!(Storage::<16>::new(None));
                                let begin3 = begin3_storage.create(|dst| {
                                    ffi::value_begin_2(dst, range3);
                                });
                                let end3_storage = std::pin::pin!(Storage::<16>::new(None));
                                let end3 = end3_storage.create(|dst| {
                                    ffi::value_end_2(dst, range3);
                                });
                                while ffi::value_iterator_base_different(begin3, end3) {
                                    {
                                        let target: Ptr = ffi::value_iterator_star(begin3);
                                        {
                                            valid = ((valid as i32)
                                                | ((ffi::value_as_u_int(ffi::value_at(
                                                    target,
                                                    c_text(c"id"),
                                                )) == *seat.add(SEAT_TARGET).cast::<u32>())
                                                    as i32))
                                                != 0i32;
                                        }
                                    }
                                    ffi::value_iterator_next(begin3);
                                }
                            }
                            if !valid {
                                *seat.add(SEAT_TARGET).cast::<u32>() =
                                    *player.add(PLAYER_STATE_PLAYER_ID).cast::<u32>();
                            }
                        }
                        {
                            let tmp_28 = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_29 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::im_draw_list_push_clip_rect(
                                draw,
                                tmp_28.create(|dst| {
                                    ffi::box_min(dst, area);
                                }),
                                tmp_29.create(|dst| {
                                    ffi::box_max(dst, area);
                                }),
                                true,
                            );
                        }
                        if open {
                            {
                                let tmp_30 = std::pin::pin!(Storage::<16>::new(None));
                                ffi::progression_ui_anonymous_namespace_shop(
                                    draw,
                                    player,
                                    view,
                                    tmp_30.create(|dst| {
                                        copy_bytes(area, dst, 16);
                                    }),
                                    seat,
                                    input,
                                    keyboard_owner,
                                    now,
                                    audit,
                                );
                            }
                        } else {
                            if !(*engine.add(ENGINE_WAITING_FOR_INPUT).cast::<bool>())
                                && !personal_menu
                            {
                                let s: f32 =
                                    ffi::progression_ui_anonymous_namespace_gameplay_scale(area);
                                let wallet_storage = std::pin::pin!(Storage::<16>::new(None));
                                let wallet = wallet_storage.create(|dst| {
                                    ffi::progression_ui_anonymous_namespace_gameplay_wallet(
                                        dst, area, s,
                                    );
                                });
                                {
                                    let tmp_31 = std::pin::pin!(Storage::<16>::new(None));
                                    ffi::progression_ui_anonymous_namespace_balance(
                                        draw,
                                        seat.add(SEAT_WALLET),
                                        tmp_31.create(|dst| {
                                            copy_bytes(wallet, dst, 16);
                                        }),
                                        now,
                                        s,
                                    );
                                }
                                let stats_storage = std::pin::pin!(Storage::<16>::new(None));
                                let stats = stats_storage.create(|dst| {
                                    ffi::progression_ui_anonymous_namespace_gameplay_stats_2(
                                        dst,
                                        area,
                                        s,
                                        ffi::progression_ui_anonymous_namespace_stats_rows(
                                            ffi::value_at_3(view, c_text(c"stats")),
                                        ),
                                    );
                                });
                                if {
                                    let tmp_32 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::string_variant_to_bool(ffi::config_at(
                                        ffi::global_config(),
                                        tmp_32.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                c_text(c"show_stats_readout"),
                                            );
                                        }),
                                    ))
                                } {
                                    {
                                        let tmp_33 = std::pin::pin!(Storage::<16>::new(None));
                                        ffi::progression_ui_anonymous_namespace_stats_column_2(
                                            draw,
                                            tmp_33.create(|dst| {
                                                copy_bytes(stats, dst, 16);
                                            }),
                                            ffi::value_at_3(view, c_text(c"stats")),
                                            s,
                                            false,
                                        );
                                    }
                                }
                                if display_reward {
                                    ffi::progression_ui_anonymous_namespace_checkpoint_reward(
                                        draw,
                                        area,
                                        player,
                                        seat,
                                        view,
                                        keyboard_owner,
                                        audit,
                                    );
                                }
                                {
                                    let tmp_34 = std::pin::pin!(Storage::<16>::new(None));
                                    let tmp_35 = std::pin::pin!(Storage::<16>::new(None));
                                    let range4: Ptr = tmp_35.create(|dst| {
                                        {
                                            let items = tmp_34.create(|dst| {
                                                {
                                                    zero_bytes(dst, 16);
                                                    *dst.add(0).cast::<f32>() =
                                                        *stats.add(BOX_X).cast::<f32>();
                                                    *dst.add(4).cast::<f32>() =
                                                        *stats.add(BOX_Y).cast::<f32>();
                                                    *dst.add(8).cast::<f32>() =
                                                        *stats.add(BOX_X).cast::<f32>()
                                                            + *stats.add(BOX_W).cast::<f32>();
                                                    *dst.add(12).cast::<f32>() =
                                                        *stats.add(BOX_Y).cast::<f32>()
                                                            + *stats.add(BOX_H).cast::<f32>();
                                                };
                                            });
                                            *dst.cast::<Ptr>() = items;
                                            *dst.add(8).cast::<usize>() = 4;
                                        };
                                    });
                                    let mut begin4: Ptr = ffi::initializer_list_begin_3(range4);
                                    let end4: Ptr = ffi::initializer_list_end_3(range4);
                                    while begin4 != end4 {
                                        {
                                            let value: f32 = *begin4.cast::<f32>();
                                            {
                                                {
                                                    let tmp_36 = std::pin::pin!(
                                                        Storage::<24>::new(Some(ffi::drop_value))
                                                    );
                                                    ffi::value_append(
                                                        ffi::value_at_3(
                                                            audit,
                                                            c_text(c"stats_rect"),
                                                        ),
                                                        tmp_36.create(|dst| {
                                                            ffi::init_value_4(dst, value as f64);
                                                        }),
                                                    );
                                                }
                                            }
                                        }
                                        begin4 = begin4.wrapping_offset((1i32 as isize) * 4);
                                    }
                                }
                                if *ffi::global_arena_score_frame().cast::<i32>()
                                    == ffi::im_gui_get_frame_count()
                                {
                                    {
                                        let tmp_37 = std::pin::pin!(Storage::<16>::new(None));
                                        let tmp_38 = std::pin::pin!(Storage::<16>::new(None));
                                        let range5: Ptr = tmp_38.create(|dst| {
                                            {
                                                let items = tmp_37.create(|dst| {
                                                    {
                                                        zero_bytes(dst, 16);
                                                        *dst.add(0).cast::<f32>() =
                                                            *ffi::global_arena_score()
                                                                .add(BOX_X)
                                                                .cast::<f32>();
                                                        *dst.add(4).cast::<f32>() =
                                                            *ffi::global_arena_score()
                                                                .add(BOX_Y)
                                                                .cast::<f32>();
                                                        *dst.add(8).cast::<f32>() =
                                                            *ffi::global_arena_score()
                                                                .add(BOX_X)
                                                                .cast::<f32>()
                                                                + *ffi::global_arena_score()
                                                                    .add(BOX_W)
                                                                    .cast::<f32>();
                                                        *dst.add(12).cast::<f32>() =
                                                            *ffi::global_arena_score()
                                                                .add(BOX_Y)
                                                                .cast::<f32>()
                                                                + *ffi::global_arena_score()
                                                                    .add(BOX_H)
                                                                    .cast::<f32>();
                                                    };
                                                });
                                                *dst.cast::<Ptr>() = items;
                                                *dst.add(8).cast::<usize>() = 4;
                                            };
                                        });
                                        let mut begin5: Ptr = ffi::initializer_list_begin_3(range5);
                                        let end5: Ptr = ffi::initializer_list_end_3(range5);
                                        while begin5 != end5 {
                                            {
                                                let value_2: f32 = *begin5.cast::<f32>();
                                                {
                                                    {
                                                        let tmp_39 =
                                                            std::pin::pin!(Storage::<24>::new(
                                                                Some(ffi::drop_value,)
                                                            ));
                                                        ffi::value_append(
                                                            ffi::value_at_3(
                                                                audit,
                                                                c_text(c"arena_score_rect"),
                                                            ),
                                                            tmp_39.create(|dst| {
                                                                ffi::init_value_4(
                                                                    dst,
                                                                    value_2 as f64,
                                                                );
                                                            }),
                                                        );
                                                    }
                                                }
                                            }
                                            begin5 = begin5.wrapping_offset((1i32 as isize) * 4);
                                        }
                                    }
                                }
                                if *ffi::global_arena_announcement_frame().cast::<i32>()
                                    == ffi::im_gui_get_frame_count()
                                {
                                    {
                                        let tmp_40 = std::pin::pin!(Storage::<16>::new(None));
                                        let tmp_41 = std::pin::pin!(Storage::<16>::new(None));
                                        let range5_2: Ptr = tmp_41.create(|dst| {
                                            {
                                                let items = tmp_40.create(|dst| {
                                                    {
                                                        zero_bytes(dst, 16);
                                                        *dst.add(0).cast::<f32>() =
                                                            *ffi::global_arena_announcement()
                                                                .add(BOX_X)
                                                                .cast::<f32>();
                                                        *dst.add(4).cast::<f32>() =
                                                            *ffi::global_arena_announcement()
                                                                .add(BOX_Y)
                                                                .cast::<f32>();
                                                        *dst.add(8).cast::<f32>() =
                                                            *ffi::global_arena_announcement()
                                                                .add(BOX_X)
                                                                .cast::<f32>()
                                                                + *ffi::global_arena_announcement()
                                                                    .add(BOX_W)
                                                                    .cast::<f32>();
                                                        *dst.add(12).cast::<f32>() =
                                                            *ffi::global_arena_announcement()
                                                                .add(BOX_Y)
                                                                .cast::<f32>()
                                                                + *ffi::global_arena_announcement()
                                                                    .add(BOX_H)
                                                                    .cast::<f32>();
                                                    };
                                                });
                                                *dst.cast::<Ptr>() = items;
                                                *dst.add(8).cast::<usize>() = 4;
                                            };
                                        });
                                        let mut begin5_2: Ptr =
                                            ffi::initializer_list_begin_3(range5_2);
                                        let end5_2: Ptr = ffi::initializer_list_end_3(range5_2);
                                        while begin5_2 != end5_2 {
                                            {
                                                let value_3: f32 = *begin5_2.cast::<f32>();
                                                {
                                                    {
                                                        let tmp_42 =
                                                            std::pin::pin!(Storage::<24>::new(
                                                                Some(ffi::drop_value,)
                                                            ));
                                                        ffi::value_append(
                                                            ffi::value_at_3(
                                                                audit,
                                                                c_text(c"arena_announcement_rect"),
                                                            ),
                                                            tmp_42.create(|dst| {
                                                                ffi::init_value_4(
                                                                    dst,
                                                                    value_3 as f64,
                                                                );
                                                            }),
                                                        );
                                                    }
                                                }
                                            }
                                            begin5_2 =
                                                begin5_2.wrapping_offset((1i32 as isize) * 4);
                                        }
                                    }
                                }
                                {
                                    let tmp_43 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_44 =
                                        std::pin::pin!(Storage::<24>::new(Some(ffi::drop_value)));
                                    ffi::value_assign(
                                        ffi::value_at_3(audit, c_text(c"stats_drawn")),
                                        tmp_44.create(|dst| {
                                            ffi::init_value_6(
                                                dst,
                                                ffi::string_variant_to_bool(ffi::config_at(
                                                    ffi::global_config(),
                                                    tmp_43.create(|dst| {
                                                        ffi::init_basic_string(
                                                            dst,
                                                            c_text(c"show_stats_readout"),
                                                        );
                                                    }),
                                                )),
                                            );
                                        }),
                                    );
                                }
                            }
                        }
                        ffi::im_draw_list_pop_clip_rect(draw);
                        ffi::value_append(ffi::global_layout(), audit);
                    }
                }
                view::advance_cursor(begin1, 72);
            }
        }
        {
            let it_storage = std::pin::pin!(Storage::<8>::new(None));
            let it = it_storage.create(|dst| {
                ffi::map_begin_2(dst, ffi::global_seats());
            });
            while {
                let tmp_45 = std::pin::pin!(Storage::<8>::new(None));
                ffi::std_different_3(
                    it,
                    tmp_45.create(|dst| {
                        ffi::map_end_4(dst, ffi::global_seats());
                    }),
                )
            } {
                if !(ffi::set_count(present, ffi::rb_tree_iterator_get_2(it).add(PAIR_FIRST_4))
                    != 0u64)
                {
                    {
                        let tmp_46 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_47 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::rb_tree_iterator_assign_2(
                            it,
                            tmp_47.create(|dst| {
                                ffi::map_erase(
                                    dst,
                                    ffi::global_seats(),
                                    tmp_46.create(|dst| {
                                        copy_bytes(it, dst, 8);
                                    }),
                                );
                            }),
                        );
                    }
                } else {
                    ffi::rb_tree_iterator_next(it);
                }
            }
        }
    }
}

unsafe fn progression_ui_anonymous_namespace_default_number(output: Ptr, value: f64) -> Ptr {
    unsafe { progression_ui_anonymous_namespace_number(output, value, 2) }
}
