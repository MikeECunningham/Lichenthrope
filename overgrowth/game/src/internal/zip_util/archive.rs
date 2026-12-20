//! ZIP records used by map navigation, character collision normals and the
//! editor. Members stay in central-directory order, including repeated names.
//! Paths in the central directory are labels, never extraction destinations.
//! Verify the declared size and CRC before publishing any expanded data.
use flate2::{Compression, Decompress, FlushDecompress, Status, write::DeflateEncoder};
use std::{
    io::{self, Write},
    ops::Range,
};

type Result<T> = io::Result<T>;

fn invalid() -> io::Error {
    io::ErrorKind::InvalidData.into()
}
fn size(n: u64) -> Result<usize> {
    n.try_into().map_err(|_| invalid())
}

fn span(data: &[u8], at: usize, len: usize) -> Result<&[u8]> {
    data.get(at..)
        .and_then(|r| r.get(..len))
        .ok_or_else(invalid)
}

fn word(data: &[u8], at: usize) -> Result<u16> {
    Ok(u16::from_le_bytes(span(data, at, 2)?.try_into().unwrap()))
}
fn dword(data: &[u8], at: usize) -> Result<u32> {
    Ok(u32::from_le_bytes(span(data, at, 4)?.try_into().unwrap()))
}
fn qword(data: &[u8], at: usize) -> Result<u64> {
    Ok(u64::from_le_bytes(span(data, at, 8)?.try_into().unwrap()))
}

pub(super) struct Archive<'a> {
    payload: &'a [u8],
    directory: &'a [u8],
    comment: &'a [u8],
    pub entries: Vec<Entry<'a>>,
}

pub(super) struct Entry<'a> {
    pub name: &'a [u8],
    pub len: usize,
    method: u16,
    crc: u32,
    data: &'a [u8],
}

const LOCAL: u32 = 0x04034b50;
const CENTRAL: u32 = 0x02014b50;
const END: u32 = 0x06054b50;
const END64: u32 = 0x06064b50;
const LOCATOR: u32 = 0x07064b50;

// Resolve the 64-bit fields in specification order. The extended record
// omits every field which still fits in the ordinary directory entry.
fn extended(extra: &[u8], plain: u32, packed: u32, offset: u32) -> Result<[usize; 3]> {
    let mut values = [plain as usize, packed as usize, offset as usize];
    if !values.contains(&(u32::MAX as usize)) {
        return Ok(values);
    }
    let mut tail = extra;
    while !tail.is_empty() {
        let n = word(tail, 2)? as usize;
        let item = span(tail, 4, n)?;
        if word(tail, 0)? == 1 {
            let mut at = 0;
            for f in &mut values {
                if *f == u32::MAX as usize {
                    *f = size(qword(item, at)?)?;
                    at += 8;
                }
            }
            return Ok(values);
        }
        tail = &tail[4 + n..];
    }
    Err(invalid())
}

fn directory(data: &[u8]) -> Result<(Range<usize>, usize, &[u8])> {
    let limit = data.len().checked_sub(22).ok_or_else(invalid)?;
    let footer = (limit.saturating_sub(65535)..=limit)
        .rev()
        .find(|&i| {
            data[i] == b'P'
                && data[i..].starts_with(&END.to_le_bytes())
                && i + 22 + u16::from_le_bytes([data[i + 20], data[i + 21]]) as usize == data.len()
        })
        .ok_or_else(invalid)?;
    let e = &data[footer..];
    if dword(e, 4)? != 0 || word(e, 8)? != word(e, 10)? {
        return Err(invalid());
    }
    let (count, len, start, end) = if footer >= 20 && dword(data, footer - 20)? == LOCATOR {
        let l = &data[footer - 20..footer];
        if dword(l, 4)? != 0 || dword(l, 16)? != 1 {
            return Err(invalid());
        }
        let at = size(qword(l, 8)?)?;
        let x = span(data, at, 56)?;
        if dword(x, 0)? != END64 || qword(x, 16)? != 0 || qword(x, 24)? != qword(x, 32)? {
            return Err(invalid());
        }
        (
            size(qword(x, 32)?)?,
            size(qword(x, 40)?)?,
            size(qword(x, 48)?)?,
            at,
        )
    } else {
        (
            word(e, 10)? as usize,
            dword(e, 12)? as usize,
            dword(e, 16)? as usize,
            footer,
        )
    };
    if count > len / 46 || start.checked_add(len).is_none_or(|n| n > end) {
        return Err(invalid());
    }
    Ok((start..start + len, count, &e[22..]))
}

impl<'a> Archive<'a> {
    pub fn read(data: &'a [u8]) -> Result<Self> {
        let (range, count, comment) = directory(data)?;
        let payload = &data[..range.start];
        let directory = &data[range];
        let mut entries = Vec::with_capacity(count);
        let mut dir = directory;
        for _ in 0..count {
            if dword(dir, 0)? != CENTRAL || word(dir, 34)? != 0 {
                return Err(invalid());
            }
            let flags = word(dir, 8)?;
            let method = word(dir, 10)?;
            if flags & 0x41 != 0 || !matches!(method, 0 | 8) {
                return Err(io::ErrorKind::Unsupported.into());
            }
            let name_len = word(dir, 28)? as usize;
            let extra_len = word(dir, 30)? as usize;
            let comment_len = word(dir, 32)? as usize;
            let name = span(dir, 46, name_len)?;
            if name.contains(&0) {
                return Err(invalid());
            }
            let extra = span(dir, 46 + name_len, extra_len)?;
            let [len, packed, offset] =
                extended(extra, dword(dir, 24)?, dword(dir, 20)?, dword(dir, 42)?)?;
            let local = payload.get(offset..).ok_or_else(invalid)?;
            if dword(local, 0)? != LOCAL || word(local, 6)? & 0x41 != 0 || word(local, 8)? != method
            {
                return Err(invalid());
            }
            let l = word(local, 26)? as usize;
            if span(local, 30, l)? != name {
                return Err(invalid());
            }
            let bytes = span(local, 30 + l + word(local, 28)? as usize, packed)?;
            entries.push(Entry {
                name,
                len,
                method,
                crc: dword(dir, 16)?,
                data: bytes,
            });
            dir = dir
                .get(46 + name_len + extra_len + comment_len..)
                .ok_or_else(invalid)?;
        }
        if !dir.is_empty() {
            return Err(invalid());
        }
        Ok(Self {
            payload,
            directory,
            comment,
            entries,
        })
    }
}

impl Entry<'_> {
    pub fn expand(&self) -> Result<Vec<u8>> {
        let mut output = Vec::new();
        if self.method == 0 {
            if self.data.len() != self.len {
                return Err(invalid());
            }
            output.extend_from_slice(self.data);
        } else {
            // Grow by actual output, never by an untrusted size field.
            let mut z = Decompress::new(false);
            let mut buf = [0u8; 32768];
            loop {
                let read = z.total_in();
                let status = z
                    .decompress(&self.data[read as usize..], &mut buf, FlushDecompress::None)
                    .map_err(|_| invalid())?;
                let n = size(z.total_out())?;
                if n > self.len {
                    return Err(invalid());
                }
                let wrote = n - output.len();
                output
                    .try_reserve(wrote)
                    .map_err(|_| io::ErrorKind::OutOfMemory)?;
                output.extend_from_slice(&buf[..wrote]);
                if status == Status::StreamEnd {
                    break;
                }
                if wrote == 0 && z.total_in() == read {
                    return Err(invalid());
                }
            }
            if size(z.total_in())? != self.data.len() {
                return Err(invalid());
            }
        }
        if output.len() != self.len || crc32fast::hash(&output) != self.crc {
            return Err(invalid());
        }
        Ok(output)
    }
}

fn short(out: &mut Vec<u8>, n: usize) -> Result<()> {
    let x = u16::try_from(n).map_err(|_| invalid())?;
    out.extend_from_slice(&x.to_le_bytes());
    Ok(())
}

fn long(out: &mut Vec<u8>, n: usize) -> Result<()> {
    let x = u32::try_from(n).map_err(|_| invalid())?;
    out.extend_from_slice(&x.to_le_bytes());
    Ok(())
}

// The map/editor API writes 32-bit member sizes. Keep the previous local
// records and directory intact on append. Their exact order is observable
// through ExpandedZipFile::GetEntry. No wall-clock, path or file metadata
// other than the requested member name enters new archive bytes.
pub(super) fn pack(previous: Option<&[u8]>, name: &[u8], bytes: &[u8]) -> Result<Vec<u8>> {
    let name = &name[name
        .iter()
        .take_while(|&&b| matches!(b, b'/' | b'\\'))
        .count()..];
    if name.is_empty() || name.contains(&0) || bytes.len() >= u32::MAX as usize {
        return Err(invalid());
    }
    let existing = previous.map(Archive::read).transpose()?;
    let mut out = Vec::new();
    let (count, dir, comment) = if let Some(old) = existing {
        out.extend_from_slice(old.payload);
        (old.entries.len() + 1, old.directory, old.comment)
    } else {
        (1, &[][..], &[][..])
    };
    let local = out.len();
    let mut encoder = DeflateEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(bytes)?;
    let compressed = encoder.finish()?;
    out.extend_from_slice(&LOCAL.to_le_bytes());
    let shared = out.len();
    for f in [20, 0, 8, 0, 33] {
        // version, flags, deflate, 00:00 on 1980-01-01
        short(&mut out, f)?;
    }
    out.extend_from_slice(&crc32fast::hash(bytes).to_le_bytes());
    long(&mut out, compressed.len())?;
    long(&mut out, bytes.len())?;
    short(&mut out, name.len())?;
    short(&mut out, 0)?;
    let end = out.len();
    out.extend_from_slice(name);
    out.extend_from_slice(&compressed);
    let start = out.len();
    out.extend_from_slice(dir);
    out.extend_from_slice(&CENTRAL.to_le_bytes());
    short(&mut out, 20)?;
    out.extend_from_within(shared..end);
    out.extend_from_slice(&[0; 10]); // comment length, disk and file attributes
    long(&mut out, local)?;
    out.extend_from_slice(name);
    let len = out.len() - start;
    if count >= 65535 || start >= u32::MAX as usize || len >= u32::MAX as usize {
        let offset = out.len();
        out.extend_from_slice(&END64.to_le_bytes());
        out.extend_from_slice(&44u64.to_le_bytes());
        short(&mut out, 45)?;
        short(&mut out, 45)?;
        out.extend_from_slice(&[0; 8]);
        for n in [count, count, len, start] {
            out.extend_from_slice(&(n as u64).to_le_bytes());
        }
        out.extend_from_slice(&LOCATOR.to_le_bytes());
        long(&mut out, 0)?;
        out.extend_from_slice(&(offset as u64).to_le_bytes());
        long(&mut out, 1)?;
    }
    out.extend_from_slice(&END.to_le_bytes());
    long(&mut out, 0)?;
    short(&mut out, count.min(65535))?;
    short(&mut out, count.min(65535))?;
    long(&mut out, len.min(u32::MAX as usize))?;
    long(&mut out, start.min(u32::MAX as usize))?;
    short(&mut out, comment.len())?;
    out.extend_from_slice(comment);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_members_produce_same_zip_bytes_with_a_stable_calendar_date() {
        let plain = (0..129_373).map(|n| (n % 251) as u8).collect::<Vec<_>>();
        let bytes = pack(None, b"\\//Mesh", &plain).unwrap();
        assert_eq!(bytes, pack(None, b"Mesh", &plain).unwrap());
        assert_eq!(&bytes[10..14], &[0, 0, 33, 0]);
        let items = Archive::read(&bytes).unwrap().entries;
        assert_eq!(items[0].name, b"Mesh");
        assert_eq!(items[0].expand().unwrap(), plain);
    }

    #[test]
    fn append_preserves_directory_order_names_comments_and_empty_members() {
        let mut before = pack(None, b"data", b"first").unwrap();
        let n = before.len();
        before[n - 2..].copy_from_slice(&4u16.to_le_bytes());
        before.extend_from_slice(b"note");
        let next = pack(Some(&before), b"data", b"").unwrap();
        let bytes = pack(Some(&next), b"other", b"third").unwrap();
        let arc = Archive::read(&bytes).unwrap();
        assert_eq!(arc.comment, b"note");
        assert_eq!(arc.entries.len(), 3);
        for (entry, (name, content)) in arc.entries.iter().zip([
            (b"data".as_slice(), b"first".as_slice()),
            (b"data", b""),
            (b"other", b"third"),
        ]) {
            assert_eq!(entry.name, name);
            assert_eq!(entry.expand().unwrap(), content);
        }
    }

    #[test]
    fn verify_crc_size_end_of_stream_and_all_offsets() {
        let bytes = pack(None, b"nav", b"mesh payload").unwrap();
        for i in 0..bytes.len() {
            assert!(Archive::read(&bytes[..i]).is_err());
        }
        let dir = directory(&bytes).unwrap().0.start;
        for (at, value) in [(dir + 16, 0u32), (dir + 24, 20), (dir + 20, 1)] {
            let mut corrupt = bytes.clone();
            corrupt[at..at + 4].copy_from_slice(&value.to_le_bytes());
            assert!(
                Archive::read(&corrupt).unwrap().entries[0]
                    .expand()
                    .is_err()
            );
        }
        for at in [dir + 42, dir + 20, dir + 24, dir + 28, bytes.len() - 6] {
            let mut broken = bytes.clone();
            broken[at..at + 4].fill(255);
            assert!(Archive::read(&broken).is_err());
        }
    }

    #[test]
    fn extended_directory_fields_and_zip64_footer() {
        let mut zip = pack(None, b"data", b"game").unwrap();
        let d = directory(&zip).unwrap().0;
        let offset = d.start;
        let n = d.len();
        zip.truncate(d.end);
        let x64 = dword(&zip, offset + 20).unwrap() as u64;
        zip[offset + 20..offset + 24].fill(255);
        zip[offset + 42..offset + 46].fill(255);
        zip[offset + 30..offset + 32].copy_from_slice(&20u16.to_le_bytes());
        zip.extend_from_slice(&[1, 0, 16, 0]);
        zip.extend_from_slice(&x64.to_le_bytes());
        zip.extend_from_slice(&0u64.to_le_bytes());
        let end = zip.len();
        zip.extend_from_slice(&END64.to_le_bytes());
        zip.extend_from_slice(&44u64.to_le_bytes());
        zip.extend_from_slice(&[45, 0, 45, 0]);
        for item in [0, 1, 1, n + 20, offset] {
            zip.extend_from_slice(&(item as u64).to_le_bytes());
        }
        zip.extend_from_slice(&LOCATOR.to_le_bytes());
        zip.extend_from_slice(&[0; 4]);
        zip.extend_from_slice(&(end as u64).to_le_bytes());
        zip.extend_from_slice(&1u32.to_le_bytes());
        zip.extend_from_slice(&END.to_le_bytes());
        zip.extend_from_slice(&[0; 4]);
        zip.extend_from_slice(&[255; 12]);
        zip.extend_from_slice(&[0; 2]);
        let parsed = Archive::read(&zip).unwrap();
        assert_eq!(parsed.entries[0].expand().unwrap(), b"game");
    }
}
