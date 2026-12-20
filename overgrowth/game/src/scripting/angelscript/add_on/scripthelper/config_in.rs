//! Import non-executable type declarations for compilation and inspection.
//! No registered dummy function or dummy property may be called or read.
use super::*;
use crate::scripting::angelscript::callable;
use std::ffi::CString;

struct Parser<'a> {
    engine: Ptr,
    source: &'a [u8],
    file: Ptr,
    line: i32,
    factory: Ptr,
}

type Error = &'static CStr;
const NO_FACTORY: Error = c"Cannot register string factory without the actual implementation";
const INVALID: Error = c"Malformed configuration entry";
type Result<T> = std::result::Result<T, Error>;
fn token(s: &CStr) -> Ptr {
    s.as_ptr().cast_mut().cast()
}

impl<'a> Parser<'a> {
    fn next(&mut self) -> Result<&'a [u8]> {
        while !self.source.is_empty() {
            let mut n = 0u32;
            let kind = unsafe {
                engine_parse_token(
                    self.engine,
                    self.source.as_ptr().cast_mut(),
                    self.source.len() as u64,
                    addr(&mut n),
                )
            };
            if n == 0 || n as usize > self.source.len() {
                return Err(INVALID);
            }
            let (part, tail) = self.source.split_at(n as usize);
            self.source = tail;
            self.line += part.iter().filter(|&&c| c == b'\n').count() as i32;
            if !matches!(kind, 4 | 5) {
                return Ok(part);
            }
        }
        Ok(&[])
    }
    fn word(&mut self) -> Result<CString> {
        let value = self.next()?;
        if value.is_empty() {
            return Err(INVALID);
        }
        CString::new(value).map_err(|_| INVALID)
    }
    fn quoted(&mut self) -> Result<CString> {
        let s = self.next()?;
        if s.len() < 2 || s.first() != Some(&b'"') || s.last() != Some(&b'"') {
            return Err(INVALID);
        }
        let mut src = &s[1..s.len() - 1];
        let mut value = Vec::with_capacity(src.len());
        while let Some(&b) = src.first() {
            if src.starts_with(b"\\\"") {
                value.push(b'"');
                src = &src[2..];
            } else {
                value.push(b);
                src = &src[1..];
            }
        }
        CString::new(value).map_err(|_| INVALID)
    }
    fn number(&mut self, radix: u32) -> Result<u64> {
        let mut value = self.next()?;
        let negative = value == b"-";
        if negative {
            value = self.next()?;
        }
        let s = std::str::from_utf8(value).map_err(|_| INVALID)?;
        let n = u64::from_str_radix(s, radix).map_err(|_| INVALID)?;
        Ok(if negative { n.wrapping_neg() } else { n })
    }
    fn message(&self, level: u32, message: Error) {
        unsafe {
            engine_write_message(self.engine, self.file, self.line, 0, level, c_text(message));
        }
    }
    unsafe fn parse(&mut self) -> Result<()> {
        unsafe {
            let engine = self.engine;
            engine_set_engine_property(engine, 9, 0); // Never initialize globals during an offline build.
            let mut descriptor = [0u64; 5];
            let dummy = addr(&mut descriptor);
            callable::generic(dummy, NULL);
            loop {
                let (result, error) = match self.next()? {
                    b"" => return Ok(()),
                    b"ep" => {
                        let key = self.number(10)? as u32;
                        let value = self.number(10)?;
                        if !matches!(key, 3 | 4 | 9 | 15 | 16) && key < 28 {
                            engine_set_engine_property(engine, key, value);
                        }
                        continue;
                    }
                    b"namespace" => (
                        engine_set_default_namespace(engine, token(&self.quoted()?)),
                        c"Failed to set namespace",
                    ),
                    b"access" => {
                        engine_set_default_access_mask(engine, self.number(16)? as u32);
                        continue;
                    }
                    b"objtype" => {
                        let name = self.quoted()?;
                        let flags = self.number(10)? as u32;
                        (
                            engine_register_object_type(
                                engine,
                                token(&name),
                                i32::from(flags & 2 != 0),
                                flags,
                            ),
                            c"Failed to register object type",
                        )
                    }
                    b"objbeh" => {
                        let name = self.quoted()?;
                        let kind = self.number(10)? as u32;
                        let mut declaration = self.quoted()?.into_bytes();
                        if let Some(dollar) = declaration.iter_mut().find(|b| **b == b'$') {
                            *dollar = b' ';
                        }
                        let declaration = CString::new(declaration).map_err(|_| INVALID)?;
                        if kind == 8 {
                            self.message(1,c"Cannot register template callback without the actual implementation");
                            continue;
                        }
                        (
                            engine_register_object_behaviour_default(
                                engine,
                                token(&name),
                                kind,
                                token(&declaration),
                                dummy,
                                6,
                            ),
                            c"Failed to register behaviour",
                        )
                    }
                    b"objmthd" => (
                        engine_register_object_method_default(
                            engine,
                            token(&self.quoted()?),
                            token(&self.quoted()?),
                            dummy,
                            6,
                        ),
                        c"Failed to register object method",
                    ),
                    b"objprop" => {
                        let name = self.quoted()?;
                        let declaration = self.quoted()?;
                        let offset = self.number(10)?;
                        let indirect = self.number(10)?;
                        let ty = engine_get_type_info_by_id(
                            engine,
                            engine_get_type_id_by_decl(engine, token(&name)),
                        );
                        if ty.is_null() {
                            return Err(c"Type doesn't exist for property registration");
                        }
                        let pos = type_info_get_property_count(ty) as i32;
                        (
                            engine_register_object_property(
                                engine,
                                token(&name),
                                token(&declaration),
                                pos,
                                if offset == 0 { 0 } else { pos },
                                indirect != 0,
                            ),
                            c"Failed to register object property",
                        )
                    }
                    b"intf" => (
                        engine_register_interface(engine, token(&self.word()?)),
                        c"Failed to register interface",
                    ),
                    b"intfmthd" => (
                        engine_register_interface_method(
                            engine,
                            token(&self.word()?),
                            token(&self.quoted()?),
                        ),
                        c"Failed to register interface method",
                    ),
                    b"func" => (
                        engine_register_global_function_default(
                            engine,
                            token(&self.quoted()?),
                            dummy,
                            6,
                        ),
                        c"Failed to register global function",
                    ),
                    b"prop" => (
                        engine_register_global_property(
                            engine,
                            token(&self.quoted()?),
                            (engine_get_global_property_count(engine) + 1) as usize as Ptr,
                        ),
                        c"Failed to register global property",
                    ),
                    b"strfactory" => {
                        let s = self.quoted()?;
                        if self.factory.is_null() {
                            return Err(NO_FACTORY);
                        }
                        (
                            engine_register_string_factory(engine, token(&s), self.factory),
                            c"Failed to register string factory",
                        )
                    }
                    b"defarray" => (
                        engine_register_default_array_type(engine, token(&self.quoted()?)),
                        c"Failed to register the default array type",
                    ),
                    b"enum" => (
                        engine_register_enum(engine, token(&self.word()?)),
                        c"Failed to register enum type",
                    ),
                    b"enumval" => (
                        engine_register_enum_value(
                            engine,
                            token(&self.word()?),
                            token(&self.word()?),
                            self.number(10)? as i32,
                        ),
                        c"Failed to register enum value",
                    ),
                    b"typedef" => (
                        engine_register_typedef(
                            engine,
                            token(&self.word()?),
                            token(&self.quoted()?),
                        ),
                        c"Failed to register typedef",
                    ),
                    b"funcdef" => (
                        engine_register_funcdef(engine, token(&self.quoted()?)),
                        c"Failed to register funcdef",
                    ),
                    _ => continue,
                };
                if result < 0 {
                    return Err(error);
                }
            }
        }
    }
}

/// Load the host declarations from bytes owned by the caller. The
/// supplied engine and optional factory remain live throughout parsing.
pub(crate) unsafe fn load(engine: Ptr, mut input: Vec<u8>, file: Ptr, factory: Ptr) -> i32 {
    unsafe {
        // The SDK tokenizer can inspect the character just past the token.
        input.push(0);
        let mut parser = Parser {
            engine,
            source: &input[..input.len() - 1],
            file,
            line: 1,
            factory,
        };
        match parser.parse() {
            Ok(()) => 0,
            Err(message) => {
                parser.message(u32::from(message == NO_FACTORY), message);
                -1
            }
        }
    }
}
