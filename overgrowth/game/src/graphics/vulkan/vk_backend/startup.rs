//! Instance, surface and device ownership. The surface is created for the
//! winit window on the main thread. Driver names are only borrowed for create.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
use super::{validation, vk_mem_alloc, vk_ngx};
use crate::graphics::drivers;
use ash::{ext, khr, vk, vk::Handle};
use lichenthrope_platform::window;
use std::{ffi::CStr, sync::Arc};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn version(v: u32) -> String {
    format!(
        "{}.{}.{}",
        vk::api_version_major(v),
        vk::api_version_minor(v),
        vk::api_version_patch(v)
    )
}
fn description(p: &vk::PhysicalDeviceProperties) -> String {
    let d = p.driver_version;
    let driver = if p.vendor_id == 0x10de {
        format!(
            "{}.{}.{}.{}",
            (d >> 22) & 1023,
            (d >> 14) & 255,
            (d >> 6) & 255,
            d & 63
        )
    } else {
        version(d)
    };
    let name = p
        .device_name_as_c_str()
        .unwrap_or(c"Unknown GPU")
        .to_string_lossy();
    format!("{name}, driver {driver}, Vulkan {}", version(p.api_version))
}

fn has(list: &[vk::ExtensionProperties], name: &CStr) -> bool {
    list.iter()
        .any(|item| item.extension_name_as_c_str() == Ok(name))
}

fn extend<'a>(names: &mut Vec<&'a CStr>, additions: impl IntoIterator<Item = &'a CStr>) {
    for name in additions {
        if !names.contains(&name) {
            names.push(name)
        }
    }
}

struct Instance {
    raw: ash::Instance,
    surface_api: khr::surface::Instance,
    surface: vk::SurfaceKHR,
    debug: Option<(ext::debug_utils::Instance, vk::DebugUtilsMessengerEXT)>,
    labels: bool,
}

impl Drop for Instance {
    fn drop(&mut self) {
        // All device and queue objects have gone away before the surface.
        unsafe {
            if !self.surface.is_null() {
                self.surface_api.destroy_surface(self.surface, None);
            }
            if let Some((api, messenger)) = &self.debug {
                api.destroy_debug_utils_messenger(*messenger, None);
            }
            self.raw.destroy_instance(None);
        }
        validation::finish();
    }
}

impl Instance {
    unsafe fn open(level: i32) -> Result<Self> {
        validation::reset();
        let entry = drivers::entry().ok_or("Vulkan loader not installed")?;
        let loader =
            unsafe { entry.try_enumerate_instance_version()? }.unwrap_or(vk::API_VERSION_1_0);
        if loader < vk::API_VERSION_1_3 {
            return Err(format!("Vulkan loader {} predates 1.3", version(loader)).into());
        }
        let available = unsafe { entry.enumerate_instance_extension_properties(None)? };
        let required =
            window::with(|d| d.extensions()).ok_or("no Vulkan surface for this display")?;
        let mut names: Vec<_> = required
            .iter()
            .map(|&s| unsafe { CStr::from_ptr(s) })
            .collect();
        let labels = has(&available, ext::debug_utils::NAME);
        if labels {
            extend(&mut names, [ext::debug_utils::NAME]);
        }
        let mut layers = Vec::new();
        let layer = c"VK_LAYER_KHRONOS_validation";
        let mut configure = false;
        let ngx = unsafe { vk_ngx::vk_ngx_requested() };
        if level > 0 {
            if unsafe { entry.enumerate_instance_layer_properties()? }
                .iter()
                .any(|p| p.layer_name_as_c_str() == Ok(layer))
            {
                layers.push(layer.as_ptr());
                if level > 1 || ngx {
                    let available =
                        unsafe { entry.enumerate_instance_extension_properties(Some(layer))? };
                    configure = has(&available, ext::validation_features::NAME);
                    if configure {
                        extend(&mut names, [ext::validation_features::NAME]);
                    }
                }
            } else {
                report!(
                    8,
                    "Vulkan validation requested but VK_LAYER_KHRONOS_validation is missing"
                );
            }
        }
        let extra = unsafe { vk_ngx::extensions(None, &available) };
        extend(&mut names, extra.iter().map(|s| s.as_c_str()));
        let names: Vec<_> = names.iter().map(|s| s.as_ptr()).collect();
        let app = vk::ApplicationInfo::default()
            .application_name(c"Lichenthrope")
            .engine_name(c"Bevy / Lichenthrope")
            .application_version(1)
            .engine_version(1)
            .api_version(vk::API_VERSION_1_3);
        let mut info = vk::InstanceCreateInfo::default()
            .application_info(&app)
            .enabled_extension_names(&names)
            .enabled_layer_names(&layers);
        let mut options = vk::ValidationFeaturesEXT::default();
        let mut messenger = validation::messenger();
        if configure {
            if level > 1 {
                options = options.enabled_validation_features(&[
                    vk::ValidationFeatureEnableEXT::SYNCHRONIZATION_VALIDATION,
                ]);
            }
            // NGX uses driver image handles directly. Keep sync checks active.
            if ngx {
                options = options.disabled_validation_features(&[
                    vk::ValidationFeatureDisableEXT::UNIQUE_HANDLES,
                ]);
            }
            info = info.push_next(&mut options);
        }
        if !layers.is_empty() && labels {
            info = info.push_next(&mut messenger);
        }
        let raw = unsafe { entry.create_instance(&info, None)? };
        let mut instance = Instance {
            surface_api: khr::surface::Instance::new(entry, &raw),
            surface: vk::SurfaceKHR::null(),
            raw,
            debug: None,
            labels,
        };
        if !layers.is_empty() && labels {
            let debug = ext::debug_utils::Instance::new(entry, &instance.raw);
            let handle =
                unsafe { debug.create_debug_utils_messenger(&validation::messenger(), None)? };
            instance.debug = Some((debug, handle));
        }
        let checks = if layers.is_empty() {
            "no validation layer"
        } else if configure && level > 1 {
            "validation layer with synchronization checks"
        } else {
            "validation layer"
        };
        report!(
            4,
            "Vulkan instance: loader {}, {checks}{}",
            version(loader),
            if configure && ngx {
                " (no handle wrapping: DLSS)"
            } else {
                ""
            }
        );
        instance.surface = window::with(|desktop| unsafe { desktop.surface(entry, &instance.raw) })
            .ok_or("could not create the window surface")?;
        Ok(instance)
    }

    fn pick(&self) -> Result<Adapter> {
        let mut best = None;
        let mut rank = 0;
        for physical in unsafe { self.raw.enumerate_physical_devices()? } {
            let p = unsafe { self.raw.get_physical_device_properties(physical) };
            let score = match p.device_type {
                vk::PhysicalDeviceType::DISCRETE_GPU => 3,
                vk::PhysicalDeviceType::INTEGRATED_GPU => 2,
                _ => 1,
            };
            if score <= rank {
                continue;
            }
            match self.check(physical, p) {
                Ok(adapter) => {
                    best = Some(adapter);
                    rank = score;
                }
                Err(e) => report!(4, "Vulkan: skipping {} ({e})", description(&p)),
            }
        }
        best.ok_or_else(|| "No suitable Vulkan 1.3 graphics and presentation queue".into())
    }

    fn check(
        &self,
        physical: vk::PhysicalDevice,
        properties: vk::PhysicalDeviceProperties,
    ) -> Result<Adapter> {
        if properties.api_version < vk::API_VERSION_1_3 {
            return Err("Vulkan 1.3 required".into());
        }
        let extensions = unsafe { self.raw.enumerate_device_extension_properties(physical)? };
        for name in [khr::swapchain::NAME, khr::push_descriptor::NAME] {
            if !has(&extensions, name) {
                return Err(format!("missing {}", name.to_string_lossy()).into());
            }
        }
        let mut v12 = vk::PhysicalDeviceVulkan12Features::default();
        let mut v13 = vk::PhysicalDeviceVulkan13Features::default();
        unsafe {
            self.raw.get_physical_device_features2(
                physical,
                &mut vk::PhysicalDeviceFeatures2::default()
                    .push_next(&mut v12)
                    .push_next(&mut v13),
            )
        };
        if v13.dynamic_rendering == 0 || v13.synchronization2 == 0 || v12.timeline_semaphore == 0 {
            return Err(
                "missing dynamic rendering, synchronization2 or timeline semaphores".into(),
            );
        }
        for (i, queue) in unsafe {
            self.raw
                .get_physical_device_queue_family_properties(physical)
        }
        .iter()
        .enumerate()
        {
            if queue
                .queue_flags
                .contains(vk::QueueFlags::GRAPHICS | vk::QueueFlags::COMPUTE)
                && unsafe {
                    self.surface_api.get_physical_device_surface_support(
                        physical,
                        i as u32,
                        self.surface,
                    )?
                }
            {
                return Ok(Adapter {
                    physical,
                    properties,
                    extensions,
                    family: i as u32,
                    timestamp_bits: queue.timestamp_valid_bits,
                });
            }
        }
        Err("no graphics/compute queue for this display".into())
    }
}

struct Adapter {
    physical: vk::PhysicalDevice,
    properties: vk::PhysicalDeviceProperties,
    family: u32,
    extensions: Vec<vk::ExtensionProperties>,
    timestamp_bits: u32,
}

/// Immutable for the lifetime of a render device. Pipeline workers may read
/// this concurrently, but submissions stay on the graphics owner thread.
pub(super) struct Gpu {
    instance: Instance,
    pub device: ash::Device,
    pub queue: vk::Queue,
    pub family: u32,
    pub swap: khr::swapchain::Device,
    pub push: khr::push_descriptor::Device,
    pub wait: Option<khr::present_wait::Device>,
    pub labels: Option<ext::debug_utils::Device>,
    pub acceleration: Option<khr::acceleration_structure::Device>,
    pub physical: vk::PhysicalDevice,
    pub properties: vk::PhysicalDeviceProperties,
    pub features: vk::PhysicalDeviceFeatures,
    pub timestamp_bits: u32,
    pub max_push_descriptors: u32,
    pub depth_resolve_modes: vk::ResolveModeFlags,
    pub position_fetch: bool,
    pub budget: bool,
    pub description: String,
    pub pool: Option<Box<vk_mem_alloc::Pool>>,
}

impl Drop for Gpu {
    fn drop(&mut self) {
        // The pool can call the device during destruction. The last owning
        // reference is dropped only after shutdown hooks and GPU retirement.
        drop(self.pool.take());
        unsafe { self.device.destroy_device(None) };
    }
}

impl Gpu {
    pub(super) fn scratch_alignment(&self) -> u64 {
        let mut limits = vk::PhysicalDeviceAccelerationStructurePropertiesKHR::default();
        let mut properties = vk::PhysicalDeviceProperties2::default().push_next(&mut limits);
        unsafe {
            self.instance
                .raw
                .get_physical_device_properties2(self.physical, &mut properties)
        };
        u64::from(limits.min_acceleration_structure_scratch_offset_alignment).max(1)
    }

    pub(super) fn format_features(&self, format: vk::Format) -> vk::FormatFeatureFlags {
        unsafe {
            self.instance
                .raw
                .get_physical_device_format_properties(self.physical, format)
        }
        .optimal_tiling_features
    }

    pub fn surface(&self) -> (&khr::surface::Instance, vk::SurfaceKHR) {
        (&self.instance.surface_api, self.instance.surface)
    }

    pub unsafe fn open(level: i32) -> Result<Arc<Self>> {
        let instance = unsafe { Instance::open(level)? };
        let Adapter {
            physical,
            properties,
            family,
            extensions,
            timestamp_bits,
        } = instance.pick()?;
        let api = &instance.raw;
        let available = |s: &CStr| has(&extensions, s);
        let mut names = vec![khr::swapchain::NAME, khr::push_descriptor::NAME];
        let budget = available(ext::memory_budget::NAME);
        if budget {
            names.push(ext::memory_budget::NAME);
        }
        let mut flags11 = vk::PhysicalDeviceVulkan11Features::default();
        let mut flags12 = vk::PhysicalDeviceVulkan12Features::default();
        let mut flags13 = vk::PhysicalDeviceVulkan13Features::default();
        let mut id = vk::PhysicalDevicePresentIdFeaturesKHR::default();
        let mut wait = vk::PhysicalDevicePresentWaitFeaturesKHR::default();
        let mut accel = vk::PhysicalDeviceAccelerationStructureFeaturesKHR::default();
        let mut rays = vk::PhysicalDeviceRayQueryFeaturesKHR::default();
        let mut fetch = vk::PhysicalDeviceRayTracingPositionFetchFeaturesKHR::default();
        let can_wait = available(khr::present_id::NAME) && available(khr::present_wait::NAME);
        let ray_names = [
            khr::acceleration_structure::NAME,
            khr::ray_query::NAME,
            khr::deferred_host_operations::NAME,
        ];
        let can_ray = ray_names.iter().all(|s| available(s))
            && !unsafe { crate::internal::config::lookup::boolean("vk_no_ray_tracing") };
        let can_fetch = can_ray && available(khr::ray_tracing_position_fetch::NAME);
        let mut support = vk::PhysicalDeviceFeatures2::default()
            .push_next(&mut flags11)
            .push_next(&mut flags12)
            .push_next(&mut flags13);
        if can_wait {
            support = support.push_next(&mut id).push_next(&mut wait);
        }
        if can_ray {
            support = support.push_next(&mut accel).push_next(&mut rays);
        }
        if can_fetch {
            support = support.push_next(&mut fetch);
        }
        unsafe { api.get_physical_device_features2(physical, &mut support) };
        let supported = support.features;
        macro_rules! enable {
            ($ty:ident,$flags:ident,$($name:ident),+ $(,)?)=>{
                vk::$ty{$($name:$flags.$name,)+..Default::default()}
            };
        }
        let features = enable!(
            PhysicalDeviceFeatures,
            supported,
            sampler_anisotropy,
            texture_compression_bc,
            image_cube_array,
            independent_blend,
            fill_mode_non_solid,
            wide_lines,
            large_points,
            depth_clamp,
            depth_bias_clamp,
            sample_rate_shading,
            shader_clip_distance,
            occlusion_query_precise,
            multi_draw_indirect,
            draw_indirect_first_instance,
            geometry_shader,
            shader_int16,
            shader_storage_image_read_without_format,
            shader_storage_image_write_without_format
        );
        let mut v11 = enable!(
            PhysicalDeviceVulkan11Features,
            flags11,
            shader_draw_parameters,
            storage_buffer16_bit_access,
            uniform_and_storage_buffer16_bit_access
        );
        let mut v12 = enable!(
            PhysicalDeviceVulkan12Features,
            flags12,
            timeline_semaphore,
            host_query_reset,
            buffer_device_address,
            shader_float16,
            shader_storage_buffer_array_non_uniform_indexing,
            shader_sampled_image_array_non_uniform_indexing,
            shader_storage_image_array_non_uniform_indexing
        );
        let mut v13 = enable!(
            PhysicalDeviceVulkan13Features,
            flags13,
            dynamic_rendering,
            synchronization2,
            subgroup_size_control,
            compute_full_subgroups
        );
        let pacing = can_wait && id.present_id != 0 && wait.present_wait != 0;
        let address = v12.buffer_device_address != 0;
        let tracing = can_ray
            && address
            && accel.acceleration_structure != 0
            && rays.ray_query != 0
            && flags12.runtime_descriptor_array != 0
            && flags12.descriptor_binding_partially_bound != 0
            && flags12.descriptor_binding_sampled_image_update_after_bind != 0
            && flags12.descriptor_binding_update_unused_while_pending != 0
            && flags12.shader_sampled_image_array_non_uniform_indexing != 0;
        let position_fetch = tracing && can_fetch && fetch.ray_tracing_position_fetch != 0;
        let mut chosen = vk::PhysicalDeviceFeatures2::default()
            .features(features)
            .push_next(&mut v11)
            .push_next(&mut v13);
        // Never recycle the driver's query chain as a device enable chain.
        let mut id = vk::PhysicalDevicePresentIdFeaturesKHR::default().present_id(true);
        let mut wait = vk::PhysicalDevicePresentWaitFeaturesKHR::default().present_wait(true);
        if pacing {
            names.extend([khr::present_id::NAME, khr::present_wait::NAME]);
            chosen = chosen.push_next(&mut id).push_next(&mut wait);
        }
        let mut accel = vk::PhysicalDeviceAccelerationStructureFeaturesKHR::default()
            .acceleration_structure(true);
        let mut rays = vk::PhysicalDeviceRayQueryFeaturesKHR::default().ray_query(true);
        let mut fetch = vk::PhysicalDeviceRayTracingPositionFetchFeaturesKHR::default()
            .ray_tracing_position_fetch(true);
        if tracing {
            names.extend(ray_names);
            v12 = v12
                .runtime_descriptor_array(true)
                .descriptor_binding_partially_bound(true)
                .descriptor_binding_sampled_image_update_after_bind(true)
                .descriptor_binding_update_unused_while_pending(true);
            chosen = chosen.push_next(&mut accel).push_next(&mut rays);
            if position_fetch {
                names.push(khr::ray_tracing_position_fetch::NAME);
                chosen = chosen.push_next(&mut fetch);
            }
        }
        chosen = chosen.push_next(&mut v12);
        let extra = if properties.vendor_id == 0x10de {
            unsafe { vk_ngx::extensions(Some((api.handle(), physical)), &extensions) }
        } else {
            vec![]
        };
        extend(&mut names, extra.iter().map(|s| s.as_c_str()));
        let extensions: Vec<_> = names.iter().map(|n| n.as_ptr()).collect();
        let mut push = vk::PhysicalDevicePushDescriptorPropertiesKHR::default();
        let mut resolve = vk::PhysicalDeviceDepthStencilResolveProperties::default();
        unsafe {
            api.get_physical_device_properties2(
                physical,
                &mut vk::PhysicalDeviceProperties2::default()
                    .push_next(&mut push)
                    .push_next(&mut resolve),
            )
        };
        let queues = [vk::DeviceQueueCreateInfo::default()
            .queue_family_index(family)
            .queue_priorities(&[1.])];
        let info = vk::DeviceCreateInfo::default()
            .queue_create_infos(&queues)
            .enabled_extension_names(&extensions)
            .push_next(&mut chosen);
        let device = unsafe { api.create_device(physical, &info, None)? };
        let mut gpu = Self {
            queue: unsafe { device.get_device_queue(family, 0) },
            family,
            swap: khr::swapchain::Device::new(api, &device),
            push: khr::push_descriptor::Device::new(api, &device),
            wait: pacing.then(|| khr::present_wait::Device::new(api, &device)),
            labels: instance
                .labels
                .then(|| ext::debug_utils::Device::new(api, &device)),
            acceleration: tracing.then(|| khr::acceleration_structure::Device::new(api, &device)),
            device,
            instance,
            physical,
            properties,
            features,
            timestamp_bits,
            max_push_descriptors: push.max_push_descriptors,
            depth_resolve_modes: resolve.supported_depth_resolve_modes
                | vk::ResolveModeFlags::SAMPLE_ZERO,
            position_fetch,
            budget,
            description: description(&properties),
            pool: None,
        };
        gpu.pool = Some(
            unsafe {
                vk_mem_alloc::create(&gpu.instance.raw, physical, &gpu.device, address, budget)
            }
            .ok_or("device memory allocator unavailable")?,
        );
        Ok(Arc::new(gpu))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn duplicate_runtime_names_are_removed_by_value() {
        let owned = c"VK_KHR_x".to_owned();
        let mut names = vec![c"VK_KHR_x"];
        extend(&mut names, [owned.as_c_str(), c"VK_KHR_y"]);
        assert_eq!(names, [c"VK_KHR_x", c"VK_KHR_y"]);
    }
}
