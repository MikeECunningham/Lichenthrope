// SPDX-License-Identifier: Apache-2.0
//! Same typed interface when the optional NRD library is unavailable.
use super::{Channels, Frame, vk};
pub(crate) fn vk_nrd_available() -> bool {
    false
}
pub(crate) fn vk_nrd_release_images() {}
pub(crate) fn vk_nrd_live_image_bytes() -> u64 {
    0
}
pub(crate) fn vk_nrd_estimated_image_bytes(_: u32, _: u32) -> u64 {
    0
}
pub(in crate::graphics::vulkan) fn prepare(_: vk::CommandBuffer, _: [u32; 2]) -> Option<Channels> {
    None
}
pub(crate) fn frame_index() -> u32 {
    0
}
pub(in crate::graphics::vulkan) fn denoise(_: vk::CommandBuffer, _: &Frame, _: i32) -> u32 {
    0
}
