// SPDX-License-Identifier: Apache-2.0
// Only the independent Overdone comparison needs these C++ names.
// Exercise the same byte operations and in-place return values as the client.
use host_files as file_ops;
use std::ffi::CStr;

fn c_text(input: &'static CStr) -> Ptr {
    input.as_ptr().cast_mut().cast()
}
mod error {
    pub unsafe fn report_fatal(_: crate::Ptr, _: crate::Ptr) -> ! {
        panic!("unexpected file failure in foundation check")
    }
}

macro_rules! export {
    ($symbol:literal, $name:ident($($param:ident: $ty:ty),*) -> $result:ty, $call:expr) => {
        #[unsafe(export_name = $symbol)]
        unsafe extern "C" fn $name($($param: $ty),*) -> $result { unsafe { $call } }
    };
}

export!(
    "_ZN4PathC1Ev",
    init_path(out: Ptr) -> (),
    asset_path::new(out)
);
export!(
    "_ZN4PathC2Ev",
    init_base(out: Ptr) -> (),
    asset_path::new(out)
);
export!(
    "_ZNK4Path11GetFullPathEv",
    full(p: Ptr) -> Ptr,
    asset_path::full(p)
);
export!(
    "_ZNK4Path15GetOriginalPathEv",
    requested(p: Ptr) -> Ptr,
    asset_path::original(p)
);
export!(
    "_ZNK4Path7isValidEv",
    valid(p: Ptr) -> bool,
    asset_path::valid(p)
);
export!("_ZNK4Path12GetModsourceEv", source(p: Ptr) -> i32, {
    let mut module = 0i32;
    asset_path::source((&raw mut module).cast(), p);
    module
});
export!(
    "_ZNK4Path13GetAbsPathStrB5cxx11Ev",
    abs_text(out: Ptr, p: Ptr) -> Ptr,
    {
        asset_path::absolute_string(out, p);
        out
    }
);
export!(
    "_ZNK4Path14GetFullPathStrB5cxx11Ev",
    full_text(out: Ptr, p: Ptr) -> Ptr,
    {
        asset_path::full_string(out, p);
        out
    }
);
export!(
    "_ZNK4Path18GetOriginalPathStrB5cxx11Ev",
    requested_text(out: Ptr, p: Ptr) -> Ptr,
    {
        asset_path::requested_string(out, p);
        out
    }
);

#[unsafe(export_name = "_ZNK4PatheqERKS_")]
extern "C" fn equal(a: &AssetPath, b: &AssetPath) -> bool {
    a == b
}
#[unsafe(export_name = "_ZNK4PathltERKS_")]
extern "C" fn less(a: &AssetPath, b: &AssetPath) -> bool {
    // The reference operator implicitly converts strcmp's return to bool.
    a.resolved() != b.resolved()
}
export!(
    "_ZlsRSoRK4Path",
    show(out: Ptr, p: Ptr) -> Ptr,
    asset_io::display(out, p)
);
export!(
    "_Z20GetDateModifiedInt64PKc",
    date(p: Ptr) -> i64,
    asset_io::modified(p)
);
export!(
    "_Z20GetDateModifiedInt64RK4Path",
    date_path(p: Ptr) -> i64,
    asset_io::path_modified(p)
);
export!(
    "_Z11FloatStringB5cxx11fi",
    float_text(out: Ptr, v: f32, n: i32) -> Ptr,
    asset_io::float_text(out, v, n)
);
export!(
    "_Z12textFileReadRKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEPS4_",
    read(p: Ptr, out: Ptr) -> (),
    asset_io::read(p, out)
);

#[unsafe(export_name = "_Z17IsPathCaseCorrectRKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEPS4_")]
unsafe extern "C" fn correct(input: *const EngineText, out: *mut EngineText) -> bool {
    let bytes = unsafe { (*input).bytes() };
    let path = file_ops::correct(bytes);
    let matches = bytes.len() != path.len() || bytes == path || std::ptr::eq(input, out);
    unsafe { (*out).set(&path) };
    matches
}

#[unsafe(export_name = "_Z13textFileWritePcS_")]
unsafe extern "C" fn write_file(p: Ptr, data: Ptr) -> i32 {
    if p.is_null() || data.is_null() {
        return 0;
    }
    let name = unsafe { CStr::from_ptr(p.cast()) }.to_bytes();
    let bytes = unsafe { CStr::from_ptr(data.cast()) }.to_bytes();
    i32::from(file_ops::write(name, bytes).is_ok())
}
#[unsafe(export_name = "_Z21GetDateModifiedStringPKcPci")]
unsafe extern "C" fn date_text(p: Ptr, out: Ptr, len: i32) -> bool {
    if p.is_null() || len < 0 || (len > 0 && out.is_null()) {
        return false;
    }
    let path = unsafe { CStr::from_ptr(p.cast()) }.to_bytes();
    let Ok(t) = file_ops::modified(path) else {
        return false;
    };
    if len > 0 {
        let text = t.to_string();
        let n = text.len().min(len as usize);
        unsafe {
            out.write_bytes(0, len as usize);
            out.copy_from_nonoverlapping(text.as_ptr(), n);
        }
    }
    true
}

// Direct comparison of the old C++ calls against the application's record
// parser. Only this fixture maps the standalone one-record entry points.
export!(
    "_Z7memreadPvmmRKSt6vectorIcSaIcEERi",
    read_at(dst: Ptr, size: u64, count: u64, v: Ptr, cursor: Ptr) -> (),
    view::buffers::read_at(dst, size, count, v, cursor)
);
export!(
    "_Z7memreadPvmmRKSt6vectorIcSaIcEE",
    read_first(dst: Ptr, size: u64, count: u64, v: Ptr) -> (),
    view::buffers::read_first(dst, size, count, v)
);
export!(
    "_Z8memwritePKvmmRSt6vectorIcSaIcEE",
    store(src: Ptr, size: u64, count: u64, v: Ptr) -> (),
    view::buffers::store(src, size, count, v)
);
export!(
    "_Z28MemReadNavMeshConnectionDataR21NavMeshConnectionDataRKSt6vectorIcSaIcEERi",
    read_nav(dst: Ptr, v: Ptr, cursor: Ptr) -> (),
    view::buffers::read_at(dst, 4, 3, v, cursor)
);
export!(
    "_Z29MemWriteNavMeshConnectionDataRK21NavMeshConnectionDataRSt6vectorIcSaIcEE",
    write_nav(src: Ptr, v: Ptr) -> (),
    view::buffers::store(src, 4, 3, v)
);

#[repr(C)]
struct FixtureItem {
    id: i32,
    kind: i32,
    name: EngineText,
    mirrored: i32,
}
export!(
    "_Z26MemWriteItemConnectionDataRK18ItemConnectionDataRSt6vectorIcSaIcEE",
    write_item(src: *const FixtureItem, v: Ptr) -> (),
    {
        let item = &*src;
        let mut bytes = Vec::new();
        connection_records::Attachment {
            id: item.id,
            kind: item.kind,
            mirrored: item.mirrored,
            name: item.name.bytes(),
        }
        .write(&mut bytes);
        view::buffers::store(bytes.as_mut_ptr(), 1, bytes.len() as u64, v)
    }
);
export!(
    "_Z25MemReadItemConnectionDataR18ItemConnectionDataRKSt6vectorIcSaIcEERi",
    read_item(dst: *mut FixtureItem, v: Ptr, cursor: &mut i32) -> (),
    {
        let n = view::vector::Ops::plain(1).len(v);
        let bytes = std::slice::from_raw_parts(v.cast::<Ptr>().read(), n);
        let (item, rest) =
            connection_records::Attachment::read(&bytes[*cursor as usize..]).unwrap();
        (*dst).id = item.id;
        (*dst).kind = item.kind;
        (*dst).mirrored = item.mirrored;
        (*dst).name.set(item.name);
        *cursor = (n - rest.len()) as i32;
    }
);

// Native callers reference the global defined in the game crate.
#[unsafe(export_name = "CoreGameModID")]
static CORE_GAME_MOD_ID: i32 = -2;


// Use the same owner-thread check as the live window, for the duration of
// the C++ reference process. No window or platform session is required.
#[path = "../../game/src/internal/error/dialogs.rs"]
mod dialogs;
static DIALOGS: std::sync::LazyLock<dialogs::Dialogs> = std::sync::LazyLock::new(Default::default);
static WINDOW: std::sync::OnceLock<dialogs::Session<'static>> = std::sync::OnceLock::new();

#[unsafe(export_name = "_Z20RegisterMainThreadIDv")]
extern "C" fn register() {
    WINDOW.get_or_init(|| DIALOGS.start());
}
#[unsafe(export_name = "_Z12IsMainThreadv")]
extern "C" fn owner() -> bool {
    DIALOGS.on_owner()
}
#[unsafe(export_name = "_Z16AssertMainThreadv")]
extern "C" fn assert_owner() -> bool {
    assert!(owner());
    true
}
