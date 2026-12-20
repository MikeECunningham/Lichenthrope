//! A command party resumes from a content-addressed prefix. Only the shared
//! tape identity is needed on returning peers. New participants may request
//! verified inputs for a public, clean start. Checkpoints are always local.
mod initial;
use super::{Header, Reader, invite::Invite};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize)]
pub(super) enum Offer {
    Start(Box<Invite>),
    Continue(Point),
}
impl Offer {
    pub fn with_party(self, players: u32) -> Result<Self, String> {
        Ok(match self {
            Self::Start(invitation) => Self::Start(Box::new(invitation.with_party(players)?)),
            Self::Continue(point) if point.players == players => self,
            Self::Continue(point) => {
                return Err(format!(
                    "This save needs {} human seats. The group has {players}.",
                    point.players
                ));
            }
        })
    }
}

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Point {
    pub players: u32,
    pub ticks: u64,
    // Include the initial entry, seed, negotiated rules and mod identity.
    pub header: [u8; 32],
    pub digest: [u8; 32],
}
pub(super) struct Resolved {
    pub path: PathBuf,
    pub ticks: u64,
    pub source: [u8; 32],
    temporary: bool,
}

impl Drop for Resolved {
    fn drop(&mut self) {
        if self.temporary {
            let _ = std::fs::remove_file(&self.path);
            if let Some(dir) = self.path.parent() {
                let _ = std::fs::remove_dir(dir);
            }
        }
    }
}

impl Point {
    pub fn validate_transfer(self, header: &Header) -> Result<(), String> {
        initial::validate(self, header)
    }

    pub fn stage(self, root: &Path) -> std::io::Result<Resolved> {
        // A failed or cancelled admission must not replace any local recording.
        let cache = root.join("Cache/Chronicle");
        std::fs::create_dir_all(&cache)?;
        let id = std::process::id();
        // Concurrent transfers can finish and start in either order. Avoid
        // reusing a just-retired path while another caller is checking it.
        // create_dir is still authoritative after a process restart.
        use std::sync::atomic::{AtomicU64, Ordering};
        static SERIAL: AtomicU64 = AtomicU64::new(0);
        for _ in 0..256 {
            let n = SERIAL.fetch_add(1, Ordering::Relaxed);
            let dir = cache.join(format!("incoming-{id}-{n}"));
            match std::fs::create_dir(&dir) {
                Ok(()) => {
                    return Ok(Resolved {
                        path: dir.join("party.lct"),
                        ticks: self.ticks,
                        source: self.digest,
                        temporary: true,
                    });
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e),
            }
        }
        Err(std::io::Error::other(
            "No staging directory available for party.",
        ))
    }

    pub fn for_reader(reader: &Reader) -> Option<Self> {
        let room = reader.header.entry.as_ref()?.room.as_ref()?;
        if room.honour || room.humans < 2 || reader.count == 0 {
            return None;
        }
        let bytes = rmp_serde::to_vec(&reader.header).ok()?;
        Some(Self {
            players: room.humans,
            ticks: reader.count,
            header: *blake3::hash(&bytes).as_bytes(),
            digest: reader.id,
        })
    }

    pub fn possible(self, wanted: Self) -> bool {
        self.header == wanted.header && self.players == wanted.players && self.ticks >= wanted.ticks
    }

    pub fn resolve(self, root: &Path, players: u32) -> Result<(Resolved, Header), String> {
        if self.ticks == 0 || self.players != players || !(2..=32).contains(&players) {
            return Err("This save needs the original number of human seats.".into());
        }
        for path in super::library::candidates(root, self) {
            let Ok(mut reader) = Reader::open(&path) else {
                continue;
            };
            if !Self::for_reader(&reader).is_some_and(|p| p.possible(self))
                || reader.prefix_id(self.ticks).ok() != Some(self.digest)
            {
                continue;
            }
            return Ok((
                Resolved {
                    path,
                    ticks: self.ticks,
                    source: reader.id,
                    temporary: false,
                },
                reader.header,
            ));
        }
        Err(
            "No matching game in this replay library. Use the recording from the original party."
                .into(),
        )
    }
}
