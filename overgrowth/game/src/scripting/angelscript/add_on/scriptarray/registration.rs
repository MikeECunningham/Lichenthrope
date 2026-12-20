//! Native and generic AngelScript registrations, in declaration order.
//! The generated function ids are part of compiled script references.
use super::*;
use crate::scripting::angelscript::callable;

unsafe extern "C" fn validate(ty: Ptr, no_gc: *mut bool) -> bool {
    unsafe {
        let id = type_info_get_sub_type_id(ty, 0);
        if id == 0 {
            return false;
        }
        if id & OBJECT == 0 {
            no_gc.write(true);
            return true;
        }
        let engine = type_info_get_engine(ty);
        let sub = engine_get_type_info_by_id(engine, id);
        if sub.is_null() {
            return false;
        }
        let flags = type_info_get_flags(sub);
        if id & HANDLE == 0 {
            let issue = if flags & VALUE != 0 && flags & POD == 0 {
                let found = (0..type_info_get_behaviour_count(sub)).any(|i| {
                    let mut which = 0u32;
                    let f = type_info_get_behaviour_by_index(sub, i, (&raw mut which).cast());
                    which == 0 && function_get_param_count(f) == 0
                });
                (!found).then_some(c"The subtype has no default constructor")
            } else if flags & REF != 0 {
                let found = engine_get_engine_property(engine, 20) == 0
                    && (0..type_info_get_factory_count(sub)).any(|i| {
                        function_get_param_count(type_info_get_factory_by_index(sub, i)) == 0
                    });
                (!found).then_some(c"The subtype has no default factory")
            } else {
                None
            };
            if let Some(reason) = issue {
                engine_write_message(engine, c_text(c"array"), 0, 0, 0, c_text(reason));
                return false;
            }
        }
        // A handle to a non-final script class might refer to a derived
        // class with cycles even when the declared class has none.
        if flags & GC == 0 && (id & HANDLE == 0 || flags & SCRIPT == 0 || flags & FINAL != 0) {
            no_gc.write(true);
        }
        true
    }
}

struct Generic(Ptr);
impl Generic {
    unsafe fn array(&self) -> This {
        unsafe { generic_get_object(self.0).cast() }
    }
    unsafe fn object(&self) -> This {
        unsafe { generic_get_arg_object(self.0, 0).cast() }
    }
    unsafe fn indirect(&self, i: u32) -> Ptr {
        unsafe {
            generic_get_address_of_arg(self.0, i)
                .cast::<Ptr>()
                .read_unaligned()
        }
    }
    unsafe fn address(&self, i: u32) -> Ptr {
        unsafe { generic_get_arg_address(self.0, i) }
    }
    unsafe fn number(&self, i: u32) -> u32 {
        unsafe { generic_get_arg_d_word(self.0, i) }
    }
    unsafe fn write<T: Copy>(&self, v: T) {
        unsafe {
            generic_get_address_of_return_location(self.0)
                .cast::<T>()
                .write_unaligned(v)
        }
    }
    unsafe fn index(&self, i: i32) {
        unsafe {
            generic_set_return_d_word(self.0, i as u32);
        }
    }
}

const FACTORY: u32 = 3;
const LIST: u32 = 4;
const ADDREF: u32 = 5;
const RELEASE: u32 = 6;
const TEMPLATE: u32 = 8;
const REFCOUNT: u32 = 9;
const MARK: u32 = 10;
const MARKED: u32 = 11;
const TRACE: u32 = 12;
const CLEAR: u32 = 13;
const METHOD: u32 = u32::MAX;

struct Bind {
    engine: Ptr,
    generic: bool,
}
impl Bind {
    unsafe fn add(
        &self,
        behaviour: u32,
        decl: &'static CStr,
        native: Ptr,
        generic: unsafe extern "C" fn(Ptr),
    ) {
        use callable::HostCall;
        let call = if self.generic {
            HostCall::Generic(generic as *const ())
        } else if matches!(behaviour, FACTORY | LIST | TEMPLATE) {
            HostCall::Cdecl(native.cast())
        } else {
            HostCall::Method(native.cast())
        };
        let hook = (behaviour != METHOD).then_some(behaviour);
        let result = unsafe { call.register_direct(self.engine, c"array<T>", decl, hook) };
        debug_assert!(result >= 0, "could not register {decl:?}");
    }
}
#[cfg_attr(
    lich_addon_fixture,
    unsafe(export_name = "_Z19RegisterScriptArrayP15asIScriptEngineb")
)]
pub(crate) unsafe extern "C" fn register(engine: Ptr, default: bool) {
    unsafe {
        let opts = CStr::from_ptr(asGetLibraryOptions().cast());
        let generic = opts
            .to_bytes()
            .windows(b"AS_MAX_PORTABILITY".len())
            .any(|w| w == b"AS_MAX_PORTABILITY");
        install(engine, default, generic);
    }
}
pub(crate) unsafe fn install(engine: Ptr, default: bool, generic: bool) {
    let bind = Bind { engine, generic };
    macro_rules! bind {
        ($kind:ident,$decl:expr,$func:ident,|$g:ident|$body:expr) => {{
            unsafe extern "C" fn adapter(p: Ptr) {
                let $g = Generic(p);
                unsafe {
                    $body;
                }
            }
            bind.add($kind, $decl, $func as Ptr, adapter);
        }};
    }
    unsafe {
        engine_set_type_info_cleanup(engine, cleanup as Ptr, CACHE_KEY);
        engine_register_object_type(engine, c_text(c"array<class T>"), 0, REF | GC | 64);
        bind!(TEMPLATE, c"bool f(int&in, bool&out)", validate, |g| g
            .write(validate(g.indirect(0), g.indirect(1).cast())));
        bind!(FACTORY, c"array<T>@ f(int&in)", empty, |g| g
            .write(empty(g.indirect(0))));
        bind!(FACTORY, c"array<T>@ f(int&in, uint length)", create, |g| g
            .write(create(g.indirect(0), g.number(1))));
        bind!(
            FACTORY,
            c"array<T>@ f(int&in, uint length, const T &in value)",
            repeated,
            |g| g.write(repeated(g.indirect(0), g.number(1), g.address(2)))
        );
        let list_decl = if generic {
            c"array<T>@ f(int&in, int&in) {repeat T}"
        } else {
            c"array<T>@ f(int&in type, int&in list) {repeat T}"
        };
        bind!(LIST, list_decl, list, |g| g
            .write(list(g.indirect(0), g.address(1))));
        bind!(ADDREF, c"void f()", retain, |g| retain(g.array()));
        bind!(RELEASE, c"void f()", release, |g| release(g.array()));
        bind!(METHOD, c"T &opIndex(uint index)", at, |g| {
            generic_set_return_address(g.0, at(g.array(), g.number(0)))
        });
        bind!(
            METHOD,
            c"const T &opIndex(uint index) const",
            const_at,
            |g| generic_set_return_address(g.0, const_at(g.array(), g.number(0)))
        );
        bind!(
            METHOD,
            c"array<T> &opAssign(const array<T>&in)",
            assign,
            |g| generic_set_return_object(g.0, assign(g.array(), g.object()).cast())
        );
        bind!(
            METHOD,
            c"void insertAt(uint index, const T&in value)",
            insert,
            |g| insert(g.array(), g.number(0), g.address(1))
        );
        bind!(
            METHOD,
            c"void insertAt(uint index, const array<T>& arr)",
            insert_array,
            |g| insert_array(g.array(), g.number(0), g.address(1).cast())
        );
        bind!(
            METHOD,
            c"void insertLast(const T&in value)",
            push,
            |g| push(g.array(), g.address(0))
        );
        bind!(METHOD, c"void removeAt(uint index)", remove, |g| remove(
            g.array(),
            g.number(0)
        ));
        bind!(METHOD, c"void removeLast()", pop, |g| pop(g.array()));
        bind!(
            METHOD,
            c"void removeRange(uint start, uint count)",
            remove_range,
            |g| remove_range(g.array(), g.number(0), g.number(1))
        );
        bind!(METHOD, c"uint length() const", len, |g| {
            generic_set_return_d_word(g.0, len(g.array()))
        });
        bind!(METHOD, c"void reserve(uint length)", reserve, |g| reserve(
            g.array(),
            g.number(0)
        ));
        bind!(METHOD, c"void resize(uint length)", resize, |g| resize(
            g.array(),
            g.number(0)
        ));
        bind!(METHOD, c"void sortAsc()", ascending, |g| ascending(
            g.array()
        ));
        bind!(
            METHOD,
            c"void sortAsc(uint startAt, uint count)",
            asc_range,
            |g| asc_range(g.array(), g.number(0), g.number(1))
        );
        bind!(METHOD, c"void sortDesc()", descending, |g| descending(
            g.array()
        ));
        bind!(
            METHOD,
            c"void sortDesc(uint startAt, uint count)",
            desc_range,
            |g| desc_range(g.array(), g.number(0), g.number(1))
        );
        bind!(METHOD, c"void reverse()", reverse, |g| reverse(g.array()));
        bind!(
            METHOD,
            c"int find(const T&in if_handle_then_const value) const",
            find,
            |g| g.index(find(g.array(), g.address(0)))
        );
        bind!(
            METHOD,
            c"int find(uint startAt, const T&in if_handle_then_const value) const",
            find_from,
            |g| g.index(find_from(g.array(), g.number(0), g.address(1)))
        );
        bind!(
            METHOD,
            c"int findByRef(const T&in if_handle_then_const value) const",
            find_ref,
            |g| g.index(find_ref(g.array(), g.address(0)))
        );
        bind!(
            METHOD,
            c"int findByRef(uint startAt, const T&in if_handle_then_const value) const",
            find_ref_from,
            |g| g.index(find_ref_from(g.array(), g.number(0), g.address(1)))
        );
        bind!(
            METHOD,
            c"bool opEquals(const array<T>&in) const",
            equal,
            |g| generic_set_return_byte(g.0, equal(g.array(), g.object()) as u8)
        );
        bind!(METHOD, c"bool isEmpty() const", is_empty, |g| g
            .write(is_empty(g.array())));
        engine_register_funcdef(
            engine,
            c_text(c"bool array<T>::less(const T&in a, const T&in b)"),
        );
        bind!(
            METHOD,
            c"void sort(const less &in, uint startAt = 0, uint count = uint(-1))",
            custom,
            |g| custom(g.array(), g.address(0), g.number(1), g.number(2))
        );
        bind!(METHOD, c"uint get_length() const", len, |g| {
            generic_set_return_d_word(g.0, len(g.array()))
        });
        bind!(METHOD, c"void set_length(uint)", resize, |g| resize(
            g.array(),
            g.number(0)
        ));
        bind!(REFCOUNT, c"int f()", references, |g| g
            .write(references(g.array())));
        bind!(MARK, c"void f()", mark, |g| mark(g.array()));
        bind!(MARKED, c"bool f()", marked, |g| g.write(marked(g.array())));
        bind!(TRACE, c"void f(int&in)", trace, |g| trace(
            g.array(),
            g.indirect(0)
        ));
        bind!(CLEAR, c"void f(int&in)", clear, |g| clear(
            g.array(),
            g.indirect(0)
        ));
        if default {
            engine_register_default_array_type(engine, c_text(c"array<T>"));
        }
    }
}
