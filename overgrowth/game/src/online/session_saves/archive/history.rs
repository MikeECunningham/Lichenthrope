//! An autosave can be a playable checkpoint (card and optional tape) or a
//! complete run (tape only). Keep the ordinary slot zero as Continue's
//! recovery point, including when the most recent run ended in defeat.
use super::*;
use std::time::UNIX_EPOCH;

pub const WINDOW: usize = 12;
pub const RUN_VERSION: u64 = 3;
static ROTATE: OnceLock<fn(&Path)> = OnceLock::new();

pub fn install_rotation(trim: fn(&Path)) {
    ROTATE.set(trim).expect("history already installed");
}

fn regular(path: &Path) -> bool {
    path.symlink_metadata().is_ok_and(|meta| meta.is_file())
}

// Files are immutable once published. Linking them keeps even a long match
// cheap to retain. Always create exclusively on filesystems without links.
fn retain(source: &Path, target: &Path) -> io::Result<()> {
    if !regular(source) {
        return Err(io::ErrorKind::InvalidData.into());
    }
    match fs::hard_link(source, target) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => Err(e),
        Err(_) => {
            let mut src = File::open(source)?;
            let mut dst = File::create_new(target)?;
            let copied = io::copy(&mut src, &mut dst).and_then(|_| dst.sync_all());
            if let Ok(time) = src.metadata().and_then(|m| m.modified()) {
                let _ = dst.set_modified(time);
            }
            drop(dst);
            if copied.is_err() {
                let _ = fs::remove_file(target);
            }
            copied
        }
    }
}

impl Card {
    // Never recycle a media nonce. A prior card keeps its own image and
    // timeline. Only the small manifest changes names when slot zero moves.
    pub(super) fn retain_previous(&self, bytes: &[u8]) -> io::Result<()> {
        let id = validate_header(bytes).ok_or(io::ErrorKind::InvalidData)?;
        let backup = self.manifest.with_file_name(format!("auto-{id}.json"));
        match retain(&self.manifest, &backup) {
            Err(e)
                if e.kind() == io::ErrorKind::AlreadyExists
                    && regular(&backup)
                    && fs::read(&backup)? == bytes =>
            {
                Ok(())
            }
            other => other,
        }
    }
    pub(super) fn rotate(&self) {
        if let (Some(trim), Some(root)) = (ROTATE.get(), self.data.parent()) {
            trim(root);
        }
    }
}

#[derive(Clone)]
pub struct Checkpoint {
    pub path: PathBuf,
    pub current: bool,
    pub modified: SystemTime,
    pub identity: [u8; 32],
    pub image: String,
    pub mode: String,
    pub map: String,
    pub date: String,
    pub tape: Option<(PathBuf, [u8; 32], u64)>,
}

impl Checkpoint {
    fn checked(&self, root: &Path) -> io::Result<(Card, Vec<u8>)> {
        let mut card = Card::new(root, 0).ok_or(io::ErrorKind::InvalidInput)?;
        if !self.current {
            let nonce = self
                .image
                .strip_prefix("Textures/SessionSaves/slot0-")
                .and_then(|s| s.strip_suffix(".jpg"))
                .filter(|n| !n.is_empty() && n.bytes().all(|x| x.is_ascii_digit()))
                .ok_or(io::ErrorKind::InvalidInput)?;
            // Do not remove the live media if a previous exchange failed.
            if card.read().is_some_and(|(_, live)| live == self.image) {
                return Err(io::ErrorKind::InvalidData.into());
            }
            card.manifest.set_file_name(format!("auto-{nonce}.json"));
        }
        if self.path != card.manifest || !regular(&card.manifest) {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let (bytes, image) = card.read().ok_or(io::ErrorKind::NotFound)?;
        if image != self.image || blake3::hash(&bytes).as_bytes() != &self.identity {
            return Err(io::Error::other("The checkpoint has changed."));
        }
        Ok((card, bytes))
    }
    pub fn remove(&self, root: &Path) -> io::Result<()> {
        let (card, bytes) = self.checked(root)?;
        fs::remove_file(&card.manifest)?;
        card.remove_media(&bytes, &self.image);
        Ok(())
    }
    pub fn keep(&self, root: &Path) -> io::Result<i32> {
        let (card, bytes) = self.checked(root)?;
        let thumb = card.data.join(&self.image);
        let tape = self.tape.as_ref().map(|(p, _, _)| p.as_path());
        // A save received without its optional thumbnail is still usable.
        promote(
            root,
            &bytes,
            regular(&thumb).then_some(thumb.as_path()),
            tape,
        )
    }
}

pub fn checkpoints(root: &Path) -> Vec<Checkpoint> {
    let Some(mut card) = Card::new(root, 0) else {
        return vec![];
    };
    let dir = card.data.join("SessionSaves");
    if !dir.symlink_metadata().is_ok_and(|m| m.is_dir()) {
        return vec![];
    }
    let mut entries = vec![card.manifest.clone()];
    if let Ok(files) = fs::read_dir(&dir) {
        entries.extend(
            files
                .flatten()
                .filter(|f| {
                    f.file_name()
                        .to_str()
                        .and_then(|s| s.strip_prefix("auto-")?.strip_suffix(".json"))
                        .is_some_and(|id| {
                            !id.is_empty()
                                && id.len() <= 24
                                && id.bytes().all(|b| b.is_ascii_digit())
                        })
                })
                .map(|f| f.path()),
        );
    }
    let mut live = None;
    entries
        .into_iter()
        .filter_map(|path| {
            let current = path.file_name()? == "slot0.json";
            let meta = path.symlink_metadata().ok()?;
            if !meta.is_file() {
                return None;
            }
            card.manifest = path.clone();
            let (bytes, json, image) = card.read_record()?;
            let id = header_id(&json)?;
            if current {
                live = Some(image.clone());
            } else if path != dir.join(format!("auto-{id}.json")) || live.as_ref() == Some(&image) {
                return None;
            }
            let tape = card.recording_data(&json, &image);
            Some(Checkpoint {
                path,
                current,
                modified: meta.modified().unwrap_or(UNIX_EPOCH),
                identity: *blake3::hash(&bytes).as_bytes(),
                mode: mode_label(&json),
                map: json["map_name"]
                    .as_str()
                    .or_else(|| json["map"].as_str())?
                    .to_owned(),
                date: json["date"].as_str()?.to_owned(),
                image,
                tape,
            })
        })
        .collect()
}

/// A full game ends after its last playable checkpoint. Persist the
/// timeline as a distinct card type, never overlay earlier world data.
pub struct Run<'a> {
    pub source: &'a Path,
    pub id: [u8; 32],
    pub ticks: u64,
    pub map: &'a str,
    pub mode: &'a str,
    pub date: &'a str,
    pub preview: Option<&'a Checkpoint>,
}
impl Run<'_> {
    pub fn keep(self, root: &Path) -> io::Result<i32> {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_micros();
        let name = Path::new(self.map)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or(self.map)
            .replace('_', " ");
        let mode = if self.mode.is_empty() {
            self.preview.map_or("Game", |p| p.mode.as_str())
        } else {
            self.mode
        };
        let bytes = serde_json::to_vec(&json!({
            "version": RUN_VERSION, "image_id": nonce.to_string(), "date": self.date,
            "map":self.map,"map_name":name,"mode":mode,
            "timeline":{"version":1,"digest":blake3::Hash::from_bytes(self.id).to_hex().as_str(),"ticks":self.ticks}
        }))?;
        let preview = self.preview.and_then(|p| {
            let (card, _) = p.checked(root).ok()?;
            let path = card.data.join(&p.image);
            regular(&path).then_some(path)
        });
        promote(root, &bytes, preview.as_deref(), Some(self.source))
    }
}

pub fn is_run(root: &Path, slot: i32) -> bool {
    slot > 0
        && Card::new(root, slot)
            .and_then(|c| c.read_record())
            .is_some_and(|(_, v, _)| v["version"] == RUN_VERSION)
}

fn promote(
    root: &Path,
    bytes: &[u8],
    thumb: Option<&Path>,
    tape: Option<&Path>,
) -> io::Result<i32> {
    let id = validate_header(bytes).ok_or(io::ErrorKind::InvalidData)?;
    let data = root.join("Data");
    fs::create_dir_all(data.join("SessionSaves"))?;
    if thumb.is_some() {
        fs::create_dir_all(data.join("Textures/SessionSaves"))?
    }
    for slot in 1..=i32::MAX {
        let card = Card::new(root, slot).ok_or(io::ErrorKind::InvalidInput)?;
        if card.occupied()? || super::super::cards::REQUESTS.contains(slot) {
            continue;
        }
        let picture = image(slot, &id);
        let jpg = data.join(&picture);
        let recording = card.tape(&picture);
        if jpg.try_exists()? || recording.try_exists()? {
            continue;
        }
        let mut created = Vec::new();
        let result = (|| {
            for (source, path) in [(thumb, &jpg), (tape, &recording)] {
                if let Some(source) = source {
                    retain(source, path)?;
                    created.push(path);
                }
            }
            // Publish last. If another client reserved this slot, leave
            // their manifest alone and retry with the next slot number.
            let tmp = card
                .manifest
                .with_extension(format!("json.keep.{}.{id}", std::process::id()));
            write_new(&tmp, bytes)?;
            let result = retain(&tmp, &card.manifest);
            let _ = fs::remove_file(tmp);
            result
        })();
        match result {
            Ok(()) => return Ok(slot),
            Err(e) => {
                for file in created {
                    let _ = fs::remove_file(file);
                }
                if e.kind() != io::ErrorKind::AlreadyExists {
                    return Err(e);
                }
            }
        }
    }
    Err(io::Error::other("No free save slots"))
}
