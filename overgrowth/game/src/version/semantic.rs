//! Version/version from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: version.cpp
//      Developer: Wolfire Games LLC
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
//
//   Copyright 2022 Wolfire Games LLC
//
//   Licensed under the Apache License, Version 2.0 (the "License");
//   you may not use this file except in compliance with the License.
//   You may obtain a copy of the License at
//
//       http://www.apache.org/licenses/LICENSE-2.0
//
//   Unless required by applicable law or agreed to in writing, software
//   distributed under the License is distributed on an "AS IS" BASIS,
//   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//   See the License for the specific language governing permissions and
//   limitations under the License.
//
//-----------------------------------------------------------------------------

//! Release ordering for the mod browser. The multiplayer protocol compares
//! entire identifiers, including metadata, and never calls this ordering.
//!
//! The SDK accepts arbitrary bytes and numbers of any length. Comparing the
//! length first is exact because validated numbers have no leading zeroes.
use std::cmp::Ordering;

#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Number<'a>(usize, &'a [u8]);

impl<'a> Number<'a> {
    fn parse(id: &'a [u8]) -> Option<Self> {
        if id.is_empty() || (id.len() > 1 && id[0] == b'0') || !id.iter().all(u8::is_ascii_digit) {
            return None;
        }
        Some(Self(id.len(), id))
    }
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Part<'a> {
    Numeric(Number<'a>),
    Text(&'a [u8]),
}

fn part(id: &[u8]) -> Part<'_> {
    Number::parse(id).map_or(Part::Text(id), Part::Numeric)
}

struct Version<'a> {
    core: [Number<'a>; 3],
    prerelease: Option<&'a [u8]>,
}

fn split(text: &[u8], delim: u8) -> (&[u8], Option<&[u8]>) {
    match text.iter().position(|&b| b == delim) {
        Some(i) => (&text[..i], Some(&text[i + 1..])),
        None => (text, None),
    }
}

fn components(text: &[u8]) -> impl Iterator<Item = &[u8]> {
    text.split(|&b| b == b'.')
}

fn identifier(id: &[u8]) -> bool {
    !id.is_empty() && id.iter().all(|&b| b.is_ascii_alphanumeric() || b == b'-')
}

fn parse(text: &[u8]) -> Option<Version<'_>> {
    let (release, meta) = split(text, b'+');
    if meta.is_some_and(|m| !components(m).all(identifier)) {
        return None;
    }
    let (numbers, prerelease) = split(release, b'-');
    if let Some(pre) = prerelease {
        for id in components(pre) {
            if !identifier(id)
                || (id.len() > 1 && id[0] == b'0' && id.iter().all(u8::is_ascii_digit))
            {
                return None;
            }
        }
    }
    let mut fields = components(numbers);
    let mut next = || Number::parse(fields.next()?);
    let core = [next()?, next()?, next()?];
    fields
        .next()
        .is_none()
        .then_some(Version { core, prerelease })
}

/// Invalid mod versions compare by their original bytes and sort below
/// valid versions. An empty prerelease list denotes the final release.
pub(super) fn compare(a: &[u8], b: &[u8]) -> Ordering {
    match (parse(a), parse(b)) {
        (Some(left), Some(right)) => {
            left.core
                .cmp(&right.core)
                .then_with(|| match (left.prerelease, right.prerelease) {
                    (Some(x), Some(y)) => components(x).map(part).cmp(components(y).map(part)),
                    (x, y) => x.is_none().cmp(&y.is_none()),
                })
        }
        (None, None) => a.cmp(b),
        (x, y) => x.is_some().cmp(&y.is_some()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn releases() {
        let order = [
            "0.99.999999999999999999999999999999999999999999999999",
            "1.0.0-0",
            "1.0.0-10",
            "1.0.0-000a",
            "1.0.0-alpha",
            "1.0.0-alpha.1",
            "1.0.0-alpha.beta",
            "1.0.0-beta",
            "1.0.0-beta.2",
            "1.0.0-beta.11",
            "1.0.0-rc.1",
            "1.0.0-rc.12345678901234567890123456789012345678901234567890",
            "1.0.0",
            "1.0.1-alpha",
            "1.1.0",
            "2.0.0",
        ];
        for (i, a) in order.iter().enumerate() {
            for (j, b) in order.iter().enumerate() {
                let with_meta = format!("{b}+build.00B.002");
                assert_eq!(compare(a.as_bytes(), with_meta.as_bytes()), i.cmp(&j));
            }
        }
    }
    #[test]
    fn invalid_versions() {
        let invalid: &[&[u8]] = &[
            b"",
            b".",
            b"0.0",
            b"0.0.1.",
            b"00.1.0",
            b"1.0.1-00",
            b"0.0.0-",
            b"1.2.3-pre..1",
            b"1.2.3+",
            b"1.2.3-1+",
            b"1.2.3+1+2",
            b"1.2.3+w_x",
            b"1.2.3-a\0b",
            b"\xff.0.0",
            b"v2.0.0",
        ];
        for &a in invalid {
            assert_eq!(compare(a, b"0.0.0"), Ordering::Less);
            for &b in invalid {
                assert_eq!(compare(a, b), a.cmp(b));
            }
        }
    }
}
