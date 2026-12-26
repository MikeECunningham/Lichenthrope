//! A passive overlay inside one split viewport. Drawing never captures input,
//! pauses the match or rolls a choice. Only a deliberate new button press can
//! submit a generation that was visible on the previous frame.
use super::*;
use crate::calls::with_text;
use crate::json::jsoncpp::Value;

const IVORY: u32 = 4292209908;
const GOLD: u32 = 4285516281;
const INK: u32 = 4178777368;
const MUTED: u32 = 4288723140;

// These wrappers borrow the active draw list. All coordinates and text are
// copied into the current frame before their temporary storage goes away.
struct Canvas(Ptr);
impl Canvas {
    fn fill(&self, [x, y, w, h]: HudRect, color: u32, radius: f32) {
        if w <= 0. || h <= 0. {
            return;
        }
        unsafe {
            ffi::im_draw_list_add_rect_filled(
                self.0,
                [x, y].as_mut_ptr().cast(),
                [x + w, y + h].as_mut_ptr().cast(),
                color,
                radius,
            );
        }
    }
    fn size(&self, text: &[u8], font_size: f32, heading: bool, wrap: f32) -> [f32; 2] {
        let mut out = [0.; 2];
        unsafe {
            with_text(text, |s| {
                ffi::im_font_calc_text_size_a(
                    out.as_mut_ptr().cast(),
                    ffi::progression_ui_anonymous_namespace_font(heading),
                    font_size,
                    10000.,
                    wrap,
                    view::characters(s).first,
                )
            });
        }
        out
    }
    fn label(
        &self,
        mut rect: HudRect,
        text: &[u8],
        size: f32,
        color: u32,
        heading: bool,
        wrap: bool,
    ) {
        unsafe {
            with_text(text, |s| {
                progression_ui_anonymous_namespace_label(
                    self.0,
                    rect.as_mut_ptr().cast(),
                    s,
                    size,
                    color,
                    heading,
                    wrap,
                )
            });
        }
    }
    fn direction(&self, [cx, cy]: [f32; 2], r: f32, i: usize) {
        let [a, b] = [[0., -1.], [1., 0.], [0., 1.], [-1., 0.]][i];
        unsafe {
            ffi::im_draw_list_add_triangle_filled(
                self.0,
                [cx + r * a, cy + r * b].as_mut_ptr().cast(),
                [cx - r * (a + b), cy - r * (b - a)].as_mut_ptr().cast(),
                [cx - r * (a - b), cy - r * (b + a)].as_mut_ptr().cast(),
                GOLD,
            );
        }
    }
}

pub(super) unsafe fn coin_wallet(draw: Ptr, wallet: Ptr, rect: HudRect, now: f64, s: f32) {
    let ui = Canvas(draw);
    let [left, top, width, height] = rect;
    ui.fill(rect, u32::from_le_bytes([24, 21, 19, 225]), 3.);
    let w = (width - 21. * s) * 0.5;
    let pulse = unsafe { ffi::wallet_pulse(wallet, now) };
    for (index, caption, offset, color) in [
        (
            0,
            b"Coins".as_slice(),
            WALLET_HELD,
            u32::from_le_bytes([133, 225, 140, 255]),
        ),
        (
            1,
            b"Unbanked".as_slice(),
            WALLET_POOL,
            u32::from_le_bytes([207, 158, 246, 255]),
        ),
    ] {
        let x = left + 6. * s + index as f32 * (w + 9. * s);
        let y = top + 2. * s;
        let amount = unsafe { wallet.add(offset).cast::<f64>().read() };
        let fraction = unsafe {
            if index == 0 {
                ffi::wallet_held_fraction(wallet)
            } else {
                ffi::wallet_pooled_fraction(wallet)
            }
        };
        let text = (amount.round() as i64).to_string();
        let units = ui.size(caption, 1., false, 0.)[0]
            + ui.size(text.as_bytes(), 1., true, 0.)[0] * pulse
            + if index == 0 { 1. } else { 0. };
        let size = (18. * s).min(w * 0.14).min((w - 5. * s) / units.max(1.));
        let coin = if index == 0 { size } else { 0. };
        if coin > 0. {
            ui.fill(
                [x, y + 0.15 * coin, 0.8 * coin, 0.8 * coin],
                u32::from_le_bytes([255, 220, 139, 255]),
                0.4 * coin,
            );
            ui.fill(
                [x + 0.09 * coin, y + 0.24 * coin, 0.62 * coin, 0.62 * coin],
                u32::from_le_bytes([197, 125, 45, 255]),
                0.31 * coin,
            );
            ui.fill(
                [x + 0.15 * coin, y + 0.28 * coin, 0.46 * coin, 0.46 * coin],
                GOLD,
                0.23 * coin,
            );
        }
        ui.label(
            [x + coin, y, w - coin, height],
            caption,
            size,
            color,
            false,
            false,
        );
        let prefix = coin + ui.size(caption, size, false, 0.)[0] + 5. * s;
        ui.label(
            [x + prefix, y, w - prefix, height],
            text.as_bytes(),
            size * pulse,
            color,
            true,
            false,
        );
        ui.fill(
            [x, top + height - 9. * s, w, 3. * s],
            u32::from_le_bytes([83, 75, 77, 255]),
            0.,
        );
        ui.fill(
            [x, top + height - 9. * s, w * fraction as f32, 3. * s],
            color,
            0.,
        );
    }
}

// Put the level meter next to the coin wallet, or in its place for a run
// with no shop. This is also the space reserved by the Arena score layout.
// No focus or hotkeys. This reports awards that have already been applied.
pub(super) unsafe fn chest_receipt(draw: Ptr, area: Ptr, view: Ptr, s: f32, audit: Ptr) {
    let v = unsafe { &*view.cast::<Value>() };
    let Some(rows) = v.field(b"boss_chest").elements() else {
        return;
    };
    if rows.len() == 0 {
        return;
    }
    let ui = Canvas(draw);
    let [left, y, w, h] = unsafe { area.cast::<HudRect>().read_unaligned() };
    let width = (w * 0.41).min(276. * s);
    let step = 22. * s;
    let x = left + w - width - 12. * s;
    let top = y + h * 0.20;
    ui.fill(
        [x, top, width, (rows.len() + 1) as f32 * step + 4. * s],
        INK,
        4. * s,
    );
    let caption = format!("Boss chest   +{}", v.field_int(b"boss_chest_count"));
    ui.label(
        [x + 9. * s, top + 2. * s, width - 16. * s, step],
        caption.as_bytes(),
        16. * s,
        GOLD,
        true,
        false,
    );
    for (i, row) in rows.enumerate() {
        let y = top + step * (i + 1) as f32;
        let tier = rarity(row.field_int(b"rarity").clamp(0, 4));
        let mut label = row.field_bytes(b"recipient").to_vec();
        if !label.is_empty() {
            label.extend_from_slice(b" / ");
        }
        label.extend_from_slice(row.field_bytes(b"label"));
        ui.fill(
            [x + 4. * s, y + 2. * s, 3. * s, step - 4. * s],
            tier.accent,
            0.,
        );
        ui.label(
            [x + 12. * s, y + 2. * s, width - 18. * s, step],
            &label,
            15. * s,
            IVORY,
            false,
            false,
        );
    }
    let audit = unsafe { &mut *audit.cast::<Value>() };
    *audit.member(b"boss_chest") = v.field(b"boss_chest").clone();
}

pub(super) unsafe fn balances(
    draw: Ptr,
    area: Ptr,
    wallet: Ptr,
    seat: Ptr,
    view: Ptr,
    now: f64,
    s: f32,
) {
    unsafe {
        let ui = Canvas(draw);
        let v = &*view.cast::<Value>();
        let [x, _, width, _] = area.cast::<HudRect>().read_unaligned();
        let mut rect = wallet.cast::<HudRect>().read_unaligned();
        let coins = v.field_bool(b"shop_enabled");
        if v.field_bool(b"xp_enabled") {
            if coins {
                let w = rect[2].min(width * 0.54);
                rect[0] += rect[2] - w;
                rect[2] = w;
            }
            let right = if coins {
                rect[0] - 6. * s
            } else {
                rect[0] + rect[2]
            };
            let w = (214. * s).min(right - x - 12. * s);
            let y = rect[1];
            let h = rect[3];
            let left = right - w;
            let xp = v.field(b"level_xp").number().unwrap_or_default();
            let target = v.field(b"level_target").number().unwrap_or(1.).max(1.);
            let text = format!(
                "Lv {}    {} / {} XP",
                v.field_int(b"level"),
                xp as i64,
                target as i64
            );
            ui.fill(
                [left, y, w, h],
                u32::from_le_bytes([24, 21, 19, 220]),
                3. * s,
            );
            let inner = w - 12. * s;
            let size = (17. * s).min(inner / ui.size(text.as_bytes(), 1., true, 0.)[0].max(1.));
            ui.label(
                [left + 6. * s, y + 3. * s, inner, h],
                text.as_bytes(),
                size,
                IVORY,
                true,
                false,
            );
            let bar = [left + 6. * s, y + h - 8. * s, inner, 4. * s];
            ui.fill(bar, u32::from_le_bytes([83, 75, 77, 255]), 0.);
            ui.fill(
                [
                    bar[0],
                    bar[1],
                    inner * (xp / target).clamp(0., 1.) as f32,
                    bar[3],
                ],
                GOLD,
                0.,
            );
        }
        if coins {
            ffi::progression_ui_anonymous_namespace_balance(
                draw,
                seat.add(SEAT_WALLET),
                rect.as_mut_ptr().cast(),
                now,
                s,
            );
        }
    }
}

struct Layout {
    scale: f32,
    cols: usize,
    rect: HudRect,
    card_w: f32,
}
impl Layout {
    fn new([x, y, w, h]: HudRect, n: usize, hud_scale: f32) -> Self {
        let cols = n
            .min(if w >= 820. {
                4
            } else if w >= 360. {
                2
            } else {
                1
            })
            .max(1);
        let rows = n.div_ceil(cols);
        let width = 245. * cols as f32;
        let height = 24. + 61. * rows as f32;
        let scale = (0.78 + h / 2100.)
            .min(w / (width + 24.))
            .min(h * 0.31 / height);
        let width = width * scale;
        let height = height * scale;
        Self {
            cols,
            scale,
            rect: [
                x + (w - width) * 0.5,
                y + h - 52. * hud_scale - height,
                width,
                height,
            ],
            card_w: (width - 5. * scale * (cols - 1) as f32) / cols as f32,
        }
    }
}

pub(super) unsafe fn cards(
    draw: Ptr,
    viewport: Ptr,
    view: Ptr,
    keyboard: bool,
    pad: bool,
    audit: Ptr,
) {
    unsafe {
        let ui = Canvas(draw);
        let v = &*view.cast::<Value>();
        let audit = &mut *audit.cast::<Value>();
        let Some(cards) = v.field(b"reward_cards").elements() else {
            return;
        };
        let n = cards.len().min(4);
        let hud_scale = ffi::progression_ui_anonymous_namespace_gameplay_scale(viewport);
        let Layout {
            scale: s,
            cols,
            rect: [left, top, w, h],
            card_w: cw,
        } = Layout::new(viewport.cast::<HudRect>().read_unaligned(), n, hud_scale);
        let pad_x = 6. * s;
        let right = left + w;
        let heading = 24. * s;
        ui.fill([left, top, w, heading], INK, 3. * s);
        let mut title = "Level up".to_owned();
        let name = v.field_bytes(b"level_recipient");
        if !name.is_empty() {
            title += &format!("   {}", String::from_utf8_lossy(name));
        }
        let queued = v.field_int(b"level_queue");
        if queued > 0 {
            title += &format!("   +{queued} queued");
        }
        let title_w = w - 2. * pad_x - if pad { 58. * s } else { 0. };
        ui.label(
            [left + pad_x, top + s, title_w, heading],
            title.as_bytes(),
            16. * s,
            IVORY,
            true,
            false,
        );
        if pad {
            let size = ui.size(b"D-PAD", 16. * s, true, 0.)[0] + pad_x;
            ui.label(
                [right - size, top + 3. * s, size, heading],
                b"D-PAD",
                16. * s,
                GOLD,
                true,
                false,
            );
        }
        *audit.member(b"page") = Value::string(b"reward");
        let mut bounds = Value::array();
        for pos in [left, top, right, top + h] {
            bounds.push(Value::real(f64::from(pos)));
        }
        *audit.member(b"choice_rect") = bounds;
        let mut ids = Value::array();
        for (i, card) in cards.take(n).enumerate() {
            let tier = rarity(card.field_int(b"rarity").clamp(0, 4));
            let col = if cols == 2 && i + 1 == n && i % 2 == 0 {
                0.5
            } else {
                (i % cols) as f32
            };
            let x = left + col * (cw + 5. * s);
            let y = top + heading + 5. * s + (i / cols) as f32 * 61. * s;
            let ch = 56. * s;
            let mut key = if keyboard {
                (i + 1).to_string()
            } else {
                String::new()
            };
            if pad {
                if keyboard {
                    key += " / ";
                }
                key += ["UP", "RIGHT", "DOWN", "LEFT"][i];
            }
            let arrow = if pad { 14. * s } else { 0. };
            let kw = ui.size(key.as_bytes(), 17. * s, true, 0.)[0] + 2. * pad_x + arrow;
            ui.fill([x, y, cw, ch], tier.surface, 3. * s);
            ui.fill([x, y, kw, ch], INK, 3. * s);
            ui.fill([x + kw, y, s, ch], tier.accent, 0.);
            if pad {
                ui.direction([x + pad_x + arrow * 0.5, y + ch * 0.5], 6. * s, i);
            }
            ui.label(
                [
                    x + pad_x + arrow,
                    y + (ch - 19. * s) * 0.5,
                    kw - arrow,
                    20. * s,
                ],
                key.as_bytes(),
                17. * s,
                tier.accent,
                true,
                false,
            );
            let tx = x + kw + pad_x;
            let tw = (cw - kw - 2. * pad_x).max(1.);
            let title = card.field_bytes(b"label");
            let text_y = y + pad_x;
            let name_h = ui.size(title, 16. * s, true, tw)[1];
            ui.label(
                [tx, text_y, tw, y + ch - text_y],
                title,
                16. * s,
                IVORY,
                true,
                true,
            );
            let dy = text_y + name_h + 2. * s;
            let detail = card.field_bytes(b"description");
            let available = y + ch - dy;
            if ui.size(detail, 15. * s, false, tw)[1] <= available {
                ui.label([tx, dy, tw, available], detail, 15. * s, MUTED, false, true);
            }
            ids.push(card.field(b"id").clone());
        }
        *audit.member(b"visible_cards") = ids;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn choices_fit_above_the_meters_in_each_viewport() {
        for (w, h) in [
            (300., 530.),
            (426., 240.),
            (960., 540.),
            (1920., 1080.),
            (3840., 1080.),
        ] {
            for n in 1..=4 {
                let Layout {
                    rect: [x, y, width, height],
                    ..
                } = Layout::new([640., 500., w, h], n, 0.8);
                assert!(x >= 640. && x + width <= 640. + w);
                assert!(y > 500. + h * 0.5 && y + height <= 500. + h - 40.);
            }
        }
    }
}
