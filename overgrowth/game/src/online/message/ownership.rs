//! A packet is stored once in the message handler. Each queue entry
//! holds one count on its ID. Moving a C++ message reference historically
//! copied that count, so the temporary is still valid until it is dropped.
use crate::{
    Ptr,
    online::online::{
        destroy_online_message_ref_online_message_ref as release,
        initialize_online_message_ref_online_message_ref as init,
        initialize_online_message_ref_online_message_ref_3 as retain,
        online_message_ref_assign as replace,
    },
    view::{
        element::Ops,
        list,
        nodes::{Field, Int, Text, elements, record},
        owners,
    },
};

unsafe extern "C" fn assign(p: Ptr, src: Ptr) {
    unsafe {
        replace(p, src);
    }
}
pub(crate) const REFS: Ops = Ops::copying(4, init, release, retain).assignments(assign, assign);

// The first four bytes hold either a sender or a broadcast bit and
// target. They do not participate in ownership.
unsafe extern "C" fn new_entry(p: Ptr) {
    unsafe {
        p.write_bytes(0, 4);
        init(p.add(4));
    }
}
unsafe extern "C" fn drop_entry(p: Ptr) {
    unsafe { release(p.add(4)) }
}
unsafe extern "C" fn copy_entry(p: Ptr, src: Ptr) {
    unsafe {
        p.copy_from_nonoverlapping(src, 4);
        retain(p.add(4), src.add(4));
    }
}
unsafe extern "C" fn assign_entry(p: Ptr, src: Ptr) {
    if p != src {
        unsafe {
            p.copy_from_nonoverlapping(src, 4);
            replace(p.add(4), src.add(4));
        }
    }
}
pub(crate) const ENVELOPES: Ops =
    Ops::copying(8, new_entry, drop_entry, copy_entry).assignments(assign_entry, assign_entry);

record!(Chat,40,{time:Int,message:Text});
pub(crate) const CHAT: Ops = elements::<Chat>();

#[repr(transparent)]
pub(crate) struct Pending([u64; 3]);
impl Field for Pending {
    const DROP: bool = true;
    unsafe fn init(p: Ptr) {
        unsafe { owners::list(p) }
    }
    unsafe fn copy(p: Ptr, src: Ptr) {
        unsafe {
            owners::list(p);
            list::visit(src, |id| REFS.list_push(p, id, false, false));
        }
    }
    unsafe fn take(p: Ptr, src: Ptr) {
        unsafe {
            owners::list(p);
            list::splice(p, p, src);
        }
    }
    unsafe fn release(p: Ptr) {
        unsafe { REFS.list_clear(p) }
    }
}

// A held hit keeps the reference live until the host closes its
// compensation window. Preserve copy-before-retire during vector growth.
unsafe extern "C" fn empty_hit(dst: Ptr) {
    unsafe {
        init(dst);
        dst.add(4).write_bytes(0, 12)
    }
}
unsafe extern "C" fn copy_hit(dst: Ptr, src: Ptr) {
    unsafe {
        retain(dst, src);
        dst.add(4).copy_from_nonoverlapping(src.add(4), 12)
    }
}
unsafe extern "C" fn replace_hit(dst: Ptr, src: Ptr) {
    if dst != src {
        unsafe {
            replace(dst, src);
            dst.add(4).copy_from_nonoverlapping(src.add(4), 12)
        }
    }
}
pub(crate) const HITS: Ops =
    Ops::copying(16, empty_hit, release, copy_hit).assignments(replace_hit, replace_hit);
