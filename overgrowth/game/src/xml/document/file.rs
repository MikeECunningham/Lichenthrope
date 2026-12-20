//! Loading and writing the XML files shared with the editor and scripts.
//! Diagnostic strings from TinyXML. See overgrowth/TINYXML-LICENSE.txt.
use super::*;
use lichenthrope_storage::OsStrExt;
use std::{ffi::OsStr, fs};

const ERRORS: [&[u8]; 16] = [
    b"No error",
    b"Error",
    b"Failed to open file",
    b"Error parsing Element.",
    b"Failed to read Element name",
    b"Error reading Element value.",
    b"Error reading Attributes.",
    b"Error: empty tag.",
    b"Error reading end tag.",
    b"Error parsing Unknown.",
    b"Error parsing Comment.",
    b"Error parsing Declaration.",
    b"Error document empty.",
    b"Error null (0) or unexpected EOF found in input stream.",
    b"Error parsing CDATA.",
    b"Error when TiXmlDocument added to document, because TiXmlDocument can only be at the root.",
];

unsafe fn error(p: Link, code: i32, at: Position) {
    unsafe {
        let doc = &mut *p.cast::<Document>();
        if doc.error {
            return;
        }
        doc.error = true;
        doc.code = code;
        doc.location = at;
        doc.message.set(ERRORS[code as usize]);
    }
}

pub(super) unsafe fn document_child_error(mut p: Link) {
    unsafe {
        while !p.is_null() {
            if (*p).kind == DOC {
                error(p, 15, Position::ABSENT);
                return;
            }
            p = (*p).parent;
        }
    }
}

unsafe fn read(p: Link, input: &[u8], encoding: u32) -> Option<usize> {
    unsafe {
        let doc = p.cast::<Document>();
        (*doc).error = false;
        (*doc).code = 0;
        (*doc).location = Position::default();
        (*doc).message.set(&[]);
        let mut parent = p;
        let result = parse::parse(
            input,
            (*doc).tab,
            encoding,
            !(*p).first.is_null(),
            |at, e| match e {
                Event::Element(name) => {
                    let child = create(ELEMENT, name, at);
                    append(parent, child);
                    parent = child;
                }
                Event::Close => parent = (*parent).parent,
                Event::Attribute(key, value) => add_attribute(parent, key, &value, at, p),
                Event::Text(text, cdata) => {
                    let t = create(TEXT, &text, at);
                    (*t.cast::<Text>()).cdata = cdata;
                    append(parent, t);
                }
                Event::Other(raw) => append(parent, create(OTHER, raw, at)),
                Event::Comment(raw) => append(parent, create(COMMENT, raw, at)),
                Event::Declaration(values) => {
                    let t = create(DECL, &[], at);
                    for (i, v) in values.iter().enumerate() {
                        (*t.cast::<Declaration>()).fields[i].set(v);
                    }
                    append(parent, t);
                }
            },
        );
        (*p).base.at = result.position;
        (*doc).bom |= result.bom;
        if let Some((code, at)) = result.error {
            error(p, code, at);
        }
        result.end
    }
}

pub(super) unsafe extern "C" fn parse_document(
    p: Link,
    start: Ptr,
    _previous: Ptr,
    encoding: u32,
) -> Ptr {
    unsafe { read(p, cstr(start), encoding).map_or(null_mut(), |n| start.add(n)) }
}

#[unsafe(export_name = "_ZN13TiXmlDocument8LoadFileE13TiXmlEncoding")]
unsafe extern "C" fn load(p: Link, encoding: u32) -> bool {
    unsafe { load_named(p, (*p).value.c_str(), encoding) }
}
#[unsafe(export_name = "_ZN13TiXmlDocument8LoadFileEPKc13TiXmlEncoding")]
unsafe extern "C" fn load_named(p: Link, name: Ptr, encoding: u32) -> bool {
    unsafe {
        let path = cstr(name).to_vec();
        (*p).value.set(&path);
        let Ok(mut bytes) = fs::read(OsStr::from_bytes(&path)) else {
            error(p, 2, Position::ABSENT);
            return false;
        };
        clear(p);
        (*p).base.at = Position::ABSENT;
        if bytes.is_empty() {
            error(p, 12, Position::ABSENT);
            return false;
        }
        parse::normalize(&mut bytes);
        read(p, &bytes, encoding);
        !(*p.cast::<Document>()).error
    }
}

fn escaped(out: &mut Vec<u8>, mut bytes: &[u8]) {
    const DIGITS: &[u8] = b"0123456789ABCDEF";
    while let Some((&b, rest)) = bytes.split_first() {
        match b {
            b'&' if rest.starts_with(b"#x") => {
                let n = bytes
                    .iter()
                    .position(|&c| c == b';')
                    .map_or(bytes.len().saturating_sub(1), |i| i + 1);
                out.extend_from_slice(&bytes[..n]);
                bytes = &bytes[n..];
                continue;
            }
            b'&' => out.extend_from_slice(b"&amp;"),
            b'<' => out.extend_from_slice(b"&lt;"),
            b'>' => out.extend_from_slice(b"&gt;"),
            b'"' => out.extend_from_slice(b"&quot;"),
            b'\'' => out.extend_from_slice(b"&apos;"),
            0..=31 => out.extend_from_slice(&[
                b'&',
                b'#',
                b'x',
                DIGITS[(b >> 4) as usize],
                DIGITS[(b & 15) as usize],
                b';',
            ]),
            _ => out.push(b),
        }
        bytes = rest;
    }
}

fn indent(out: &mut Vec<u8>, depth: usize) {
    out.extend(std::iter::repeat_n(b' ', depth * 4));
}

unsafe fn attr_bytes(a: *mut Attribute, output: &mut Vec<u8>) {
    unsafe {
        let value = (*a).value.bytes();
        let quote = if value.contains(&b'"') { b'\'' } else { b'"' };
        escaped(output, (*a).name.bytes());
        output.extend_from_slice(&[b'=', quote]);
        escaped(output, value);
        output.push(quote);
    }
}

unsafe fn write_node(root: Link, out: &mut Vec<u8>, initial: usize) {
    enum Part {
        Start(Link, usize),
        End(Link, usize, bool),
        Newline,
    }
    let mut todo = vec![Part::Start(root, initial)];
    while let Some(part) = todo.pop() {
        unsafe {
            let (p, depth) = match part {
                Part::Start(p, depth) => (p, depth),
                Part::End(p, depth, inline) => {
                    if !inline {
                        out.push(b'\n');
                        indent(out, depth);
                    }
                    out.extend_from_slice(b"</");
                    out.extend_from_slice(cvalue(p));
                    out.push(b'>');
                    continue;
                }
                Part::Newline => {
                    out.push(b'\n');
                    continue;
                }
            };
            let n = &*p;
            match n.kind {
                DOC => {
                    let mut child = n.last;
                    while !child.is_null() {
                        todo.push(Part::Newline);
                        todo.push(Part::Start(child, depth));
                        child = (*child).prev;
                    }
                }
                ELEMENT => {
                    indent(out, depth);
                    out.push(b'<');
                    out.extend_from_slice(cvalue(p));
                    fields(p, |a| {
                        out.push(b' ');
                        attr_bytes(a, out);
                    });
                    if n.first.is_null() {
                        out.extend_from_slice(b" />");
                        continue;
                    }
                    out.push(b'>');
                    let inline = n.first == n.last && (*n.first).kind == TEXT;
                    todo.push(Part::End(p, depth, inline));
                    let mut child = n.last;
                    while !child.is_null() {
                        todo.push(Part::Start(child, depth + 1));
                        if (*child).kind != TEXT {
                            todo.push(Part::Newline);
                        }
                        child = (*child).prev;
                    }
                }
                COMMENT => {
                    indent(out, depth);
                    out.extend_from_slice(b"<!--");
                    out.extend_from_slice(cvalue(p));
                    out.extend_from_slice(b"-->");
                }
                OTHER => {
                    indent(out, depth);
                    out.push(b'<');
                    out.extend_from_slice(cvalue(p));
                    out.push(b'>');
                }
                TEXT if (*p.cast::<Text>()).cdata => {
                    out.push(b'\n');
                    indent(out, depth);
                    out.extend_from_slice(b"<![CDATA[");
                    out.extend_from_slice(cvalue(p));
                    out.extend_from_slice(b"]]>\n");
                }
                TEXT => escaped(out, n.value.bytes()),
                DECL => {
                    out.extend_from_slice(b"<?xml ");
                    for (name, value) in [b"version".as_slice(), b"encoding", b"standalone"]
                        .iter()
                        .zip(&(*p.cast::<Declaration>()).fields)
                    {
                        if value.bytes().is_empty() {
                            continue;
                        }
                        out.extend_from_slice(name);
                        out.extend_from_slice(b"=\"");
                        out.extend_from_slice(cstr(value.c_str()));
                        out.extend_from_slice(b"\" ");
                    }
                    out.extend_from_slice(b"?>");
                }
                _ => unreachable!(),
            }
        }
    }
}

#[unsafe(export_name = "_ZNK13TiXmlDocument8SaveFileEPKc")]
pub(super) unsafe extern "C" fn save(p: Link, path: Ptr) -> bool {
    unsafe {
        let mut out = Vec::new();
        if (*p.cast::<Document>()).bom {
            out.extend_from_slice(b"\xef\xbb\xbf");
        }
        write_node(p, &mut out, 0);
        fs::write(OsStr::from_bytes(cstr(path)), out).is_ok()
    }
}
unsafe extern "C" {
    fn fwrite(bytes: Ptr, size: u64, count: u64, file: Ptr) -> u64;
}
pub(super) unsafe extern "C" fn print(node: Link, file: Ptr, depth: i32) {
    unsafe {
        let mut out = vec![];
        write_node(node, &mut out, depth.max(0) as usize);
        fwrite(out.as_mut_ptr(), 1, out.len() as u64, file);
    }
}
pub(super) unsafe extern "C" fn print_attribute(a: *mut Attribute, file: Ptr, _depth: i32) {
    unsafe {
        let mut out = vec![];
        attr_bytes(a, &mut out);
        fwrite(out.as_mut_ptr(), 1, out.len() as u64, file);
    }
}
