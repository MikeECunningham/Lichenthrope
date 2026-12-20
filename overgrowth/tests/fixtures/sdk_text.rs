// Shared game ABI imports for fixtures that link a subset of the SDK.
#[path = "../../game/src/storage.rs"]
mod storage;
use storage::{Ptr, c_text};
// Imports required by text::stream_vec3, discarded by the fixture linker.
mod sdk {
    use crate::Ptr;
    unsafe extern "C" {
        #[link_name = "lich_sdk_basic_ostream_append_v3"]
        pub(crate) fn basic_ostream_append_v3(out: Ptr, value: f32) -> Ptr;
        #[link_name = "lich_sdk_std_append"]
        pub(crate) fn std_append(out: Ptr, text: Ptr) -> Ptr;
    }
}
#[path = "../../game/src/text.rs"]
mod text;
