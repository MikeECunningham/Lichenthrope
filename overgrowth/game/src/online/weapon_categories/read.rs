// SPDX-License-Identifier: Apache-2.0
//! The catalog needs only element names, ordered children, the first text
//! node and attributes. Build them straight from the game's XML events.
#![forbid(unsafe_code)]
use super::catalog::{Attribute, Element};
use crate::xml::events::{self, Event};
use std::path::Path;

pub(super) fn document(path: &Path, tag: &[u8]) -> Option<Element> {
    let mut input = std::fs::read(path).ok()?;
    events::normalize(&mut input);
    parse(&input, tag)
}

/// The game reads these attributes with a decimal integer query. "1x"
/// returns 1 here, but the mechanics check separately requires a full match.
fn integer(bytes: &[u8]) -> Option<i32> {
    let s = bytes.trim_ascii_start();
    let sign = usize::from(matches!(s.first(), Some(b'-' | b'+')));
    let digits = s[sign..].iter().take_while(|b| b.is_ascii_digit()).count();
    if digits == 0 {
        return None;
    }
    let number = std::str::from_utf8(&s[..sign + digits]).ok()?;
    let n = number
        .parse::<i64>()
        .unwrap_or(if s[0] == b'-' { i64::MIN } else { i64::MAX });
    Some(n as i32)
}

#[derive(Default)]
struct Branch {
    node: Element,
    has_child: bool,
}

fn parse(input: &[u8], tag: &[u8]) -> Option<Element> {
    let mut stack = Vec::<Branch>::new();
    let mut skipped = 0;
    let mut result = None;
    let mut overflow = false;
    let scan = events::parse(input, 4, 0, false, |_, event| {
        if result.is_some() || overflow {
            return;
        }
        match event {
            Event::Element(name) => {
                if skipped != 0 || (stack.is_empty() && name != tag) {
                    skipped += 1;
                    return;
                }
                // Bound recursive comparison / destruction of malformed items.
                if stack.len() >= 256 {
                    overflow = true;
                    return;
                }
                if let Some(parent) = stack.last_mut() {
                    parent.has_child = true;
                }
                let mut branch = Branch::default();
                branch.node.name = name.to_owned();
                stack.push(branch);
            }
            Event::Close => {
                if skipped != 0 {
                    skipped -= 1;
                    return;
                }
                if let Some(branch) = stack.pop() {
                    if let Some(parent) = stack.last_mut() {
                        parent.node.children.push(branch.node);
                    } else {
                        result = Some(branch.node);
                    }
                }
            }
            Event::Attribute(name, value) => {
                if let Some(node) = stack.last_mut() {
                    let integer = match name {
                        b"hands" | b"legacy" | b"rarity" => integer(&value),
                        _ => None,
                    };
                    node.node.attributes.insert(
                        name.to_owned(),
                        Attribute {
                            raw: value.into_owned(),
                            integer,
                        },
                    );
                }
            }
            event => {
                if let Some(parent) = stack.last_mut() {
                    // A comment or nested element before the text makes
                    // TinyXML's GetText return null for this element.
                    if !parent.has_child
                        && let Event::Text(text, _) = event
                    {
                        parent.node.text = Some(text.into_owned());
                    }
                    parent.has_child = true;
                }
            }
        }
    });
    if scan.error.is_none() { result } else { None }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn first_matching_root_and_first_text_node() {
        let doc=parse(br#"<ignore><item/></ignore><item rarity="+03q"><kind>knife &amp; fork</kind><kind><!-- x -->other</kind><label><![CDATA[ grip ]]></label></item><item/>"#,b"item").unwrap();
        assert_eq!(doc.number(b"rarity"), Some(3));
        assert_eq!(doc.value(b"kind"), Some(b"knife & fork".as_slice()));
        assert_eq!(doc.children[1].text, None);
        assert_eq!(doc.value(b"label"), Some(b" grip ".as_slice()));
        assert!(parse(b"<item/><broken>", b"item").is_none());
        assert!(parse(b"<other><item/></other>", b"item").is_none());
    }
    #[test]
    fn nested_garbage_is_rejected_without_recursing_into_the_parser() {
        let input = format!(
            "<item>{}{}</item>",
            "<attr>".repeat(4096),
            "</attr>".repeat(4096)
        );
        assert!(parse(input.as_bytes(), b"item").is_none());
    }
    #[test]
    fn c_decimal_prefix_queries() {
        assert_eq!(integer(b" +1xx"), Some(1));
        assert_eq!(integer(b" -00042.1"), Some(-42));
        assert_eq!(integer(b"1.0"), Some(1));
        assert_eq!(integer(b"0x10"), Some(0));
        assert_eq!(integer(b"+null"), None);
        assert_eq!(integer(&[0xff]), None);
    }
}
