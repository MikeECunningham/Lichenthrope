// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
// Rust port of Source/Game/savefile.cpp for Lichenthrope.

//! The existing game stores counted byte strings, including embedded NULs,
//! in its v3 save files. Integers are little endian on the original target.
//! Share a single length-checked decoder between the original local save,
//! campaign timeline checkpoints and Command Link admission. Byte strings
//! borrow the input until the visitor returns. No native object is retained.
const MARKER: &[u8] = b"Overgrowth Save";
pub(crate) const VERSION: u16 = 3;

pub(super) type Bytes<'a> = &'a [u8];

pub(super) struct Entry<'a, T> {
    pub(super) key: Bytes<'a>,
    pub(super) value: T,
}

pub(super) struct Level<'a> {
    pub(super) key: [Bytes<'a>; 3],
    pub(super) digest: [u8; 16],
    pub(super) strings: Vec<Entry<'a, Bytes<'a>>>,
    pub(super) arrays: Vec<Entry<'a, Vec<Bytes<'a>>>>,
    pub(super) integers: Vec<Entry<'a, i32>>,
}

#[derive(Debug, PartialEq)]
pub(super) enum Error {
    Marker,
    Version,
    Truncated,
    TooLarge,
    Output,
}

type Result<T> = std::result::Result<T, Error>;

pub(super) struct Reader<'a>(pub(super) &'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let (value, rest) = self.0.split_at_checked(n).ok_or(Error::Truncated)?;
        self.0 = rest;
        Ok(value)
    }

    fn fixed<const N: usize>(&mut self) -> Result<[u8; N]> {
        self.take(N)?.try_into().map_err(|_| Error::Truncated)
    }

    fn count(&mut self) -> Result<u16> {
        Ok(u16::from_le_bytes(self.fixed()?))
    }

    fn string(&mut self) -> Result<Bytes<'a>> {
        let n = self.count()?;
        self.take(n as usize)
    }

    fn list<T>(&mut self, mut parse: impl FnMut(&mut Self) -> Result<T>) -> Result<Vec<T>> {
        // Grow only after a successfully decoded element. A corrupt count
        // near the end of a file must not reserve a large nested collection.
        let mut values = Vec::new();
        for _ in 0..self.count()? {
            values.push(parse(self)?);
        }
        Ok(values)
    }

    pub(super) fn visit(&mut self, mut emit: impl FnMut(&Level<'a>) -> Result<()>) -> Result<u16> {
        if self.take(MARKER.len())? != MARKER {
            return Err(Error::Marker);
        }
        let version = self.count()?;
        // The original reader accepts 0 as well as 3 and ignores trailing bytes.
        if version != 0 && version != VERSION {
            return Err(Error::Version);
        }
        for _ in 0..self.count()? {
            let key = [self.string()?, self.string()?, self.string()?];
            let digest = self.fixed()?;
            let strings = self.list(|r| {
                Ok(Entry {
                    key: r.string()?,
                    value: r.string()?,
                })
            })?;
            let arrays = self.list(|r| {
                Ok(Entry {
                    key: r.string()?,
                    value: r.list(Self::string)?,
                })
            })?;
            let integers = self.list(|r| {
                Ok(Entry {
                    key: r.string()?,
                    value: i32::from_le_bytes(r.fixed()?),
                })
            })?;
            emit(&Level {
                key,
                digest,
                strings,
                arrays,
                integers,
            })?;
        }
        Ok(version)
    }
}

#[derive(Default)]
pub(super) struct Writer(pub(super) Vec<u8>);

impl Writer {
    fn count(&mut self, len: usize) -> Result<()> {
        // Do not wrap a collection length and then write more data than
        // announced: that would shift the following record on the next load.
        let size = u16::try_from(len).map_err(|_| Error::TooLarge)?;
        self.0.extend_from_slice(&size.to_le_bytes());
        Ok(())
    }

    fn string(&mut self, bytes: Bytes<'_>) -> Result<()> {
        self.count(bytes.len())?;
        self.0.extend_from_slice(bytes);
        Ok(())
    }

    pub(super) fn header(&mut self, count: usize) -> Result<()> {
        self.0.extend_from_slice(MARKER);
        self.0.extend_from_slice(&VERSION.to_le_bytes());
        self.count(count)
    }

    pub(super) fn level(&mut self, level: &Level<'_>, include_key: bool) -> Result<()> {
        // SavedLevel::SerializeToRAM alone writes only the payload. Full
        // SaveFile serialization prefixes campaign, category and level name.
        if include_key {
            for field in level.key {
                self.string(field)?;
            }
        }
        self.0.extend_from_slice(&level.digest);
        self.count(level.strings.len())?;
        for pair in &level.strings {
            self.string(pair.key)?;
            self.string(pair.value)?;
        }
        self.count(level.arrays.len())?;
        for array in &level.arrays {
            self.string(array.key)?;
            self.count(array.value.len())?;
            for &item in &array.value {
                self.string(item)?;
            }
        }
        self.count(level.integers.len())?;
        for integer in &level.integers {
            self.string(integer.key)?;
            self.0.extend_from_slice(&integer.value.to_le_bytes());
        }
        Ok(())
    }
}

/// Only a newly unlocked initial level is public setup. In particular,
/// never transfer the user's completion flags, stats, profile IDs or
/// other games' campaign records to another computer.
pub fn new_campaign(bytes: &[u8], id: &str) -> bool {
    let mut file = Reader(bytes);
    let mut seen = false;
    let ok = file.visit(|level| {
        let [levels] = level.arrays.as_slice() else {
            return Err(Error::Output);
        };
        let [first] = levels.value.as_slice() else {
            return Err(Error::Output);
        };
        if seen
            || level.key[0] != id.as_bytes()
            || level.key[1] != b"linear_campaign"
            || !level.key[2].is_empty()
            || level.digest != [0; 16]
            || !level.strings.is_empty()
            || !level.integers.is_empty()
            || levels.key != b"unlocked_levels"
            || first.is_empty()
            || first.len() > 128
            || !first
                .iter()
                .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(b))
        {
            return Err(Error::Output);
        }
        seen = true;
        Ok(())
    });
    seen && ok == Ok(VERSION) && file.0.is_empty()
}

/// Only the linear-campaign fields the current online party can write by
/// finishing a level. A host additionally needs a fresh, isolated game before
/// sharing a chapter. Recognizing these fields cannot grant access to a save.
pub fn shared_chapter(bytes: &[u8], id: &str) -> bool {
    let token = |s: &[u8]| {
        !s.is_empty()
            && s.len() <= 128
            && s.iter()
                .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(c))
    };
    if !token(id.as_bytes()) || bytes.len() > 128 * 1024 {
        return false;
    }
    let mut seen = std::collections::BTreeSet::new();
    let mut file = Reader(bytes);
    let result = file.visit(|level| {
        let name = level.key[2];
        if level.key[..2] != [id.as_bytes(), b"linear_campaign"]
            || level.digest != [0; 16]
            || !level.integers.is_empty()
            || !seen.insert(name)
        {
            return Err(Error::Output);
        }
        if name.is_empty() {
            if !level.strings.iter().all(|s| {
                matches!(s.key, b"last_level_finished" | b"last_level_played") && token(s.value)
            }) || !matches!(level.arrays.as_slice(), [a] if a.key == b"unlocked_levels"
                && !a.value.is_empty() && a.value.iter().all(|v| token(v)))
            {
                return Err(Error::Output);
            }
        } else if !token(name)
            || !level
                .strings
                .iter()
                .all(|s| s.key == b"level_played" && s.value == b"true")
            || !level
                .arrays
                .iter()
                .all(|a| a.key == b"finished_difficulties" && a.value.iter().all(|v| token(v)))
        {
            return Err(Error::Output);
        }
        Ok(())
    });
    result == Ok(VERSION) && file.0.is_empty() && seen.contains(b"".as_slice())
}

pub fn campaign_archive(bytes: &[u8], id: &str) -> bool {
    if id.is_empty() || bytes.len() > 128 * 1024 {
        return false;
    }
    let mut file = Reader(bytes);
    let version = file.visit(|level| {
        if level.key[0] == id.as_bytes() {
            Ok(())
        } else {
            Err(Error::Output)
        }
    });
    version == Ok(VERSION) && file.0.is_empty()
}

/// A timeline may carry exactly one record from GetSavedLevel(name).
/// Empty campaign alone is insufficient. Global preferences use it too.
/// Check the name a second time against the mounted scene, before Init.
pub fn level_archive(bytes: &[u8], name: Option<&str>) -> bool {
    if bytes.is_empty() {
        return true;
    }
    if bytes.len() > 128 * 1024 {
        return false;
    }
    let mut file = Reader(bytes);
    let mut seen = false;
    let version = file.visit(|level| {
        let [campaign, category, key] = level.key;
        if seen
            || !campaign.is_empty()
            || !category.is_empty()
            || key.is_empty()
            || key.contains(&0)
            || name.is_some_and(|n| n.as_bytes() != key)
        {
            return Err(Error::Output);
        }
        seen = true;
        Ok(())
    });
    seen && version == Ok(VERSION) && file.0.is_empty()
}
#[cfg(test)]
mod tests {
    use super::*;

    // savefile.sav3 from the campaign landing smoke test. The new level's
    // unused field was zero-initialized. Empty key fields and values are real.
    const CAMPAIGN: &[u8] = b"Overgrowth Save\x03\0\x01\0\
        \0\0\x06\0global\0\0\
        \0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\
        \x01\0\x14\0last_campaign_played\0\0\0\0\0\0";

    // A second level, in the native writer's order, with a binary string,
    // two arrays (one empty), and both signed extremes of an int32.
    const BINARY_LEVEL: &[u8] = b"\x01\0x\x01\0y\x01\0z\
        0123456789abcdef\
        \x01\0\x01\0s\x03\0\xff\0a\
        \x02\0\x01\0a\0\0\x01\0b\x02\0\0\0\x02\0ok\
        \x02\0\x01\0i\0\0\0\x80\x01\0j\xff\xff\xff\x7f";

    fn round_trip(bytes: &[u8]) -> Result<Vec<u8>> {
        let mut count = 0;
        let mut payload = Writer::default();
        Reader(bytes).visit(|level| {
            count += 1;
            payload.level(level, true)
        })?;
        let mut writer = Writer::default();
        writer.header(count)?;
        writer.0.extend(payload.0);
        Ok(writer.0)
    }

    #[test]
    fn standalone_history_is_limited_to_the_loaded_level() {
        let mut file = Writer::default();
        file.header(1).unwrap();
        let record = Level {
            key: [b"", b"", b"high tower"],
            digest: [0; 16],
            strings: vec![Entry {
                key: b"visited",
                value: b"yes",
            }],
            arrays: Vec::new(),
            integers: Vec::new(),
        };
        file.level(&record, true).unwrap();
        assert!(level_archive(&[], Some("high tower")));
        assert!(level_archive(&file.0, None));
        assert!(level_archive(&file.0, Some("high tower")));
        assert!(!level_archive(&file.0, Some("other")));
        assert!(!level_archive(CAMPAIGN, None));
        assert!(!level_archive(&file.0[..file.0.len() - 1], None));
        let mut double = Writer::default();
        double.header(2).unwrap();
        double.level(&record, true).unwrap();
        double.level(&record, true).unwrap();
        assert!(!level_archive(&double.0, None));
        file.0.push(0);
        assert!(!level_archive(&file.0, None));
    }

    #[test]
    fn shared_chapters_exclude_local_profile_fields_and_other_campaigns() {
        let mut book = Level {
            key: [b"story", b"linear_campaign", b""],
            digest: [0; 16],
            strings: vec![Entry {
                key: b"last_level_finished",
                value: b"one",
            }],
            arrays: vec![Entry {
                key: b"unlocked_levels",
                value: vec![b"one", b"two"],
            }],
            integers: vec![],
        };
        let mut chapter = Level {
            key: [b"story", b"linear_campaign", b"one"],
            digest: [0; 16],
            strings: vec![Entry {
                key: b"level_played",
                value: b"true",
            }],
            arrays: vec![Entry {
                key: b"finished_difficulties",
                value: vec![b"Normal"],
            }],
            integers: vec![],
        };
        let encode = |a: &Level, b: &Level| {
            let mut file = Writer::default();
            file.header(2).unwrap();
            file.level(a, true).unwrap();
            file.level(b, true).unwrap();
            file.0
        };
        let data = encode(&book, &chapter);
        assert!(shared_chapter(&data, "story"));
        assert!(!new_campaign(&data, "story"));
        assert!(!shared_chapter(&data, "other"));
        assert!(!shared_chapter(&encode(&book, &book), "story"));
        chapter.strings[0].key = b"profile";
        assert!(!shared_chapter(&encode(&book, &chapter), "story"));
        chapter.strings[0].key = b"level_played";
        book.arrays[0].value.push(b"../other");
        assert!(!shared_chapter(&encode(&book, &chapter), "story"));
    }

    #[test]
    fn timeline_save_is_bounded_and_contains_only_its_own_campaign() {
        let mut file = b"Overgrowth Save\x03\0\x01\0".to_vec();
        file.extend_from_slice(BINARY_LEVEL);
        assert!(campaign_archive(&file, "x"));
        assert!(!campaign_archive(&file, "y"));
        assert!(!campaign_archive(&file[..file.len() - 1], "x"));
        assert!(!campaign_archive(CAMPAIGN, ""));
        file.push(0);
        assert!(!campaign_archive(&file, "x"));
    }

    #[test]
    fn original_empty_and_campaign_saves_round_trip() {
        let empty = b"Overgrowth Save\x03\0\0\0";
        assert_eq!(round_trip(empty).unwrap(), empty);
        assert_eq!(CAMPAIGN.len(), 77);
        assert_eq!(round_trip(CAMPAIGN).unwrap(), CAMPAIGN);
    }

    #[test]
    fn multiple_levels_keep_opaque_digest_arrays_and_signed_values() {
        let mut bytes = CAMPAIGN.to_vec();
        bytes[MARKER.len() + 2] = 2;
        bytes.extend_from_slice(BINARY_LEVEL);
        let mut seen = 0;
        Reader(&bytes)
            .visit(|level| {
                seen += 1;
                if seen == 2 {
                    assert_eq!(&level.digest, b"0123456789abcdef");
                    assert_eq!(level.strings[0].value, b"\xff\0a");
                    let arrays = level.arrays.as_slice();
                    assert!(arrays[0].value.is_empty());
                    assert_eq!(arrays[1].value[1], b"ok");
                    assert_eq!(level.integers[0].value, i32::MIN);
                    assert_eq!(level.integers[1].value, i32::MAX);
                    let mut payload = Writer::default();
                    payload.level(level, false)?;
                    assert_eq!(payload.0, &BINARY_LEVEL[9..]);
                }
                Ok(())
            })
            .unwrap();
        assert_eq!(seen, 2);
        assert_eq!(round_trip(&bytes).unwrap(), bytes);
    }

    #[test]
    fn every_truncated_prefix_and_corrupt_count_fails() {
        let mut bytes = CAMPAIGN.to_vec();
        bytes[MARKER.len() + 2] = 2;
        bytes.extend_from_slice(BINARY_LEVEL);
        for end in 0..bytes.len() {
            assert_eq!(
                round_trip(&bytes[..end]),
                Err(Error::Truncated),
                "length {end}"
            );
        }
        bytes[MARKER.len() + 4..MARKER.len() + 6].fill(0xff);
        assert_eq!(round_trip(&bytes), Err(Error::Truncated));
        bytes[0] = 0;
        assert_eq!(round_trip(&bytes), Err(Error::Marker));
    }

    #[test]
    fn version_rules_match_the_fork() {
        let mut bytes = CAMPAIGN.to_vec();
        for version in [1_u16, 2, 4, u16::MAX] {
            bytes[MARKER.len()..MARKER.len() + 2].copy_from_slice(&version.to_le_bytes());
            assert_eq!(round_trip(&bytes), Err(Error::Version));
        }
        bytes[MARKER.len()..MARKER.len() + 2].fill(0);
        bytes.push(4);
        assert_eq!(Reader(&bytes).visit(|_| Ok(())).unwrap(), 0);
        assert_eq!(round_trip(&bytes).unwrap(), CAMPAIGN);
    }

    #[test]
    fn lengths_do_not_wrap_at_the_wire_limit() {
        let mut writer = Writer::default();
        let bytes = vec![0x80; 65536];
        assert_eq!(writer.string(&bytes), Err(Error::TooLarge));
        assert!(writer.0.is_empty());
        writer.string(&bytes[..65535]).unwrap();
        assert_eq!(Reader(&writer.0).string().unwrap(), &bytes[..65535]);
        assert_eq!(writer.header(65536), Err(Error::TooLarge));
    }
}
