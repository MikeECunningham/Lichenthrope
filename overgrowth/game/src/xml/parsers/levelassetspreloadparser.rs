// Based on XML/Parsers/levelassetspreloadparser.cpp, copyright 2022 Wolfire Games LLC.
// SPDX-License-Identifier: Apache-2.0
//! A global list plus one list per level keeps lookup proportional to the
//! selected assets. The original order and repeated paths affect asset IDs.
#![forbid(unsafe_code)]

use crate::asset::kinds;
use quick_xml::{
    Reader, XmlVersion,
    events::{BytesStart, Event},
};
use std::{collections::HashMap, ffi::CString, io};

#[derive(Debug)]
pub(crate) struct Asset {
    pub path: CString,
    pub kind: u32,
    pub flags: u32,
    order: usize,
}

#[derive(Default)]
pub(crate) struct Manifest {
    global: Vec<Asset>,
    levels: HashMap<Box<[u8]>, Vec<Asset>>,
}

fn bad(error: impl std::fmt::Display) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, error.to_string())
}

impl Manifest {
    pub fn parse(bytes: &[u8]) -> io::Result<Self> {
        let mut reader = Reader::from_reader(bytes);
        let mut depth = 0usize;
        let mut root = false;
        let mut result = Self::default();
        loop {
            let event = reader.read_event().map_err(bad)?;
            match &event {
                Event::Start(element) | Event::Empty(element) => {
                    if depth == 0 {
                        if root {
                            return Err(bad("multiple preload roots"));
                        }
                        root = true;
                    } else if depth == 1 && element.name().as_ref() == b"Asset" {
                        result.append(element, reader.buffer_position() as usize)?;
                    }
                    // Empty elements emit no matching End event.
                    if matches!(event, Event::Start(_)) {
                        depth += 1;
                    }
                }
                Event::End(_) => {
                    depth = depth
                        .checked_sub(1)
                        .ok_or_else(|| bad("unexpected closing tag"))?
                }
                Event::Eof if depth == 0 && root => return Ok(result),
                Event::Eof => return Err(bad("incomplete preload manifest")),
                _ => {}
            }
        }
    }

    fn append(&mut self, element: &BytesStart<'_>, order: usize) -> io::Result<()> {
        let mut path = None;
        let mut level = None;
        let (mut kind, mut flags, mut global) = (0, 0, false);
        for attr in element.attributes() {
            let attr = attr.map_err(bad)?;
            let value = attr
                .normalized_value(XmlVersion::Implicit1_0)
                .map_err(bad)?;
            match attr.key.as_ref() {
                b"path" => path = Some(CString::new(value.as_bytes()).map_err(bad)?),
                b"level_name" => level = Some(value),
                b"asset_type" => kind = kinds::lookup(value.as_bytes()),
                b"all_levels" => global = value == "true",
                b"load_flags" => flags = kinds::mask(value.as_bytes()).unwrap_or(0),
                _ => {}
            }
        }
        let Some(path) = path.filter(|p| !p.is_empty()) else {
            return Ok(());
        };
        let asset = Asset {
            path,
            kind,
            flags,
            order,
        };
        if global {
            self.global.push(asset);
        } else {
            let key = level.as_deref().unwrap_or("").as_bytes();
            if let Some(list) = self.levels.get_mut(key) {
                list.push(asset);
            } else {
                self.levels.insert(key.into(), vec![asset]);
            }
        }
        Ok(())
    }

    pub fn selected(&self, name: &[u8]) -> impl Iterator<Item = &Asset> {
        let mut global = self.global.iter().peekable();
        let mut level = self.levels.get(name).into_iter().flatten().peekable();
        std::iter::from_fn(move || match (global.peek(), level.peek()) {
            (Some(a), Some(b)) if a.order < b.order => global.next(),
            (_, Some(_)) => level.next(),
            _ => global.next(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_and_global_rows_are_merged_in_document_order() {
        let xml = br#"<AssetPreload>
            <Asset level_name="one" path="A &amp; B" asset_type="ATTACK_ASSET" load_flags="F0000001" />
            <Asset path="global" all_levels="true"></Asset>
            <Ignored><Asset path="nested" all_levels="true"/></Ignored>
            <Asset path="other" level_name="two" />
            <Asset path="A &amp; B" level_name="one" all_levels="false" load_flags="000000A!" />
            <Asset path="last" all_levels="true" load_flags="123" />
        </AssetPreload>"#;
        let m = Manifest::parse(xml).unwrap();
        let rows: Vec<_> = m.selected(b"one").collect();
        let names: Vec<_> = rows.iter().map(|r| r.path.to_str().unwrap()).collect();
        assert_eq!(names, ["A & B", "global", "A & B", "last"]);
        assert_eq!((rows[0].kind, rows[0].flags), (6, 0xf0000001));
        assert_eq!(rows[2].flags, 0xa0);
        assert_eq!(rows[3].flags, 0);
        assert_eq!(m.selected(b"two").count(), 3);
        assert_eq!(m.selected(b"ONE").count(), 2);
    }

    #[test]
    fn invalid_document_never_publishes_a_prefix() {
        for xml in [
            "",
            "<Level><Asset path='a'/>",
            "<one/><two/>",
            "<Level><Asset/></mismatch>",
        ] {
            assert!(Manifest::parse(xml.as_bytes()).is_err());
        }
        assert_eq!(
            Manifest::parse(b"<Level/>").unwrap().selected(b"").count(),
            0
        );
    }

    #[test]
    #[ignore = "requires the installed manifest via LICH_TEST_GAME"]
    fn every_installed_level_selects_its_entire_ordered_subsequence() {
        let path = std::path::PathBuf::from(std::env::var_os("LICH_TEST_GAME").unwrap())
            .join("Data/preload.xml");
        let bytes = std::fs::read(path).unwrap();
        let manifest = Manifest::parse(&bytes).unwrap();
        let rows = manifest.levels.values().map(Vec::len).sum::<usize>() + manifest.global.len();
        assert_eq!(bytes.windows(7).filter(|w| *w == b"<Asset ").count(), rows);
        for (name, entries) in &manifest.levels {
            let mut selected = manifest.selected(name);
            let order: Vec<_> = selected.by_ref().map(|row| row.order).collect();
            assert_eq!(order.len(), entries.len() + manifest.global.len());
            assert!(order.windows(2).all(|p| p[0] < p[1]));
        }
        println!(
            "{rows} preload entries, {} levels, {} global",
            manifest.levels.len(),
            manifest.global.len()
        );
    }
}
