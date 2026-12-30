//! Viewers pull one bounded block at a time over the lobby's ordered stream.
//! A transfer has no remote filename, save slot or destination directory.
use super::{Film, Message, library, send};
use crate::chronicle::{Reader, files, inputs};
use lichenthrope_game::screening::{self, BLOCK, BLOCK_BYTES, BLOCK_HEADER};
use std::{
    fs::{self, File},
    io::{self, Read, Seek, SeekFrom, Write},
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

// Bound both a single recording and automatic writes across repeated host
// selections. A viewer can explicitly refresh to start another allowance.
pub(super) const ALLOWANCE: u64 = 512 << 20;
const RETRY: Duration = Duration::from_secs(15);

fn length(total: u64, offset: u64) -> io::Result<usize> {
    if offset >= total || total > ALLOWANCE || !offset.is_multiple_of(BLOCK_BYTES as u64) {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok((total - offset).min(BLOCK_BYTES as u64) as usize)
}

#[derive(Default)]
pub(super) struct Upload {
    source: Option<([u8; 32], File)>,
}

impl Upload {
    fn block(&mut self, film: &Film, offset: u64) -> io::Result<Vec<u8>> {
        let count = length(film.bytes, offset)?;
        let source = match &mut self.source {
            Some((id, file)) if *id == film.id => file,
            _ => &mut self.source.insert((film.id, library::recording(film)?)).1,
        };
        let mut bytes = Vec::with_capacity(BLOCK_HEADER + count);
        bytes.push(BLOCK);
        bytes.extend_from_slice(&film.id);
        bytes.extend_from_slice(&offset.to_le_bytes());
        bytes.resize(BLOCK_HEADER + count, 0);
        source.seek(SeekFrom::Start(offset))?;
        source.read_exact(&mut bytes[BLOCK_HEADER..])?;
        Ok(bytes)
    }

    pub(super) fn serve(&mut self, peer: u8, film: &Film, offset: u64) -> io::Result<()> {
        let bytes = self.block(film, offset)?;
        // SAFETY: only called by the owner during a waiting lobby poll.
        unsafe { screening::send(peer, &bytes) };
        Ok(())
    }
}

pub(super) struct Download {
    film: Film,
    file: File,
    path: PathBuf,
    received: u64,
    requested: Option<Instant>,
    attempts: u8,
    verifying: Option<JoinHandle<io::Result<Reader>>>,
}

impl Drop for Download {
    fn drop(&mut self) {
        if files::same_file(&self.file, &self.path).unwrap_or(false) {
            let _ = fs::remove_file(&self.path);
        }
    }
}

impl Download {
    pub(super) fn new(film: &Film, spent: &mut u64) -> io::Result<Self> {
        length(film.bytes, 0)?;
        if film.bytes > ALLOWANCE.saturating_sub(*spent) {
            return Err(io::Error::other("Automatic replay download limit reached"));
        }
        let dir = library::replay_dir()?;
        files::ensure_dir(&dir)?;
        static SERIAL: AtomicU64 = AtomicU64::new(0);
        let pid = std::process::id();
        for _ in 0..256 {
            let n = SERIAL.fetch_add(1, Ordering::Relaxed);
            let path = dir.join(format!(".incoming-{pid}-{n}.part"));
            let file = match files::create_private(&path) {
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                other => other?,
            };
            *spent += film.bytes;
            return Ok(Self {
                film: film.clone(),
                file,
                path,
                received: 0,
                requested: None,
                attempts: 0,
                verifying: None,
            });
        }
        Err(io::Error::other("Cannot create temporary recording"))
    }

    pub(super) fn status(&self) -> String {
        if self.verifying.is_some() {
            return "Verifying recording…".into();
        }
        format!(
            "Downloading recording to Replays   {}%   ({:.1} / {:.1} MiB)",
            self.received * 100 / self.film.bytes,
            self.received as f64 / 1048576.0,
            self.film.bytes as f64 / 1048576.0
        )
    }

    pub(super) fn accept(&mut self, block: &[u8]) -> io::Result<()> {
        // A delayed reply to a previous selection or retry is harmless.
        if self.requested.is_none()
            || block.len() <= BLOCK_HEADER
            || block[0] != BLOCK
            || block[1..33] != self.film.id
            || block[33..BLOCK_HEADER] != self.received.to_le_bytes()
        {
            return Ok(());
        }
        let bytes = &block[BLOCK_HEADER..];
        if bytes.len() != length(self.film.bytes, self.received)? {
            return Err(io::ErrorKind::InvalidData.into());
        }
        self.file.write_all(bytes)?;
        self.received += bytes.len() as u64;
        self.requested = None;
        self.attempts = 0;
        if self.received == self.film.bytes {
            let path = self.path.clone();
            let film = self.film.clone();
            let file = self.file.try_clone()?;
            // Verification can walk hundreds of thousands of ticks. Only
            // the lobby thread may publish the result for a current selection.
            self.verifying = Some(thread::Builder::new().name("verify replay".into()).spawn(
                move || {
                    file.sync_all()?;
                    let mut reader = Reader::open(&path)?;
                    if reader.id != film.id
                        || reader.count != film.ticks
                        || !files::same_file(&file, &path)?
                    {
                        return Err(io::ErrorKind::InvalidData.into());
                    }
                    let mut keys = inputs::Keys::new();
                    for tick in 0..reader.count {
                        let (changes, _) = reader.next(tick)?;
                        inputs::patch(&mut keys, changes)
                            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
                    }
                    Ok(reader)
                },
            )?);
        }
        Ok(())
    }

    pub(super) fn poll(&mut self, host: u8) -> io::Result<bool> {
        if let Some(job) = &self.verifying {
            if !job.is_finished() {
                return Ok(false);
            }
            let reader = self
                .verifying
                .take()
                .unwrap()
                .join()
                .map_err(|_| io::Error::other("Replay verification failed"))??;
            if !files::same_file(&self.file, &self.path)? {
                return Err(io::ErrorKind::InvalidData.into());
            }
            library::keep_recording(&self.path, &reader)?;
            return Ok(true);
        }
        if self.requested.is_none_or(|last| last.elapsed() >= RETRY) {
            if self.attempts >= 3 {
                return Err(io::ErrorKind::TimedOut.into());
            }
            self.requested = Some(Instant::now());
            self.attempts += 1;
            send(
                host,
                &Message::Fetch {
                    id: self.film.id,
                    offset: self.received,
                },
            );
        }
        Ok(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chronicle::{Header, Writer, environment, tape};

    #[test]
    fn automatic_download_only_publishes_current_complete_tape() {
        let root = std::env::temp_dir().join(format!("watch-transfer-{}", std::process::id()));
        let host = root.join("host");
        let guest = root.join("guest");
        let path = host.join("Replays/Last game.lct");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let mut writer = Writer::create(
            path.clone(),
            &Header {
                level: "Data/Levels/Practice_Room.xml".into(),
                seed: 12,
                no_dialogues: false,
                environment: Some(environment::tests::sample()),
                entry: None,
                level_history: Default::default(),
                witness: tape::WITNESS,
            },
        )
        .unwrap();
        for _ in 0..13000 {
            writer.push(&[], Some([1; 16])).unwrap();
        }
        let id = writer.commit().unwrap();
        library::index_recordings(&host);
        let mut film = library::film(0).unwrap();
        assert_eq!(film.id, id);
        let mut upload = Upload::default();
        assert!(upload.block(&film, 1).is_err());
        assert!(upload.block(&film, film.bytes).is_err());
        let blocks: Vec<_> = (0..film.bytes)
            .step_by(BLOCK_BYTES)
            .map(|offset| upload.block(&film, offset).unwrap())
            .collect();
        assert_eq!(blocks.len(), 3);
        drop(upload);

        library::index_recordings(&guest);
        // Wire names and map labels must have no influence on the destination.
        film.name = "../../Last game".into();
        film.map = "../Last game".into();
        let mut spent = 0;
        let mut partial = Download::new(&film, &mut spent).unwrap();
        let staging = partial.path.clone();
        partial.requested = Some(Instant::now());
        partial.accept(&blocks[1]).unwrap();
        let mut stale = blocks[0].clone();
        stale[1] ^= 1;
        partial.accept(&stale).unwrap();
        assert_eq!(partial.received, 0);
        partial.accept(&blocks[0]).unwrap();
        partial.requested = Some(Instant::now());
        partial.accept(&blocks[0]).unwrap();
        assert_eq!(partial.received, BLOCK_BYTES as u64);
        assert!(partial.accept(&blocks[1][..BLOCK_HEADER + 2]).is_err());
        drop(partial);
        assert!(!staging.exists());
        let mut exhausted = ALLOWANCE;
        assert!(Download::new(&film, &mut exhausted).is_err());
        assert!(length(ALLOWANCE + 1, 0).is_err());

        let dir = guest.join("Replays");
        let existing = dir.join("Last game.lct");
        fs::write(&existing, b"private recording").unwrap();
        for corrupt in [true, false] {
            let mut download = Download::new(&film, &mut spent).unwrap();
            for (n, mut block) in blocks.iter().cloned().enumerate() {
                if corrupt && n == 1 {
                    block[BLOCK_HEADER] ^= 1;
                }
                download.requested = Some(Instant::now());
                download.accept(&block).unwrap();
            }
            let worker = download.verifying.as_ref().unwrap();
            while !worker.is_finished() {
                thread::park_timeout(Duration::from_millis(1));
            }
            assert!(library::find_film(&id, false).is_none());
            let published = download.poll(0);
            drop(download);
            if corrupt {
                assert!(published.is_err());
                assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
            } else {
                assert!(published.unwrap());
                assert!(library::find_film(&id, false).is_some());
                assert_eq!(fs::read_dir(&dir).unwrap().count(), 2);
            }
            assert_eq!(fs::read(&existing).unwrap(), b"private recording");
        }
        library::index_recordings(&guest);
        assert_eq!(library::film(0).unwrap().id, id);
        assert!(
            library::film(0)
                .unwrap()
                .name
                .starts_with("Shared Practice Room")
        );
        fs::remove_dir_all(root).unwrap();
    }
}
