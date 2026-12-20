//! AngelScript string value operations. Byte indices are intentional.
//! Object-last callbacks receive the object after the explicit arguments.
//! Nontrivial returns construct the SDK value in the caller's hidden slot.
use super::numbers::{self, Number};
use super::*;

unsafe extern "C" fn copy(other: Ptr, out: Ptr) {
    unsafe {
        text::copy(out, other);
    }
}
unsafe extern "C" fn append(other: Ptr, out: Ptr) -> Ptr {
    unsafe { text::append(out, other) }
}
unsafe extern "C" fn add(out: Ptr, a: Ptr, b: Ptr) -> Ptr {
    unsafe {
        text::edit::copy_pair(out, a, b);
    }
    out
}
unsafe extern "C" fn compare(a: Ptr, b: Ptr) -> i32 {
    unsafe { text::bytes(a).cmp(text::bytes(b)) as i32 }
}
unsafe extern "C" fn length(s: Ptr) -> u32 {
    unsafe { text::bytes(s).len() as u32 }
}
unsafe extern "C" fn empty(s: Ptr) -> bool {
    unsafe { text::bytes(s).is_empty() }
}
unsafe extern "C" fn resize(size: u32, s: Ptr) {
    unsafe {
        text::edit::resize(s, size.into());
    }
}
unsafe extern "C" fn at(index: u32, s: Ptr) -> Ptr {
    unsafe {
        if index >= length(s) {
            exception(c"Out of range");
            return NULL;
        }
        s.cast::<Ptr>().read().add(index as usize)
    }
}
fn count(n: i32) -> u64 {
    if n < 0 { u64::MAX } else { n as u64 }
}
unsafe extern "C" fn substring(out: Ptr, start: u32, n: i32, s: Ptr) -> Ptr {
    unsafe {
        text::substring(out, s, start.into(), count(n));
    }
    out
}
unsafe extern "C" fn insert(pos: u32, other: Ptr, s: Ptr) {
    unsafe {
        if pos > length(s) {
            exception(c"Out of range");
            return;
        }
        text::edit::insert(s, pos.into(), other);
    }
}
unsafe extern "C" fn erase(pos: u32, n: i32, s: Ptr) {
    unsafe {
        if pos > length(s) {
            exception(c"Out of range");
            return;
        }
        text::edit::erase(s, pos.into(), count(n));
    }
}

fn locate(h: &[u8], sub: &[u8], at: usize, reverse: bool) -> Option<usize> {
    if sub.is_empty() {
        return if reverse {
            Some(at.min(h.len()))
        } else {
            (at <= h.len()).then_some(at)
        };
    }
    if reverse {
        let end = at.saturating_add(sub.len()).min(h.len());
        h[..end].windows(sub.len()).rposition(|s| s == sub)
    } else {
        h.get(at..)?
            .windows(sub.len())
            .position(|s| s == sub)
            .map(|n| at + n)
    }
}
unsafe extern "C" fn find(sub: Ptr, start: u32, s: Ptr) -> i32 {
    unsafe {
        locate(text::bytes(s), text::bytes(sub), start as usize, false).map_or(-1, |i| i as i32)
    }
}
unsafe extern "C" fn last(sub: Ptr, start: i32, s: Ptr) -> i32 {
    unsafe {
        locate(
            text::bytes(s),
            text::bytes(sub),
            count(start) as usize,
            true,
        )
        .map_or(-1, |i| i as i32)
    }
}
unsafe extern "C" fn one_of<const BACK: bool, const NEGATE: bool>(
    sub: Ptr,
    start: u32,
    s: Ptr,
) -> i32 {
    let (h, set) = unsafe { (text::bytes(s), text::bytes(sub)) };
    let at = start as usize;
    let matches = |c: &u8| set.contains(c) != NEGATE;
    let result = if BACK {
        h[..h.len().min(at + 1)].iter().rposition(matches)
    } else {
        h.get(at..)
            .and_then(|r| r.iter().position(matches))
            .map(|i| at + i)
    };
    result.map_or(-1, |i| i as i32)
}

#[cfg_attr(
    lich_addon_fixture,
    unsafe(export_name = "_Z17RegisterStdStringP15asIScriptEngine")
)]
pub(crate) unsafe extern "C" fn register(engine: Ptr) {
    unsafe {
        install(engine, generic_mode());
    }
}
unsafe extern "C" fn native(engine: Ptr) {
    unsafe {
        install(engine, false);
    }
}
#[cfg_attr(
    lich_addon_fixture,
    unsafe(export_name = "_Z25RegisterStdString_GenericP15asIScriptEngine")
)]
unsafe extern "C" fn generic(engine: Ptr) {
    unsafe {
        install(engine, true);
    }
}

pub(crate) unsafe fn install(engine: Ptr, generic: bool) {
    let registry = Registry { engine, generic };
    macro_rules! bind {
        ($call:ident,$decl:expr,$entry:expr,|$g:ident|$body:expr) => {{
            unsafe extern "C" fn adapter(p: Ptr) {
                let $g = Generic(p);
                unsafe {
                    $body;
                }
            }
            registry.bind(Call::$call, $decl, $entry as Ptr, adapter);
        }};
    }
    unsafe {
        let name = c_text(c"string");
        engine_register_object_type(engine, name, 32, 0x1f02);
        engine_register_string_factory(engine, name, factory::address());
        bind!(Construct, c"void f()", text::empty, |g| text::empty(
            g.object()
        ));
        bind!(Construct, c"void f(const string &in)", copy, |g| copy(
            g.arg(0),
            g.object()
        ));
        bind!(Destruct, c"void f()", text::destroy, |g| text::destroy(
            g.object()
        ));
        bind!(
            Bound,
            c"string &opAssign(const string &in)",
            text::assign,
            |g| generic_set_return_address(g.0, text::assign(g.object(), g.arg(0)))
        );
        bind!(
            Method,
            c"string &opAddAssign(const string &in)",
            append,
            |g| generic_set_return_address(g.0, append(g.arg(0), g.object()))
        );
        bind!(
            MethodFirst,
            c"bool opEquals(const string &in) const",
            text::equal,
            |g| g.value(text::equal(g.object(), g.arg(0)))
        );
        bind!(
            MethodFirst,
            c"int opCmp(const string &in) const",
            compare,
            |g| g.value(compare(g.object(), g.arg(0)))
        );
        bind!(
            MethodFirst,
            c"string opAdd(const string &in) const",
            add,
            |g| add(g.out(), g.object(), g.arg(0))
        );
        bind!(Method, c"uint length() const", length, |g| g
            .value(length(g.object())));
        bind!(Method, c"void resize(uint)", resize, |g| resize(
            g.n(0),
            g.object()
        ));
        bind!(Method, c"uint get_length() const", length, |g| g
            .value(length(g.object())));
        bind!(Method, c"void set_length(uint)", resize, |g| resize(
            g.n(0),
            g.object()
        ));
        bind!(Method, c"bool isEmpty() const", empty, |g| g
            .value(empty(g.object())));
        bind!(Method, c"uint8 &opIndex(uint)", at, |g| {
            generic_set_return_address(g.0, at(g.n(0), g.object()))
        });
        bind!(Method, c"const uint8 &opIndex(uint) const", at, |g| {
            generic_set_return_address(g.0, at(g.n(0), g.object()))
        });

        macro_rules! number {
            ($t:ty, $assign:expr,$append:expr,$suffix:expr,$prefix:expr) => {
                bind!(Method, $assign, numbers::assign::<$t>, |g| {
                    generic_set_return_address(g.0, numbers::assign(<$t>::get(g.0), g.object()))
                });
                bind!(Method, $append, numbers::append::<$t>, |g| {
                    generic_set_return_address(g.0, numbers::append(<$t>::get(g.0), g.object()))
                });
                bind!(MethodFirst, $suffix, numbers::suffix::<$t>, |g| {
                    numbers::suffix(g.out(), g.object(), <$t>::get(g.0))
                });
                bind!(Method, $prefix, numbers::prefix::<$t>, |g| numbers::prefix(
                    g.out(),
                    <$t>::get(g.0),
                    g.object()
                ));
            };
        }
        number!(
            f64,
            c"string &opAssign(double)",
            c"string &opAddAssign(double)",
            c"string opAdd(double) const",
            c"string opAdd_r(double) const"
        );
        number!(
            f32,
            c"string &opAssign(float)",
            c"string &opAddAssign(float)",
            c"string opAdd(float) const",
            c"string opAdd_r(float) const"
        );
        number!(
            i64,
            c"string &opAssign(int64)",
            c"string &opAddAssign(int64)",
            c"string opAdd(int64) const",
            c"string opAdd_r(int64) const"
        );
        number!(
            u64,
            c"string &opAssign(uint64)",
            c"string &opAddAssign(uint64)",
            c"string opAdd(uint64) const",
            c"string opAdd_r(uint64) const"
        );
        number!(
            u32,
            c"string &opAssign(bool)",
            c"string &opAddAssign(bool)",
            c"string opAdd(bool) const",
            c"string opAdd_r(bool) const"
        );

        bind!(
            Method,
            c"string substr(uint start = 0, int count = -1) const",
            substring,
            |g| substring(g.out(), g.n(0), g.n(1) as i32, g.object())
        );
        bind!(
            Method,
            c"int findFirst(const string &in, uint start = 0) const",
            find,
            |g| g.value(find(g.arg(0), g.n(1), g.object()))
        );
        bind!(
            Method,
            c"int findFirstOf(const string &in, uint start = 0) const",
            one_of::<false, false>,
            |g| g.value(one_of::<false, false>(g.arg(0), g.n(1), g.object()))
        );
        bind!(
            Method,
            c"int findFirstNotOf(const string &in, uint start = 0) const",
            one_of::<false, true>,
            |g| g.value(one_of::<false, true>(g.arg(0), g.n(1), g.object()))
        );
        bind!(
            Method,
            c"int findLast(const string &in, int start = -1) const",
            last,
            |g| g.value(last(g.arg(0), g.n(1) as i32, g.object()))
        );
        bind!(
            Method,
            c"int findLastOf(const string &in, int start = -1) const",
            one_of::<true, false>,
            |g| g.value(one_of::<true, false>(g.arg(0), g.n(1), g.object()))
        );
        bind!(
            Method,
            // 2.32 dispatches findLastNotOf to find_last_of too. This
            // surprising result is part of the script API.
            c"int findLastNotOf(const string &in, int start = -1) const",
            one_of::<true, false>,
            |g| g.value(one_of::<true, false>(g.arg(0), g.n(1), g.object()))
        );
        bind!(
            Method,
            c"void insert(uint pos, const string &in other)",
            insert,
            |g| insert(g.n(0), g.arg(1), g.object())
        );
        bind!(
            Method,
            c"void erase(uint pos, int count = -1)",
            erase,
            |g| erase(g.n(0), g.n(1) as i32, g.object())
        );

        bind!(
            Global,
            c"string formatInt(int64 val, const string &in options = \"\", uint width = 0)",
            numbers::format::<true>,
            |g| numbers::format::<true>(g.out(), generic_get_arg_q_word(g.0, 0), g.arg(1), g.n(2))
        );
        bind!(
            Global,
            c"string formatUInt(uint64 val, const string &in options = \"\", uint width = 0)",
            numbers::format::<false>,
            |g| numbers::format::<false>(g.out(), generic_get_arg_q_word(g.0, 0), g.arg(1), g.n(2))
        );
        bind!(Global,c"string formatFloat(double val, const string &in options = \"\", uint width = 0, uint precision = 0)",numbers::format_float,|g|numbers::format_float(g.out(),generic_get_arg_double(g.0,0),g.arg(1),g.n(2),g.n(3)));
        bind!(
            Global,
            c"int64 parseInt(const string &in, uint base = 10, uint &out byteCount = 0)",
            numbers::parse::<true>,
            |g| generic_set_return_q_word(g.0, numbers::parse::<true>(g.arg(0), g.n(1), g.arg(2)))
        );
        bind!(
            Global,
            c"uint64 parseUInt(const string &in, uint base = 10, uint &out byteCount = 0)",
            numbers::parse::<false>,
            |g| generic_set_return_q_word(g.0, numbers::parse::<false>(g.arg(0), g.n(1), g.arg(2)))
        );
        bind!(
            Global,
            c"double parseFloat(const string &in, uint &out byteCount = 0)",
            numbers::parse_float,
            |g| generic_set_return_double(g.0, numbers::parse_float(g.arg(0), g.arg(1)))
        );
    }
}
