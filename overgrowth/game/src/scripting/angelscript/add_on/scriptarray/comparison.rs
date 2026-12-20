//! The VM can call back into the current script. Preserve its context,
//! including abort propagation and the order of user comparator calls.
use super::*;
use std::{cmp::Ordering as Order, ffi::CString};

pub(super) const CACHE_KEY: u64 = 1000;
const MISSING: i32 = -6;
const MULTIPLE: i32 = -14;
#[repr(C)]
struct Cache {
    compare: Ptr,
    equals: Ptr,
    compare_status: i32,
    equals_status: i32,
}
const _: () = assert!(size_of::<Cache>() == 24);

unsafe fn cache(a: This) -> *mut Cache {
    unsafe { type_info_get_user_data((*a).ty, CACHE_KEY).cast() }
}
pub(super) unsafe extern "C" fn cleanup(ty: Ptr) {
    unsafe {
        let data = type_info_get_user_data(ty, CACHE_KEY);
        if !data.is_null() {
            free(data);
        }
    }
}
fn add(slot: &mut Ptr, status: &mut i32, f: Ptr) {
    if slot.is_null() && *status == MISSING {
        *slot = f;
        *status = 0;
    } else {
        *slot = NULL;
        *status = MULTIPLE;
    }
}
unsafe fn discover(id: i32, sub: Ptr) -> Cache {
    let mut result = Cache {
        compare: NULL,
        equals: NULL,
        compare_status: MISSING,
        equals_status: MISSING,
    };
    if sub.is_null() {
        return result;
    }
    let constant = id & READ_ONLY != 0;
    unsafe {
        for i in 0..type_info_get_method_count(sub) {
            let f = type_info_get_method_by_index(sub, i, true);
            if function_get_param_count(f) != 1 || constant && !function_is_read_only(f) {
                continue;
            }
            let mut flags = 0u32;
            let flag_ptr = (&raw mut flags).cast();
            let ret = function_get_return_type_id(f, flag_ptr);
            if flags != 0 {
                continue;
            }
            let name = CStr::from_ptr(function_get_name(f).cast());
            let cmp = ret == 4 && name == c"opCmp";
            let eq = ret == 1 && name == c"opEquals";
            if !cmp && !eq {
                continue;
            }
            let mut param = 0i32;
            function_get_param(f, 0, (&raw mut param).cast(), flag_ptr, NULL, NULL);
            if (param ^ id) & !(HANDLE | READ_ONLY) != 0 {
                continue;
            }
            if flags & 1 != 0 {
                if param & HANDLE != 0 || (constant && flags & 4 == 0) {
                    continue;
                }
            } else if param & HANDLE == 0 || constant && param & READ_ONLY == 0 {
                continue;
            }
            if cmp {
                add(&mut result.compare, &mut result.compare_status, f);
            } else {
                add(&mut result.equals, &mut result.equals_status, f);
            }
        }
    }
    result
}
pub(super) unsafe extern "C" fn precache(a: This) {
    unsafe {
        let ty = (*a).ty;
        let id = type_info_get_sub_type_id(ty, 0);
        (*a).id = id;
        if id & OBJECT == 0 || !cache(a).is_null() {
            return;
        }
        asAcquireExclusiveLock();
        if cache(a).is_null() {
            let data = alloc(size_of::<Cache>());
            if !data.is_null() {
                let sub = engine_get_type_info_by_id(type_info_get_engine(ty), id);
                data.cast::<Cache>().write(discover(id, sub));
                type_info_set_user_data(ty, data, CACHE_KEY);
            }
        }
        asReleaseExclusiveLock();
    }
}

struct Context {
    ctx: Ptr,
    engine: Ptr,
    nested: bool,
    pooled: bool,
}
impl Context {
    unsafe fn enter(a: This, pooled: bool, custom: bool) -> Self {
        unsafe {
            if !custom && (*a).id & OBJECT == 0 {
                return Self {
                    ctx: NULL,
                    engine: NULL,
                    nested: false,
                    pooled,
                };
            }
            let engine = type_info_get_engine((*a).ty);
            let mut ctx = asGetActiveContext();
            let nested =
                !ctx.is_null() && context_get_engine(ctx) == engine && context_push_state(ctx) >= 0;
            if !nested {
                ctx = if pooled {
                    engine_request_context(engine)
                } else {
                    engine_create_context(engine)
                };
            }
            Self {
                ctx,
                engine,
                nested,
                pooled,
            }
        }
    }
}
impl Drop for Context {
    fn drop(&mut self) {
        unsafe {
            if self.ctx.is_null() {
                return;
            }
            if self.nested {
                let aborted = context_get_state(self.ctx) == 2;
                context_pop_state(self.ctx);
                if aborted {
                    context_abort(self.ctx);
                }
            } else if self.pooled {
                engine_return_context(self.engine, self.ctx);
            } else {
                context_release(self.ctx);
            }
        }
    }
}

unsafe fn missing(a: This, sort: bool, multiple: bool) {
    unsafe {
        if asGetActiveContext().is_null() {
            return;
        }
        let sub = type_info_get_sub_type((*a).ty, 0);
        let name = CStr::from_ptr(type_info_get_name(sub).cast()).to_string_lossy();
        let op = if sort { "opCmp" } else { "opEquals or opCmp" };
        let reason = if multiple {
            format!("has multiple matching {op} methods")
        } else {
            format!("does not have a matching {op} method")
        };
        error(&CString::new(format!("Type '{name}' {reason}")).unwrap());
    }
}

unsafe fn primitive(id: i32, x: Ptr, y: Ptr) -> Option<Order> {
    macro_rules! cmp {
        ($t:ty) => {{
            let x = unsafe { x.cast::<$t>().read_unaligned() };
            let y = unsafe { y.cast::<$t>().read_unaligned() };
            x.partial_cmp(&y)
        }};
    }
    match id {
        1 | 6 => cmp!(u8),
        2 => cmp!(i8),
        3 => cmp!(i16),
        7 => cmp!(u16),
        8 => cmp!(u32),
        10 => cmp!(f32),
        11 => cmp!(f64),
        // Overdone's 2.32 add-on groups enums and both 64-bit integer
        // types with signed int. Only the low word is compared on x86.
        _ => cmp!(i32),
    }
}
unsafe fn operands(a: This, x: Ptr, y: Ptr) -> (Ptr, Ptr) {
    unsafe {
        if (*a).id & HANDLE != 0 {
            (
                x.cast::<Ptr>().read_unaligned(),
                y.cast::<Ptr>().read_unaligned(),
            )
        } else {
            (x, y)
        }
    }
}
unsafe fn execute(ctx: Ptr, method: Ptr, x: Ptr, y: Ptr) -> bool {
    unsafe {
        if ctx.is_null() || method.is_null() {
            return false;
        }
        if context_prepare(ctx, method) < 0 {
            return false;
        }
        context_set_object(ctx, x);
        context_set_arg_object(ctx, 0, y);
        context_execute(ctx) == 0
    }
}
unsafe extern "C" fn less(a: This, x: Ptr, y: Ptr, asc: bool, ctx: Ptr, c: *mut Cache) -> bool {
    let (x, y) = if asc { (x, y) } else { (y, x) };
    unsafe {
        if (*a).id & OBJECT == 0 {
            return primitive((*a).id, x, y) == Some(Order::Less);
        }
        let (x, y) = operands(a, x, y);
        if (*a).id & HANDLE != 0 {
            if x.is_null() {
                return true;
            }
            if y.is_null() {
                return false;
            }
        }
        !c.is_null()
            && execute(ctx, (*c).compare, x, y)
            && (context_get_return_d_word(ctx) as i32) < 0
    }
}
unsafe extern "C" fn equals(a: This, x: Ptr, y: Ptr, ctx: Ptr, c: *mut Cache) -> bool {
    unsafe {
        if (*a).id & OBJECT == 0 {
            return primitive((*a).id, x, y) == Some(Order::Equal);
        }
        let (x, y) = operands(a, x, y);
        if (*a).id & HANDLE != 0 && x == y {
            return true;
        }
        if c.is_null() {
            return false;
        }
        if !(*c).equals.is_null() {
            execute(ctx, (*c).equals, x, y) && context_get_return_byte(ctx) != 0
        } else {
            execute(ctx, (*c).compare, x, y) && context_get_return_d_word(ctx) == 0
        }
    }
}
#[cfg_attr(lich_addon_fixture, unsafe(export_name = "_ZNK12CScriptArrayeqERKS_"))]
pub(super) unsafe extern "C" fn equal(a: This, b: This) -> bool {
    unsafe {
        if (*a).ty != (*b).ty || len(a) != len(b) {
            return false;
        }
        let ctx = Context::enter(a, false, false);
        let c = cache(a);
        let mut i = 0;
        while i < len(a) {
            if i >= len(b) || !equals(a, at(a, i), at(b, i), ctx.ctx, c) {
                return false;
            }
            i += 1;
        }
        true
    }
}
#[cfg_attr(
    lich_addon_fixture,
    unsafe(export_name = "_ZNK12CScriptArray9FindByRefEPv")
)]
pub(super) unsafe extern "C" fn find_ref(a: This, value: Ptr) -> i32 {
    unsafe { find_ref_from(a, 0, value) }
}
#[cfg_attr(
    lich_addon_fixture,
    unsafe(export_name = "_ZNK12CScriptArray9FindByRefEjPv")
)]
pub(super) unsafe extern "C" fn find_ref_from(a: This, first: u32, value: Ptr) -> i32 {
    unsafe {
        for i in first..len(a) {
            let (x, y) = operands(a, at(a, i), value);
            if x == y {
                return i as i32;
            }
        }
        -1
    }
}
#[cfg_attr(lich_addon_fixture, unsafe(export_name = "_ZNK12CScriptArray4FindEPv"))]
pub(super) unsafe extern "C" fn find(a: This, value: Ptr) -> i32 {
    unsafe { find_from(a, 0, value) }
}
#[cfg_attr(
    lich_addon_fixture,
    unsafe(export_name = "_ZNK12CScriptArray4FindEjPv")
)]
pub(super) unsafe extern "C" fn find_from(a: This, first: u32, value: Ptr) -> i32 {
    unsafe {
        let c = if (*a).id & OBJECT == 0 {
            ptr::null_mut()
        } else {
            cache(a)
        };
        if (*a).id & OBJECT != 0 && (c.is_null() || (*c).compare.is_null() && (*c).equals.is_null())
        {
            missing(a, false, !c.is_null() && (*c).equals_status == MULTIPLE);
            return -1;
        }
        let ctx = Context::enter(a, false, false);
        for i in first..len(a) {
            if i >= len(a) {
                break;
            }
            if equals(a, at(a, i), value, ctx.ctx, c) {
                return i as i32;
            }
        }
        -1
    }
}

unsafe extern "C" fn copy(a: This, dst: Ptr, src: Ptr) {
    unsafe {
        ptr::copy(src, dst, (*a).width as usize);
    }
}
unsafe extern "C" fn item(a: This, index: i32) -> Ptr {
    unsafe { slot(a, (*a).buffer, index as u32) }
}
unsafe extern "C" fn value(a: This, raw: Ptr) -> Ptr {
    unsafe {
        if (*a).id & OBJECT != 0 && (*a).id & HANDLE == 0 {
            raw.cast::<Ptr>().read_unaligned()
        } else {
            raw
        }
    }
}
#[cfg_attr(
    lich_addon_fixture,
    unsafe(export_name = "_ZN12CScriptArray7ReverseEv")
)]
pub(super) unsafe extern "C" fn reverse(a: This) {
    unsafe {
        if sorting(a) {
            return;
        }
        let n = len(a);
        for i in 0..n / 2 {
            ptr::swap_nonoverlapping(
                slot(a, (*a).buffer, i),
                slot(a, (*a).buffer, n - i - 1),
                (*a).width as usize,
            );
        }
    }
}

// The reference add-on uses insertion sort. Comparator order and the
// intermediate contents of the array are observable from script code.
// Don't let a nested comparison resize this storage during a shift.
thread_local! {
    static SORTING:std::cell::RefCell<Vec<This>>=const {std::cell::RefCell::new(Vec::new())};
}
struct Sorting;
impl Drop for Sorting {
    fn drop(&mut self) {
        SORTING.with_borrow_mut(|active| {
            active.pop();
        });
    }
}
pub(super) unsafe fn sorting(a: This) -> bool {
    if SORTING.with_borrow(|active| active.contains(&a)) {
        unsafe {
            error(c"Cannot modify an array while sorting it");
        }
        true
    } else {
        false
    }
}
unsafe fn order(a: This, start: u32, end: u32, mut less: impl FnMut(Ptr, Ptr) -> bool) {
    unsafe {
        if sorting(a) {
            return;
        }
        SORTING.with_borrow_mut(|active| active.push(a));
        let _scope = Sorting;
        let b = (*a).buffer;
        let mut tmp = std::mem::MaybeUninit::<u64>::uninit();
        let p = tmp.as_mut_ptr().cast();
        assert!((*a).width <= 8);
        for i in start + 1..end {
            copy(a, p, slot(a, b, i));
            let mut j = i;
            while j > start && less(value(a, p), at(a, j - 1)) {
                copy(a, slot(a, b, j), slot(a, b, j - 1));
                j -= 1;
            }
            copy(a, slot(a, b, j), p);
        }
    }
}
pub(super) unsafe extern "C" fn sort(a: This, start: u32, count: u32, asc: bool) {
    unsafe {
        let c = cache(a);
        if (*a).id & OBJECT != 0 && (c.is_null() || (*c).compare.is_null()) {
            missing(a, true, !c.is_null() && (*c).compare_status == MULTIPLE);
            return;
        }
        if count < 2 {
            return;
        }
        if start >= len(a) || count > len(a) - start {
            error(c"Index out of bounds");
            return;
        }
        let ctx = Context::enter(a, true, false);
        order(a, start, start + count, |x, y| {
            less(a, x, y, asc, ctx.ctx, c)
        });
    }
}
pub(super) unsafe extern "C" fn custom(a: This, func: Ptr, start: u32, count: u32) {
    unsafe {
        if count < 2 {
            return;
        }
        if start >= len(a) {
            error(c"Index out of bounds");
            return;
        }
        let end = start.saturating_add(count).min(len(a));
        let scope = Context::enter(a, true, true);
        let ctx = scope.ctx;
        if ctx.is_null() {
            return;
        }
        order(a, start, end, |x, y| {
            if context_prepare(ctx, func) < 0 {
                return false;
            }
            context_set_arg_address(ctx, 0, x);
            context_set_arg_address(ctx, 1, y);
            context_execute(ctx) == 0 && context_get_address_of_return_value(ctx).read() != 0
        });
    }
}
#[cfg_attr(
    lich_addon_fixture,
    unsafe(export_name = "_ZN12CScriptArray7SortAscEv")
)]
pub(super) unsafe extern "C" fn ascending(a: This) {
    unsafe { sort(a, 0, len(a), true) }
}
pub(super) unsafe extern "C" fn descending(a: This) {
    unsafe { sort(a, 0, len(a), false) }
}
#[cfg_attr(
    lich_addon_fixture,
    unsafe(export_name = "_ZN12CScriptArray7SortAscEjj")
)]
pub(super) unsafe extern "C" fn asc_range(a: This, start: u32, n: u32) {
    unsafe { sort(a, start, n, true) }
}
#[cfg_attr(
    lich_addon_fixture,
    unsafe(export_name = "_ZN12CScriptArray8SortDescEjj")
)]
pub(super) unsafe extern "C" fn desc_range(a: This, start: u32, n: u32) {
    unsafe { sort(a, start, n, false) }
}
