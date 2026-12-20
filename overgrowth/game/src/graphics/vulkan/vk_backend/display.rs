//! Presentation waits on one semaphore per image. A command pool or a frame
//! number alone does not imply that the compositor has finished with an image.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
use super::{startup::Gpu, vk_gl};
use ash::vk::{
    self, AccessFlags2 as Access, Handle, ImageLayout as Layout, PipelineStageFlags2 as Stage,
    PresentModeKHR as Mode,
};
use lichenthrope_platform::window;
use std::{sync::Arc, time::Instant};
type Result<T> = std::result::Result<T, vk::Result>;

fn choose(vsync: bool, modes: &[Mode]) -> (Mode, &'static str) {
    if vsync && modes.contains(&Mode::FIFO_RELAXED) {
        (Mode::FIFO_RELAXED, "FIFO_RELAXED")
    } else if !vsync && modes.contains(&Mode::IMMEDIATE) {
        (Mode::IMMEDIATE, "IMMEDIATE")
    } else if !vsync && modes.contains(&Mode::MAILBOX) {
        (Mode::MAILBOX, "MAILBOX")
    } else {
        (Mode::FIFO, "FIFO")
    }
}

fn size_for(window: [i32; 2], caps: &vk::SurfaceCapabilitiesKHR) -> Option<vk::Extent2D> {
    let mut size = caps.current_extent;
    if size.width == u32::MAX {
        if window.iter().any(|&n| n <= 0) {
            return None;
        }
        let min = caps.min_image_extent;
        let max = caps.max_image_extent;
        size = vk::Extent2D {
            width: (window[0] as u32).clamp(min.width, max.width),
            height: (window[1] as u32).clamp(min.height, max.height),
        };
    }
    (size.width != 0 && size.height != 0).then_some(size)
}

fn format_for(formats: &[vk::SurfaceFormatKHR]) -> Option<vk::SurfaceFormatKHR> {
    let color_space = vk::ColorSpaceKHR::SRGB_NONLINEAR;
    for format in [vk::Format::B8G8R8A8_UNORM, vk::Format::R8G8B8A8_UNORM] {
        if formats.iter().any(|f| {
            f.format == vk::Format::UNDEFINED || f.format == format && f.color_space == color_space
        }) {
            return Some(vk::SurfaceFormatKHR {
                format,
                color_space,
            });
        }
    }
    formats.first().copied()
}

struct Chain {
    gpu: Arc<Gpu>,
    handle: vk::SwapchainKHR,
    extent: vk::Extent2D,
    images: Vec<vk::Image>,
    rendered: Vec<vk::Semaphore>,
    id: u64,
    vsync: bool,
    window: [i32; 2],
}
impl Drop for Chain {
    fn drop(&mut self) {
        // Rebuild and shutdown wait for device idle before replacing the chain.
        unsafe {
            for signal in self.rendered.drain(..) {
                self.gpu.device.destroy_semaphore(signal, None);
            }
            self.gpu.swap.destroy_swapchain(self.handle, None);
        }
    }
}
impl Chain {
    fn build(
        gpu: &Arc<Gpu>,
        window: [i32; 2],
        vsync: bool,
        old: vk::SwapchainKHR,
    ) -> Result<Option<Self>> {
        let (api, surface) = gpu.surface();
        let p = gpu.physical;
        let caps = unsafe { api.get_physical_device_surface_capabilities(p, surface)? };
        let Some(extent) = size_for(window, &caps) else {
            return Ok(None);
        };
        let formats = unsafe { api.get_physical_device_surface_formats(p, surface)? };
        let format = format_for(&formats).ok_or(vk::Result::ERROR_FORMAT_NOT_SUPPORTED)?;
        let modes = unsafe { api.get_physical_device_surface_present_modes(p, surface)? };
        let (mode, name) = choose(vsync, &modes);
        use vk::{CompositeAlphaFlagsKHR as Alpha, ImageUsageFlags as Usage};
        let usage = caps.supported_usage_flags
            & (Usage::COLOR_ATTACHMENT | Usage::TRANSFER_SRC | Usage::TRANSFER_DST);
        if !usage.contains(Usage::TRANSFER_DST) {
            return Err(vk::Result::ERROR_FORMAT_NOT_SUPPORTED);
        }
        let alpha = [
            Alpha::OPAQUE,
            Alpha::INHERIT,
            Alpha::PRE_MULTIPLIED,
            Alpha::POST_MULTIPLIED,
        ]
        .into_iter()
        .find(|&flag| caps.supported_composite_alpha.contains(flag))
        .ok_or(vk::Result::ERROR_FORMAT_NOT_SUPPORTED)?;
        let mut count = caps.min_image_count + 1;
        if caps.max_image_count != 0 {
            count = count.min(caps.max_image_count);
        }
        let info = vk::SwapchainCreateInfoKHR::default()
            .surface(surface)
            .min_image_count(count)
            .image_format(format.format)
            .image_color_space(format.color_space)
            .image_extent(extent)
            .image_array_layers(1)
            .image_usage(usage)
            .image_sharing_mode(vk::SharingMode::EXCLUSIVE)
            .pre_transform(caps.current_transform)
            .composite_alpha(alpha)
            .present_mode(mode)
            .clipped(true)
            .old_swapchain(old);
        let handle = unsafe { gpu.swap.create_swapchain(&info, None)? };
        let mut chain = Self {
            gpu: gpu.clone(),
            handle,
            extent,
            images: vec![],
            rendered: vec![],
            id: 0,
            vsync,
            window,
        };
        chain.images = unsafe { gpu.swap.get_swapchain_images(handle)? };
        for _ in &chain.images {
            chain.rendered.push(unsafe {
                gpu.device
                    .create_semaphore(&vk::SemaphoreCreateInfo::default(), None)?
            });
        }
        report!(
            4,
            "Vulkan swapchain: {}x{}, {} images, format {}, {name}{}",
            extent.width,
            extent.height,
            chain.images.len(),
            format.format.as_raw(),
            if gpu.wait.is_some() && vsync {
                ", paced by present wait"
            } else {
                ""
            }
        );
        Ok(Some(chain))
    }
}

#[derive(Clone, Copy)]
pub(super) struct Target {
    pub acquired: vk::Semaphore,
    pub rendered: vk::Semaphore,
    index: u32,
    image: vk::Image,
    size: vk::Extent2D,
}

impl Target {
    /// No borrow of the queue is held while legacy drawing requests its command buffer.
    pub unsafe fn fill(self, gpu: &Gpu, cmd: vk::CommandBuffer, frame: u32) {
        let region = vk::ImageSubresourceRange::default()
            .aspect_mask(vk::ImageAspectFlags::COLOR)
            .level_count(1)
            .layer_count(1);
        let barrier = |src, dst, read, write, old, new| {
            let image = vk::ImageMemoryBarrier2::default()
                .src_stage_mask(src)
                .dst_stage_mask(dst)
                .src_access_mask(read)
                .dst_access_mask(write)
                .old_layout(old)
                .new_layout(new)
                .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
                .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
                .image(self.image)
                .subresource_range(region);
            unsafe {
                gpu.device.cmd_pipeline_barrier2(
                    cmd,
                    &vk::DependencyInfo::default().image_memory_barriers(&[image]),
                )
            };
        };
        barrier(
            Stage::ALL_TRANSFER,
            Stage::ALL_TRANSFER,
            Access::empty(),
            Access::TRANSFER_WRITE,
            Layout::UNDEFINED,
            Layout::TRANSFER_DST_OPTIMAL,
        );
        if frame != 0 {
            vk_gl::vkgl_blit_to_swapchain(frame, self.image, self.size.width, self.size.height);
        } else {
            let black = vk::ClearColorValue {
                float32: [0., 0., 0., 1.],
            };
            unsafe {
                gpu.device.cmd_clear_color_image(
                    cmd,
                    self.image,
                    Layout::TRANSFER_DST_OPTIMAL,
                    &black,
                    &[region],
                );
            }
        }
        barrier(
            Stage::ALL_TRANSFER,
            Stage::NONE,
            Access::TRANSFER_WRITE,
            Access::empty(),
            Layout::TRANSFER_DST_OPTIMAL,
            Layout::PRESENT_SRC_KHR,
        );
    }
}

pub(super) struct Display {
    chain: Option<Chain>,
    pub vsync: bool,
    stale: bool,
    pub presented: u64,
}

impl Display {
    pub fn new(gpu: &Arc<Gpu>, vsync: bool) -> Result<Self> {
        let size = window::with(|w| w.size());
        let chain = Chain::build(gpu, size, vsync, vk::SwapchainKHR::null())?;
        Ok(Self {
            chain,
            stale: false,
            vsync,
            presented: 0,
        })
    }
    pub fn acquire(&mut self, gpu: &Arc<Gpu>, acquired: vk::Semaphore) -> Result<Option<Target>> {
        let (window, minimized) = window::with(|w| (w.size(), w.flags() & 64 != 0));
        if minimized || window.iter().any(|&i| i <= 0) {
            return Ok(None);
        }
        if self.stale
            || self
                .chain
                .as_ref()
                .is_none_or(|c| c.window != window || c.vsync != self.vsync)
        {
            let old = self
                .chain
                .as_ref()
                .map_or(vk::SwapchainKHR::null(), |c| c.handle);
            if !old.is_null() {
                unsafe { gpu.device.device_wait_idle()? };
            }
            self.chain = Chain::build(gpu, window, self.vsync, old)?;
            self.stale = false;
        }
        let Some(chain) = &self.chain else {
            return Ok(None);
        };
        match unsafe {
            gpu.swap
                .acquire_next_image(chain.handle, u64::MAX, acquired, vk::Fence::null())
        } {
            Ok((index, suboptimal)) => {
                self.stale = suboptimal;
                Ok(Some(Target {
                    acquired,
                    rendered: chain.rendered[index as usize],
                    index,
                    image: chain.images[index as usize],
                    size: chain.extent,
                }))
            }
            Err(vk::Result::ERROR_OUT_OF_DATE_KHR) => {
                self.stale = true;
                Ok(None)
            }
            Err(e) => Err(e),
        }
    }
    pub fn show(&mut self, target: Target) -> Result<f64> {
        let chain = self.chain.as_mut().expect("acquired swapchain");
        let gpu = &chain.gpu;
        chain.id += 1;
        let mut present_id =
            vk::PresentIdKHR::default().present_ids(std::slice::from_ref(&chain.id));
        let mut info = vk::PresentInfoKHR::default()
            .swapchains(std::slice::from_ref(&chain.handle))
            .wait_semaphores(std::slice::from_ref(&target.rendered))
            .image_indices(std::slice::from_ref(&target.index));
        if gpu.wait.is_some() {
            info = info.push_next(&mut present_id);
        }
        let mut delay = 0.;
        match unsafe { gpu.swap.queue_present(gpu.queue, &info) } {
            Ok(suboptimal) => {
                self.stale |= suboptimal;
                if let Some(wait) = &gpu.wait
                    && self.vsync
                    && chain.id > 2
                {
                    let start = Instant::now();
                    // IDs belong to this swapchain. A resize restarts numbering.
                    match unsafe { wait.wait_for_present(chain.handle, chain.id - 2, 100_000_000) }
                    {
                        Ok(()) | Err(vk::Result::TIMEOUT) => (),
                        Err(vk::Result::ERROR_OUT_OF_DATE_KHR) => self.stale = true,
                        Err(e) => return Err(e),
                    }
                    delay = start.elapsed().as_secs_f64() * 1e3;
                }
            }
            Err(vk::Result::ERROR_OUT_OF_DATE_KHR) => self.stale = true,
            Err(e) => return Err(e),
        }
        self.presented += 1;
        Ok(delay)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pacing_follows_the_driver_and_the_user() {
        let all = [Mode::IMMEDIATE, Mode::FIFO_RELAXED, Mode::MAILBOX];
        assert!(choose(true, &all).0 == Mode::FIFO_RELAXED);
        assert!(choose(false, &all).0 == Mode::IMMEDIATE);
        assert!(choose(false, &all[1..]).0 == Mode::MAILBOX);
        assert!(choose(true, &all[2..]).0 == Mode::FIFO);
    }
    #[test]
    fn extent_defers_minimized_windows_and_clamps_variable_surfaces() {
        let mut caps = vk::SurfaceCapabilitiesKHR::default();
        assert!(size_for([800, 600], &caps).is_none());
        caps.current_extent = vk::Extent2D {
            width: u32::MAX,
            height: u32::MAX,
        };
        caps.min_image_extent = vk::Extent2D {
            width: 16,
            height: 16,
        };
        caps.max_image_extent = vk::Extent2D {
            width: 4096,
            height: 4096,
        };
        assert!(size_for([0, 900], &caps).is_none());
        let extent = size_for([5000, 9], &caps).unwrap();
        assert_eq!([extent.width, extent.height], [4096, 16]);
    }
    #[test]
    fn prefer_native_linear_color_transfer_but_obey_exotic_surfaces() {
        use vk::Format as F;
        let srgb = |f| {
            vk::SurfaceFormatKHR::default()
                .format(f)
                .color_space(vk::ColorSpaceKHR::SRGB_NONLINEAR)
        };
        for (formats, expected) in [
            (
                vec![srgb(F::R8G8B8A8_UNORM), srgb(F::B8G8R8A8_UNORM)],
                F::B8G8R8A8_UNORM,
            ),
            (vec![srgb(F::UNDEFINED)], F::B8G8R8A8_UNORM),
            (vec![srgb(F::R16G16B16A16_SFLOAT)], F::R16G16B16A16_SFLOAT),
        ] {
            assert!(format_for(&formats).unwrap().format == expected);
        }
    }
}
