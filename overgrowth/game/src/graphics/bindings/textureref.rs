// Imports for Graphics/textureref. Keep the C ABI signatures in sync with the storage bindings.


pub(super) use crate::graphics::textures::textures_decrement_ref_count as textures_decrement_ref_count;
pub(super) use crate::graphics::textures::textures_increment_ref_count as textures_increment_ref_count;
pub(super) use crate::graphics::textureref::texture_ref_clear as texture_ref_clear;

pub(super) use crate::services::textures_instance;
