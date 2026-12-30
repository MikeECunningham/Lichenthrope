//! Config files describe registrations for offline tooling. Contents are
//! AngelScript tokens, not necessarily UTF-8 or one statement per line.
use super::*;
use lichenthrope_storage::OsStrExt;

#[path = "config_in.rs"]
pub(crate) mod input;

use lichenthrope_language::host::as_get_library_version as asGetLibraryVersion;
use lichenthrope_language::host::as_get_library_options as asGetLibraryOptions;

unsafe extern "C" fn file(engine: Ptr, path: Ptr) -> i32 {
    unsafe {
        let path = std::ffi::OsStr::from_bytes(bytes(path));
        if std::fs::write(path, encode(engine)).is_ok() {
            0
        } else {
            -1
        }
    }
}

struct Writer {
    engine: Ptr,
    data: Vec<u8>,
    namespace: Vec<u8>,
    mask: u32,
}

impl Writer {
    fn put(&mut self, chunk: &[u8]) {
        self.data.extend_from_slice(chunk);
    }
    fn quoted(&mut self, value: &[u8]) {
        self.data.push(b'"');
        for &b in value {
            if b == b'"' {
                self.data.push(b'\\');
            }
            self.data.push(b);
        }
        self.data.push(b'"');
    }
    fn access(&mut self, mask: u32) {
        if self.mask != mask {
            self.mask = mask;
            let _ = writeln!(self.data, "access {mask:x}");
        }
    }
    unsafe fn space(&mut self, name: Ptr) {
        unsafe {
            let value = bytes(name);
            if self.namespace != value {
                self.put(b"namespace ");
                self.quoted(value);
                self.put(b"\n");
                self.namespace = value.to_vec();
                engine_set_default_namespace(self.engine, name);
            }
        }
    }
    unsafe fn decl(&mut self, id: i32) {
        unsafe {
            self.put(bytes(engine_get_type_declaration(self.engine, id, false)));
        }
    }
    unsafe fn signature(&mut self, function: Ptr, qualified: bool) {
        unsafe {
            self.quoted(bytes(function_get_declaration(
                function, qualified, false, false,
            )));
        }
        self.put(b"\n");
    }
    unsafe fn members(&mut self, ty: Ptr) {
        unsafe {
            self.space(type_info_get_namespace(ty));
            let name = bytes(engine_get_type_declaration(
                self.engine,
                type_info_get_type_id(ty),
                false,
            ))
            .to_vec();
            let interface = type_info_get_flags(ty) & (1 << 21) != 0;
            if !interface {
                for i in 0..type_info_get_factory_count(ty) {
                    let f = type_info_get_factory_by_index(ty, i);
                    self.access(function_get_access_mask(f));
                    self.put(b"objbeh ");
                    self.quoted(&name);
                    self.put(b" 3 ");
                    self.signature(f, false);
                }
                for i in 0..type_info_get_behaviour_count(ty) {
                    let mut kind = 0u32;
                    let f = type_info_get_behaviour_by_index(ty, i, addr(&mut kind));
                    self.put(b"objbeh ");
                    self.quoted(&name);
                    let _ = write!(self.data, " {kind} ");
                    let declaration = bytes(function_get_declaration(f, false, false, false));
                    if matches!(kind, 0 | 2) {
                        let mut decl = b"void ".to_vec();
                        decl.extend_from_slice(if kind == 2 {
                            declaration.strip_prefix(b"~").unwrap_or(declaration)
                        } else {
                            declaration
                        });
                        self.quoted(&decl);
                    } else {
                        self.quoted(declaration);
                    }
                    self.put(b"\n");
                }
            }
            for i in 0..type_info_get_method_count(ty) {
                let f = type_info_get_method_by_index(ty, i, true);
                self.access(function_get_access_mask(f));
                if interface {
                    self.put(b"intfmthd ");
                    self.put(&name);
                } else {
                    self.put(b"objmthd ");
                    self.quoted(&name);
                }
                self.put(b" ");
                self.signature(f, false);
            }
            if !interface {
                for i in 0..type_info_get_property_count(ty) {
                    let (mut mask, mut offset, mut indirect) = (0u32, 0i32, false);
                    type_info_get_property(
                        ty,
                        i,
                        NULL,
                        NULL,
                        NULL,
                        NULL,
                        NULL,
                        NULL,
                        addr(&mut mask),
                        addr(&mut offset),
                        addr(&mut indirect),
                    );
                    self.access(mask);
                    self.put(b"objprop ");
                    self.quoted(&name);
                    self.put(b" ");
                    self.quoted(bytes(type_info_get_property_declaration(ty, i, false)));
                    let _ = writeln!(self.data, " {offset} {}", u8::from(indirect));
                }
            }
        }
    }
}

pub(crate) unsafe fn encode(engine: Ptr) -> Vec<u8> {
    unsafe {
        let mut w = Writer {
            engine,
            data: Vec::new(),
            namespace: Vec::new(),
            mask: 0,
        };
        engine_set_default_namespace(engine, c_text(c""));
        w.put(b"// AngelScript ");
        w.put(bytes(asGetLibraryVersion()));
        w.put(b"\n// Lib options ");
        w.put(bytes(asGetLibraryOptions()));
        w.put(b"\n// Engine properties\n");
        for n in 0..28 {
            let _ = writeln!(w.data, "ep {n} {}", engine_get_engine_property(engine, n));
        }
        let expand = engine_get_engine_property(engine, 15);
        engine_set_engine_property(engine, 15, 1);
        w.put(b"\n// Enums\n");
        for i in 0..engine_get_enum_count(engine) {
            let ty = engine_get_enum_by_index(engine, i);
            w.access(type_info_get_access_mask(ty));
            w.space(type_info_get_namespace(ty));
            let name = bytes(type_info_get_name(ty));
            w.put(b"enum ");
            w.put(name);
            w.put(b"\n");
            for j in 0..type_info_get_enum_value_count(ty) {
                let mut number = 0i32;
                let value = bytes(type_info_get_enum_value_by_index(ty, j, addr(&mut number)));
                w.put(b"enumval ");
                w.put(name);
                w.put(b" ");
                w.put(value);
                let _ = writeln!(w.data, " {number}");
            }
        }

        w.put(b"\n// Types\n");
        // Register template members before uses. Preserve registration order
        // within each group so allocation addresses never affect the file.
        let mut templates = Vec::new();
        let mut other = Vec::new();
        for i in 0..engine_get_object_type_count(engine) {
            let ty = engine_get_object_type_by_index(engine, i);
            w.access(type_info_get_access_mask(ty));
            w.space(type_info_get_namespace(ty));
            let flags = type_info_get_flags(ty);
            if flags & (1 << 21) != 0 {
                w.put(b"intf ");
                w.put(bytes(type_info_get_name(ty)));
                w.put(b"\n");
            } else {
                w.put(b"objtype \"");
                w.decl(type_info_get_type_id(ty));
                let _ = writeln!(w.data, "\" {}", flags & 0x1fffff);
                if flags & 64 != 0 {
                    let sub = type_info_get_sub_type(ty, 0);
                    if !sub.is_null() && type_info_get_flags(sub) & (1 << 27) != 0 {
                        templates.push(ty);
                        continue;
                    }
                }
            }
            other.push(ty);
        }
        for i in 0..engine_get_typedef_count(engine) {
            let t = engine_get_typedef_by_index(engine, i);
            w.space(type_info_get_namespace(t));
            w.access(type_info_get_access_mask(t));
            w.put(b"typedef ");
            w.put(bytes(type_info_get_name(t)));
            w.put(b" \"");
            w.decl(type_info_get_typedef_type_id(t));
            w.put(b"\"\n");
        }
        for i in 0..engine_get_funcdef_count(engine) {
            let t = engine_get_funcdef_by_index(engine, i);
            let ns = type_info_get_namespace(t);
            if !ns.is_null() {
                w.space(ns);
            }
            w.access(type_info_get_access_mask(t));
            w.put(b"funcdef \"");
            w.put(bytes(function_get_declaration_default(
                type_info_get_funcdef_signature(t),
            )));
            w.put(b"\"\n");
        }

        w.put(b"\n// Template type members\n");
        for ty in templates {
            w.members(ty);
        }
        w.put(b"\n// Type members\n");
        for ty in other {
            w.members(ty);
        }
        w.put(b"\n// Functions\n");
        for i in 0..engine_get_global_function_count(engine) {
            let f = engine_get_global_function_by_index(engine, i);
            w.space(function_get_namespace(f));
            w.access(function_get_access_mask(f));
            w.put(b"func ");
            w.signature(f, true);
        }
        w.put(b"\n// Properties\n");
        for i in 0..engine_get_global_property_count(engine) {
            let (mut name, mut ns, mut id, mut constant, mut mask) =
                (NULL, NULL, 0i32, false, 0u32);
            engine_get_global_property_by_index(
                engine,
                i,
                addr(&mut name),
                addr(&mut ns),
                addr(&mut id),
                addr(&mut constant),
                NULL,
                NULL,
                addr(&mut mask),
            );
            w.access(mask);
            w.space(ns);
            w.put(b"prop \"");
            if constant {
                w.put(b"const ");
            }
            w.decl(id);
            w.put(b" ");
            w.put(bytes(name));
            w.put(b"\"\n");
        }

        w.put(b"\n// String factory\n");
        w.space(c_text(c""));
        let mut flags = 0u32;
        let id = engine_get_string_factory_return_type_id(engine, addr(&mut flags));
        if id > 0 {
            w.put(b"strfactory \"");
            if flags & 4 != 0 {
                w.put(b"const ");
            }
            w.decl(id);
            if flags & 3 != 0 {
                w.put(b"&");
            }
            w.put(b"\"\n");
        }
        w.put(b"\n// Default array type\n");
        let id = engine_get_default_array_type_id(engine);
        if id > 0 {
            w.put(b"defarray \"");
            w.decl(id);
            w.put(b"\"\n");
        }
        engine_set_engine_property(engine, 15, expand);
        w.data
    }
}
