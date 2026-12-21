// Copyright 2022 Wolfire Games LLC
// SPDX-License-Identifier: Apache-2.0
//! Script source files, include expansion and line numbers. Keep bytes opaque.
//! Paths in older mods are not necessarily UTF-8.
use std::{path::Path, sync::OnceLock, time::Duration};

pub type Processor = fn(&Path, bool, Vec<u8>, &mut dyn FnMut(&[u8])) -> Vec<u8>;
static PROCESSOR: OnceLock<Processor> = OnceLock::new();

/// Set up source adaptation once, before loading scripts. Hot reload, startup
/// and nested includes must all use the same processor.
pub fn install(process: Processor) {
    PROCESSOR
        .set(process)
        .expect("script processor already installed");
}

pub(super) fn load(
    path: &Path,
    core: bool,
    mut log: impl FnMut(&[u8]),
) -> std::io::Result<Vec<u8>> {
    // Strip only a leading UTF-8 signature. A nested include must not
    // insert an editor's byte order mark into the middle of a module.
    let mut raw = read(path)?;
    if raw.starts_with(b"\xEF\xBB\xBF") {
        raw.drain(..3);
    }
    Ok(match PROCESSOR.get() {
        Some(adapt) => adapt(path, core, raw, &mut log),
        None => raw,
    })
}

fn find(text: &[u8], needle: &[u8]) -> Option<usize> {
    let mut at = 0;
    while at + needle.len() <= text.len() {
        at += text[at..].iter().position(|&b| b == needle[0])?;
        if text[at..].starts_with(needle) {
            return Some(at);
        }
        at += 1;
    }
    None
}

fn read(path: &Path) -> std::io::Result<Vec<u8>> {
    // Editors may replace the file between an mtime check and a read.
    // Wait briefly for the replacement, including the empty-file case.
    for i in 0..=10 {
        match std::fs::read(path) {
            Ok(data) if !data.is_empty() => return Ok(data),
            Ok(_) if i == 10 => {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::UnexpectedEof,
                    "empty script file",
                ));
            }
            Err(e) if i == 10 => return Err(e),
            _ => std::thread::sleep(Duration::from_millis(50)),
        }
    }
    unreachable!()
}

fn lines(s: &[u8]) -> u32 {
    1 + s.iter().filter(|&&b| b == b'\n').count() as u32
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub(super) struct Range {
    pub(super) start: u32,
    pub(super) length: u32,
    pub(super) offset: u32,
    pub(super) file: u32,
}
fn splice_ranges(ranges: &mut Vec<Range>, line: u32, len: u32, file: u32) {
    let at = ranges.iter().rposition(|r| r.start <= line).unwrap_or(0);
    let parent = ranges[at];
    let cut = line - parent.start;
    if parent.length > cut {
        ranges.insert(
            at + 1,
            Range {
                start: line,
                length: parent.length - cut,
                ..parent
            },
        );
        ranges[at].length = cut;
    }
    for r in &mut ranges[at + 1..] {
        r.start += len;
        r.offset += len - 1;
    }
    ranges.insert(
        at + 1,
        Range {
            start: line,
            length: len,
            offset: line - 1,
            file,
        },
    );
    if ranges[at].length == 0 {
        ranges.remove(at);
    }
}

pub(super) struct Expanded {
    pub(super) text: Vec<u8>,
    pub(super) ranges: Vec<Range>,
}
pub(super) fn expand(
    mut text: Vec<u8>,
    prefix: &[u8],
    dump: bool,
    mut resolve: impl FnMut(&[u8]) -> Option<(u32, Vec<u8>)>,
) -> Expanded {
    let mut ranges = vec![Range {
        start: 1,
        length: lines(&text),
        offset: 0,
        file: 0,
    }];
    let mut at = 0;
    let mut line = 1;
    while let Some(relative) = find(&text[at..], b"#include") {
        let start = at + relative;
        line += lines(&text[at..start]) - 1;
        let disabled = text[..start]
            .iter()
            .rev()
            .take_while(|&&b| b != b'\n' && b != b'\r')
            .any(|&b| b == b'/');
        let mut pos = start + 8;
        while matches!(text.get(pos), Some(b' ' | b'\t')) {
            pos += 1;
        }
        // Leave malformed input to the compiler instead of indexing past
        // EOF or swallowing the following line's first quoted string.
        at = start + 8;
        if text.get(pos) != Some(&b'"') {
            continue;
        }
        pos += 1;
        let Some(n) = text[pos..]
            .iter()
            .position(|&b| matches!(b, b'"' | b'\r' | b'\n'))
        else {
            break;
        };
        let end = pos + n;
        if text[end] != b'"' {
            continue;
        }
        let path = [prefix, &text[pos..end]].concat();
        let replacement = if disabled { None } else { resolve(&path) };
        let mut body = Vec::new();
        if let Some((file, raw)) = replacement {
            if dump {
                body.extend_from_slice(b"/*include - START - ");
                body.extend_from_slice(&path);
                body.extend_from_slice(b" */\n");
                body.extend(raw);
                body.extend_from_slice(b"/*include - END   - ");
                body.extend_from_slice(&path);
                body.extend_from_slice(b" */\n");
            } else {
                body = raw;
            }
            splice_ranges(&mut ranges, line, lines(&body), file);
        }
        text.splice(start..=end, body);
        // Process nested includes in the inserted unexpanded source. The
        // top-level dependency list owns duplicate suppression across siblings.
        at = start;
    }
    Expanded { text, ranges }
}

pub(super) fn paths(text: &[u8], mut send: impl FnMut(&[u8])) {
    let mut cursor = 0;
    while let Some(n) = find(&text[cursor..], b"\"Data/") {
        cursor += n + 1;
        let end = text[cursor..]
            .iter()
            .position(|&b| b == b'"')
            .map_or(text.len(), |n| cursor + n);
        send(&text[cursor..end]);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::internal::name_hash::djb2;
    use std::collections::BTreeSet;

    #[test]
    fn only_strip_a_utf8_signature_at_the_start_of_each_source() {
        let path = std::env::temp_dir().join(format!("lich-bom-{}.as", std::process::id()));
        let body = b"#include \"a.as\"\n// \xef\xbb\xbf inside the script\n";
        let bytes = [b"\xef\xbb\xbf".as_slice(), body].concat();
        std::fs::write(&path, bytes).unwrap();
        let raw = load(&path, false, |_| {}).unwrap();
        std::fs::remove_file(path).unwrap();
        assert_eq!(raw, body);
    }

    #[test]
    fn nested_includes_correct_source_lines_and_suppress_repeats() {
        let mut seen = BTreeSet::new();
        let r = expand(
            b"one\n#include \"a\"\n#include \"b\"\ntail".to_vec(),
            b"Data/",
            false,
            |name| {
                if !seen.insert(name.to_vec()) {
                    return None;
                }
                match name {
                    b"Data/a" => Some((1, b"a\n#include \"b\"\na3".to_vec())),
                    b"Data/b" => Some((2, b"b1\nb2".to_vec())),
                    _ => panic!(),
                }
            },
        );
        assert_eq!(r.text, b"one\na\nb1\nb2\na3\n\ntail");
        let correction = |line| {
            let range = r.ranges.iter().rev().find(|r| r.start <= line).unwrap();
            (range.file, line - range.offset)
        };
        assert_eq!(correction(1), (0, 1));
        assert_eq!(correction(2), (1, 1));
        assert_eq!(correction(3), (2, 1));
        assert_eq!(correction(4), (2, 2));
        assert_eq!(correction(5), (1, 3));
        assert_eq!(correction(7), (0, 4));
    }
    #[test]
    fn disabled_includes_and_malformed_quotes_do_not_read_files() {
        let data = b"// #include \"disabled\"\r\n#include \"unclosed\n#include\nend\xff";
        let r = expand(data.to_vec(), b"", false, |_| panic!());
        assert_eq!(r.text, b"// \r\n#include \"unclosed\n#include\nend\xff");
        assert_eq!(djb2(b"\xff\0ignored"), 5381 * 33 - 1);
    }
    #[test]
    fn asset_paths_and_debug_wrappers_keep_original_bytes() {
        let r = expand(
            b"#include \"x.as\"".to_vec(),
            b"Data/Scripts/",
            true,
            |_| Some((1, b"\"Data/a\" \"Data/b\xff\"".to_vec())),
        );
        assert!(
            r.text
                .starts_with(b"/*include - START - Data/Scripts/x.as */\n")
        );
        assert!(
            r.text
                .ends_with(b"/*include - END   - Data/Scripts/x.as */\n")
        );
        let mut list = vec![];
        paths(&r.text, |p| list.push(p.to_vec()));
        assert_eq!(list, vec![b"Data/a".to_vec(), b"Data/b\xff".to_vec()]);
    }
}
