//! Split and join. Only the last field in the original split operation
//! uses the zero-terminated overload. Preserve that distinction for old
//! scripts. An empty delimiter never advances in the old code, so treat
//! it as one unsplit field.
use super::super::scriptarray::scriptarray as array;
use super::*;

fn fields<'a>(input: &'a [u8], separator: &'a [u8]) -> impl Iterator<Item = &'a [u8]> {
    let mut remaining = Some(input);
    std::iter::from_fn(move || {
        let rest = remaining.take()?;
        if !separator.is_empty()
            && let Some(i) = rest.windows(separator.len()).position(|w| w == separator)
        {
            remaining = Some(&rest[i + separator.len()..]);
            return Some(&rest[..i]);
        }
        Some(&rest[..rest.iter().position(|b| *b == 0).unwrap_or(rest.len())])
    })
}

unsafe extern "C" fn split(delimiter: Ptr, string: Ptr) -> Ptr {
    unsafe {
        let ctx = asGetActiveContext();
        let engine = context_get_engine(ctx);
        let ty = engine_get_type_info_by_decl(engine, c_text(c"array<string>"));
        let input = text::bytes(string);
        let sep = text::bytes(delimiter);
        let Ok(count) = u32::try_from(fields(input, sep).count()) else {
            context_set_exception(ctx, c_text(c"Too large array size"));
            return NULL;
        };
        let out = array::create(ty, count);
        if !out.is_null() && array::len(out) == count {
            for (index, field) in fields(input, sep).enumerate() {
                let dst = array::at(out, index as u32);
                if dst.is_null() {
                    break;
                }
                text::assign_n(dst, field.as_ptr().cast_mut(), field.len() as u64);
            }
        }
        out.cast()
    }
}
unsafe extern "C" fn split_generic(g: Ptr) {
    let g = Generic(g);
    unsafe { g.value(split(g.arg(0), g.object())) }
}
// The native ABI returns a nontrivial string through a hidden first
// argument. Construct directly there to preserve the inline data pointer.
unsafe extern "C" fn join(out: Ptr, input: Ptr, delimiter: Ptr) -> Ptr {
    unsafe {
        text::empty(out);
        for i in 0..array::len(input.cast()) {
            if i != 0 {
                text::append(out, delimiter);
            }
            text::append(out, array::at(input.cast(), i));
        }
        out
    }
}
unsafe extern "C" fn join_generic(g: Ptr) {
    let g = Generic(g);
    unsafe {
        join(g.out(), g.arg(0), g.arg(1));
    }
}

pub(crate) unsafe extern "C" fn register(engine: Ptr) {
    unsafe {
        install(engine, generic_mode());
    }
}
pub(crate) unsafe fn install(engine: Ptr, generic: bool) {
    unsafe {
        let registry = Registry { engine, generic };
        registry.bind(
            Call::Method,
            c"array<string>@ split(const string &in) const",
            split as Ptr,
            split_generic,
        );
        registry.bind(
            Call::Global,
            c"string join(const array<string> &in, const string &in)",
            join as Ptr,
            join_generic,
        );
    }
}
#[cfg(test)]
mod tests {
    use super::fields;
    #[test]
    fn fields_keep_boundaries_and_counted_bytes() {
        let values = fields(b"::y\0z::::end\0hidden", b"::").collect::<Vec<_>>();
        assert_eq!(values, [b"".as_slice(), b"y\0z", b"", b"end"]);
        assert_eq!(fields(b"ab", b"").collect::<Vec<_>>(), [b"ab"]);
        assert_eq!(fields(b"::", b"::").collect::<Vec<_>>(), [b"", b""]);
    }
}
