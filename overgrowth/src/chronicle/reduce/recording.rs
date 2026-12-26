//! The tape is always written by the session owner. A local game can
//! advance the next simulation step while a Bevy worker hashes the last
//! sample. There is at most one job and one set of reusable world buffers.
use super::{Change, Digest, Sample};
use crate::chronicle::Writer;
use bevy_tasks::{ComputeTaskPool, Task, TaskPool, block_on};
use std::io;

pub(in crate::chronicle) enum Check {
    Ready(Option<Digest>),
    Deferred(Box<Sample>),
}

impl Check {
    // A peer heartbeat or strict replay comparison must be ready before
    // advancing. Neither is allowed to silently lose an observation.
    pub(in crate::chronicle) fn immediate(&self) -> Result<Option<Digest>, String> {
        match self {
            Self::Ready(hash) => Ok(*hash),
            Self::Deferred(_) => Err("Unexpected deferred multiplayer or replay check".into()),
        }
    }
}

struct Pending {
    changes: Vec<Change>,
    job: Task<(Digest, Box<Sample>)>,
}

pub(in crate::chronicle) struct Recording {
    tape: Writer,
    pending: Option<Pending>,
    recycled: Option<Box<Sample>>,
}

impl From<Writer> for Recording {
    fn from(tape: Writer) -> Self {
        Self {
            tape,
            pending: None,
            recycled: None,
        }
    }
}

impl Recording {
    pub(in crate::chronicle) fn ready(&mut self) -> io::Result<&mut Writer> {
        if let Some(Pending { changes, job }) = self.pending.take() {
            let (hash, sample) = block_on(job);
            self.recycled = Some(sample);
            self.tape.push(&changes, Some(hash))?;
        }
        Ok(&mut self.tape)
    }

    pub(super) fn recycle(&mut self) -> io::Result<Option<Box<Sample>>> {
        self.ready()?;
        Ok(self.recycled.take())
    }

    pub(in crate::chronicle) fn finish(mut self) -> io::Result<Writer> {
        self.ready()?;
        Ok(self.tape)
    }

    pub(in crate::chronicle) fn write(
        &mut self,
        changes: Vec<Change>,
        check: Check,
    ) -> io::Result<()> {
        self.ready()?;
        match check {
            Check::Ready(hash) => self.tape.push(&changes, hash),
            Check::Deferred(sample) => {
                self.defer(changes, sample, ComputeTaskPool::get());
                Ok(())
            }
        }
    }

    fn defer(&mut self, changes: Vec<Change>, mut sample: Box<Sample>, pool: &TaskPool) {
        debug_assert!(self.pending.is_none());
        let job = pool.spawn(async move {
            let hash = sample.checksum();
            (hash, sample)
        });
        self.pending = Some(Pending { changes, job });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chronicle::{Header, Reader, environment, tape};
    use bevy_tasks::TaskPoolBuilder;
    use lichenthrope_game::ActorSample;

    #[test]
    fn a_save_and_a_chapter_end_publish_the_last_job_in_order() {
        let folder = std::env::temp_dir().join(format!("lt-job-{}", std::process::id()));
        std::fs::create_dir(&folder).unwrap();
        let path = folder.join("film.lct");
        let save = folder.join("save.lct");
        let header = Header {
            level: "Data/Levels/Test.xml".to_owned(),
            seed: 9,
            no_dialogues: false,
            environment: Some(environment::tests::sample()),
            entry: None,
            witness: tape::WITNESS,
            level_history: Default::default(),
        };
        let mut recording: Recording = Writer::create(path.clone(), &header).unwrap().into();
        let workers = TaskPoolBuilder::new().num_threads(1).build();
        let mut sample = Box::new(Sample::default());
        sample.rows.observed.extend([4, 2, 3].map(|id| {
            let mut actor = ActorSample::default();
            actor.codes[0] = id;
            actor
        }));
        sample.rows.placements.extend(0..6100);
        let ptr = sample.rows.placements.as_ptr();
        let first = sample.checksum();
        sample.rows.observed.reverse();
        recording.defer(vec![], sample, &workers);
        let (ticks, id) = recording.ready().unwrap().snapshot(&save).unwrap().unwrap();
        assert_eq!(ticks, 1);
        let mut sample = recording.recycle().unwrap().unwrap();
        assert_eq!(sample.rows.placements.as_ptr(), ptr);
        recording.write(vec![], Check::Ready(None)).unwrap();
        sample.rules.0.extend_from_slice(b"updated rules");
        let last = sample.checksum();
        assert_ne!(first, last);
        recording.defer(vec![], sample, &workers);
        recording.finish().unwrap().commit().unwrap();

        let mut tape = Reader::open(&path).unwrap();
        assert_eq!(tape.prefix_id(1).unwrap(), id);
        assert_eq!(Reader::open(&save).unwrap().id, id);
        for (i, expected) in [Some(first), None, Some(last)].into_iter().enumerate() {
            assert_eq!(tape.next(i as u64).unwrap().1, expected);
        }
        drop(tape);
        std::fs::remove_dir_all(folder).unwrap();
    }
}
