//! Vulkan denoising for Overdone. SDKs are installed locally, independently
//! of the renderer. The built-in compute filter also works without NRD.
#[cfg(not(lich_nrd))]
mod fallback;
#[cfg(not(lich_nrd))]
pub(crate) use fallback::*;

#[cfg(lich_nrd)]
mod gpu;
#[cfg(lich_nrd)]
mod sdk;
#[cfg(lich_nrd)]
pub(crate) use gpu::*;

use ash::vk;
pub(super) struct Channels {
    pub inputs: [vk::ImageView; 7],
    pub outputs: [vk::ImageView; 3],
}
pub(super) struct Frame {
    pub width: u32,
    pub height: u32,
    pub view: [f32; 16],
    pub proj: [f32; 16],
    pub view_prev: [f32; 16],
    pub proj_prev: [f32; 16],
    pub sun: [f32; 3],
    pub ao_range: f32,
    pub sun_shadow: bool,
    pub ao: bool,
    pub lights: bool,
    pub gi: bool,
    pub reset: bool,
    pub denoising_range: f32,
    pub sh: [vk::ImageView; 4],
}
impl Frame {
    pub fn signals(&self) -> u32 {
        u32::from(self.sun_shadow)
            | (u32::from(self.ao) << 1)
            | (u32::from(self.lights) << 2)
            | (u32::from(self.gi) << 3)
    }
}
