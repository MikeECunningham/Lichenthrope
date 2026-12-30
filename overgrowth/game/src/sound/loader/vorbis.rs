// SPDX-License-Identifier: Apache-2.0
//! Buffered music and effects. Position is the next *frame* returned to
//! the game, independent of the decoder's packet and page boundaries.
use lewton::{
    audio::{self, PreviousWindowRight},
    header::HeaderSet,
    samples::InterleavedSamples,
};
use ogg::PacketReader;
use std::{
    fs::File,
    io::{self, BufReader, Read, Seek, SeekFrom},
    path::{Path, PathBuf},
};

type Pages = PacketReader<BufReader<File>>;
struct Decoder {
    pages: Pages,
    headers: HeaderSet,
    serial: u32,
    window: PreviousWindowRight,
    first: std::collections::VecDeque<ogg::Packet>,
}
impl Decoder {
    fn new(file: File) -> io::Result<Self> {
        let mut pages = Pages::new(BufReader::new(file));
        let (headers, serial) =
            lewton::inside_ogg::read_headers(&mut pages).map_err(|_| invalid())?;
        Ok(Self {
            pages,
            headers,
            serial,
            window: PreviousWindowRight::new(),
            first: Default::default(),
        })
    }
    fn packet(&mut self) -> io::Result<Option<ogg::Packet>> {
        if let Some(p) = self.first.pop_front() {
            return Ok(Some(p));
        }
        while let Some(packet) = self.pages.read_packet().map_err(|_| invalid())? {
            if packet.stream_serial() == self.serial {
                return Ok(Some(packet));
            }
        }
        Ok(None)
    }
    // The initial granule need not be zero. Calculate the first page's
    // duration from adjacent window centres before trusting the EOS count.
    fn origin(&mut self) -> io::Result<u64> {
        let mut prev = 0u64;
        let mut duration = 0;
        let mut first = std::collections::VecDeque::new();
        while let Some(p) = self.packet()? {
            let n = audio::get_decoded_sample_count(&self.headers.0, &self.headers.2, &p.data)
                .map_err(|_| invalid())? as u64;
            let small = 1_u64 << self.headers.0.blocksize_0;
            let width = if n == small / 2 {
                small
            } else {
                1_u64 << self.headers.0.blocksize_1
            };
            if prev != 0 {
                duration += (prev + width) / 4;
            }
            prev = width;
            let last = p.last_in_page();
            let granule = p.absgp_page();
            first.push_back(p);
            if last {
                self.first = first;
                return Ok(granule.saturating_sub(duration));
            }
        }
        Err(invalid())
    }
    fn decode(&mut self, packet: &ogg::Packet) -> io::Result<Vec<i16>> {
        let result: InterleavedSamples<i16> = audio::read_audio_packet_generic(
            &self.headers.0,
            &self.headers.2,
            &packet.data,
            &mut self.window,
        )
        .map_err(|_| invalid())?;
        Ok(result.samples)
    }
}

fn invalid() -> io::Error {
    io::ErrorKind::InvalidData.into()
}

fn frame_count(file: &mut File) -> io::Result<u64> {
    // The last complete Ogg page contains its stream's exact sample count.
    // A page has a 27-byte header, at most 255 laces and 255 bytes per lace.
    let end = file.metadata()?.len();
    let len = end.min(27 + 255 + 255 * 255);
    file.seek(SeekFrom::Start(end - len))?;
    let mut tail = vec![0; len as usize];
    file.read_exact(&mut tail)?;
    file.rewind()?;
    for (pos, h) in tail.windows(27).enumerate().rev() {
        if &h[..5] != b"OggS\0" || h[5] & 4 == 0 {
            continue;
        }
        let start = pos + 27;
        let Some(laces) = tail.get(start..start + usize::from(h[26])) else {
            continue;
        };
        let n: usize = laces.iter().map(|&n| usize::from(n)).sum();
        if start + laces.len() + n != tail.len() {
            continue;
        }
        let frames = u64::from_le_bytes(h[6..14].try_into().unwrap());
        if frames < i64::MAX as u64 {
            return Ok(frames);
        }
    }
    Err(invalid())
}

pub(crate) struct Stream {
    file: PathBuf,
    decoder: Decoder,
    packet: Vec<i16>,
    marks: std::collections::HashMap<u64, u64>,
    next: usize,
    pub channels: usize,
    pub rate: u32,
    pub frames: u64,
    pub pos: u64,
    pub ended: bool,
}
impl Stream {
    pub fn open(path: &Path) -> io::Result<Self> {
        let mut file = File::open(path)?;
        let frames = frame_count(&mut file)?;
        let mut decoder = Decoder::new(file)?;
        let frames = frames.checked_sub(decoder.origin()?).ok_or_else(invalid)?;
        let channels = usize::from(decoder.headers.0.audio_channels);
        let rate = decoder.headers.0.audio_sample_rate;
        if !(1..=2).contains(&channels) || !(8000..=384000).contains(&rate) {
            return Err(invalid());
        }
        Ok(Self {
            file: path.to_owned(),
            decoder,
            packet: Vec::new(),
            marks: Default::default(),
            next: 0,
            channels,
            rate,
            frames,
            pos: 0,
            ended: false,
        })
    }

    fn ensure_packet(&mut self) -> io::Result<bool> {
        while self.next == self.packet.len() {
            let Some(packet) = self.decoder.packet()? else {
                return Ok(false);
            };
            self.packet = self.decoder.decode(&packet)?;
            if packet.last_in_page() {
                self.marks.insert(
                    packet.absgp_page(),
                    self.pos + (self.packet.len() / self.channels) as u64,
                );
            }
            self.next = 0;
        }
        Ok(true)
    }
    fn advance(&mut self, frames: usize) {
        self.next += self.channels * frames;
        self.pos += frames as u64;
    }
    /// Deliver complete interleaved frames directly to the destination.
    /// A short read returns the last samples. The next read reports EOF.
    pub(super) fn read_samples(
        &mut self,
        limit: usize,
        mut accept: impl FnMut(&[i16]),
    ) -> io::Result<usize> {
        let mut written = 0;
        while limit - written >= self.channels && self.pos < self.frames {
            if !self.ensure_packet()? {
                return Err(invalid());
            }
            let frames = ((self.packet.len() - self.next) / self.channels)
                .min((limit - written) / self.channels)
                .min((self.frames - self.pos) as usize);
            if frames == 0 {
                return Err(invalid());
            }
            let count = frames * self.channels;
            accept(&self.packet[self.next..self.next + count]);
            written += count;
            self.advance(frames);
        }
        self.ended = written == 0 && self.pos == self.frames;
        Ok(written)
    }

    pub fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        let mut offset = 0;
        self.read_samples(out.len() / 2, |packet| {
            let bytes = bytemuck::cast_slice(packet);
            out[offset..offset + bytes.len()].copy_from_slice(bytes);
            offset += bytes.len();
        })?;
        Ok(offset)
    }

    // Ogg granules can be early or late by half a window at block size
    // transitions. Only use them as page IDs. Track actual decoded frames.
    // For an unplayed region scan the packet headers without running MDCT.
    fn index_until(&mut self, goal: u64) -> io::Result<()> {
        let mut scan = Decoder::new(File::open(&self.file)?)?;
        let mut pos = 0u64;
        let mut prime = true;
        while let Some(packet) = scan.packet()? {
            if !prime {
                let count =
                    audio::get_decoded_sample_count(&scan.headers.0, &scan.headers.2, &packet.data)
                        .map_err(|_| invalid())?;
                pos = pos.checked_add(count as u64).ok_or_else(invalid)?;
            }
            prime = false;
            if packet.last_in_page() {
                self.marks.insert(packet.absgp_page(), pos);
                if packet.absgp_page() >= goal {
                    break;
                }
            }
        }
        Ok(())
    }
    fn from_page(&mut self, target: u64) -> io::Result<()> {
        let earlier = target.saturating_sub(u64::from(self.rate));
        let d = &mut self.decoder;
        if !d
            .pages
            .seek_absgp(Some(d.serial), earlier)
            .map_err(|_| invalid())?
        {
            return Err(invalid());
        }
        d.first.clear();
        d.window = PreviousWindowRight::new();
        self.packet.clear();
        self.next = 0;
        while let Some(packet) = self.decoder.packet()? {
            self.decoder.decode(&packet)?;
            if packet.last_in_page() {
                let granule = packet.absgp_page();
                if !self.marks.contains_key(&granule) {
                    self.index_until(target)?;
                }
                let frame = *self.marks.get(&granule).ok_or_else(invalid)?;
                if frame > target {
                    return Err(invalid());
                }
                self.pos = frame;
                return Ok(());
            }
        }
        Err(invalid())
    }
    pub fn seek(&mut self, target: u64) -> io::Result<()> {
        if target > self.frames {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        self.ended = false;
        if target == self.pos {
            return Ok(());
        }
        if target == self.frames {
            self.pos = target;
            return Ok(());
        }
        let short_forward = target >= self.pos && target - self.pos < (self.rate as u64);
        if !short_forward && (target < u64::from(self.rate) * 2 || self.from_page(target).is_err())
        {
            self.decoder = Decoder::new(File::open(&self.file)?)?;
            self.packet.clear();
            self.next = 0;
            self.pos = 0;
        }
        while self.pos < target {
            if !self.ensure_packet()? {
                return Err(invalid());
            }
            let skip =
                ((self.packet.len() - self.next) / self.channels).min((target - self.pos) as usize);
            self.advance(skip);
        }
        Ok(())
    }

    pub fn mono(path: &Path) -> io::Result<(u32, Vec<u8>)> {
        let mut stream = Self::open(path)?;
        if stream.channels != 1 || stream.frames == 0 || stream.frames > 128 * 1024 * 1024 {
            return Err(invalid());
        }
        let mut pcm = vec![0; stream.frames as usize * 2];
        if stream.read(&mut pcm)? != pcm.len() {
            return Err(invalid());
        }
        Ok((stream.rate, pcm))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn installed_ogg() {
        let Some(path) = std::env::var_os("LICH_TEST_GAME") else {
            return;
        };
        fn check(path: &Path, count: &mut usize) {
            for entry in std::fs::read_dir(path).unwrap().flatten() {
                let p = entry.path();
                if entry.file_type().unwrap().is_dir() {
                    check(&p, count);
                    continue;
                }
                if !p.extension().is_some_and(|e| e.eq_ignore_ascii_case("ogg")) {
                    continue;
                }
                let mut s = Stream::open(&p).unwrap_or_else(|e| panic!("{} ({e})", p.display()));
                if s.channels == 1 {
                    let (rate, m) = Stream::mono(&p).unwrap();
                    assert_eq!((rate, m.len()), (s.rate, s.frames as usize * 2));
                }
                let mut buf = [0x5au8; 16388];
                let frame = s.channels * 2;
                let tests = [s.frames / 2, s.frames.saturating_sub(8), 0, s.frames / 7];
                let mut refs = vec![Vec::new(); tests.len()];
                while s.pos < s.frames {
                    let start = s.pos;
                    let n = s
                        .read(&mut buf[..16383])
                        .unwrap_or_else(|e| panic!("{} at {start} ({e})", p.display()));
                    assert!(n > 0 && n % frame == 0);
                    assert_eq!(buf[16383], 0x5a);
                    for (i, &pos) in tests.iter().enumerate() {
                        let lo = start.max(pos);
                        let hi = s.pos.min(pos + 256);
                        if lo < hi {
                            refs[i].extend_from_slice(
                                &buf[(lo - start) as usize * frame..(hi - start) as usize * frame],
                            );
                        }
                    }
                }
                assert_eq!(s.read(&mut buf).unwrap(), 0);
                assert!(s.ended);
                for (pos, expected) in tests.into_iter().zip(refs) {
                    s.seek(pos).unwrap_or_else(|e| {
                        panic!(
                            "{} seek {pos}, got {} frames {} ({e})",
                            p.display(),
                            s.pos,
                            s.frames
                        )
                    });
                    let actual = s.read(&mut buf[..256 * frame]).unwrap();
                    assert_eq!(actual, expected.len());
                    assert!(buf[..actual] == expected, "{} frame {pos}", p.display());
                }
                *count += 1;
            }
        }
        let mut count = 0;
        check(&Path::new(&path).join("Data"), &mut count);
        assert!(count != 0);
        eprintln!(
            "{count} Ogg streams, all PCM frames and {} seeks",
            count * 4
        );
    }
}
