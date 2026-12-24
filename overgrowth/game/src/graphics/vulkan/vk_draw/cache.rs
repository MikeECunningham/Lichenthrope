//! The render thread owns published pipelines. Workers only hold the
//! thread-safe driver cache until stop() joins them. Old draw commands keep
//! their pipelines until the recording fence signals.
// SPDX-License-Identifier: Apache-2.0
use super::{INFO, backend, factory::Job, pipeline::Key};
use ash::vk;
use std::{
    cell::RefCell,
    collections::HashMap,
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::Arc,
};

// Only pipeline state and renderer-generated IDs enter this hot lookup.
type Pipelines = HashMap<Key, vk::Pipeline, bevy_platform::hash::FixedHasher>;

thread_local! {
    static READY:RefCell<Pipelines>=RefCell::default();
    static DRIVER:RefCell<Option<Arc<Compiler>>>=const{RefCell::new(None)};
}

pub(super) struct Compiler {
    device: ash::Device,
    cache: vk::PipelineCache,
    path: PathBuf,
}

// Per Vulkan's cache header v1, fields are little endian regardless of
// the application's native word order. Never send another GPU's data.
fn compatible(data: &[u8], properties: &vk::PhysicalDeviceProperties) -> bool {
    let Some(header) = data.first_chunk::<32>() else {
        return false;
    };
    let word = |i: usize| u32::from_le_bytes(header[i..i + 4].try_into().unwrap());
    (32..=data.len()).contains(&(word(0) as usize))
        && word(4) == 1
        && word(8) == properties.vendor_id
        && word(12) == properties.device_id
        && header[16..] == properties.pipeline_cache_uuid
}

fn read(path: &Path, properties: &vk::PhysicalDeviceProperties) -> Option<Vec<u8>> {
    let mut file = fs::File::open(path).ok()?;
    let bytes = file.metadata().ok()?.len();
    if !(32..=256 * 1024 * 1024).contains(&bytes) {
        return None;
    }
    let mut data = vec![0u8; bytes as usize];
    file.read_exact(&mut data).ok()?;
    compatible(&data, properties).then_some(data)
}

impl Compiler {
    unsafe fn open() -> Self {
        let (device, properties) = backend::pipeline_support();
        let path = unsafe { super::pipeline_library().driver_cache() };
        let mut data = read(&path, &properties).unwrap_or_default();
        let load = |bytes: &[u8]| unsafe {
            device.create_pipeline_cache(
                &vk::PipelineCacheCreateInfo::default().initial_data(bytes),
                None,
            )
        };
        let cache = load(&data)
            .or_else(|_| {
                data.clear();
                load(&[])
            })
            .unwrap_or_default();
        let status = if cache == vk::PipelineCache::null() {
            "unavailable".to_owned()
        } else if data.is_empty() {
            "new".to_owned()
        } else {
            format!("{} KB from earlier runs", data.len() / 1024)
        };
        crate::logging::Line::new(INFO, b"__", b"vk_draw/cache.rs", line!() as i32)
            .bytes(b"Vulkan pipeline cache: ")
            .bytes(status.as_bytes())
            .newline();
        Self {
            device,
            cache,
            path,
        }
    }
    pub(super) unsafe fn build(&self, job: &Job) -> Option<vk::Pipeline> {
        unsafe { job.build(&self.device, self.cache) }
    }
    fn save(&self) {
        if self.cache != vk::PipelineCache::null()
            && let Ok(bytes) = unsafe { self.device.get_pipeline_cache_data(self.cache) }
            && !bytes.is_empty()
        {
            let _ = crate::internal::atomic_file::publish(&self.path, |out| out.write_all(&bytes));
        }
    }
}

pub(super) unsafe fn compiler() -> Arc<Compiler> {
    DRIVER.with_borrow_mut(|slot| {
        slot.get_or_insert_with(|| Arc::new(unsafe { Compiler::open() }))
            .clone()
    })
}
pub(super) fn get(key: &Key) -> Option<vk::Pipeline> {
    READY.with_borrow(|map| map.get(key).copied())
}
pub(super) fn count() -> u64 {
    READY.with_borrow(|map| map.len() as u64)
}

pub(super) unsafe fn insert(key: Key, object: vk::Pipeline) -> bool {
    let added = READY.with_borrow_mut(|map| {
        if let std::collections::hash_map::Entry::Vacant(slot) = map.entry(key) {
            slot.insert(object);
            true
        } else {
            false
        }
    });
    if !added {
        // A foreground request may have won the race to this key.
        unsafe {
            backend::retire(backend::Release::Pipeline(object));
        }
    }
    added
}
pub(super) fn save() {
    if let Some(driver) = DRIVER.with_borrow(Clone::clone) {
        driver.save();
    }
}

/// # Safety
/// Warm-up workers have joined. The device is still live.
pub(super) unsafe fn shutdown() {
    for (_, object) in READY.take() {
        unsafe {
            backend::retire(backend::Release::Pipeline(object));
        }
    }
    if let Some(driver) = DRIVER.take() {
        debug_assert_eq!(Arc::strong_count(&driver), 1);
        driver.save();
        if driver.cache != vk::PipelineCache::null() {
            unsafe {
                driver.device.destroy_pipeline_cache(driver.cache, None);
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cache_headers_are_device_and_driver_specific() {
        let props = vk::PhysicalDeviceProperties {
            vendor_id: 0x10de,
            device_id: 0x2468,
            pipeline_cache_uuid: [91; 16],
            ..Default::default()
        };
        let mut data = Vec::new();
        for v in [32, 1, props.vendor_id, props.device_id] {
            data.extend(v.to_le_bytes());
        }
        data.extend(props.pipeline_cache_uuid);
        assert!(compatible(&data, &props));
        for end in 0..32 {
            assert!(!compatible(&data[..end], &props));
        }
        for i in 0..32 {
            data[i] ^= 1;
            assert!(!compatible(&data, &props));
            data[i] ^= 1;
        }
    }
}
