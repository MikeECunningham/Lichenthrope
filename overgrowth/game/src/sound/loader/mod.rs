// Copyright 2022 Wolfire Games LLC
// SPDX-License-Identifier: Apache-2.0
//! A queued segment and its playing copy share one cursor on the mixer thread.
//! Empty tracks have defined timing and need no decoder or heap allocation.
#![forbid(unsafe_code)]

pub(crate) mod vorbis;

use crate::{
    audio::{Pcm, SAMPLES},
    internal::path::AssetPath,
};
use lichenthrope_storage::OsStrExt;
use std::{cell::RefCell, ffi::OsStr, io, path::Path, rc::Rc};
use vorbis::Stream;

#[derive(Clone, Default)]
pub(crate) enum Decoder {
    #[default]
    Silent,
    Failed,
    Playing(Rc<RefCell<Stream>>),
}

const _: () = {
    assert!(size_of::<Decoder>() == 16);
    assert!(align_of::<Decoder>() == 8);
};

impl Decoder {
    pub(crate) fn open(asset: &AssetPath) -> Self {
        let path = Path::new(OsStr::from_bytes(asset.resolved()));
        match Stream::open(path) {
            Ok(stream) => Self::Playing(Rc::new(RefCell::new(stream))),
            Err(error) => {
                eprintln!("Could not open {} ({error})", path.display());
                Self::Failed
            }
        }
    }

    pub(crate) fn frames(&self) -> i64 {
        match self {
            Self::Silent => 22000,
            Self::Failed => 0,
            Self::Playing(s) => s.borrow().frames as i64,
        }
    }

    pub(crate) fn channels(&self) -> usize {
        match self {
            Self::Silent => 2,
            Self::Failed => 0,
            Self::Playing(s) => s.borrow().channels,
        }
    }

    pub(crate) fn rate(&self) -> usize {
        match self {
            Self::Silent => 44100,
            Self::Failed => 0,
            Self::Playing(s) => s.borrow().rate as usize,
        }
    }

    pub(crate) fn position(&self) -> i64 {
        match self {
            Self::Silent => 0,
            Self::Failed => -1,
            Self::Playing(s) => s.borrow().pos as i64,
        }
    }

    pub(crate) fn at_end(&self) -> bool {
        match self {
            Self::Playing(s) => s.borrow().ended,
            _ => true,
        }
    }

    pub(crate) fn seek(&self, pos: i64) {
        if let Self::Playing(s) = self
            && s.borrow_mut().seek(pos as u64).is_err()
        {
            eprintln!("Ogg seek failed at frame {pos}");
        }
    }

    pub(crate) fn rewind(&self) -> bool {
        match self {
            Self::Silent => true,
            Self::Failed => false,
            Self::Playing(s) => s.borrow_mut().seek(0).is_ok(),
        }
    }

    // Keep complete interleaved frames. A caller can request fewer samples
    // than a block holds, including a final incomplete stereo frame.
    pub(crate) fn read(&self, out: &mut Pcm, limit: usize) -> io::Result<()> {
        let capacity = limit.min(SAMPLES - out.len());
        match self {
            Self::Silent => {
                static SILENCE: [i16; SAMPLES] = [0; SAMPLES];
                out.append(&SILENCE[..capacity]);
            }
            Self::Failed => (),
            Self::Playing(s) => {
                let mut stream = s.borrow_mut();
                if let Err(e) = stream.read_samples(capacity, |samples| out.append(samples)) {
                    stream.ended = true;
                    return Err(e);
                }
            }
        }
        Ok(())
    }

    pub(crate) fn decode(&self) -> Pcm {
        let mut pcm = Pcm::empty();
        pcm.channels = self.channels();
        pcm.rate = self.rate();
        // A short final block needs a second read to signal end. A full
        // block leaves the transition for the next mixer update.
        while pcm.len() < SAMPLES {
            let before = pcm.len();
            if let Err(error) = self.read(&mut pcm, SAMPLES) {
                eprintln!("Could not decode music ({error})");
                pcm.replace(std::iter::empty());
                break;
            }
            if pcm.len() == before {
                break;
            }
        }
        pcm
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silence_has_timing_but_a_missing_stream_has_no_frames() {
        let silence = Decoder::Silent;
        let block = silence.decode();
        assert_eq!(
            (block.channels, block.rate, block.len()),
            (2, 44100, SAMPLES)
        );
        assert!(block.data().iter().all(|&v| v == 0));
        assert!(silence.at_end() && silence.rewind());
        assert_eq!((silence.frames(), silence.position()), (22000, 0));
        let failure = Decoder::Failed;
        let empty = failure.decode();
        assert_eq!((empty.channels, empty.rate, empty.len()), (0, 0, 0));
        assert!(failure.at_end() && !failure.rewind());
        assert_eq!((failure.frames(), failure.position()), (0, -1));
    }
}
