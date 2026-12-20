pub(super) use crate::utility::desktop::report_assertion as sdl_report_assertion;
pub(super) use crate::diagnostics::debug_trap as builtin_debugtrap;
// Imports for Graphics/vbocontainer. Keep the C ABI signatures in sync with the storage bindings.

pub(super) use crate::graphics::vbocontainer::vbo_container_dispose as vbo_container_dispose;
pub(super) use crate::graphics::graphics::graphics_unbind_vbo as graphics_unbind_vbo;
pub(super) use crate::graphics::vbocontainer::vbo_container_valid as vbo_container_valid;

pub(super) use crate::runtime::copy as memcpy;
pub(super) use crate::services::graphics_instance;
