// SPDX-License-Identifier: Apache-2.0
//! Read the small, fixed C data contract of the optional NRD 4.18 SDK.
//! Descriptor tables consist of integer enums and POD records. Settings
//! additionally have scalar and array initializers. Reject new syntax
//! instead of guessing its ABI. The SDK is never compiled or executed.
use std::{collections::BTreeSet, fmt::Write, fs, path::Path};

fn identifier(s: &str) -> &str {
    assert!(
        s.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
            && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'),
        "unexpected SDK identifier {s}"
    );
    s
}

fn primitive<'a>(name: &'a str, enums: &BTreeSet<String>) -> String {
    match name {
        "uint8_t" => "u8",
        "uint16_t" => "u16",
        "uint32_t" => "u32",
        "uint64_t" => "u64",
        "char" => "std::ffi::c_char",
        "void" => "std::ffi::c_void",
        "float" => "f32",
        t if enums.contains(t) => return format!("{t}::Type"),
        t => identifier(t),
    }
    .to_owned()
}
fn scalar(s: &str) -> String {
    let s = s.trim();
    if let Some(n) = s.strip_suffix('f').and_then(|v| v.parse::<f32>().ok()) {
        assert!(n.is_finite());
        return format!("{n:?}f32");
    }
    if let Ok(i) = s.parse::<u32>() {
        return i.to_string();
    }
    if let Some((ty, value)) = s.split_once("::") {
        return format!("{}::{}", identifier(ty), identifier(value));
    }
    identifier(s).to_owned()
}
fn initializer(expr: &str, n: Option<usize>) -> String {
    let expr = expr.trim();
    if expr.is_empty() || expr == "{}" {
        return if n.is_some() {
            "[Default::default(); _]"
        } else {
            "Default::default()"
        }
        .to_owned();
    }
    if let Some(n) = n {
        let list = expr
            .strip_prefix('{')
            .and_then(|v| v.strip_suffix('}'))
            .expect("array initializer");
        let entries: Vec<_> = list
            .split(',')
            .filter(|s| !s.trim().is_empty())
            .map(scalar)
            .collect();
        assert_eq!(entries.len(), n);
        format!("[{}]", entries.join(","))
    } else {
        scalar(expr)
    }
}

fn record(out: &mut String, name: &str, items: &str, enums: &BTreeSet<String>) {
    let mut defaults = String::new();
    writeln!(out, "#[repr(C)] #[derive(Clone,Copy)] pub struct {name} {{").unwrap();
    for item in items
        .split_terminator(';')
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let (decl, expression) = item.split_once('=').unwrap_or((item, ""));
        let (field, ty, init) = if let Some((_, f)) = decl.split_once("(NRD_CALL *") {
            // The allocator is always supplied by NRD. Nullable function
            // pointers have pointer layout on the supported platforms.
            assert_eq!(name, "AllocationCallbacks");
            (
                identifier(f.split_once(')').unwrap().0),
                "*const std::ffi::c_void".to_owned(),
                "std::ptr::null()".to_owned(),
            )
        } else {
            let (ty, f) = decl.trim().rsplit_once(' ').expect("SDK field");
            let (f, n) = if let Some((f, n)) = f.split_once('[') {
                let n = n.strip_suffix(']').unwrap().parse::<usize>().unwrap();
                assert!((1..=4096).contains(&n));
                (f, Some(n))
            } else {
                (f, None)
            };
            let f = if f == "type" { "type_" } else { identifier(f) };
            let ty = if let Some(p) = ty.strip_suffix('*') {
                let (mutability, base) = p
                    .strip_prefix("const ")
                    .map_or(("mut", p), |p| ("const", p));
                format!("*{mutability} {}", primitive(base, enums))
            } else {
                primitive(ty, enums)
            };
            let ty = n.map_or(ty.clone(), |n| format!("[{ty};{n}]"));
            (f, ty, initializer(expression, n))
        };
        writeln!(out, "pub {field}: {ty},").unwrap();
        writeln!(defaults, "{field}: {init},").unwrap();
    }
    writeln!(
        out,
        "}} impl Default for {name} {{fn default()->Self{{ Self{{ {defaults} }} }} }}"
    )
    .unwrap();
}
fn clean(input: &str) -> String {
    let mut result = String::new();
    let mut tail = input;
    while let Some((text, comment)) = tail.split_once('/') {
        result.push_str(text);
        tail = if let Some(line) = comment.strip_prefix('/') {
            line.split_once('\n').map_or("", |(_, rest)| rest)
        } else if let Some(block) = comment.strip_prefix('*') {
            block.split_once("*/").expect("block comment").1
        } else {
            panic!("unexpected token in SDK")
        };
        result.push(' ');
    }
    result.push_str(tail);
    result.split_whitespace().collect::<Vec<_>>().join(" ")
}
fn declarations(out: &mut String, input: &str, enums: &mut BTreeSet<String>) {
    let source = clean(input);
    let mut rest = source
        .split_once("namespace nrd {")
        .expect("nrd namespace")
        .1
        .trim_end_matches('}')
        .trim();
    while !rest.is_empty() {
        if let Some(s) = rest.strip_prefix("enum class ") {
            let (desc, s) = s.split_once('{').unwrap();
            let (name, repr) = desc.trim().split_once(" : ").unwrap();
            let name = identifier(name);
            assert!(enums.insert(name.into()));
            let (items, s) = s.split_once("};").unwrap();
            writeln!(
                out,
                "pub mod {name} {{pub type Type = {};",
                primitive(repr, enums)
            )
            .unwrap();
            for (index, id) in items
                .split_terminator(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .enumerate()
            {
                writeln!(out, "pub const {}:Type={index};", identifier(id)).unwrap();
            }
            out.push_str("}\n");
            rest = s;
        } else if let Some(s) = rest.strip_prefix("struct Instance;") {
            out.push_str("#[repr(C)] pub struct Instance { _opaque:[u8;0] }\n");
            rest = s;
        } else if let Some(s) = rest.strip_prefix("struct ") {
            let (name, s) = s.split_once('{').unwrap();
            // Array initializers also end in '};'. Only close the record
            // once the initializer braces have balanced.
            let mut depth = 0;
            let end = s
                .find(|c| match c {
                    '{' => {
                        depth += 1;
                        false
                    }
                    '}' if depth == 0 => true,
                    '}' => {
                        depth -= 1;
                        false
                    }
                    _ => false,
                })
                .unwrap();
            record(out, identifier(name.trim()), &s[..end], enums);
            rest = s[end..].strip_prefix("};").unwrap();
        } else if let Some(s) = rest.strip_prefix("typedef uint32_t Identifier;") {
            out.push_str("pub type Identifier = u32;\n");
            rest = s;
        } else if let Some(s) = rest.strip_prefix("inline uint32_t GetMaxAccumulatedFrameNum(") {
            // A convenience function, outside the descriptor layout.
            rest = s.split_once('}').unwrap().1;
        } else if let Some(s) = rest.strip_prefix("const ") {
            let (item, s) = s.split_once(';').unwrap();
            let (ty, assignment) = item.split_once(' ').unwrap();
            let (name, expr) = assignment.split_once(" = ").unwrap();
            writeln!(
                out,
                "pub const {}:{}={};",
                identifier(name),
                primitive(ty, enums),
                scalar(expr)
            )
            .unwrap();
            rest = s;
        } else {
            panic!(
                "unexpected NRD declaration {}",
                rest.chars().take(50).collect::<String>()
            );
        }
        rest = rest.trim();
    }
}
pub fn generate(inc: &Path, out: &Path) {
    let mut types =
        String::from("#[allow(non_snake_case,dead_code,non_camel_case_types)] pub mod root {\n");
    let mut enums = BTreeSet::new();
    for (file, prefix) in [
        ("NRD", "NRD"),
        ("NRDDescs", "NRD_DESCS"),
        ("NRDSettings", "NRD_SETTINGS"),
    ] {
        let path = inc.join(format!("{file}.h"));
        println!("cargo:rerun-if-changed={}", path.display());
        let header =
            fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        for (suffix, expected) in [("MAJOR", 4), ("MINOR", 18)] {
            let marker = format!("#define {prefix}_VERSION_{suffix} ");
            let value = header
                .lines()
                .find_map(|s| s.trim().strip_prefix(&marker))
                .and_then(|s| s.trim().parse::<u32>().ok());
            assert_eq!(
                value,
                Some(expected),
                "The Vulkan backend expects NRD 4.18. Set NRD_SDK='' to build with the built-in denoiser only."
            );
            if file == "NRD" {
                writeln!(types, "pub const NRD_VERSION_{suffix}:u32={expected};").unwrap();
            }
        }
        if file == "NRD" {
            types.push_str("pub mod nrd {\n");
        } else {
            declarations(&mut types, &header, &mut enums);
        }
    }
    types.push_str("}}\n");
    fs::write(out.join("nrd.rs"), types).unwrap();
}
