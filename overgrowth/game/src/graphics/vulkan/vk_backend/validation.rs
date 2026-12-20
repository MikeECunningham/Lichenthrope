//! Khronos diagnostics. Keep driver-owned resources separate from game errors.
// SPDX-License-Identifier: Apache-2.0
use ash::vk;
use std::{
    ffi::{CStr, c_void},
    sync::atomic::{AtomicI32, AtomicU32, Ordering::Relaxed},
};

pub(super) static ERRORS: AtomicI32 = AtomicI32::new(0);
static SEEN: AtomicU32 = AtomicU32::new(0);
static RR_CLEARS: AtomicU32 = AtomicU32::new(0);

#[derive(Debug, PartialEq)]
enum Source {
    Loader,
    UnusedOutput,
    MissingOutput,
    ReconstructionClear,
    Renderer,
}

fn classify(id: &str, message: &str) -> Source {
    match id {
        "Loader Message" => Source::Loader,
        "Undefined-Value-ShaderOutputNotConsumed-DynamicRendering" => Source::UnusedOutput,
        "Undefined-Value-OutputNotWritten-DynamicRendering" => Source::MissingOutput,
        // 310.9.16 issues both commands *inside* one EvaluateFeature call.
        // A barrier on our inputs cannot synchronize an internal clear.
        // Never exempt a game image just because a dispatch mentions NGX.
        "SYNC-HAZARD-WRITE-AFTER-WRITE"
            if message.contains("vkCmdClearColorImage")
                && message.contains("[nv.ngx.dlssd.resource]")
                && message.contains("vkCmdPipelineBarrier[nv.ngx.dlssd.Evaluate]") =>
        {
            Source::ReconstructionClear
        }
        _ => Source::Renderer,
    }
}

pub(super) fn reset() {
    ERRORS.store(0, Relaxed);
    SEEN.store(0, Relaxed);
    RR_CLEARS.store(0, Relaxed);
}

pub(super) fn finish() {
    let count = RR_CLEARS.load(Relaxed);
    if count != 0 {
        report!(
            8,
            "Vulkan SDK diagnostics: {count} NVIDIA Ray Reconstruction internal clear hazards"
        );
    }
}

unsafe extern "system" fn callback(
    severity: vk::DebugUtilsMessageSeverityFlagsEXT,
    _: vk::DebugUtilsMessageTypeFlagsEXT,
    data: *const vk::DebugUtilsMessengerCallbackDataEXT<'_>,
    _: *mut c_void,
) -> vk::Bool32 {
    let Some(data) = (unsafe { data.as_ref() }) else {
        return vk::FALSE;
    };
    // The strings only live for this invocation. The callback can run on
    // other threads and must not borrow the queue or the window here.
    let name = |p: *const std::ffi::c_char| {
        if p.is_null() {
            c""
        } else {
            unsafe { CStr::from_ptr(p) }
        }
        .to_string_lossy()
    };
    let id = name(data.p_message_id_name);
    let message = name(data.p_message);
    match classify(&id, &message) {
        Source::Loader => report!(8, "Vulkan loader: {message}"),
        Source::ReconstructionClear => {
            if RR_CLEARS.fetch_add(1, Relaxed) == 0 {
                report!(8, "Vulkan SDK diagnostic {id}: {message}");
            }
        }
        issue @ (Source::UnusedOutput | Source::MissingOutput) => {
            let flag = 1 << issue as u32;
            if SEEN.fetch_or(flag, Relaxed) & flag == 0 {
                report!(4, "Vulkan GL shader output {id}: {message}");
            }
        }
        Source::Renderer => {
            let level = if severity.contains(vk::DebugUtilsMessageSeverityFlagsEXT::ERROR) {
                "error"
            } else {
                "warning"
            };
            match ERRORS.fetch_add(1, Relaxed) {
                0..=99 => report!(16, "Vulkan {level} {id}: {message}"),
                100 => report!(
                    16,
                    "Vulkan: further validation messages counted but not logged"
                ),
                _ => (),
            }
        }
    }
    vk::FALSE
}

pub(super) fn messenger() -> vk::DebugUtilsMessengerCreateInfoEXT<'static> {
    use vk::{
        DebugUtilsMessageSeverityFlagsEXT as Severity, DebugUtilsMessageTypeFlagsEXT as Category,
    };
    vk::DebugUtilsMessengerCreateInfoEXT::default()
        .message_severity(Severity::WARNING | Severity::ERROR)
        .message_type(Category::GENERAL | Category::VALIDATION | Category::PERFORMANCE)
        .pfn_user_callback(Some(callback))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sdk_calls_do_not_exempt_engine_images_or_shader_format_errors() {
        let kind = "SYNC-HAZARD-WRITE-AFTER-WRITE";
        let issue = "vkCmdClearColorImage writes to [nv.ngx.dlssd.resource] after vkCmdPipelineBarrier[nv.ngx.dlssd.Evaluate]";
        assert_eq!(classify(kind, issue), Source::ReconstructionClear);
        assert_eq!(
            classify(kind, &issue.replace("nv.ngx.dlssd.resource", "scene.color")),
            Source::Renderer
        );
        assert_eq!(
            classify("SYNC-HAZARD-WRITE-AFTER-READ", issue),
            Source::Renderer
        );
        assert_eq!(
            classify(
                "Undefined-Value-StorageImage-FormatMismatch-ImageView",
                "image"
            ),
            Source::Renderer
        );
    }
}
