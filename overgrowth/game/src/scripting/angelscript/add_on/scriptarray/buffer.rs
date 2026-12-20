//! A buffer starts with its capacity and length. Primitives live inline,
//! objects in pointer-sized slots. At() dereferences value objects but
//! returns the address of a handle so script can replace the handle.
use super::*;

#[repr(C)]
pub(super) struct Buffer {
    capacity: u32,
    len: u32,
}
// The C++ allocator contract includes tail padding from data[1].
const OVERHEAD: usize = 11;

pub(super) unsafe fn data(b: *mut Buffer) -> Ptr {
    unsafe { b.add(1).cast() }
}
pub(super) unsafe fn slot(a: This, b: *mut Buffer, index: u32) -> Ptr {
    unsafe { data(b).add(index as usize * (*a).width as usize) }
}
#[cfg_attr(
    lich_addon_fixture,
    unsafe(export_name = "_ZN12CScriptArray9GetBufferEv")
)]
pub(super) unsafe extern "C" fn raw(a: This) -> Ptr {
    unsafe {
        if (*a).buffer.is_null() {
            NULL
        } else {
            data((*a).buffer)
        }
    }
}
#[cfg_attr(
    lich_addon_fixture,
    unsafe(export_name = "_ZNK12CScriptArray7GetSizeEv")
)]
pub(crate) unsafe extern "C" fn len(a: This) -> u32 {
    unsafe {
        let b = (*a).buffer;
        if b.is_null() { 0 } else { (*b).len }
    }
}
#[cfg_attr(
    lich_addon_fixture,
    unsafe(export_name = "_ZNK12CScriptArray7IsEmptyEv")
)]
pub(super) unsafe extern "C" fn is_empty(a: This) -> bool {
    unsafe { len(a) == 0 }
}
pub(super) unsafe extern "C" fn allowed(a: This, n: u32) -> bool {
    unsafe {
        let width = (*a).width;
        if width <= 0 || n as usize > (u32::MAX as usize - OVERHEAD) / width as usize {
            error(c"Too large array size");
            return false;
        }
        true
    }
}
pub(super) unsafe fn allocate_buffer(a: This, len: u32, capacity: u32) -> *mut Buffer {
    unsafe {
        let p = alloc(OVERHEAD + capacity as usize * (*a).width as usize).cast::<Buffer>();
        if !p.is_null() {
            p.write(Buffer { capacity, len });
        }
        p
    }
}
pub(super) unsafe extern "C" fn create_buffer(a: This, target: *mut *mut Buffer, n: u32) {
    unsafe {
        let b = allocate_buffer(a, n, n);
        target.write(b);
        if !b.is_null() {
            construct(a, b, 0, n);
        }
    }
}
pub(super) unsafe extern "C" fn delete_buffer(a: This, b: *mut Buffer) {
    unsafe {
        destruct(a, b, 0, (*b).len);
        free(b.cast());
    }
}
pub(super) unsafe extern "C" fn construct(a: This, b: *mut Buffer, first: u32, end: u32) {
    unsafe {
        if (*a).id & (OBJECT | HANDLE) != 0 && (*a).id & HANDLE == 0 {
            let engine = type_info_get_engine((*a).ty);
            let sub = type_info_get_sub_type((*a).ty, 0);
            for i in first..end {
                let obj = engine_create_script_object(engine, sub);
                let dest = slot(a, b, i).cast::<Ptr>();
                if obj.is_null() {
                    dest.write_bytes(0, (end - i) as usize);
                    break;
                }
                dest.write(obj);
            }
        } else {
            slot(a, b, first).write_bytes(0, (end - first) as usize * (*a).width as usize);
        }
    }
}
unsafe extern "C" fn destruct(a: This, b: *mut Buffer, first: u32, end: u32) {
    unsafe {
        if (*a).id & OBJECT != 0 {
            let engine = type_info_get_engine((*a).ty);
            let sub = type_info_get_sub_type((*a).ty, 0);
            for i in first..end {
                let obj = slot(a, b, i).cast::<Ptr>().read();
                if !obj.is_null() {
                    engine_release_script_object(engine, obj, sub);
                }
            }
        }
    }
}
pub(super) unsafe extern "C" fn trace(a: This, engine: Ptr) {
    unsafe {
        if (*a).id & OBJECT != 0 {
            for i in 0..len(a) {
                let obj = slot(a, (*a).buffer, i).cast::<Ptr>().read();
                if !obj.is_null() {
                    engine_gc_enum_callback(engine, obj);
                }
            }
        }
    }
}
pub(super) unsafe extern "C" fn clear(a: This, _engine: Ptr) {
    unsafe { resize(a, 0) }
}

#[cfg_attr(
    lich_addon_fixture,
    unsafe(export_name = "_ZN12CScriptArray7ReserveEj")
)]
pub(super) unsafe extern "C" fn reserve(a: This, n: u32) {
    unsafe {
        if sorting(a) {
            return;
        }
        let b = (*a).buffer;
        if b.is_null() || n <= (*b).capacity || !allowed(a, n) {
            return;
        }
        let r = allocate_buffer(a, (*b).len, n);
        if !r.is_null() {
            ptr::copy_nonoverlapping(data(b), data(r), (*b).len as usize * (*a).width as usize);
            free(b.cast());
            (*a).buffer = r;
        }
    }
}

#[cfg_attr(lich_addon_fixture, unsafe(export_name = "_ZN12CScriptArray6ResizeEj"))]
pub(crate) unsafe extern "C" fn resize(a: This, n: u32) {
    unsafe {
        if !allowed(a, n) {
            return;
        }
        let old = len(a);
        if n > old {
            insert_space(a, old, n - old);
        } else if n < old {
            remove_range(a, n, old - n);
        }
    }
}
unsafe extern "C" fn change(a: This, delta: i32, at: u32) {
    unsafe {
        let old = len(a);
        if delta > 0 {
            insert_space(a, at.min(old), delta as u32);
        } else if delta < 0 {
            let count = delta.unsigned_abs().min(old);
            remove_range(a, at.min(old - count), count);
        }
    }
}

// Move the old tail without taking a second reference. While a script
// constructor runs it must observe the old length, even when the growth
// fits in our reserved space.
unsafe fn insert_space(a: This, index: u32, count: u32) -> bool {
    unsafe {
        if sorting(a) {
            return false;
        }
        let old = len(a);
        let b = (*a).buffer;
        if b.is_null() || index > old {
            error(c"Index out of bounds");
            return false;
        }
        if count == 0 {
            return true;
        }
        let Some(n) = old.checked_add(count) else {
            error(c"Too large array size");
            return false;
        };
        if !allowed(a, n) {
            return false;
        }
        let width = (*a).width as usize;
        let tail = (old - index) as usize * width;
        if (*b).capacity < n {
            let next = allocate_buffer(a, n, n);
            if next.is_null() {
                return false;
            }
            ptr::copy_nonoverlapping(data(b), data(next), index as usize * width);
            ptr::copy_nonoverlapping(slot(a, b, index), slot(a, next, index + count), tail);
            construct(a, next, index, index + count);
            free(b.cast());
            (*a).buffer = next;
        } else {
            ptr::copy(slot(a, b, index), slot(a, b, index + count), tail);
            construct(a, b, index, index + count);
            (*b).len = n;
        }
        true
    }
}
#[cfg_attr(
    lich_addon_fixture,
    unsafe(export_name = "_ZN12CScriptArray11RemoveRangeEjj")
)]
pub(super) unsafe extern "C" fn remove_range(a: This, start: u32, count: u32) {
    unsafe {
        if sorting(a) {
            return;
        }
        if count == 0 {
            return;
        }
        let b = (*a).buffer;
        let n = len(a);
        if b.is_null() || start > n {
            error(c"Index out of bounds");
            return;
        }
        let end = start + count.min(n - start);
        destruct(a, b, start, end);
        ptr::copy(
            slot(a, b, end),
            slot(a, b, start),
            (n - end) as usize * (*a).width as usize,
        );
        (*b).len -= end - start;
    }
}
#[cfg_attr(
    lich_addon_fixture,
    unsafe(export_name = "_ZN12CScriptArray8RemoveAtEj")
)]
pub(super) unsafe extern "C" fn remove(a: This, index: u32) {
    unsafe {
        if index >= len(a) {
            error(c"Index out of bounds");
        } else {
            remove_range(a, index, 1);
        }
    }
}
#[cfg_attr(
    lich_addon_fixture,
    unsafe(export_name = "_ZN12CScriptArray10RemoveLastEv")
)]
pub(super) unsafe extern "C" fn pop(a: This) {
    unsafe {
        remove(a, len(a).wrapping_sub(1));
    }
}

#[cfg_attr(lich_addon_fixture, unsafe(export_name = "_ZNK12CScriptArray2AtEj"))]
pub(super) unsafe extern "C" fn const_at(a: This, index: u32) -> Ptr {
    unsafe {
        if index >= len(a) {
            error(c"Index out of bounds");
            return NULL;
        }
        let p = slot(a, (*a).buffer, index);
        if (*a).id & OBJECT != 0 && (*a).id & HANDLE == 0 {
            p.cast::<Ptr>().read()
        } else {
            p
        }
    }
}
#[cfg_attr(lich_addon_fixture, unsafe(export_name = "_ZN12CScriptArray2AtEj"))]
pub(crate) unsafe extern "C" fn at(a: This, index: u32) -> Ptr {
    unsafe { const_at(a, index) }
}
unsafe fn assign_handle(engine: Ptr, sub: Ptr, dst: Ptr, src: Ptr) {
    unsafe {
        let new = src.cast::<Ptr>().read_unaligned();
        let old = dst.cast::<Ptr>().replace(new);
        if !new.is_null() {
            engine_add_ref_script_object(engine, new, sub);
        }
        if !old.is_null() {
            engine_release_script_object(engine, old, sub);
        }
    }
}
#[cfg_attr(
    lich_addon_fixture,
    unsafe(export_name = "_ZN12CScriptArray8SetValueEjPv")
)]
pub(crate) unsafe extern "C" fn set(a: This, index: u32, value: Ptr) {
    unsafe {
        if sorting(a) {
            return;
        }
        let dst = at(a, index);
        if dst.is_null() {
            return;
        }
        if (*a).id & OBJECT == 0 {
            ptr::copy(value, dst, (*a).width as usize);
        } else {
            let engine = type_info_get_engine((*a).ty);
            let sub = type_info_get_sub_type((*a).ty, 0);
            if (*a).id & HANDLE != 0 {
                assign_handle(engine, sub, dst, value);
            } else {
                engine_assign_script_object(engine, dst, value, sub);
            }
        }
    }
}
unsafe extern "C" fn copy_buffer(a: This, dst: *mut Buffer, src: *mut Buffer) {
    unsafe {
        let n = (*dst).len.min((*src).len);
        if (*a).id & OBJECT == 0 {
            ptr::copy(data(src), data(dst), n as usize * (*a).width as usize);
        } else {
            let engine = type_info_get_engine((*a).ty);
            let sub = type_info_get_sub_type((*a).ty, 0);
            for i in 0..n {
                let d = slot(a, dst, i);
                let s = slot(a, src, i);
                if (*a).id & HANDLE != 0 {
                    assign_handle(engine, sub, d, s);
                } else {
                    engine_assign_script_object(
                        engine,
                        d.cast::<Ptr>().read(),
                        s.cast::<Ptr>().read(),
                        sub,
                    );
                }
            }
        }
    }
}
#[cfg_attr(lich_addon_fixture, unsafe(export_name = "_ZN12CScriptArrayaSERKS_"))]
pub(super) unsafe extern "C" fn assign(a: This, other: This) -> This {
    unsafe {
        if sorting(a) {
            return a;
        }
        if a != other && (*a).ty == (*other).ty {
            resize(a, len(other));
            if !(*a).buffer.is_null() && !(*other).buffer.is_null() {
                copy_buffer(a, (*a).buffer, (*other).buffer);
            }
        }
        a
    }
}

#[cfg_attr(
    lich_addon_fixture,
    unsafe(export_name = "_ZN12CScriptArray8InsertAtEjPv")
)]
pub(super) unsafe extern "C" fn insert(a: This, index: u32, value: Ptr) {
    unsafe {
        // A script may insert a reference to an existing slot. Copy a
        // primitive or handle before moving the storage. Value objects
        // live separately and their addresses survive the move.
        if index > len(a) {
            error(c"Index out of bounds");
            return;
        }
        let mut saved = std::mem::MaybeUninit::<u64>::uninit();
        let value = if (*a).id & OBJECT == 0 || (*a).id & HANDLE != 0 {
            let p = saved.as_mut_ptr().cast::<u8>();
            let width = (*a).width as usize;
            assert!(width <= 8);
            ptr::copy_nonoverlapping(value, p, width);
            p
        } else {
            value
        };
        if insert_space(a, index, 1) {
            set(a, index, value);
        }
    }
}
#[cfg_attr(
    lich_addon_fixture,
    unsafe(export_name = "_ZN12CScriptArray10InsertLastEPv")
)]
pub(crate) unsafe extern "C" fn push(a: This, value: Ptr) {
    unsafe {
        insert(a, len(a), value);
    }
}
#[cfg_attr(
    lich_addon_fixture,
    unsafe(export_name = "_ZN12CScriptArray8InsertAtEjRKS_")
)]
pub(super) unsafe extern "C" fn insert_array(a: This, index: u32, other: This) {
    unsafe {
        if index > len(a) {
            error(c"Index out of bounds");
            return;
        }
        if (*a).ty != (*other).ty {
            error(c"Mismatching array types");
            return;
        }
        let count = len(other);
        if insert_space(a, index, count) {
            for i in 0..count {
                let from = if a == other && i >= index {
                    i + count
                } else {
                    i
                };
                set(a, index + i, at(other, from));
            }
        }
    }
}
