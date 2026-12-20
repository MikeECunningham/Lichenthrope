//! Ordered action-to-byte table used by the original connection handshake.
//! The session and message both own their keys. Preserve the first binding
//! on a duplicate, including ID zero. Never serialize a hash traversal.
use crate::{
    Ptr, Storage, text,
    view::{
        owners,
        tree::{self, lookup::Key, mutation::Ops},
    },
};

unsafe extern "C" fn copy_entry(dst: Ptr, entry: Ptr, _: Ptr) {
    unsafe {
        text::copy(dst, entry);
        dst.add(32).write(entry.add(32).read());
    }
}

const TABLE: Ops = Ops::owned(72, 32, copy_entry, text::destroy);

pub(crate) unsafe fn lich_bind_init(table: Ptr) {
    unsafe { owners::tree(table) }
}
pub(crate) unsafe fn lich_bind_free(table: Ptr) {
    unsafe { TABLE.free(table) }
}
pub(crate) unsafe fn lich_bind_reset(table: Ptr) {
    unsafe { TABLE.clear(table) }
}
pub(crate) unsafe fn lich_bind_assign(dst: Ptr, src: Ptr) {
    unsafe {
        TABLE.copy_assign(dst, src);
    }
}
pub(crate) unsafe fn lich_bind_insert(table: Ptr, name: Ptr, value: u8) {
    unsafe {
        let row = std::pin::pin!(Storage::<40>::new(Some(text::destroy)));
        let pair = row.create(|p| text::from_c(p, name));
        pair.add(32).write(value);
        TABLE.insert(
            Key::Text,
            std::ptr::null_mut(),
            table,
            pair,
            std::ptr::null_mut(),
            false,
        );
    }
}
pub(crate) unsafe fn lich_bind_each(
    table: Ptr,
    context: Ptr,
    emit: unsafe extern "C" fn(Ptr, Ptr, u8),
) {
    unsafe {
        let mut cursor: Ptr = std::ptr::null_mut();
        let it = (&raw mut cursor).cast();
        tree::begin(it, table);
        for _ in 0..tree::size(table) {
            let pair = tree::value(it);
            emit(context, pair.cast::<Ptr>().read(), pair.add(32).read());
            tree::next(it);
        }
    }
}
