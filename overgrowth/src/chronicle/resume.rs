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
    // The wire clock carries on at its original cadence after a late join.
    Join { point: Point, origin: u64 },
}
impl Offer {
    pub fn with_party(self, players: u32) -> Result<Self, String> {
        Ok(match self {
            Self::Join { .. } => {
                return Err("Live invitations are created only by an active host.".into());
            }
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
// Only a running lobby can offer a chapter it produced itself. Continuing a
// file from disk must never implicitly publish a user's prior progression.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Transfer {
    Initial,
    OpenLocal,
    Live,
}
#[derive(Default)]
pub(super) struct Prefixes {
    pub ids: std::collections::BTreeMap<u64, Vec<[u8; 32]>>,
    pub longest: Option<(u64, [u8; 32], PathBuf)>,
}
impl Prefixes {
    pub fn consider(&mut self, point: Point, path: &Path) {
        self.ids.entry(point.ticks).or_default().push(point.digest);
        if self
            .longest
            .as_ref()
            .is_none_or(|(ticks, _, _)| point.ticks > *ticks)
        {
            self.longest = Some((point.ticks, point.digest, path.to_owned()));
        }
    }
    // The header and seed are shared by all branches. Check the actual
    // commands through each candidate tick during the existing copy pass.
    pub fn matched(&mut self, writer: &super::Writer) -> Option<[u8; 32]> {
        let tick = writer.confirmed()?;
        if self.ids.first_key_value()?.0 != &tick {
            return None;
        }
        let id = writer.prefix_digest();
        self.ids.pop_first()?.1.contains(&id).then_some(id)
    }
    pub fn earlier(&self) -> Option<Reader> {
        let (ticks, id, path) = self.longest.as_ref()?;
        let local = Reader::open(path).ok()?;
        (local.count == *ticks && local.id == *id).then_some(local)
    }
}
pub(super) struct Resolved {
    // Only digests of local histories matched against the incoming byte
    // stream. Checkpoint memory never crosses the network.
    pub anchors: Vec<[u8; 32]>,
    pub shorter: Prefixes,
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
    pub fn validate_transfer(self, header: &Header, scope: Transfer) -> Result<(), String> {
        initial::validate(self, header, scope)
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
                        anchors: vec![],
                        shorter: Prefixes::default(),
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
        if room.honour || reader.count == 0 {
            return None;
        }
        let bytes = rmp_serde::to_vec(&reader.header).ok()?;
        Some(Self {
            players: room.humans.max(reader.joined.into()),
            ticks: reader.count,
            header: *blake3::hash(&bytes).as_bytes(),
            digest: reader.id,
        })
    }

    pub fn possible(self, wanted: Self) -> bool {
        self.header == wanted.header && self.players >= wanted.players && self.ticks >= wanted.ticks
    }

    pub fn resolve(
        self,
        root: &Path,
        players: u32,
        prefixes: &mut Prefixes,
    ) -> Result<(Resolved, Header), String> {
        if self.ticks == 0 || self.players != players || !(1..=32).contains(&players) {
            return Err("This save needs the original number of human seats.".into());
        }
        let mut found: Option<(Resolved, Header)> = None;
        for path in super::library::candidates(root, self, prefixes) {
            let Ok(mut reader) = Reader::open(&path) else {
                continue;
            };
            if !Self::for_reader(&reader).is_some_and(|p| p.possible(self))
                || reader.prefix_id(self.ticks).ok() != Some(self.digest)
            {
                continue;
            }
            // An exact copy may be a download that was never watched. A
            // longer game played here can have newer checkpoints than it.
            if let Some((source, _)) = &mut found {
                source.anchors.push(reader.id);
            } else {
                found = Some((
                    Resolved {
                        path,
                        ticks: self.ticks,
                        source: reader.id,
                        temporary: false,
                        anchors: vec![],
                        shorter: std::mem::take(prefixes),
                    },
                    reader.header,
                ));
            }
        }
        found.ok_or_else(|| "This computer has no matching timeline for the saved game.".into())
    }
}
