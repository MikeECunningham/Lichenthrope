//! Resolve exactly the extensions requested by the installed runtime. Keep SDK
//! search paths alive and independent of the process working directory.
// SPDX-License-Identifier: Apache-2.0
use super::api::*;
use crate::internal::{config::lookup, filesystem};
use ash::vk;
use lichenthrope_storage::OsStrExt;
use std::{
    ffi::{CStr, CString, OsStr, c_char},
    path::Path,
    ptr,
};

fn wide(text: &str) -> Box<[u32]> {
    text.chars().map(u32::from).chain([0]).collect()
}

extern "C" fn log(message: *const c_char, _level: u32, component: u32) {
    if message.is_null() {
        return;
    }
    let text = unsafe { CStr::from_ptr(message) }.to_string_lossy();
    use std::io::Write;
    let _ = writeln!(
        std::io::stderr().lock(),
        "NGX[{component}]: {}",
        text.trim_end()
    );
}

pub(super) struct Environment {
    _runtime: Box<[u32]>,
    _paths: Box<[*const u32; 1]>,
    pub data: Box<[u32]>,
    pub common: Box<Common>,
}
impl Environment {
    pub(super) unsafe fn local() -> Self {
        let runtime = wide(env!("LICH_DLSS_LIBRARY_DIR"));
        let paths = Box::new([runtime.as_ptr()]);
        let base = Path::new(OsStr::from_bytes(filesystem::write_dir().to_bytes()));
        let data = wide(&base.to_string_lossy());
        let debug = unsafe { lookup::boolean("dlss_log") };
        let common = Box::new(Common {
            directories: paths.as_ptr(),
            count: 1,
            reserved: ptr::null_mut(),
            log: if debug { Some(log) } else { None },
            level: u32::from(debug),
            exclusive: false,
        });
        Self {
            _runtime: runtime,
            _paths: paths,
            data,
            common,
        }
    }
    fn request(&self, feature: u32) -> Discovery {
        Discovery {
            version: key::API_VERSION,
            feature,
            id_type: IDENTIFIER_PROJECT,
            project: PROJECT.as_ptr(),
            engine: CUSTOM,
            engine_version: ENGINE.as_ptr(),
            data: self.data.as_ptr(),
            common: &*self.common,
        }
    }
}

pub(super) unsafe fn extensions(
    device: Option<(vk::Instance, vk::PhysicalDevice)>,
    available: &[vk::ExtensionProperties],
) -> Vec<CString> {
    let mut extra = Vec::<CString>::new();
    let env = unsafe { Environment::local() };
    for feature in [UPSCALE, RECONSTRUCT] {
        let request = env.request(feature);
        let mut count = 0;
        let mut requirements = ptr::null_mut();
        let result = unsafe {
            match device {
                None => NVSDK_NGX_VULKAN_GetFeatureInstanceExtensionRequirements(
                    &request,
                    &mut count,
                    &mut requirements,
                ),
                Some((i, p)) => NVSDK_NGX_VULKAN_GetFeatureDeviceExtensionRequirements(
                    i,
                    p,
                    &request,
                    &mut count,
                    &mut requirements,
                ),
            }
        };
        if let Err(e) = check(result, "extension discovery") {
            eprintln!("DLSS feature {feature}: {e}");
            continue;
        }
        if count == 0 || count > 4096 || requirements.is_null() {
            continue;
        }
        for name in unsafe { std::slice::from_raw_parts(requirements, count as usize) } {
            let Ok(name) = name.extension_name_as_c_str() else {
                continue;
            };
            if !available
                .iter()
                .any(|p| p.extension_name_as_c_str() == Ok(name))
            {
                continue;
            }
            if !extra.iter().any(|item| item.as_c_str() == name) {
                extra.push(name.to_owned());
            }
        }
    }
    extra
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn linux_paths_use_wide_characters_with_a_terminator() {
        assert_eq!(*wide("雪🐇"), [0x96ea, 0x1f407, 0]);
    }
}
