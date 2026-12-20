//! Compact checkpoint/save encoding and 3-space styled game files.
//! Build decimal strings without the process locale or changes to fenv.
use super::*;
use crate::Ptr;
use std::io::Write;

pub(super) fn decimal(value: f64) -> Vec<u8> {
    if value.is_nan() {
        return b"null".to_vec();
    }
    if value.is_infinite() {
        return if value.is_sign_negative() {
            b"-1e+9999".to_vec()
        } else {
            b"1e+9999".to_vec()
        };
    }
    if value == 0.0 {
        return if value.is_sign_negative() {
            b"-0".to_vec()
        } else {
            b"0".to_vec()
        };
    }
    // C %.17g selects exponent notation using the *rounded* exponent.
    let s = format!("{:.16e}", value.abs());
    let (significand, exponent) = s.split_once('e').unwrap();
    let power = exponent.parse::<i32>().unwrap();
    let mut digits = significand
        .as_bytes()
        .iter()
        .copied()
        .filter(|c| *c != b'.')
        .collect::<Vec<_>>();
    while digits.last() == Some(&b'0') {
        digits.pop();
    }
    let mut out = Vec::with_capacity(25);
    if value.is_sign_negative() {
        out.push(b'-');
    }
    if !(-4..17).contains(&power) {
        out.push(digits[0]);
        if digits.len() > 1 {
            out.push(b'.');
            out.extend_from_slice(&digits[1..]);
        }
        let _ = write!(out, "e{power:+03}");
    } else if power < 0 {
        out.extend_from_slice(b"0.");
        out.extend(std::iter::repeat_n(b'0', (-power - 1) as usize));
        out.extend(digits);
    } else {
        let before = power as usize + 1;
        if digits.len() > before {
            digits.insert(before, b'.');
        } else {
            digits.resize(before, b'0');
        }
        out.extend(digits);
    }
    out
}

fn quote(out: &mut Vec<u8>, s: &[u8]) {
    out.push(b'"');
    for &c in s {
        match c {
            b'"' | b'\\' => out.extend([b'\\', c]),
            b'\n' => out.extend_from_slice(b"\\n"),
            b'\r' => out.extend_from_slice(b"\\r"),
            b'\t' => out.extend_from_slice(b"\\t"),
            8 => out.extend_from_slice(b"\\b"),
            12 => out.extend_from_slice(b"\\f"),
            0..=31 => {
                let _ = write!(out, "\\u{c:04X}");
            }
            _ => out.push(c),
        }
    }
    out.push(b'"');
}

fn scalar(out: &mut Vec<u8>, d: &Data) {
    match d {
        Null => out.extend_from_slice(b"null"),
        Text(None) => {}
        Text(Some(_)) => quote(out, d.text()),
        Bool(b) => out.extend_from_slice(if *b { b"true" } else { b"false" }),
        Int(i) => {
            let _ = write!(out, "{i}");
        }
        UInt(u) => {
            let _ = write!(out, "{u}");
        }
        Real(x) => out.extend(decimal(*x)),
        Array(_) => out.extend_from_slice(b"[]"),
        Object(_) => out.extend_from_slice(b"{}"),
    }
}

fn compact(out: &mut Vec<u8>, v: &Value) {
    match &v.data {
        Array(_) => {
            out.push(b'[');
            for i in 0..v.size() {
                if i > 0 {
                    out.push(b',');
                }
                compact(out, v.at(i).unwrap_or(&MISSING));
            }
            out.push(b']');
        }
        Object(o) => {
            out.push(b'{');
            for (i, (key, entry)) in o.iter().enumerate() {
                if i > 0 {
                    out.push(b',');
                }
                quote(out, key);
                out.push(b':');
                compact(out, &entry.value);
            }
            out.push(b'}');
        }
        _ => scalar(out, &v.data),
    }
}

struct Styled {
    out: Vec<u8>,
    spaces: usize,
}
impl Styled {
    fn indent(&mut self) {
        match self.out.last() {
            Some(b' ') => return,
            None | Some(b'\n') => {}
            _ => self.out.push(b'\n'),
        }
        self.out.extend(std::iter::repeat_n(b' ', self.spaces));
    }
    fn before(&mut self, v: &Value) {
        let comment = v.comment(0);
        if !comment.is_empty() {
            self.out.push(b'\n');
            self.indent();
            for (i, &b) in comment.iter().enumerate() {
                self.out.push(b);
                if b == b'\n' && comment.get(i + 1) == Some(&b'/') {
                    self.indent();
                }
            }
            self.out.push(b'\n');
        }
    }
    fn after(&mut self, v: &Value) {
        if !v.comment(1).is_empty() {
            self.out.push(b' ');
            self.out.extend_from_slice(v.comment(1));
        }
        if !v.comment(2).is_empty() {
            self.out.push(b'\n');
            self.out.extend_from_slice(v.comment(2));
            self.out.push(b'\n');
        }
    }
    fn single_line(&mut self, v: &Value) -> bool {
        let n = v.size();
        if n >= 25 {
            return false;
        }
        let start = self.out.len();
        self.out.extend_from_slice(b"[ ");
        for i in 0..n {
            let child = v.at(i).unwrap_or(&MISSING);
            if child.size() > 0 || child.notes.is_some() {
                self.out.truncate(start);
                return false;
            }
            if i > 0 {
                self.out.extend_from_slice(b", ");
            }
            scalar(&mut self.out, &child.data);
        }
        self.out.extend_from_slice(b" ]");
        if self.out.len() - start >= 74 {
            self.out.truncate(start);
            false
        } else {
            true
        }
    }
    fn child(&mut self, v: &Value, key: Option<&[u8]>, comma: bool) {
        self.before(v);
        self.indent();
        if let Some(key) = key {
            // StyledWriter uses the zero-terminated overload for keys.
            quote(
                &mut self.out,
                key.split(|&c| c == 0).next().unwrap_or_default(),
            );
            self.out.extend_from_slice(b" : ");
        }
        self.value(v);
        if comma {
            self.out.push(b',');
        }
        self.after(v);
    }
    fn value(&mut self, v: &Value) {
        let n = v.size();
        if n == 0 {
            scalar(&mut self.out, &v.data);
            return;
        }
        let array = matches!(v.data, Array(_));
        if array && self.single_line(v) {
            return;
        }
        self.indent();
        self.out.push(if array { b'[' } else { b'{' });
        self.spaces += 3;
        if let Object(o) = &v.data {
            for (i, (key, entry)) in o.iter().enumerate() {
                self.child(&entry.value, Some(key), i + 1 < o.len());
            }
        } else {
            for i in 0..n {
                self.child(v.at(i).unwrap_or(&MISSING), None, i + 1 < n);
            }
        }
        self.spaces -= 3;
        self.indent();
        self.out.push(if array { b']' } else { b'}' });
    }
}

pub(crate) fn encode(v: &Value, pretty: bool) -> Vec<u8> {
    let mut out = if pretty {
        let mut w = Styled {
            out: Vec::new(),
            spaces: 0,
        };
        w.before(v);
        w.value(v);
        w.after(v);
        w.out
    } else {
        let mut out = Vec::new();
        compact(&mut out, v);
        out
    };
    out.push(b'\n');
    out
}

pub(crate) unsafe extern "C" fn write<const PRETTY: bool>(out: Ptr, root: Ptr) {
    unsafe {
        api::string(out, &encode(&*root.cast::<Value>(), PRETTY));
    }
}

pub(crate) unsafe extern "C" fn pretty(out: Ptr, root: Ptr) {
    unsafe { write::<true>(out, root) }
}
pub(crate) unsafe extern "C" fn fast(out: Ptr, root: Ptr) {
    unsafe { write::<false>(out, root) }
}
