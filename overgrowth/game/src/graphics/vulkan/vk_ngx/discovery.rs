// SPDX-License-Identifier: Apache-2.0
use super::api::{RECONSTRUCT, UPSCALE};
pub(super) use super::ngx::discovery::Environment;
use crate::internal::{config::lookup, filesystem};
use ash::vk;
use lichenthrope_storage::OsStrExt;
use std::{
    ffi::{CString, OsStr},
    path::Path,
};

impl Environment {
    pub(super) unsafe fn local() -> Self {
        let data = Path::new(OsStr::from_bytes(filesystem::write_dir().to_bytes()));
        Self::new(data, unsafe { lookup::boolean("dlss_log") })
    }
}

pub(super) unsafe fn extensions(
    device: Option<(vk::Instance, vk::PhysicalDevice)>,
    available: &[vk::ExtensionProperties],
) -> Vec<CString> {
    unsafe {
        super::ngx::discovery::extensions(
            &Environment::local(),
            &[UPSCALE, RECONSTRUCT],
            device,
            available,
        )
    }
}
