//! Scaled, logical-pixel layout. The same rectangles drive pointer hit tests.
use super::*;
#[path = "pins.rs"]
mod pins;

#[derive(Resource)]
pub struct Lettering {
    pins: pins::Atlas,
    body: bevy::text::FontSource,
    title: bevy::text::FontSource,
}
impl Lettering {
    fn face(&self, size: f32) -> bevy::text::FontSource {
        if size >= 25. {
            self.title.clone()
        } else {
            self.body.clone()
        }
    }
}
#[derive(Component)]
pub struct MenuIcon;
pub fn style(
    mut commands: Commands,
    mut fonts: ResMut<Assets<Font>>,
    mut images: ResMut<Assets<Image>>,
) {
    let mut load = |name| {
        lichenthrope::scenery::asset(name)
            .and_then(|path| std::fs::read(path).ok())
            .map(|bytes| bevy::text::FontSource::Handle(fonts.add(Font::from_bytes(bytes))))
            .unwrap_or_default()
    };
    commands.insert_resource(Lettering {
        pins: pins::Atlas::build(&mut images),
        body: load("Data/Fonts/Lato-Regular.ttf"),
        title: load("Data/Fonts/edosz.ttf"),
    });
    if let Some(image) = scene::texture(&mut images, "Data/Textures/ui/menus/main/icon-rabbit.png")
    {
        commands.spawn((
            MenuIcon,
            ImageNode {
                image,
                color: WARM,
                ..default()
            },
            ZIndex(10),
            Node {
                position_type: PositionType::Absolute,
                left: px(49.),
                top: px(53.),
                width: px(73.),
                height: px(73.),
                ..default()
            },
        ));
    }
}

#[derive(Component)]
pub struct Slot(usize);

pub(super) fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::new(x, y, x + w, y + h)
}
pub fn card(i: usize) -> Rect {
    rect(
        52. + 238. * (i % 2) as f32,
        195. + 44. * (i / 2) as f32,
        230.,
        38.,
    )
}
pub fn couch() -> Rect {
    rect(290., 459., 230., 38.)
}
pub fn start() -> Rect {
    rect(52., 571., 468., 52.)
}
pub fn scrub() -> Rect {
    rect(55., 618., 1170., 22.)
}
pub(super) const INK: Color = Color::srgb(0.085, 0.074, 0.066);
pub(super) const SKY: Color = Color::srgb(0.76, 0.83, 0.62);
pub(super) const WARM: Color = Color::srgb(1., 0.74, 0.29);
pub(super) const FOG: Color = Color::srgb(0.80, 0.76, 0.71);
pub(super) const WHITE: Color = Color::srgb(0.98, 0.95, 0.88);
pub(super) const BACK: Color = Color::srgba(0.054, 0.045, 0.037, 0.92);
pub(super) const DARK: Color = Color::srgb(0.176, 0.158, 0.133);
pub(super) const RED: Color = Color::srgb(1.0, 0.42, 0.3);

fn brief(mode: Mode) -> &'static str {
    use Mode::*;
    match mode {
        Campaign => "Follow checkpoints and clear each encounter.",
        Survival => "Outlast each battery of advancing enemies.",
        Arena => "Face a rival team in elimination rounds.",
        Sandbox => "Try the movement and combat controls solo.",
        Deathmatch => "Defeat the other team to reach the kill limit.",
        Ctf => "Steal their banner and carry it to your base.",
        Hill => "Hold the marked hill without an enemy in it.",
        Blade => "Hold the blade to earn points over time.",
        Juggernaut => "Hunt the wolf. Take its place and earn points.",
        Infection => "Survive the outbreak or convert the survivors.",
        Vip => "Protect your VIP and eliminate theirs.",
        Territories => "Capture the marked zones to earn points.",
        Assault => "Take the charge to their base and defend it.",
    }
}
#[derive(Default)]
pub(super) struct Ink(Vec<(Node, Color, String, Color, f32)>, Vec<pins::Pin>);
impl Ink {
    #[cfg(test)]
    pub(super) fn has(&self, value: &str) -> bool {
        self.0.iter().any(|(_, _, text, _, _)| text == value)
    }

    pub(super) fn panel(&mut self, r: Rect, color: Color) {
        self.0.push((
            Node {
                position_type: PositionType::Absolute,
                left: px(r.min.x),
                top: px(r.min.y),
                width: px(r.width()),
                height: px(r.height()),
                ..default()
            },
            color,
            String::new(),
            WHITE,
            12.,
        ));
    }
    pub(super) fn text(
        &mut self,
        x: f32,
        y: f32,
        size: f32,
        color: Color,
        text: impl Into<String>,
    ) {
        self.0.push((
            Node {
                position_type: PositionType::Absolute,
                left: px(x),
                top: px(y),
                ..default()
            },
            Color::NONE,
            text.into(),
            color,
            size,
        ));
    }
    fn menu(&mut self, c: &Client) {
        if c.setup.network.active {
            c.setup.network.draw(c, self);
            return;
        }
        self.panel(rect(28., 25., 516., 670.), BACK);
        self.text(133., 45., 53., WHITE, "Lichenthrope");
        self.text(136., 106., 14., WARM, "C H O O S E   A   G A M E");
        let p = &c.setup.preset;
        let map = p
            .map
            .as_deref()
            .map(|path| setup::map_name(std::path::Path::new(path)))
            .unwrap_or_else(|| {
                if p.mode == Mode::Campaign && p.story.is_none() && c.campaign.is_some() {
                    "Campaign manifest".to_owned()
                } else {
                    setup::default_title(p).to_owned()
                }
            });
        self.text(
            52.,
            139.,
            17.,
            FOG,
            format!(
                "{}   /   Seed {}",
                map.chars().take(24).collect::<String>(),
                p.seed
            ),
        );
        self.panel(rect(52., 173., 468., 1.), DARK);
        let pointer = c.cursor.unwrap_or(Vec2::NEG_ONE);
        for (i, m) in modes::ALL.iter().enumerate() {
            let r = card(i);
            let chosen = i == c.selected;
            self.panel(
                r,
                if chosen {
                    SKY
                } else if r.contains(pointer) {
                    Color::srgb(0.34, 0.29, 0.20)
                } else {
                    DARK
                },
            );
            self.text(
                r.min.x + 13.,
                r.min.y + 7.,
                18.,
                if chosen { INK } else { WHITE },
                m.label(),
            );
            if chosen {
                self.text(r.max.x - 29., r.min.y + 7., 18., INK, ">");
            }
        }
        self.panel(couch(), if c.setup.split() { SKY } else { INK });
        self.text(
            303.,
            467.,
            16.,
            if c.setup.split() { INK } else { SKY },
            if c.setup.split() {
                "P   Split screen  ON"
            } else {
                "P   Split screen OFF"
            },
        );
        self.text(52., 522., 15., WARM, brief(modes::ALL[c.selected]));
        self.panel(
            start(),
            if start().contains(pointer) {
                WHITE
            } else {
                WARM
            },
        );
        self.text(69., 580., 26., INK, "Start game");
        self.text(441., 587., 15., INK, "ENTER");
        self.text(
            53.,
            648.,
            15.,
            FOG,
            "F9   Load save      R   Replay      Esc   Quit",
        );
        let d = &c.setup;
        if d.open {
            self.panel(rect(568., 25., 678., 670.), BACK);
            let mut hovered = None;
            let mut hovered_level = None;
            let mut hovered_package = None;
            for (r, control, name, active) in setup::ui_buttons(d) {
                let hover = r.contains(pointer);
                if let setup::Control::Profile(profiles::Op::Look(j)) = control
                    && let Some((look, locked)) = d.profiles.look(j)
                {
                    self.style_card(r, look, locked, active, hover);
                    continue;
                }
                if hover && let setup::Control::Options(op) = control {
                    hovered = Some(op);
                }
                self.panel(
                    r,
                    if active {
                        SKY
                    } else if hover {
                        Color::srgb(0.34, 0.29, 0.20)
                    } else {
                        DARK
                    },
                );
                if let setup::Control::Package(setup::packages::Op::Toggle(i)) = control {
                    if hover {
                        hovered_package = Some(i);
                    }
                    let (tag, problem) = d.mods.badge(p, i);
                    let color = if problem {
                        RED
                    } else if active {
                        SKY
                    } else {
                        WARM
                    };
                    self.panel(rect(r.max.x - 107., r.min.y + 4., 100., 28.), INK);
                    self.text(r.max.x - 94., r.min.y + 9., 14., color, tag);
                }
                if let setup::Control::Level(i) = control {
                    if hover {
                        hovered_level = d.map_path(i);
                    }
                    if let Some(folder) = d.map_folder(i) {
                        self.text(
                            r.min.x + 452.,
                            r.min.y + 8.,
                            14.,
                            if active { INK } else { FOG },
                            folder,
                        );
                    }
                }
                self.text(
                    r.min.x + if r.width() <= 100. { 7. } else { 13. },
                    r.min.y + 8.,
                    if r.width() <= 100. { 14. } else { 16. },
                    if active { INK } else { WHITE },
                    name,
                );
            }
            match d.tab {
                0 => {
                    self.text(
                        787.,
                        574.,
                        14.,
                        FOG,
                        format!(
                            "{} maps      /      Page {} of {}",
                            d.results(),
                            d.page + 1,
                            d.pages()
                        ),
                    );
                    if d.results() == 0 {
                        self.text(
                            604.,
                            242.,
                            16.,
                            WARM,
                            if d.maps.is_empty() {
                                "No local maps or variants found."
                            } else {
                                "No matching maps. Try a shorter name or clear the filter."
                            },
                        );
                    }
                    let hint = if d.searching() {
                        "Enter to keep results     Esc to cancel     Delete to clear".to_string()
                    } else if let Some(path) = hovered_level {
                        let skip = path.chars().count().saturating_sub(76);
                        path.chars().skip(skip).collect()
                    } else if d.nav.active {
                        "Right stick click   Find      LB / RB   Page      X on Find   Clear"
                            .to_string()
                    } else {
                        "Ctrl+F or /   Find     Wheel or PgUp / PgDn   Page".to_string()
                    };
                    self.text(590., 605., 14., FOG, hint);
                }
                1 if d.preset.seats.len() > setup::PER_PAGE => self.text(
                    765.,
                    575.,
                    14.,
                    FOG,
                    format!(
                        "Page {} of {}",
                        d.seat_page + 1,
                        d.preset.seats.len().div_ceil(setup::PER_PAGE)
                    ),
                ),
                1 => self.text(
                    765.,
                    575.,
                    14.,
                    FOG,
                    "Click names to edit. Enter to confirm.",
                ),
                3 => self.text(590., 583., 15., FOG, d.profiles.help()),
                4 => self.text(
                    590.,
                    604.,
                    15.,
                    FOG,
                    "Campaign, Arena and Survival. Handicap on Players grants XP for dying.",
                ),
                5 => self.text(
                    590.,
                    598.,
                    15.,
                    FOG,
                    "Earn one token for every ten cleared batteries, levels or matches.",
                ),
                6 => {
                    let (title, detail, note, warning) = d.mods.help(p, hovered_package);
                    self.panel(rect(590., 530., 633., 91.), BACK);
                    self.text(603., 537., 16., WHITE, title);
                    self.text(603., 565., 14., FOG, detail);
                    self.text(603., 593., 14., if warning { RED } else { WARM }, note);
                }
                _ => self.text(590., 575., 14., FOG, d.rules.help(hovered)),
            }
        }
        network::toggle_button(c, self);
        self.panel(
            setup::toggle(),
            if setup::toggle().contains(pointer) {
                WARM
            } else {
                BACK
            },
        );
        self.text(
            589.,
            42.,
            16.,
            if setup::toggle().contains(pointer) {
                INK
            } else {
                WHITE
            },
            if d.open {
                "TAB     Close setup"
            } else {
                "TAB     Map, players & options"
            },
        );
    }
    fn allies(
        &mut self,
        c: &Client,
        viewer: Id,
        camera: &Camera,
        tf: &GlobalTransform,
        scale: f32,
    ) {
        if story::active(c.state()) || !camera.is_active {
            return;
        }
        let Some(bounds) = camera.logical_viewport_rect() else {
            return;
        };
        let s = c.state();
        let Some(me) = s.actors.get(&viewer) else {
            return;
        };
        let scope = camera.viewport.is_some();
        for (&id, a) in &s.actors {
            if id == viewer
                || !a.alive()
                || (a.team != me.team
                    && (s.mode != Mode::Juggernaut || modes::hostile(s, viewer, id)))
            {
                continue;
            }
            let h = match a.race {
                Race::Mouse => 1.55,
                Race::Wolf => 2.55,
                _ => 2.05,
            };
            let Ok(p) = camera.world_to_viewport(tf, world(a.pos) + Vec3::Y * h) else {
                continue;
            };
            if !(Rect {
                min: bounds.min + Vec2::splat(22. * scale),
                max: bounds.max - Vec2::splat(22. * scale),
            })
            .contains(p)
            {
                continue;
            }
            let p = p / scale;
            let tag = if !a.bot && scope && Some(id) == c.partner {
                Some("P2")
            } else if !a.bot && scope && id == c.actor {
                Some("P1")
            } else {
                None
            };
            let width = if tag.is_some() { 43. } else { 22. };
            let left = p.x - width * 0.5;
            self.panel(rect(left, p.y - 11., width, 21.), BACK);
            self.icon(pins::Glyph::Ally, rect(left + 2., p.y - 10., 18., 18.), SKY);
            if let Some(tag) = tag {
                self.text(left + 21., p.y - 8., 12., WHITE, tag);
            }
            self.panel(
                rect(
                    left,
                    p.y + 10.,
                    width * (a.hp as f32 / a.max_hp.max(1) as f32).clamp(0., 1.),
                    2.,
                ),
                SKY,
            );
        }
    }
    fn status(&mut self, c: &Client, id: Id, offset: f32, height: f32) {
        let s = c.state();
        let (stats, difficulty) = c.setup.profiles.hud();
        if !matches!(s.mode, Mode::Survival | Mode::Campaign | Mode::Arena) {
            return;
        }
        let mut rows = Vec::new();
        if stats && lichenthrope::shop::enabled(s) {
            let r = lichenthrope::traits::resolve(s, id);
            let a = &s.actors[&id];
            rows.push(format!("Bone {}%    Blood {}%", r.bone, r.bleed));
            rows.push(format!("Armor    -{}% incoming hits", a.armor.min(90)));
            rows.push(format!("Damage {}%    Speed {}%", r.damage, r.speed));
            rows.push(format!(
                "Throw   {}% range   {}% speed",
                r.throw_distance, r.throw_speed
            ));
            if let Some(b) = s.progression.builds.get(&id) {
                let benefit = |n: usize| lichenthrope::shop::gain(n, b.rank[n]);
                let fall = 100 * benefit(4) / (10000 + benefit(4));
                rows.push(format!(
                    "Falls  -{fall}%    Stealth  {} / {}%",
                    benefit(7) / 100,
                    benefit(8) / 100
                ));
                if s.rules.economy.free_choices {
                    rows.push(format!(
                        "Free roll   {}% personal",
                        (20 + benefit(9) / 100).min(100)
                    ));
                }
            }
        }
        if difficulty && s.rules.scaling {
            let level = lichenthrope::mods::scaling::difficulty(s);
            let cfg = &s.rules.difficulty;
            let rate =
                |n: u8| ["Off", "Gentle", "Standard", "Brisk", "Nightmare"][n.min(4) as usize];
            rows.push(format!("Scaling   +{level}%    AI  {}", rate(cfg.ai)));
            rows.push(format!(
                "Stats  {}    Gear  {}",
                rate(cfg.stats),
                rate(cfg.equipment)
            ));
        }
        if rows.is_empty() {
            return;
        }
        let compact = height < 500.;
        let step = if compact { 14. } else { 21. };
        let h = rows.len() as f32 * step + 13.;
        let top = offset + (height * 0.5 - h / 2.).max(191.);
        self.panel(rect(28., top, 301., h), BACK);
        self.panel(rect(28., top, 3., h), WARM);
        for (i, line) in rows.into_iter().enumerate() {
            self.text(
                43.,
                top + 5. + i as f32 * step,
                if compact { 12. } else { 15. },
                WHITE,
                line,
            )
        }
    }
    fn eliminations(&mut self, c: &Client, h: f32) {
        let s = c.state();
        let name = |id: Id| {
            let n = c.timeline().profile(id);
            if !n.is_empty() {
                return n.chars().take(14).collect::<String>();
            }
            if let Some(a) = s.actors.get(&id) {
                if id > 32 {
                    return format!("{:?}", a.race);
                }
                return format!("{} {}", if a.bot { "Bot" } else { "Player" }, id);
            }
            "Fighter".to_owned()
        };
        for (i, (_, d)) in s.game.recent.iter().rev().enumerate() {
            let text = if let Some(k) = d.killer {
                format!("{}   defeated   {}", name(k), name(d.victim))
            } else {
                format!("{}   fell", name(d.victim))
            };
            let y = h - if c.partner.is_some() { 35. } else { 99. } - i as f32 * 27.;
            self.panel(rect(842., y, 410., 25.), BACK);
            let color = if d.killer == Some(c.actor) {
                SKY
            } else if d.victim == c.actor {
                RED
            } else {
                WHITE
            };
            self.text(853., y + 3., 14., color, text);
        }
    }
    fn hud(&mut self, c: &Client, height: f32) {
        if story::paint(self, c, height) {
            return;
        }
        let s = c.state();
        let half = height * 0.5;
        if c.partner.is_some() {
            self.panel(rect(0., half - 2., 4000., 4.), INK);
        }
        for (id, yaw, offset) in [(c.actor, c.orbit, 0.)]
            .into_iter()
            .chain(c.partner.map(|id| (id, c.partner_yaw, half)))
        {
            let Some(a) = s.actors.get(&id) else { continue };
            let x = 28.;
            let top = offset + 19.;
            self.panel(rect(x, top, 301., 99.), BACK);
            if a.submerged > 0 {
                self.panel(rect(337., top, 258., 26.), BACK);
                self.text(345., top + 4., 13., WHITE, "BREATH");
                self.panel(
                    rect(
                        407.,
                        top + 9.,
                        172. * (1. - f32::from(a.submerged) / (HZ * 10) as f32).max(0.),
                        8.,
                    ),
                    Color::srgb(0.5, 0.8, 0.9),
                );
            }
            let title = if c.partner.is_some() {
                let name = c.timeline().profile(id);
                let role = if offset > 0. { "P2" } else { "P1" };
                format!(
                    "{}  /  Team {}",
                    if name.is_empty() {
                        role.into()
                    } else {
                        name.chars().take(12).collect::<String>()
                    },
                    a.team
                )
            } else {
                s.mode.label().to_owned()
            };
            self.text(43., top + 8., 19., WHITE, title);
            for (i, (label, value, color)) in [
                ("BONE", a.hp as f32 / a.max_hp.max(1) as f32, SKY),
                (
                    "BLOOD",
                    a.bleed as f32
                        / if s.game.juggernaut == Some(id) {
                            2500.
                        } else {
                            1000.
                        },
                    RED,
                ),
                ("GUARD", a.guard as f32 / 1000., WARM),
            ]
            .into_iter()
            .enumerate()
            {
                let y = top + 33. + i as f32 * 14.;
                self.text(43., y - 3., 12., FOG, label);
                self.panel(rect(98., y, 212., 8.), DARK);
                self.panel(rect(98., y, 212. * value.clamp(0., 1.), 8.), color);
            }
            self.text(
                43.,
                top + 74.,
                13.,
                WHITE,
                format!(
                    "{:?}   /   {:?}    {} K  {} D  {} A",
                    a.race, a.gear, a.kills, a.deaths, a.assists
                ),
            );
            let stash = a
                .reserve
                .iter()
                .filter(|&&gear| gear != Gear::Empty)
                .map(|gear| format!("{gear:?}"))
                .collect::<Vec<_>>();
            if !stash.is_empty() {
                let y = top
                    + if c.shop_enabled() || (offset > 0. && c.pad.is_none()) {
                        137.
                    } else {
                        102.
                    };
                self.panel(rect(28., y, 301., 30.), BACK);
                let key = if offset == 0. { "X" } else { "D-pad right" };
                self.text(
                    43.,
                    y + 6.,
                    14.,
                    WHITE,
                    format!("{key}    /    {}", stash.join("   ")),
                );
            }
            if !a.alive() {
                self.panel(rect(539., offset + 209., 197., 45.), BACK);
                self.text(554., offset + 216., 25., WARM, "Knocked out");
            }
            if offset > 0. && c.pad.is_none() && c.screen == Screen::Play {
                self.panel(rect(28., top + 102., 301., 31.), BACK);
                self.text(43., top + 109., 14., WARM, "Move a gamepad stick to join");
            }
            if c.shop_enabled() && (offset == 0. || c.pad.is_some()) {
                let hint = if offset > 0. { "Hold LS" } else { "Hold B" };
                self.panel(rect(28., top + 102., 301., 31.), BACK);
                self.text(43., top + 108., 15., WARM, {
                    let (xp, pool) = lichenthrope::shop::balance(s, id);
                    format!("{xp} XP    +{pool}    /    {hint} for upgrades")
                });
            }
            let viewport = if c.partner.is_some() { half } else { height };
            if !c.shop.visible.contains(&true) && c.screen != Screen::Finished {
                self.status(c, id, offset, viewport);
            }
            self.objectives(s, id, yaw, top, c.partner.is_some());
        }
        self.panel(rect(1010., 26., 242., 55.), BACK);
        let secs = s.tick / HZ as u64;
        let clock = format!("{:02}:{:02}", secs / 60, secs % 60);
        let line = if let Some(story) = &s.game.campaign {
            format!("Encounter {}", story.index + 1)
        } else if s.mode == Mode::Survival {
            format!("B{}   Wave {}", s.game.battery, s.game.wave)
        } else {
            format!("Round {}", s.game.round)
        };
        self.text(1025., 43., 17., FOG, format!("{line}  /  {clock}"));
        if s.mode == Mode::Survival {
            let pending = s
                .game
                .fronts
                .get(&s.actors.get(&c.actor).map_or(0, |a| a.team))
                .filter(|f| !f.out && f.launched < modes::waves_for_battery(s.game.battery))
                .map(|f| f.next);
            let (name, deadline) = if s.progression.until.is_some() {
                ("Shopping", 0)
            } else if lichenthrope::shop::enabled(s)
                && s.game.rest_until > s.tick + 10 * u64::from(HZ)
            {
                ("Shop", s.game.rest_until - 10 * u64::from(HZ))
            } else if s.game.rest_until > s.tick {
                ("Next battery", s.game.rest_until)
            } else {
                ("Next wave", pending.unwrap_or(0))
            };
            if deadline > s.tick {
                self.panel(rect(1010., 85., 242., 29.), BACK);
                self.text(
                    1025.,
                    90.,
                    15.,
                    SKY,
                    format!("{name}   {}s", (deadline - s.tick).div_ceil(HZ as u64)),
                );
            }
        }
        let unit = if s.mode == Mode::Juggernaut {
            "Player"
        } else {
            "Team"
        };
        let mut scores = s.game.scores.clone();
        if !matches!(s.mode, Mode::Survival | Mode::Sandbox | Mode::Campaign) {
            for a in s.actors.values() {
                scores.entry(a.team).or_insert(0);
            }
        }
        for (i, (&team, score)) in scores.iter().enumerate() {
            let y = if s.mode == Mode::Survival { 118. } else { 87. } + i as f32 * 31.;
            self.panel(rect(1082., y, 170., 29.), BACK);
            let color = if team == 1 { SKY } else { RED };
            self.text(1095., y + 4., 16., color, format!("{unit} {team}"));
            self.text(1195., y + 4., 16., WHITE, score.to_string());
        }
        if c.screen == Screen::Replay {
            self.panel(rect(28., 558., 1224., 137.), BACK);
            let end = c.timeline().end();
            let state = if c.paused { "Paused" } else { "Playing" };
            self.text(
                55.,
                578.,
                19.,
                WARM,
                format!(
                    "REPLAY    /    {state}  {}      /      Fighter {}      /      Tick {} of {end}",
                    RATES[c.replay_speed], c.actor, s.tick
                ),
            );
            self.panel(scrub(), DARK);
            self.panel(
                rect(
                    55.,
                    618.,
                    scrub().width() * s.tick as f32 / end.max(1) as f32,
                    22.,
                ),
                SKY,
            );
            let cues = c.timeline().record().cues();
            if let Some((&at, cue)) = cues.range(..=s.tick).next_back()
                && s.tick - at <= HZ as u64 * 2
            {
                self.text(
                    951.,
                    578.,
                    19.,
                    WHITE,
                    format!("{}   /   {at}", cue.label()),
                );
            }
            // Keep marker count bounded on long recordings.
            let mut last = -5.;
            for (&at, &cue) in cues {
                let x = scrub().min.x + scrub().width() * at as f32 / end.max(1) as f32;
                if x - last < 4. {
                    continue;
                }
                let color = if cue == lichenthrope::Cue::Elimination {
                    RED
                } else {
                    WARM
                };
                self.panel(rect(x - 1., 611., 3., 12.), color);
                last = x;
            }
            let takeover = if can_control(s) {
                "    Enter Take over"
            } else {
                ""
            };
            if c.setup.nav.active {
                self.text(55.,655.,15.,WHITE,"A   Pause      D-pad   Seek / speed      LB / RB   Previous / next event      X   Follow      Y   Take over      B   Menu");
            } else {
                self.text(55.,655.,15.,WHITE,format!("Space Pause    Left/right Seek    Shift Step    [ ] Event    Up/down Speed    Tab Follow    RMB Orbit{takeover}    Esc Menu"));
            }
        } else if c.screen == Screen::Play {
            if c.partner.is_none() {
                self.panel(rect(28., 651., 1224., 44.), BACK);
                if c.setup.nav.active {
                    self.text(45.,663.,15.,WHITE,"A   Jump    B   Dodge    Y   Grab    X   Interact    RT / LT   Strike / guard    RB   Throw    LB   Crouch    L3   Shop    View   Scores");
                } else {
                    self.text(45.,663.,15.,WHITE,"WASD Move   Space Jump   Shift Dodge   Ctrl Crouch   LMB Strike   RMB Guard   Q Grab   E Interact   F Throw   X Swap   G Drop   Tab Scores   Esc Menu");
                }
            }
        } else {
            let y = if c.partner.is_some() { 95. } else { 272. };
            self.panel(rect(377., y, 526., 174.), BACK);
            self.text(
                411.,
                y + 27.,
                35.,
                WHITE,
                s.game
                    .winner
                    .map(|t| {
                        if s.mode == Mode::Survival {
                            "Game over".into()
                        } else if t == 0 {
                            "Draw".into()
                        } else {
                            format!("{unit} {t} wins")
                        }
                    })
                    .unwrap_or_else(|| "Paused".into()),
            );
            if c.setup.nav.active {
                self.text(
                    413.,
                    y + 79.,
                    17.,
                    SKY,
                    if c.screen == Screen::Paused {
                        "A   Resume      X   Menu"
                    } else {
                        "A   Menu     Hold LB for scores"
                    },
                );
            } else if c.screen == Screen::Paused {
                self.text(
                    413.,
                    y + 79.,
                    17.,
                    SKY,
                    "Enter    Resume      P    Toggle split screen",
                );
            } else {
                self.text(413., y + 79., 17., SKY, "Hold Tab for scoreboard");
            }
            self.text(
                413.,
                y + 118.,
                16.,
                WARM,
                if c.setup.nav.active {
                    "RB   Save     View   Load     Y   Replay"
                } else {
                    "F5   Save      F9   Load      R   Replay      M   Menu"
                },
            );
        }
        if !c.shop.visible.contains(&true) && c.screen == Screen::Play && c.draft.is_none() {
            self.eliminations(c, height);
        }
        if c.shop_enabled() {
            store::paint(self, c, height)
        }
        if let Match::Peer(p) = &c.session {
            let y = if c.partner.is_none() {
                613.
            } else {
                half - 33.
            };
            self.panel(rect(28., y, 480., 31.), BACK);
            let status = if p.interrupted() && c.setup.network.from_menu {
                if p.is_host() {
                    "Connection interrupted    /    F10    Reopen lobby".into()
                } else {
                    "Connection interrupted    /    F10    Reconnect to lobby".into()
                }
            } else {
                p.status()
            };
            self.text(39., y + 7., 14., WHITE, status);
            if !p.notice().is_empty() {
                self.panel(rect(32., 215., 1200., 54.), BACK);
                self.text(46., 228., 19., RED, p.notice());
            }
            if let Some(winner) = s.game.winner
                && p.rollback().finished().is_some()
            {
                self.panel(rect(391., 121., 510., 91.), BACK);
                let result = match (s.mode, winner) {
                    (Mode::Survival, _) => "Game over".into(),
                    (_, 0) => "Draw".into(),
                    _ => format!("{unit} {winner} wins"),
                };
                self.text(413., 132., 26., WHITE, result);
                self.text(413., 173., 16., SKY, "F5    Save replay      Esc    Quit");
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn draw(
    mut commands: Commands,
    c: Res<Client>,
    time: Res<Time>,
    window: Single<&Window>,
    scale: Res<UiScale>,
    lenses: Query<(Entity, &art::Lens, &Camera, &GlobalTransform)>,
    lettering: Res<Lettering>,
    mut icons: Query<&mut Visibility, With<MenuIcon>>,
    mut glyphs: Local<Vec<Entity>>,
    mut existing: Query<(
        &Slot,
        &mut UiTargetCamera,
        &mut Node,
        &mut BackgroundColor,
        &mut Text,
        &mut TextColor,
        &mut TextFont,
    )>,
) {
    let mut ink = Ink::default();
    for mut icon in &mut icons {
        let next = if c.screen == Screen::Menu && c.setup.browser.is_none() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *icon != next {
            *icon = next
        }
    }
    if let Some(browser) = &c.setup.browser {
        browser.draw(&c, &mut ink);
    } else if c.board.visible(c.screen) {
        c.board.draw(&c, window.height() / scale.0, &mut ink);
    } else if c.screen == Screen::Menu {
        ink.menu(&c);
    } else {
        for (_, lens, camera, tf) in &lenses {
            let id = if lens.0 == 0 {
                c.actor
            } else if let Some(id) = c.partner {
                id
            } else {
                continue;
            };
            ink.allies(&c, id, camera, tf, scale.0);
        }
        ink.hud(&c, window.height() / scale.0);
        if let Some(draft) = &c.draft {
            draft.hud(&mut ink)
        } else if c.state().mode == Mode::Sandbox && c.screen == Screen::Play {
            ink.panel(rect(29., 115., 186., 30.), BACK);
            ink.text(40., 121., 15., WARM, "F4   Edit map variant");
        }
        if c.state().arena.source.is_empty() {
            ink.panel(rect(29., 266., 400., 28.), BACK);
            ink.text(
                40.,
                271.,
                14.,
                WARM,
                "This recording has no installed level scenery.",
            );
        }
    }
    if let Some(import) = &c.loading {
        import.draw(&mut ink);
    }
    if c.setup.browser.is_none()
        && !c.setup.network.active
        && !c.board.visible(c.screen)
        && matches!(c.screen, Screen::Menu | Screen::Paused | Screen::Finished)
    {
        let button = browser::toggle(&c);
        let hover = button.contains(c.cursor.unwrap_or(Vec2::NEG_ONE));
        ink.panel(button, if hover { WARM } else { DARK });
        ink.text(
            button.min.x + 12.,
            button.min.y + 10.,
            15.,
            if hover { INK } else { WHITE },
            "F2    Saves & replays",
        );
    }
    if time.elapsed_secs_f64() < c.message_until
        && c.setup.browser.is_none()
        && !c.board.visible(c.screen)
    {
        ink.panel(rect(350., 480., 830., 48.), BACK);
        ink.text(
            369.,
            494.,
            16.,
            WARM,
            c.notice.chars().take(89).collect::<String>(),
        );
    }
    c.setup.nav.paint(&c, &mut ink);
    let count = existing.iter().len();
    let mut cameras = [Entity::PLACEHOLDER; 2];
    for (entity, lens, ..) in &lenses {
        cameras[lens.0 as usize] = entity;
    }
    let split = !story::active(c.state())
        && c.screen != Screen::Menu
        && c.partner.is_some()
        && c.setup.browser.is_none();
    let half = window.height() / scale.0 / 2.;
    pins::render(
        &mut commands,
        &mut glyphs,
        &ink.1,
        &lettering.pins,
        cameras,
        if split { half } else { f32::INFINITY },
    );
    let targets: Vec<_> = ink
        .0
        .iter_mut()
        .map(|(node, _, _, _, _)| {
            if split
                && let Val::Px(y) = node.top
                && y >= half
            {
                node.top = px(y - half);
                cameras[1]
            } else {
                cameras[0]
            }
        })
        .collect();
    for (slot, mut target, mut node, mut bg, mut text, mut color, mut font) in &mut existing {
        let Some((next, fill, content, tint, size)) = ink.0.get(slot.0) else {
            if node.display != Display::None {
                node.display = Display::None;
            }
            continue;
        };
        if target.0 != targets[slot.0] {
            target.0 = targets[slot.0];
        }
        if *node != *next {
            *node = next.clone();
        }
        if bg.0 != *fill {
            bg.0 = *fill;
        }
        if text.0 != *content {
            text.0.clone_from(content);
        }
        if color.0 != *tint {
            color.0 = *tint;
        }
        if font.font_size != FontSize::Px(*size) {
            font.font_size = FontSize::Px(*size);
            font.font = lettering.face(*size);
        }
    }
    for (i, (node, fill, content, tint, size)) in ink.0.into_iter().enumerate().skip(count) {
        commands.spawn((
            Slot(i),
            UiTargetCamera(targets[i]),
            node,
            BackgroundColor(fill),
            Text::new(content),
            TextColor(tint),
            TextFont {
                font_size: FontSize::Px(size),
                font: lettering.face(size),
                ..default()
            },
            ZIndex(i as i32),
        ));
    }
}
