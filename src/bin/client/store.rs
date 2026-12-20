//! One catalog backs hit testing, paging, gamepad and keyboard navigation.
//! Only an Order crosses the input boundary.
use super::*;
use lichenthrope::shop::{self, Offer, Order};
use overlay::{BACK, DARK, FOG, Ink, RED, SKY, WARM, WHITE, rect};
#[derive(Default)]
pub(super) struct ShopInput {
    pub visible: [bool; 2],
    pending: [Option<Action>; 2],
    cursor: [usize; 2],
    recipient: [usize; 2],
    pub block_jump: bool,
    consumed: Option<GamepadButton>,
}
fn page(split: bool) -> usize {
    if split { 6 } else { 14 }
}
fn row_rect(n: usize, y: f32) -> Rect {
    rect(214., y + 58. + n as f32 * 32., 852., 30.)
}
fn origin(h: f32, i: usize, split: bool) -> f32 {
    let half = if split { h / 2. } else { h };
    half * (i as f32 + 0.5) - (page(split) as f32 * 32. + 136.) / 2.
}
fn sharing(s: &Snapshot, ids: [Option<Id>; 2]) -> bool {
    s.rules.economy.shared
        && ids[0]
            .zip(ids[1])
            .is_none_or(|(a, b)| shop::wallet(s, a) == shop::wallet(s, b))
}
fn selected_buyer(s: &Snapshot, id: Id, index: usize) -> (Id, Id, usize) {
    let buyer = shop::wallet(s, id);
    let choices = shop::recipients(s, buyer);
    let n = choices.len().max(1);
    (buyer, choices.get(index % n).copied().unwrap_or(buyer), n)
}
fn shown(s: &Snapshot, id: Id, index: usize) -> Vec<Offer> {
    let (buyer, focus, _) = selected_buyer(s, id, index);
    shop::offers_for(s, buyer, focus)
}
fn recipient_button(y: f32) -> Rect {
    rect(213., y + 7., 326., 42.)
}
impl ShopInput {
    pub(super) fn sample(
        &mut self,
        s: &Snapshot,
        ids: [Option<Id>; 2],
        keys: &ButtonInput<KeyCode>,
        pad: Option<&Gamepad>,
    ) {
        use GamepadButton::*;
        use KeyCode::*;
        let buying = shop::enabled(s);
        let waiting = s.progression.until.is_some();
        self.visible = [
            buying && (waiting || keys.pressed(KeyB)),
            buying && ids[1].is_some() && (waiting || pad.is_some_and(|g| g.pressed(LeftThumb))),
        ];
        if sharing(s, ids) && self.visible[1] {
            self.visible = [true, false]
        }
        self.block_jump = keys.pressed(Space) && (self.block_jump || self.visible[0]);
        if self
            .consumed
            .is_some_and(|b| pad.is_none_or(|p| !p.pressed(b)))
        {
            self.consumed = None
        }
        let button = |b| pad.is_some_and(|p| p.just_pressed(b));
        let key = |k| keys.just_pressed(k);
        for (i, seat) in ids.into_iter().enumerate() {
            let Some(id) = seat else { continue };
            let mk = i == 0;
            if !self.visible[i] {
                if waiting {
                    continue;
                }
                if if mk { key(KeyX) } else { button(DPadRight) } {
                    self.pending[i] = Some(Action::Swap)
                } else if if mk { key(KeyG) } else { button(DPadDown) } {
                    self.pending[i] = Some(Action::Drop)
                }
                continue;
            }
            if (mk && key(KeyC)) || (!mk && button(North)) {
                self.recipient[i] = self.recipient[i].wrapping_add(1);
                self.cursor[i] = 0;
                if !mk {
                    self.consumed = Some(North);
                }
                continue;
            }
            let offers = shown(s, id, self.recipient[i]);
            let n = offers.len().max(1);
            let cursor = &mut self.cursor[i];
            *cursor = (*cursor).min(n - 1);
            let skip = page(ids[1].is_some() && !sharing(s, ids));
            if if mk { key(ArrowDown) } else { button(DPadDown) } {
                *cursor = (*cursor + 1) % n
            }
            if if mk { key(ArrowUp) } else { button(DPadUp) } {
                *cursor = (*cursor + n - 1) % n
            }
            if if mk {
                key(PageDown) || key(ArrowRight)
            } else {
                button(DPadRight)
            } {
                *cursor = (*cursor + skip).min(n - 1)
            }
            if if mk {
                key(PageUp) || key(ArrowLeft)
            } else {
                button(DPadLeft)
            } {
                *cursor = cursor.saturating_sub(skip)
            }
            if !shop::permission(s, id) {
                continue;
            }
            let selected = offers.get(*cursor).map(|o| o.0);
            let cmd = if mk {
                if key(Enter) {
                    selected
                } else if key(KeyH) {
                    Some(Action::Shop(Order::HealAll))
                } else if key(KeyF) {
                    Some(Action::Shop(Order::SellFloor))
                } else if key(Space) {
                    Some(Action::Shop(Order::Ready))
                } else {
                    [Digit1, Digit2, Digit3, Digit4, Digit5, Digit6]
                        .iter()
                        .position(|&k| key(k))
                        .map(|j| shop::shortcut(s, id, j))
                        .filter(|a| {
                            selected_buyer(s, id, self.recipient[i]).1 == id
                                || matches!(a, Action::Shop(Order::Choose(_)))
                        })
                }
            } else {
                [
                    (South, selected),
                    (RightTrigger2, Some(Action::Shop(Order::Ready))),
                    (LeftTrigger2, Some(Action::Shop(Order::HealAll))),
                    (West, Some(Action::Shop(Order::SellFloor))),
                ]
                .into_iter()
                .find(|&(b, _)| button(b))
                .and_then(|(b, a)| {
                    self.consumed = Some(b);
                    a
                })
            };
            if let Some(a) = cmd {
                self.pending[i] = Some(a)
            }
        }
    }
    pub(super) fn pointer(&mut self, c: &Client, h: f32, wheel: f32, click: bool, moved: bool) {
        if !self.visible[0] {
            return;
        }
        let s = c.state();
        let offers = shown(s, c.actor, self.recipient[0]);
        let n = offers.len();
        if n == 0 {
            return;
        }
        let split = c.partner.is_some() && !sharing(s, [Some(c.actor), c.partner]);
        let size = page(split);
        let y = origin(h, 0, split);
        if click
            && c.cursor
                .is_some_and(|pos| recipient_button(y).contains(pos))
            && selected_buyer(s, c.actor, 0).2 > 1
        {
            self.recipient[0] = self.recipient[0].wrapping_add(1);
            self.cursor[0] = 0;
            return;
        }
        if wheel != 0. {
            self.cursor[0] = if wheel > 0. {
                self.cursor[0].saturating_sub(1)
            } else {
                (self.cursor[0] + 1).min(n - 1)
            };
        }
        if (click || moved)
            && let Some(pos) = c.cursor
        {
            for row in 0..size {
                let idx = self.cursor[0] / size * size + row;
                if row_rect(row, y).contains(pos) && idx < n {
                    self.cursor[0] = idx;
                    if click && shop::permission(s, c.actor) {
                        self.pending[0] = Some(offers[idx].0)
                    }
                    break;
                }
            }
        }
    }
    pub(super) fn apply(&self, i: usize, input: &mut Input) {
        if self.visible[i] || (i == 1 && self.consumed.is_some()) {
            *input = Input::default()
        }
        if i == 0 && self.block_jump && input.action == Action::Jump {
            input.action = Action::Idle
        }
        if let Some(a) = self.pending[i] {
            input.action = a
        }
    }
    pub(super) fn committed(&mut self) {
        self.pending = [None, None]
    }
}
pub(super) fn paint(ink: &mut Ink, c: &Client, h: f32) {
    let s = c.state();
    let seats = [Some(c.actor), c.partner];
    let split = c.partner.is_some() && !sharing(s, seats);
    let rows = page(split);
    for (i, seat) in seats.into_iter().enumerate() {
        let Some(id) = seat else { continue };
        if !c.shop.visible[i] {
            continue;
        }
        let y = origin(h, i, split);
        let (balance, pooled) = shop::balance(s, id);
        let list = shown(s, id, c.shop.recipient[i]);
        let selected = c.shop.cursor[i].min(list.len().saturating_sub(1));
        let first = selected / rows * rows;
        let bottom = y + 58. + rows as f32 * 32.;
        ink.panel(rect(197., y, 886., bottom - y + 78.), BACK);
        ink.panel(rect(197., y, 5., 54.), WARM);
        let title = if !shop::permission(s, id) {
            "Watching team purchases"
        } else if s.rules.economy.shared {
            "Team upgrades"
        } else {
            "Upgrades"
        };
        let (buyer, focus, n) = selected_buyer(s, id, c.shop.recipient[i]);
        if n > 1 {
            let key = if i == 0 { "C" } else { "Y" };
            let label = if buyer == focus {
                "Self".to_string()
            } else {
                format!("{:?}   #{}", s.actors[&focus].race, c.shop.recipient[i] % n)
            };
            ink.panel(recipient_button(y), DARK);
            ink.text(
                222.,
                y + 16.,
                18.,
                WARM,
                format!("{key}    Upgrades    /    {label}    >"),
            );
        } else {
            ink.text(220., y + 10., 26., WHITE, title);
        }
        let timer = match s.progression.until {
            Some(u64::MAX) => "Waiting for players".into(),
            Some(t) => format!("{} s", t.saturating_sub(s.tick).div_ceil(HZ as u64)),
            None => "Live".into(),
        };
        ink.text(565., y + 16., 17., SKY, timer);
        ink.text(
            788.,
            y + 15.,
            19.,
            WARM,
            format!("{balance} XP     +{pooled} pooled"),
        );
        if list.is_empty() {
            ink.text(
                235.,
                y + 74.,
                18.,
                FOG,
                "No upgrades available. Unlock new upgrades from Profiles.",
            )
        }
        for (k, o) in list.iter().enumerate().skip(first).take(rows) {
            let r = row_rect(k - first, y);
            let (a, name, cost) = o;
            let sale = matches!(a, Action::Shop(Order::Sell(..) | Order::SellFloor));
            let ready =
                matches!(a, Action::Shop(Order::Ready)) && s.progression.ready.contains(&id);
            let ok = shop::affordable(s, id, o);
            let highlight = s
                .progression
                .last
                .as_ref()
                .is_some_and(|(t, _, last)| s.tick.saturating_sub(*t) < 90 && last == name);
            ink.panel(
                r,
                if highlight || ready {
                    Color::srgb(0.21, 0.32, 0.19)
                } else if selected == k {
                    Color::srgb(0.34, 0.246, 0.118)
                } else {
                    DARK
                },
            );
            if selected == k {
                ink.panel(rect(r.min.x, r.min.y, 4., r.height()), WARM)
            }
            let color = if !ok {
                RED
            } else if sale || matches!(a, Action::Shop(Order::Choose(_))) {
                SKY
            } else {
                WHITE
            };
            ink.text(
                230.,
                r.min.y + 4.,
                17.,
                color,
                if ready { "Ready    ·    cancel" } else { name },
            );
            let value = if *cost == 0 {
                if ok {
                    String::new()
                } else {
                    "Unavailable".into()
                }
            } else if sale {
                format!("+{cost} XP")
            } else if *cost > balance && ok {
                format!("Partial    {balance} / {cost}")
            } else {
                format!("{cost} XP")
            };
            ink.text(898., r.min.y + 4., 17., color, value);
        }
        let hint = if !shop::permission(s, id) {
            "Your team leader is choosing upgrades."
        } else if i == 0 {
            "Scroll or arrows    Enter / click  Select     H  Heal team     F  Sell floor     Space  Ready"
        } else {
            "D-pad  Browse     A  Select     LT  Heal team     X  Sell floor     RT  Ready"
        };
        ink.text(222., bottom + 6., 16., FOG, hint);
        ink.text(
            962.,
            bottom + 6.,
            16.,
            WARM,
            format!(
                "{} / {}",
                first / rows + 1,
                list.len().max(1).div_ceil(rows)
            ),
        );
        if let Some((t, who, last)) = &s.progression.last
            && s.tick.saturating_sub(*t) < 3 * HZ as u64
        {
            ink.text(221., bottom + 38., 17., SKY, format!("#{who}    {last}"));
        } else {
            ink.text(221.,bottom+38.,16.,SKY,if !s.progression.free.is_empty(){"Choose one free upgrade with 1–4."}else if buyer != focus {"Select a row to upgrade this companion. Equipment and healing show the whole group."}else{"1  Heal self     2  Armor     3  Damage     4  Speed     5  Weapon     6  Recruit"});
        }
    }
}
