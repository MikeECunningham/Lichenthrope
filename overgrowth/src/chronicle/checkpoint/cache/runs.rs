//! A checkpoint often uses hundreds of consecutive pages from the same
//! capture. Keep the first directory entries literally, then refer directly
//! to their byte ranges. No reference may point at another reference.
use super::*;

const WIDTH: usize = size_of::<Span>();
const MAX_RUN: usize = 2 * MAX_PAGE / WIDTH;
// Page and directory lengths are bounded far below the top bit.
const RUN: u8 = 0x80;

#[derive(Clone, Copy)]
pub(super) struct Location {
    pub(super) span: Span,
    literal: u64,
}

impl Location {
    pub(super) fn new(span: Span) -> Self {
        Self { span, literal: 0 }
    }
}

impl Output {
    pub(super) fn pack(
        &mut self,
        key: &Id,
        position: u64,
        mut pages: &[Span],
    ) -> io::Result<Vec<u8>> {
        let mut data = Vec::with_capacity(4 + size_of_val(pages));
        data.extend_from_slice(&0u32.to_le_bytes());
        while let Some(first) = pages.first() {
            let slot = self.pages.get_mut(&page_id(first)).ok_or_else(invalid)?;
            let start = slot.literal;
            let mut n = 1;
            if start == 0 {
                slot.literal = position + data.len() as u64;
            } else if start < position {
                // Only extend into the very same contiguous literal block.
                while n < pages.len().min(MAX_RUN)
                    && self.pages[&page_id(&pages[n])].literal == start + (n * WIDTH) as u64
                {
                    n += 1;
                }
            }
            if n == 1 {
                data.extend_from_slice(first);
            } else {
                let bytes = pages[..n].as_flattened();
                data.extend_from_slice(blake3::keyed_hash(key, bytes).as_bytes());
                data.extend_from_slice(&start.to_le_bytes());
                data.extend_from_slice(&(bytes.len() as u64).to_le_bytes());
                *data.last_mut().unwrap() |= RUN;
            }
            pages = &pages[n..];
        }
        let count = ((data.len() - 4) / WIDTH) as u32;
        data[..4].copy_from_slice(&count.to_le_bytes());
        Ok(data)
    }
}

impl Catalog {
    pub(super) fn resolve(
        &mut self,
        key: &Id,
        entries: &[Span],
        position: u64,
    ) -> io::Result<Vec<Span>> {
        let mut out = Vec::with_capacity(entries.len());
        for mut entry in entries.iter().copied() {
            if entry[WIDTH - 1] & RUN == 0 {
                out.push(entry);
            } else {
                entry[WIDTH - 1] &= !RUN;
                let (spans, rest) = self.page(key, &entry, position)?.as_chunks::<WIDTH>();
                if !rest.is_empty()
                    || spans.len() < 2
                    || spans.iter().any(|s| s[WIDTH - 1] & RUN != 0)
                {
                    return Err(invalid());
                }
                out.extend_from_slice(spans);
            }
            if out.len() > MAX_PAGES {
                return Err(invalid());
            }
        }
        Ok(out)
    }
}
