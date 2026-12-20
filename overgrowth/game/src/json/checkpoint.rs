//! Preserve the compact JsonCpp text used by existing gameplay timelines.
//! Reader comment retention is enabled for game data, disabled for saves.
use super::*;
use crate::text;

/// Transfer a JsonCpp root, optionally embedded in SimpleJSONWrapper.
///
/// # Safety
/// The caller owns the root and its allocator at a script barrier. Use the
/// wrapper flag only for a JSON object, not the JSONValue it contains.
pub unsafe fn json(
    archive: &mut impl crate::online::checkpoint::Archive,
    cell: *mut std::ffi::c_void,
    wrapper: bool,
) -> Result<(), &'static str> {
    use crate::online::checkpoint::Format;
    if cell.is_null() {
        return Err("null game JSON storage");
    }
    unsafe {
        let root = cell
            .cast::<u8>()
            .add(if wrapper { SIMPLE_JSON_WRAPPER_ROOT } else { 0 });
        Root::visit(root, archive)
    }
}

// Json::Value in a game rule record. The text form is deliberate: the
// internal maps, allocator metadata and optional comments are SDK objects.
pub(crate) struct Root;
impl crate::online::checkpoint::Format for Root {
    const SIZE: usize = 24;
    const ALIGN: usize = 8;
    unsafe fn init(p: Ptr) {
        unsafe { ffi::init_value(p) }
    }
    unsafe fn release(p: Ptr) {
        unsafe { ffi::drop_value(p) }
    }
    unsafe fn visit(
        root: Ptr,
        archive: &mut impl crate::online::checkpoint::Archive,
    ) -> Result<(), &'static str> {
        unsafe {
            let buffer = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
            if archive.reading() {
                let bytes = archive.string(&[])?;
                let json = buffer
                    .create(|p| text::from_bytes(p, bytes.as_ptr().cast_mut(), bytes.len() as u64));
                if !crate::sdk::parse_document(json, root, false) {
                    return Err("invalid game rule JSON");
                }
            } else {
                let json = buffer.create(|p| ffi::fast_writer_write(p, root));
                archive.string(text::bytes(json))?;
            }
        }
        Ok(())
    }
}
