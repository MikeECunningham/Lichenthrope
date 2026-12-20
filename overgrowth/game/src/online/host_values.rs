//! Boundary helpers for host files and online strings.
use crate::{Ptr, Storage, text};

pub(super) unsafe fn write_path() -> std::path::PathBuf {
    unsafe {
        let owner = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
        let root = owner.create(|dst| {
            crate::internal::filesystem::get_write_path(
                dst,
                crate::globals::global_core_game_mod_id(),
            );
        });
        std::path::PathBuf::from(std::str::from_utf8(text::bytes(root)).unwrap_or_default())
    }
}

pub(super) unsafe fn output_bytes(output: Ptr, data: &[u8]) -> Ptr {
    unsafe {
        text::from_bytes(output, data.as_ptr().cast_mut(), data.len() as u64);
    }
    output
}

// The old script bindings accept a libstdc++ string at the game boundary.
// Keep that storage alive and pinned while the callback borrows it.
pub(super) unsafe fn with_string<T>(data: &[u8], apply: impl FnOnce(Ptr) -> T) -> T {
    unsafe {
        let tmp = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
        let s = tmp.create(|p| text::from_bytes(p, data.as_ptr().cast_mut(), data.len() as u64));
        apply(s)
    }
}
