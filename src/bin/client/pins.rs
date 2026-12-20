//! HUD silhouettes in the style of Overdone's waypoint_hud.cpp. Rasterize
//! each sign once, then reuse its alpha mask across teams and viewports.
use super::*;
use bevy::asset::RenderAssetUsages;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Glyph {
    Flag,
    Base,
    Blade,
    Plant,
    Hill,
    Zone,
    Fight,
    Target,
    Exit,
    Crown,
    Wolf,
    Ally,
    Power,
}
use Glyph::*;

fn mask(kind: Glyph, x: f32, y: f32) -> bool {
    let u = x.abs();
    let blade = |x: f32| {
        let along = x - y;
        let across = (x + y).abs();
        ((-2. ..=17.).contains(&along) && across < 3.1_f32.min((17. - along) * 0.65))
            || ((along + 6.).abs() <= 1.7 && across <= 8.)
            || ((-16. ..=-5.).contains(&along) && across < 2.)
    };
    match kind {
        Flag => {
            ((-7.5..=-5.).contains(&x) && y.abs() < 9.)
                || (x > -6. && (-8. ..=1.).contains(&y) && x < 5. + (y + 3.5).abs() * 0.86)
        }
        Base => {
            (u < 8. && (2.5..8.).contains(&y) && (y < 4. || u > 2.))
                || (u > 4. && u < 8. && y.abs() < 3.)
                || (u < 1.6 && (-9. ..-4.).contains(&y))
                || ((-5. ..1.).contains(&y) && u < 1. - y)
        }
        Blade => blade(x),
        Fight => blade(x) || blade(-x),
        Plant => {
            (u < 1.4 && (-9. ..4.).contains(&y))
                || (u < 5. && (-6. ..-3.6).contains(&y))
                || (u < 8. && y < 8. && (y > 5.5 || u > 5.5 && y > 2.5))
        }
        Hill => {
            (y <= 7. && y >= -4. + (x + 1.).abs() * 1.25)
                || (y <= 7. && y >= (x - 5.).abs() * 1.4)
                || ((-2. ..0.).contains(&x) && (-9. ..-1.).contains(&y))
                || (x >= 0. && x < 7. - (y + 6.7).abs() * 3.)
        }
        Zone => u < 7.8 && y >= -7. && y < 9. - u * 0.88,
        Target => {
            let d = x * x + y * y;
            d < 8. || (38. ..81.).contains(&d)
        }
        Exit => {
            ((-8. ..1.).contains(&x) && y.abs() < 8.5 && (x < -5.5 || y.abs() > 6.))
                || ((-3. ..8.).contains(&x) && y.abs() < 1.3)
                || ((x + y.abs() - 7.).abs() < 1.8 && y.abs() < 6.)
        }
        Crown => {
            (u < 6.5 && (5.5..=8.).contains(&y))
                || (y <= 4. && u <= 7.9 - y * 0.27 && (y > u * 1.7 - 8.5 || y > 6. - u * 1.45))
        }
        Wolf => {
            y.abs() < 9.
                && u < 9.
                && y < 8.8 - u * 0.8
                && (y > -5. + u * 0.47 || y > 3. - u * 1.36)
                && !(u > 1. && u < 6. && (y - 2. + u * 0.45).abs() < 1.1)
                && !(y > 4. && u < 1.8)
        }
        Ally => {
            x * x + (y + 6.2) * (y + 6.2) < 7.8
                || ((-2.8..2.5).contains(&y) && u < 2.2)
                || (u < 7. && (y + 2. - u * 0.4).abs() < 1.35)
                || ((1. ..9.).contains(&y) && (u - 0.4 * y).abs() < 1.6)
        }
        Power => (u < 2. && y.abs() <= 8.) || (u <= 8. && y.abs() < 2.),
    }
}

pub(super) struct Atlas(
    Vec<Handle<Image>>,
    std::collections::BTreeMap<&'static str, Handle<Image>>,
);
impl Atlas {
    pub fn build(images: &mut Assets<Image>) -> Self {
        let mut atlas = vec![];
        for kind in [
            Flag, Base, Blade, Plant, Hill, Zone, Fight, Target, Exit, Crown, Wolf, Ally, Power,
        ] {
            debug_assert_eq!(atlas.len(), kind as usize);
            let pix = ::image::RgbaImage::from_fn(32, 32, |x, y| {
                let mut alpha = 0;
                for j in 0..4 {
                    for i in 0..4 {
                        let p = |a: u32, b: u32| (a as f32 + (b as f32 + 0.5) / 4.) * 0.625 - 10.;
                        if mask(kind, p(x, i), p(y, j)) {
                            alpha += 1
                        }
                    }
                }
                ::image::Rgba([255, 255, 255, (alpha * 255 / 16) as u8])
            });
            atlas.push(images.add(Image::from_dynamic(
                pix.into(),
                true,
                RenderAssetUsages::default(),
            )));
        }
        let mut portraits = std::collections::BTreeMap::new();
        for c in lichenthrope::cosmetics::COLLECTIONS {
            for look in c.looks {
                if !portraits.contains_key(look.thumb)
                    && let Some(image) = scene::texture(
                        images,
                        &format!("Data/UI/spawner/thumbs/{}.png", look.thumb),
                    )
                {
                    portraits.insert(look.thumb, image);
                }
            }
        }
        Self(atlas, portraits)
    }
}

enum Icon {
    Glyph(Glyph),
    Portrait(&'static str),
}
pub(super) struct Pin {
    glyph: Icon,
    rect: Rect,
    tint: Color,
    layer: i32,
}

pub(super) fn render(
    commands: &mut Commands,
    pool: &mut Vec<Entity>,
    icons: &[Pin],
    atlas: &Atlas,
    cameras: [Entity; 2],
    seam: f32,
) {
    for (i, pin) in icons.iter().enumerate() {
        let bottom = pin.rect.min.y >= seam;
        let bundle = (
            ImageNode {
                image: match pin.glyph {
                    Icon::Glyph(g) => atlas.0[g as usize].clone(),
                    Icon::Portrait(thumb) => atlas
                        .1
                        .get(thumb)
                        .unwrap_or(&atlas.0[Ally as usize])
                        .clone(),
                },
                color: pin.tint,
                ..default()
            },
            Node {
                position_type: PositionType::Absolute,
                left: px(pin.rect.min.x),
                top: px(pin.rect.min.y - if bottom { seam } else { 0. }),
                width: px(pin.rect.width()),
                height: px(pin.rect.height()),
                ..default()
            },
            ZIndex(pin.layer),
            UiTargetCamera(cameras[usize::from(bottom)]),
        );
        if let Some(&id) = pool.get(i) {
            commands.entity(id).insert(bundle);
        } else {
            pool.push(commands.spawn(bundle).id())
        }
    }
    for id in pool.drain(icons.len()..) {
        commands.entity(id).despawn();
    }
}

fn caption(name: &str, distance: f32) -> (Glyph, String) {
    let mut words = name.split_whitespace();
    let kind = match words.next().unwrap_or("") {
        "Flag" | "Return" => Flag,
        "Base" => Base,
        "Heavenly" | "Blade" => Blade,
        "Fuse" | "Arm" => Plant,
        "Hill" => Hill,
        "Zone" => Zone,
        "VIP" => Crown,
        "Big" => Wolf,
        "Powerup" => Power,
        "Exit" => Exit,
        _ => Target,
    };
    let mut label = String::new();
    if kind == Zone
        && let Some(n) = words.next()
    {
        label.push_str(&format!("#{n}  "))
    }
    let mut glyph = kind;
    for token in words {
        if token == "contested" {
            glyph = Fight;
        } else if token.ends_with('%')
            || token.ends_with('s') && token.starts_with(|c: char| c.is_ascii_digit())
        {
            label.push_str(token);
            label.push_str("  ");
        }
    }
    label.push_str(&format!("{distance:.0}m"));
    (glyph, label)
}

impl Ink {
    pub(super) fn icon(&mut self, glyph: Glyph, rect: Rect, tint: Color) {
        self.1.push(Pin {
            glyph: Icon::Glyph(glyph),
            rect,
            tint,
            layer: self.0.len() as i32,
        });
    }
    pub(super) fn style_card(
        &mut self,
        r: Rect,
        l: &lichenthrope::cosmetics::Look,
        locked: bool,
        active: bool,
        hover: bool,
    ) {
        let rarity = [
            FOG,
            SKY,
            Color::srgb(0.37, 0.7, 1.),
            Color::srgb(0.82, 0.58, 1.),
            WARM,
        ][l.rarity.min(4) as usize];
        let x = r.min.x;
        let y = r.min.y;
        self.panel(
            r,
            if hover {
                WARM
            } else if active {
                SKY
            } else {
                DARK
            },
        );
        self.panel(rect(x + 2., y + 2., r.width() - 4., r.height() - 4.), BACK);
        self.panel(rect(x + 2., y + 2., r.width() - 4., 3.), rarity);
        let tint = match l.id {
            "redwood" => Color::srgb_u8(255, 149, 102),
            "ebony" => Color::srgb_u8(86, 79, 98),
            "blue_steel" => Color::srgb_u8(133, 180, 255),
            "bronze" => Color::srgb_u8(255, 166, 72),
            _ => WHITE,
        };
        self.1.push(Pin {
            glyph: Icon::Portrait(l.thumb),
            rect: rect(x + 27., y + 9., 111., 111.),
            tint: if locked {
                Color::srgba(0.8, 0.8, 0.8, 0.45)
            } else {
                tint
            },
            layer: self.0.len() as i32,
        });
        self.text(
            x + 9.,
            y + 122.,
            16.,
            if active { SKY } else { WHITE },
            l.name,
        );
        self.text(
            x + 9.,
            y + 146.,
            13.,
            rarity,
            ["Common", "Uncommon", "Rare", "Epic", "Legendary"][l.rarity.min(4) as usize],
        );
        if active || locked {
            self.text(
                x + 88.,
                y + 146.,
                13.,
                if locked { FOG } else { SKY },
                if locked { "Locked" } else { "Equipped" },
            );
        }
    }
    pub(super) fn objectives(&mut self, s: &Snapshot, id: Id, yaw: f32, top: f32, split: bool) {
        let a = &s.actors[&id];
        let mut occupied: Vec<Rect> = Vec::new();
        let mut markers = modes::markers(s);
        let opt = &s.game.options;
        markers.retain(|(pos, team, label)| {
            if *team == 0 || s.game.campaign.is_some() {
                return true;
            }
            if label == "Flag"
                && let Some(bearer) = s
                    .game
                    .flags
                    .get(team)
                    .filter(|f| f.pos == *pos)
                    .and_then(|f| f.carrier)
                    .and_then(|id| s.actors.get(&id))
            {
                return if bearer.team == a.team {
                    opt.friendly_markers
                } else {
                    opt.enemy_markers && opt.enemy_carriers
                };
            }
            if *team == a.team {
                opt.friendly_markers
            } else {
                opt.enemy_markers
            }
        });
        let show = lichenthrope::traits::resolve(s, id);
        for (&other, b) in &s.actors {
            if !b.alive() || !modes::hostile(s, id, other) {
                continue;
            }
            let appearance = lichenthrope::traits::resolve(s, other).appearance;
            let seen = show.see_all || s.last_seen.contains_key(&(id, other));
            if (appearance.waypoint == 2
                || seen && (appearance.waypoint == 1 || show.appearance.seen_markers))
                && !markers.iter().any(|(p, _, _)| *p == b.pos)
            {
                markers.push((b.pos, b.team, "Enemy".into()));
            }
        }
        markers.sort_by_key(|(_, _, label)| label == "Powerup");
        let font = if split { 14. } else { 16. };
        let height = font + 9.;
        for (pos, team, name) in markers.into_iter().take(6) {
            let p = world(pos) - world(a.pos);
            let delta = p.x.atan2(-p.z) - yaw;
            let center = 640. + delta.sin().atan2(delta.cos()) * 74.;
            let (glyph, label) = caption(&name, p.length());
            // The caption alphabet is numeric, with a handful of units.
            let text_width = label
                .chars()
                .map(|ch| match ch {
                    ' ' => 0.25,
                    'm' | '%' => 0.91,
                    's' => 0.45,
                    _ => 0.59,
                })
                .sum::<f32>()
                * font;
            let width = (height + text_width + 8.).ceil();
            let mut r = rect((center - width * 0.5).round(), top, width, height);
            while occupied
                .iter()
                .any(|b| b.min.y == r.min.y && b.min.x < r.max.x + 4. && b.max.x > r.min.x - 4.)
            {
                r.min.y += height + 3.;
                r.max.y += height + 3.;
            }
            occupied.push(r);
            let tint = if team == a.team {
                Color::srgb(0.52, 0.91, 1.)
            } else if team == 0 {
                WARM
            } else {
                Color::srgb(1., 0.49, 0.36)
            };
            self.panel(r, BACK);
            self.icon(
                glyph,
                rect(r.min.x + 3., r.min.y + 2., height - 4., height - 4.),
                tint,
            );
            self.text(r.min.x + height + 1., r.min.y + 2.5, font, WHITE, label);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flag_pins_fit_both_viewports() {
        let s = Snapshot::new(Mode::Ctf, 7, Arena::training());
        for split in [true, false] {
            let mut ink = Ink::default();
            let top = if split { 379. } else { 19. };
            ink.objectives(&s, 1, 0., top, split);
            assert!(ink.1.len() >= 2);
            assert!(ink.1.iter().all(|pin| pin.rect.min.y >= top));
            for (node, _, label, _, _) in &ink.0 {
                if label.is_empty() {
                    assert!(matches!(node.width,Val::Px(size) if size<=80.));
                }
            }
        }
    }
    #[test]
    fn objective_labels_preserve_interaction_state() {
        assert_eq!(caption("Flag", 23.), (Flag, "23m".into()));
        assert_eq!(caption("Zone 3 contested", 4.), (Fight, "#3  4m".into()));
        assert_eq!(caption("Fuse 10s", 9.), (Plant, "10s  9m".into()));
        assert_eq!(caption("Return 42%", 11.), (Flag, "42%  11m".into()));
        assert_eq!(caption("Heavenly Blade", 7.), (Blade, "7m".into()));
    }
}
