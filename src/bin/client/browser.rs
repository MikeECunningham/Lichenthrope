//! Named timeline slots. Only inspect the selected recording, and always run
//! the normal format, version and checkpoint checks when loading or replaying.
use super::*;
use bevy::input::keyboard::KeyboardInput;
use std::{fs, path::Path, time::SystemTime};

const ROWS: usize = 8;
// The recording header stores the BLAKE3 checksum of the complete encoded
// timeline. Bind the PNG to this checksum, not just the filename or tick.
const WIDTH: u32 = 320;
const HEIGHT: u32 = 180;
const KEY: &str = "Lichenthrope timeline";

#[derive(Clone, PartialEq, Eq)]
pub struct Capture {
    path: PathBuf,
    checksum: String,
    modified: SystemTime,
}
impl Capture {
    fn for_slot(path: &Path) -> Option<Self> {
        use std::io::Read;
        let mut file = fs::File::open(path).ok()?;
        let modified = file.metadata().ok()?.modified().ok()?;
        let mut header = [0; 40];
        file.read_exact(&mut header).ok()?;
        Some(Self {
            path: path.to_owned(),
            checksum: lichenthrope::hex(header[8..].try_into().ok()?),
            modified,
        })
    }
    fn sidecar(&self) -> PathBuf {
        let mut name = self.path.as_os_str().to_owned();
        name.push(".preview.png");
        name.into()
    }
    fn read(&self) -> Option<Image> {
        let file = self.sidecar();
        let meta = fs::symlink_metadata(&file).ok()?;
        if !meta.is_file() || meta.len() > 512 * 1024 {
            return None;
        }
        let bytes = fs::read(file).ok()?;
        let mut reader = png::Decoder::new(std::io::Cursor::new(bytes))
            .read_info()
            .ok()?;
        let info = reader.info();
        if info.width != WIDTH
            || info.height != HEIGHT
            || info.color_type != png::ColorType::Rgb
            || info.bit_depth != png::BitDepth::Eight
            || !info
                .uncompressed_latin1_text
                .iter()
                .any(|t| t.keyword == KEY && t.text == self.checksum)
        {
            return None;
        }
        let mut pixels = vec![0; (WIDTH * HEIGHT * 3) as usize];
        reader.next_frame(&mut pixels).ok()?;
        let image = ::image::RgbImage::from_raw(WIDTH, HEIGHT, pixels)?;
        Some(Image::from_dynamic(image.into(), true, default()))
    }
    fn store(&self, pixels: &::image::RgbImage) -> Result<bool, String> {
        use std::io::Write;
        if pixels.dimensions() != (WIDTH, HEIGHT) {
            return Err("Unexpected screenshot dimensions".into());
        }
        // GPU readback may finish after the user replaced or deleted a slot.
        if Self::for_slot(&self.path).as_ref() != Some(self) {
            return Ok(false);
        }
        let mut bytes = Vec::new();
        {
            let mut png = png::Encoder::new(&mut bytes, WIDTH, HEIGHT);
            png.set_color(png::ColorType::Rgb);
            png.set_depth(png::BitDepth::Eight);
            png.add_text_chunk(KEY.to_string(), self.checksum.clone())
                .map_err(|e| e.to_string())?;
            png.write_header()
                .and_then(|mut writer| writer.write_image_data(pixels))
                .map_err(|e| e.to_string())?;
        }
        let file = self.sidecar();
        let staging = file.with_extension(format!("{}.tmp", std::process::id()));
        let mut out = fs::File::create_new(&staging).map_err(|e| e.to_string())?;
        let written = out.write_all(&bytes);
        drop(out);
        if let Err(e) = written.and_then(|()| fs::rename(&staging, &file)) {
            let _ = fs::remove_file(staging);
            return Err(e.to_string());
        }
        Ok(true)
    }
}

pub fn save(c: &mut Client, path: &str) -> Result<(), String> {
    c.timeline().save(path)?;
    c.thumbnail = Capture::for_slot(Path::new(path));
    Ok(())
}

#[derive(Default)]
pub struct Gallery {
    // Only retain the visible page. A refresh or a finished capture invalidates it.
    generation: Option<(std::time::Instant, usize)>,
    nodes: Vec<Entity>,
}
pub fn previews(
    client: Res<Client>,
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut gallery: Local<Gallery>,
) {
    let menu = client
        .setup
        .browser
        .as_ref()
        .filter(|b| b.editing.is_none() && b.confirm.is_none());
    let stamp = menu.map(|b| (b.updated, b.selected));
    if stamp == gallery.generation {
        return;
    }
    gallery.generation = stamp;
    for id in gallery.nodes.drain(..) {
        commands.entity(id).despawn();
    }
    let Some(b) = menu else { return };
    for (i, slot) in b
        .slots
        .iter()
        .enumerate()
        .skip(b.selected / ROWS * ROWS)
        .take(ROWS)
    {
        let Some(image) = Capture::for_slot(&slot.path).and_then(|c| c.read()) else {
            continue;
        };
        let handle = images.add(image);
        let mut add = |x: f32, y: f32, w: f32, h: f32| {
            let entity = commands
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(x),
                        top: px(y),
                        width: px(w),
                        height: px(h),
                        ..default()
                    },
                    ImageNode::new(handle.clone()),
                    ZIndex(256),
                ))
                .id();
            gallery.nodes.push(entity);
        };
        add(145., 162. + (i % ROWS) as f32 * 49., 64., 36.);
        if b.selected == i && matches!(b.preview, Some(Ok(_))) {
            add(776., 145., 320., 180.);
        }
    }
}

pub fn capture(
    mut c: ResMut<Client>,
    mut commands: Commands,
    lenses: Query<(&art::Lens, &Transform, &Projection, &DistanceFog)>,
    mut target: Local<Option<Handle<Image>>>,
    mut previous: Local<Option<Entity>>,
    mut images: ResMut<Assets<Image>>,
) {
    use bevy::{
        camera::RenderTarget,
        render::{
            render_resource::TextureFormat,
            view::screenshot::{Screenshot, ScreenshotCaptured},
        },
    };
    // A tiny, reusable offscreen target. Rendering the primary lens once
    // omits UI and never has to download the whole desktop or hide menus.
    let image = target.get_or_insert_with(|| {
        images.add(Image::new_target_texture(
            WIDTH,
            HEIGHT,
            TextureFormat::Bgra8UnormSrgb,
            None,
        ))
    });
    if let Some(camera) = previous.take() {
        commands.entity(camera).despawn();
    }
    let Some(save) = c.thumbnail.take() else {
        return;
    };
    let Some((_, pose, projection, fog)) = lenses.iter().find(|(l, ..)| l.0 == 0) else {
        return;
    };
    *previous = Some(
        commands
            .spawn((
                Camera3d::default(),
                Camera {
                    order: -1,
                    ..default()
                },
                *pose,
                projection.clone(),
                fog.clone(),
                Msaa::Sample4,
                RenderTarget::Image(image.clone().into()),
            ))
            .id(),
    );
    commands.spawn(Screenshot::image(image.clone())).observe(
        move |shot: On<ScreenshotCaptured>, mut c: ResMut<Client>| {
            let result = shot
                .image
                .clone()
                .try_into_dynamic()
                .map_err(|e| e.to_string())
                .and_then(|image| save.store(&image.into_rgb8()));
            match result {
                Ok(true) => {
                    if let Some(menu) = c.setup.browser.as_mut() {
                        menu.updated = std::time::Instant::now();
                    }
                }
                Err(e) => warn!("Optional timeline preview failed: {e}"),
                Ok(false) => {}
            }
        },
    );
}

struct Entry {
    path: PathBuf,
    edited: SystemTime,
    size: u64,
}
impl Entry {
    fn name(&self) -> String {
        self.path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .chars()
            .take(42)
            .collect()
    }
    fn age(&self) -> String {
        let secs = self
            .edited
            .elapsed()
            .map(|d| d.as_secs())
            .unwrap_or_default();
        if secs < 60 {
            "Just now".to_owned()
        } else if secs < 3600 {
            format!("{} min ago", secs / 60)
        } else if secs < 86400 {
            format!("{} h ago", secs / 3600)
        } else {
            format!("{} d ago", secs / 86400)
        }
    }
    fn check(&self) -> Result<(), String> {
        let meta = fs::symlink_metadata(&self.path).map_err(|e| e.to_string())?;
        if meta.is_file()
            && self.edited == meta.modified().unwrap_or(SystemTime::UNIX_EPOCH)
            && self.size == meta.len()
        {
            Ok(())
        } else {
            Err("This file changed. Refresh before continuing.".into())
        }
    }
    fn file(&self) -> Result<&str, String> {
        self.path
            .to_str()
            .ok_or_else(|| "This file needs a UTF-8 name".to_owned())
    }
}

struct Preview {
    mode: Mode,
    map: String,
    time: String,
    seed: u64,
    progress: String,
    checkpoints: usize,
    playable: bool,
    network: bool,
}
impl Preview {
    fn read(f: &Entry) -> Result<Self, String> {
        let t = Timeline::load(f.file()?)?;
        let s = t.state();
        let secs = s.tick / HZ as u64;
        let progress = if let Some(c) = &s.game.campaign {
            format!("Encounter {} of {}", c.index + 1, c.chapters.len())
        } else if s.mode == Mode::Survival {
            format!("Battery {}   /   Wave {}", s.game.battery, s.game.wave)
        } else {
            format!("Round {}   /   {} fighters", s.game.round, s.actors.len())
        };
        Ok(Self {
            mode: s.mode,
            map: s.arena.name.replace('_', " "),
            time: format!(
                "{:02}:{:02}:{:02}",
                secs / 3600,
                (secs / 60) % 60,
                secs % 60
            ),
            seed: s.seed,
            progress,
            checkpoints: t.record().checkpoints().count(),
            playable: can_control(s),
            // Use exactly the lobby's eligibility checks. A solo game may
            // already have a companion slot available for an incoming guest.
            network: lichenthrope::lobby::room::Room::saved(&t, 1).is_ok(),
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    Row(usize),
    Host,
    New,
    Save,
    Delete,
    Resume,
    Watch,
    Prev,
    Next,
    Close,
    Refresh,
    Confirm,
    Cancel,
}
pub struct Browser {
    folder: PathBuf,
    updated: std::time::Instant,
    slots: Vec<Entry>,
    selected: usize,
    preview: Option<Result<Preview, String>>,
    pub(super) editing: Option<String>,
    confirm: Option<Choice>,
    message: String,
}

fn folder(save: &str) -> PathBuf {
    Path::new(save)
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
        .to_owned()
}
pub fn toggle(c: &Client) -> Rect {
    if c.screen == Screen::Menu {
        Rect::new(350., 639., 520., 678.)
    } else {
        let y = if c.partner.is_some() { 95. } else { 272. };
        Rect::new(377., y + 178., 903., y + 220.)
    }
}
impl Browser {
    pub fn open(save: &str) -> Self {
        let mut b = Self {
            folder: folder(save),
            updated: std::time::Instant::now(),
            slots: Vec::new(),
            selected: 0,
            preview: None,
            editing: None,
            confirm: None,
            message: String::new(),
        };
        b.refresh();
        b
    }
    fn refresh(&mut self) {
        self.updated = std::time::Instant::now();
        self.slots.clear();
        self.message.clear();
        match fs::read_dir(&self.folder) {
            Ok(files) => {
                for file in files.flatten() {
                    let path = file.path();
                    if !path
                        .extension()
                        .is_some_and(|v| v.eq_ignore_ascii_case("ltln"))
                    {
                        continue;
                    }
                    let Ok(meta) = file.metadata() else { continue };
                    if !meta.is_file() {
                        continue;
                    }
                    self.slots.push(Entry {
                        path,
                        edited: meta.modified().unwrap_or(SystemTime::UNIX_EPOCH),
                        size: meta.len(),
                    });
                }
            }
            Err(e) => self.message = e.to_string(),
        }
        self.slots
            .sort_by(|a, b| b.edited.cmp(&a.edited).then(a.path.cmp(&b.path)));
        self.select(0);
    }
    fn select(&mut self, index: usize) {
        self.selected = index.min(self.slots.len().saturating_sub(1));
        self.preview = self.slots.get(self.selected).map(Preview::read);
        self.confirm = None;
    }
    fn chosen(&self) -> Result<&Entry, String> {
        self.slots
            .get(self.selected)
            .ok_or("Select a recording".into())
    }
    fn action(&mut self, button: Choice, c: &mut Client) -> Result<bool, String> {
        use Choice::*;
        self.message.clear();
        let live = matches!(c.screen, Screen::Paused | Screen::Finished);
        match button {
            Close => return Ok(true),
            Refresh => self.refresh(),
            Prev => self.select(self.selected.saturating_sub(ROWS)),
            Next => self.select(self.selected.saturating_add(ROWS)),
            Row(i) => self.select(i),
            New if live => self.editing = Some(String::new()),
            Save if live && self.chosen().is_ok() => self.confirm = Some(Save),
            Delete if self.chosen().is_ok() => self.confirm = Some(Delete),
            Host if !live => {
                let f = self.chosen()?;
                f.check()?;
                network::host_save(c, f.file()?)?;
                return Ok(true);
            }
            Resume | Watch => {
                let f = self.chosen()?;
                f.check()?;
                let path = f.file()?.to_owned();
                let old = std::mem::replace(&mut c.save, path);
                if let Err(e) = c.load(button == Watch) {
                    c.save = old;
                    return Err(e);
                }
                return Ok(true);
            }
            Cancel => {
                self.confirm = None;
                self.editing = None;
            }
            Confirm if self.editing.is_some() && live => {
                let name = self.editing.as_ref().unwrap().trim().to_owned();
                if name.is_empty()
                    || name.chars().count() > 32
                    || !name
                        .chars()
                        .all(|k| k.is_alphanumeric() || " -_".contains(k))
                {
                    return Err("Use 1–32 letters, digits, spaces, underscores or dashes.".into());
                }
                let path = self.folder.join(format!("{name}.ltln"));
                if path.symlink_metadata().is_ok() {
                    return Err("This name already exists. Choose a different name.".into());
                }
                let path = path.to_str().ok_or("Folder needs a UTF-8 name")?;
                save(c, path)?;
                c.save = path.to_owned();
                self.editing = None;
                self.refresh();
                self.message = format!("Saved {name}.ltln");
            }
            Confirm if self.confirm.is_some() => {
                let op = self.confirm.take();
                let f = self.chosen()?;
                f.check()?;
                if op == Some(Delete) {
                    let preview = Capture::for_slot(&f.path);
                    fs::remove_file(&f.path).map_err(|e| e.to_string())?;
                    if let Some(preview) = preview
                        && preview.read().is_some()
                    {
                        let _ = fs::remove_file(preview.sidecar());
                    }
                    self.refresh();
                    self.message = "Recording deleted".into();
                } else if op == Some(Save) && live {
                    let path = f.file()?.to_string();
                    save(c, &path)?;
                    c.save = path;
                    self.refresh();
                    self.message = "Recording replaced".into();
                }
            }
            _ => {}
        }
        Ok(false)
    }

    pub(super) fn buttons(&self, live: bool) -> Vec<(Choice, Rect, String)> {
        use Choice::*;
        let mut result = Vec::new();
        let mut add = |op, x: f32, y: f32, w: f32, name: &str| {
            result.push((op, Rect::new(x, y, x + w, y + 40.), name.to_owned()))
        };
        if self.editing.is_some() || self.confirm.is_some() {
            let label = match self.confirm {
                Some(Delete) => "Delete permanently",
                Some(Save) => "Replace recording",
                _ => "Create save",
            };
            add(Confirm, 735., 472., 204., label);
            add(Cancel, 947., 472., 190., "Cancel");
        } else {
            add(Close, 996., 76., 141., "Esc   Back");
            let start = self.selected / ROWS * ROWS;
            for (i, f) in self.slots.iter().enumerate().skip(start).take(ROWS) {
                add(
                    Row(i),
                    139.,
                    160. + (i % ROWS) as f32 * 49.,
                    550.,
                    &f.name(),
                )
            }
            if !self.slots.is_empty() {
                add(Prev, 139., 565., 130., "<    Previous");
                add(Next, 559., 565., 130., "Next    >");
                if let Some(Ok(p)) = &self.preview {
                    if p.playable {
                        add(Resume, 735., 425., 194., "Enter    Load");
                    }
                    if p.network && !live {
                        add(Host, 735., 474., 194., "Host saved game");
                    }
                    add(Watch, 937., 425., 200., "R    Replay");
                }
                if live {
                    add(Save, 735., 474., 194., "Replace save");
                }
                add(Delete, 937., 474., 200., "Delete");
            }
            add(Refresh, 735., 565., 194., "Refresh");
            if live {
                add(New, 937., 565., 200., "N    New save");
            }
        }
        result
    }
    pub fn draw(&self, c: &Client, ink: &mut overlay::Ink) {
        use Choice::*;
        use overlay::{BACK, DARK, FOG, INK, RED, SKY, WARM, WHITE, rect};
        let live = matches!(c.screen, Screen::Paused | Screen::Finished);
        let point = c.cursor.unwrap_or(Vec2::NEG_ONE);
        ink.panel(rect(100., 47., 1080., 626.), BACK);
        ink.text(139., 66., 43., WHITE, "Saves and replays");
        ink.panel(rect(139., 133., 998., 1.), DARK);
        if self.slots.is_empty() {
            ink.text(139., 215., 22., WHITE, "No recordings in this folder");
            ink.text(
                139.,
                251.,
                17.,
                FOG,
                "Use F5 in a game or pause and choose New save.",
            );
        } else {
            ink.text(
                345.,
                575.,
                16.,
                FOG,
                format!(
                    "Page {} of {}",
                    1 + self.selected / ROWS,
                    self.slots.len().div_ceil(ROWS)
                ),
            );
            if let Some(Ok(p)) = &self.preview {
                ink.panel(rect(776., 145., 320., 180.), DARK);
                ink.text(890., 224., 16., FOG, "No preview");
                ink.text(
                    736.,
                    333.,
                    18.,
                    WHITE,
                    format!(
                        "{}   /   {}",
                        p.mode.label(),
                        p.map.chars().take(25).collect::<String>()
                    ),
                );
                let status = if p.network {
                    "Multiplayer"
                } else if !p.playable {
                    "Replay only"
                } else {
                    ""
                };
                ink.text(
                    736.,
                    363.,
                    16.,
                    WARM,
                    format!("{}    {}", p.progress, status),
                );
                ink.text(
                    736.,
                    392.,
                    14.,
                    FOG,
                    format!(
                        "{}   /   {} checkpoints   /   Seed {}",
                        p.time, p.checkpoints, p.seed
                    ),
                );
            } else if let Some(Err(e)) = &self.preview {
                ink.text(736., 169., 26., RED, "Unavailable");
                ink.text(736., 218., 16., FOG, e.chars().take(46).collect::<String>());
            }
        }
        if self.confirm.is_some() || self.editing.is_some() {
            ink.panel(rect(132., 155., 568., 397.), DARK);
            if let Some(name) = &self.editing {
                ink.text(159., 209., 28., WHITE, "Name the new save");
                ink.text(159., 265., 22., WARM, format!("{name}_"));
                ink.text(
                    159.,
                    330.,
                    16.,
                    FOG,
                    "Letters, digits, spaces, underscores and dashes.",
                );
                ink.text(159., 367., 16., FOG, "Enter to save. Esc to cancel.");
            } else if let Ok(f) = self.chosen() {
                let text = if self.confirm == Some(Delete) {
                    "Delete this recording?"
                } else {
                    "Replace this recording?"
                };
                ink.text(159., 210., 28., WHITE, text);
                ink.text(159., 267., 18., WARM, f.name());
                ink.text(159., 332., 16., FOG, "This action cannot be undone.");
            }
        }
        for (op, r, name) in self.buttons(live) {
            let selected = matches!(op,Row(i) if i==self.selected);
            let hover = r.contains(point);
            let fill = if hover {
                WARM
            } else if selected {
                SKY
            } else {
                DARK
            };
            let color = if hover || selected {
                INK
            } else if op == Delete || op == Confirm && self.confirm == Some(Delete) {
                RED
            } else {
                WHITE
            };
            ink.panel(r, fill);
            if let Row(i) = op {
                ink.text(
                    220.,
                    r.min.y + 9.,
                    17.,
                    color,
                    name.chars().take(33).collect::<String>(),
                );
                ink.text(589., r.min.y + 11., 14., color, self.slots[i].age());
            } else {
                ink.text(r.min.x + 13., r.min.y + 9., 17., color, name);
            }
        }
        if !self.message.is_empty() {
            ink.text(
                140.,
                628.,
                16.,
                WARM,
                self.message.chars().take(104).collect::<String>(),
            );
        }
    }
}

pub fn input(
    c: &mut Client,
    keys: &ButtonInput<KeyCode>,
    click: bool,
    scroll: f32,
    names: &mut Vec<KeyboardInput>,
) -> bool {
    use Choice::*;
    let point = c.cursor.unwrap_or(Vec2::NEG_ONE);
    if c.setup.browser.is_none() {
        if c.setup.editing.is_some()
            || c.setup.rules.typing.is_some()
            || c.setup.profiles.editing.is_some()
        {
            return false;
        }
        let toggled = matches!(c.screen, Screen::Menu | Screen::Paused | Screen::Finished)
            && click
            && toggle(c).contains(point);
        if toggled || keys.just_pressed(KeyCode::F2) && c.screen != Screen::Play {
            names.clear();
            c.setup.browser = Some(Browser::open(&c.save));
            return true;
        }
        return false;
    }
    let mut b = c.setup.browser.take().unwrap();
    let pressed = |key| keys.just_pressed(key);
    let live = matches!(c.screen, Screen::Paused | Screen::Finished);
    let op = if pressed(KeyCode::Escape) {
        Some(if b.editing.is_some() || b.confirm.is_some() {
            Cancel
        } else {
            Close
        })
    } else if click {
        b.buttons(live)
            .into_iter()
            .find(|(_, r, _)| r.contains(point))
            .map(|(op, ..)| op)
    } else if let Some(name) = &mut b.editing {
        for event in names.iter().filter(|e| e.state.is_pressed()) {
            if event.key_code == KeyCode::Backspace {
                name.pop();
            } else if let Some(text) = &event.text {
                for k in text.chars().filter(|k| !k.is_control()) {
                    if name.chars().count() < 32 {
                        name.push(k)
                    }
                }
            }
        }
        pressed(KeyCode::Enter).then_some(Confirm)
    } else if b.confirm.is_some() {
        None
    } else if pressed(KeyCode::ArrowDown) {
        Some(Row(b.selected + 1))
    } else if pressed(KeyCode::ArrowUp) {
        Some(Row(b.selected.saturating_sub(1)))
    } else if scroll < 0. || pressed(KeyCode::PageDown) {
        Some(Next)
    } else if scroll > 0. || pressed(KeyCode::PageUp) {
        Some(Prev)
    } else if pressed(KeyCode::KeyN) {
        Some(New)
    } else if pressed(KeyCode::KeyR) {
        Some(Watch)
    } else if pressed(KeyCode::Enter) {
        Some(Resume)
    } else if pressed(KeyCode::Delete) {
        Some(Delete)
    } else {
        None
    };
    names.clear();
    if let Some(op) = op {
        match b.action(op, c) {
            Ok(true) => return true,
            Ok(false) => {}
            Err(e) => b.message = e,
        }
    }
    c.setup.browser = Some(b);
    true
}

#[cfg(test)]
mod tests {
    use self::Choice::*;
    use super::*;

    #[test]
    fn browser_can_host_a_solo_recording_with_a_companion_but_not_an_empty_party() {
        let root = std::env::temp_dir().join(format!("lt-{}-solo-browser", std::process::id()));
        fs::create_dir(&root).unwrap();
        let path = root.join("solo.ltln");
        let name = path.to_str().unwrap();
        let c = Client::launch(std::iter::empty()).unwrap();
        for with_bot in [true, false] {
            let mut s = Snapshot::new(Mode::Survival, 42, c.home.clone());
            if !with_bot {
                s.actors.remove(&2);
            }
            Timeline::new(s).save(name).unwrap();
            let b = Browser::open(name);
            let can_host = |live| b.buttons(live).iter().any(|(action, ..)| *action == Host);
            assert!(!can_host(true));
            assert_eq!(can_host(false), with_bot);
        }
        fs::remove_file(path).unwrap();
        fs::remove_dir(root).unwrap();
    }

    #[test]
    fn slots_are_named_and_confirmed_before_any_destructive_operation() {
        let root = std::env::temp_dir().join(format!("lt-{}-browser", std::process::id()));
        fs::create_dir(&root).unwrap();
        let mut c = Client::launch(
            [
                "--mode".into(),
                "Arena".into(),
                "--save".into(),
                root.join("quick.ltln").to_str().unwrap().into(),
            ]
            .into_iter(),
        )
        .unwrap();
        c.screen = Screen::Paused;
        let mut browser = Browser::open(&c.save);
        assert!(browser.slots.is_empty());
        browser.action(New, &mut c).unwrap();
        browser.editing = Some("../unsafe".into());
        assert!(browser.action(Confirm, &mut c).is_err());
        browser.editing = Some("Last fight".into());
        browser.action(Confirm, &mut c).unwrap();
        assert_eq!(browser.slots.len(), 1);
        assert_eq!(
            browser.preview.as_ref().unwrap().as_ref().unwrap().mode,
            Mode::Arena
        );
        let path = root.join("Last fight.ltln");
        assert_eq!(Path::new(&c.save), path);
        let capture = c.thumbnail.take().unwrap();
        assert!(capture.read().is_none());
        let bytes = fs::read(&path).unwrap();
        let pixels = ::image::RgbImage::from_pixel(WIDTH, HEIGHT, ::image::Rgb([31, 65, 131]));
        assert!(capture.store(&pixels).unwrap());
        assert_eq!(bytes, fs::read(&path).unwrap());
        assert!(capture.read().is_some());
        let Match::Local(t) = &mut c.session else {
            unreachable!()
        };
        for _ in 0..8 {
            t.step(Frame::new())
        }
        browser.action(Save, &mut c).unwrap();
        assert_eq!(Timeline::load(&c.save).unwrap().end(), 0);
        browser.action(Confirm, &mut c).unwrap();
        assert_eq!(Timeline::load(&c.save).unwrap().end(), 8);
        let replacement = c.thumbnail.take().unwrap();
        assert!(replacement.read().is_none());
        assert!(!capture.store(&pixels).unwrap());
        fs::write(replacement.sidecar(), b"broken image").unwrap();
        assert!(replacement.read().is_none());
        assert!(replacement.store(&pixels).unwrap());
        assert!(replacement.read().is_some());
        browser.action(Watch, &mut c).unwrap();
        assert!(c.screen == Screen::Replay);
        assert_eq!(c.state().tick, 0);
        browser.action(Save, &mut c).unwrap();
        assert!(browser.confirm.is_none());
        browser.action(Resume, &mut c).unwrap();
        assert!(c.screen == Screen::Play);
        assert_eq!(c.state().tick, 8);
        c.screen = Screen::Paused;
        browser.action(Delete, &mut c).unwrap();
        browser.action(Cancel, &mut c).unwrap();
        assert!(path.exists());
        browser.action(Delete, &mut c).unwrap();
        browser.action(Confirm, &mut c).unwrap();
        assert!(!path.exists());
        assert!(!replacement.sidecar().exists());
        assert!(!replacement.store(&pixels).unwrap());
        fs::remove_dir(root).unwrap();
    }
}
