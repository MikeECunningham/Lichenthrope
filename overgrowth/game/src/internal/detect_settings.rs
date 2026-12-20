//! Internal/detect_settings from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: detect_settings.cpp
//      Developer: Wolfire Games LLC
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
//
//   Copyright 2022 Wolfire Games LLC
//
//   Licensed under the Apache License, Version 2.0 (the "License");
//   you may not use this file except in compliance with the License.
//   You may obtain a copy of the License at
//
//       http://www.apache.org/licenses/LICENSE-2.0
//
//   Unless required by applicable law or agreed to in writing, software
//   distributed under the License is distributed on an "AS IS" BASIS,
//   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//   See the License for the specific language governing permissions and
//   limitations under the License.
//
//-----------------------------------------------------------------------------

#[rustfmt::skip]
#[path = "bindings/detect_settings.rs"]
mod ffi;
use crate::{Storage, c_text};

const INFO: u32 = 4u32;

// DetectAndSetOpenGLFeatureRestrictions
pub(crate) unsafe extern "C" fn detect_and_set_open_gl_feature_restrictions() {
    unsafe {
        if ffi::has_hardware_s3_tc_support() {
            {
                crate::logging::Line::new(INFO, b"__", b"detect_settings.cpp", 37)
                    .bytes(b"Verified support for S3TC DXT5 compressed textures")
                    .newline();
            }
            *ffi::global_g_s3tc_dxt5_support().cast::<bool>() = true;
        } else {
            {
                crate::logging::Line::new(INFO, b"__", b"detect_settings.cpp", 40)
                    .bytes(b"Could not Verify support for S3TC DXT5 compressed textures, disabling compressed texture loads.")
                    .newline();
            }
            *ffi::global_g_s3tc_dxt5_support().cast::<bool>() = false;
        }
    }
}

// DetectAndSetSettings
pub(crate) unsafe extern "C" fn detect_and_set_settings() {
    unsafe {
        {
            crate::logging::Line::new(INFO, b"__", b"detect_settings.cpp", 46)
                .bytes(b"Detecting hardware and setting graphics settings to match hardware")
                .newline();
        }
        let gfx_int_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map)));
        let gfx_int = gfx_int_storage.create(|dst| {
            ffi::get_hardware_limitations_int(dst);
        });
        // Disable reflections if we don't have enough image units to allow it to fit.
        if {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *(ffi::map_at(
                gfx_int,
                tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"GL_MAX_TEXTURE_IMAGE_UNITS"));
                }),
            ))
            .cast::<i32>()
                <= 16i32
        } {
            *ffi::global_g_no_reflection_capture().cast::<bool>() = true;
            ffi::string_variant_assign(
                ffi::config_get_ref(ffi::global_config(), c_text(c"no_reflection_capture")),
                true,
            );
            {
                crate::logging::Line::new(INFO, b"__", b"detect_settings.cpp", 52)
                    .bytes(b"Limited texture samplers, disabling reflection capture")
                    .newline();
            }
        } else {
            {
                crate::logging::Line::new(INFO, b"__", b"detect_settings.cpp", 54)
                    .bytes(b"Sufficient amount of samplers to support all features.")
                    .newline();
            }
        }
    }
}
