//! Conversion between the engine's GL pixel streams and Vulkan images.
//! Only the caller mapping the actual staging range handles raw pointers.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
#![forbid(unsafe_code)]
mod pixels;
#[cfg(test)]
mod tests;
use super::vk_backend;
use crate::graphics::drivers::api as gl;
use ash::vk::{Format as Raw, FormatFeatureFlags as Features};
use std::{cell::RefCell, collections::HashSet};

fn report(what: &'static str, ids: [u32; 3]) {
    thread_local! {static SEEN:RefCell<HashSet<(&'static str,[u32;3])>>=RefCell::default()}
    if SEEN.with_borrow_mut(|s| s.insert((what, ids))) {
        let [a, b, c] = ids;
        crate::logging::Line::new(16, b"__", b"vk_formats.rs", line!() as i32)
            .bytes(format!("Vulkan formats: {what} ({a:#x}, {b:#x}, {c:#x})").as_bytes())
            .newline();
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Encoding {
    #[default]
    Unorm8,
    Unorm16,
    Half,
    Float,
    Uint,
    Depth24,
    Blocks,
}
#[derive(Clone, Copy, Default)]
pub(super) struct Format {
    pub raw: Raw,
    pub stride: u32,
    channels: u32,
    encoding: Encoding,
}
impl Format {
    pub fn new(id: u32) -> Self {
        use Encoding::*;
        let (raw, encoding, stride, channels) = match id {
            gl::RGBA8 | gl::RGBA | gl::RGB8 | gl::RGB => (Raw::R8G8B8A8_UNORM, Unorm8, 4, 4),
            gl::SRGB8_ALPHA8 | gl::SRGB_ALPHA | gl::SRGB8 | gl::SRGB => {
                (Raw::R8G8B8A8_SRGB, Unorm8, 4, 4)
            }
            gl::R8 => (Raw::R8_UNORM, Unorm8, 1, 1),
            gl::RG8 => (Raw::R8G8_UNORM, Unorm8, 2, 2),
            gl::RGBA16 => (Raw::R16G16B16A16_UNORM, Unorm16, 8, 4),
            gl::RGBA16F | gl::RGB16F => (Raw::R16G16B16A16_SFLOAT, Half, 8, 4),
            gl::RG16F => (Raw::R16G16_SFLOAT, Half, 4, 2),
            gl::R16F => (Raw::R16_SFLOAT, Half, 2, 1),
            gl::RGBA32F | gl::RGB32F => (Raw::R32G32B32A32_SFLOAT, Float, 16, 4),
            gl::RG32F => (Raw::R32G32_SFLOAT, Float, 8, 2),
            gl::R32F => (Raw::R32_SFLOAT, Float, 4, 1),
            gl::R32UI => (Raw::R32_UINT, Uint, 4, 1),
            gl::RG32UI => (Raw::R32G32_UINT, Uint, 8, 2),
            gl::RGBA32UI => (Raw::R32G32B32A32_UINT, Uint, 16, 4),
            gl::DEPTH_COMPONENT32F | gl::DEPTH_COMPONENT32 => (Raw::D32_SFLOAT, Float, 4, 1),
            gl::DEPTH_COMPONENT24 | gl::DEPTH_COMPONENT => {
                let required = Features::DEPTH_STENCIL_ATTACHMENT | Features::SAMPLED_IMAGE;
                if !crate::globals::direct3d()
                    && vk_backend::format_features(Raw::X8_D24_UNORM_PACK32).contains(required)
                {
                    (Raw::X8_D24_UNORM_PACK32, Depth24, 4, 1)
                } else {
                    (Raw::D32_SFLOAT, Float, 4, 1)
                }
            }
            gl::DEPTH_COMPONENT16 => (Raw::D16_UNORM, Unorm16, 2, 1),
            gl::COMPRESSED_RGB_S3TC_DXT1_EXT => (Raw::BC1_RGB_UNORM_BLOCK, Blocks, 8, 3),
            gl::COMPRESSED_RGBA_S3TC_DXT1_EXT => (Raw::BC1_RGBA_UNORM_BLOCK, Blocks, 8, 4),
            gl::COMPRESSED_RGBA_S3TC_DXT3_EXT => (Raw::BC2_UNORM_BLOCK, Blocks, 16, 4),
            gl::COMPRESSED_RGBA_S3TC_DXT5_EXT => (Raw::BC3_UNORM_BLOCK, Blocks, 16, 4),
            gl::COMPRESSED_SRGB_S3TC_DXT1_EXT => (Raw::BC1_RGB_SRGB_BLOCK, Blocks, 8, 3),
            gl::COMPRESSED_SRGB_ALPHA_S3TC_DXT1_EXT => (Raw::BC1_RGBA_SRGB_BLOCK, Blocks, 8, 4),
            gl::COMPRESSED_SRGB_ALPHA_S3TC_DXT3_EXT => (Raw::BC2_SRGB_BLOCK, Blocks, 16, 4),
            gl::COMPRESSED_SRGB_ALPHA_S3TC_DXT5_EXT => (Raw::BC3_SRGB_BLOCK, Blocks, 16, 4),
            _ => {
                report("internal format not mapped", [id, 0, 0]);
                return Self::default();
            }
        };
        Self {
            raw,
            encoding,
            stride,
            channels,
        }
    }
    pub fn depth(self) -> bool {
        matches!(
            self.raw,
            Raw::D16_UNORM | Raw::D32_SFLOAT | Raw::X8_D24_UNORM_PACK32
        )
    }
    pub fn color(self) -> bool {
        !self.depth() && !self.compressed() && self.encoding != Encoding::Uint
    }
    pub fn compressed(self) -> bool {
        self.encoding == Encoding::Blocks
    }
    pub fn size(self, [mut w, mut h, d]: [u32; 3]) -> u64 {
        if self.compressed() {
            w = w.div_ceil(4);
            h = h.div_ceil(4)
        }
        [w, h, d, self.stride]
            .into_iter()
            .map(u64::from)
            .fold(1, u64::saturating_mul)
    }
}
