// SPDX-License-Identifier: Apache-2.0
//! All driver symbols are scoped to the active graphics API. The render
//! thread publishes them before workers are started, and recreates them
//! only after the old device is drained. Never cache driver addresses
//! across context changes.
use std::{cell::RefCell, ffi::CStr, sync::OnceLock};

// The registry-generated table is per context. A second window on
// another thread cannot see a stale address from this one.
#[allow(
    non_snake_case,
    non_camel_case_types,
    unsafe_op_in_unsafe_fn,
    clippy::all
)]
pub(crate) mod api {
    include!(concat!(env!("OUT_DIR"), "/gl.rs"));
}

thread_local! { static GL: RefCell<Option<api::Gl>> = const { RefCell::new(None) }; }

#[inline]
pub(crate) fn gl<R>(f: impl FnOnce(&api::Gl) -> R) -> R {
    GL.with_borrow(|g| f(g.as_ref().expect("current OpenGL context")))
}

pub(super) fn gl_current() -> bool {
    GL.try_with(|slot| slot.borrow().is_some()).unwrap_or(false)
}

pub(crate) fn detach_gl() {
    GL.set(None);
    set_gl_features((0, 0), &Default::default());
}

/// The window has made its desktop GL context current on this thread.
/// Query capabilities directly from that context before publishing it.
pub(crate) unsafe fn attach_gl() -> bool {
    use std::ffi::CString;
    let context = api::Gl::load_with(|name| {
        let symbol = CString::new(name).expect("registry symbol");
        lichenthrope_platform::window::with(|w| w.proc(&symbol).cast())
    });
    if !context.GetString.is_loaded()
        || !context.GetIntegerv.is_loaded()
        || !context.GetStringi.is_loaded()
    {
        return false;
    }
    let (mut major, mut minor, mut count) = (0, 0, 0);
    let mut ext = std::collections::HashSet::new();
    unsafe {
        if context.GetString(api::VERSION).is_null() {
            return false;
        }
        context.GetIntegerv(api::MAJOR_VERSION, &mut major);
        context.GetIntegerv(api::MINOR_VERSION, &mut minor);
        if major < 3 {
            return false;
        }
        context.GetIntegerv(api::NUM_EXTENSIONS, &mut count);
        for index in 0..count {
            let name = context.GetStringi(api::EXTENSIONS, index as u32);
            if !name.is_null() {
                ext.insert(CStr::from_ptr(name.cast()).to_string_lossy().into_owned());
            }
        }
    }
    set_gl_features((major as u32, minor as u32), &ext);
    GL.set(Some(context));
    true
}

macro_rules! features {
    ($($slot:ident => $value:expr,)+) => {
        $(
            #[inline]
            pub(crate) fn $slot() -> bool {
                GL_FEATURES.with(|flags| flags.get().$slot)
            }
        )+
        #[derive(Copy, Clone, Default)]
        struct Features { $($slot: bool,)+ }
        thread_local! { static GL_FEATURES: std::cell::Cell<Features> = Default::default(); }
        fn set_gl_features(version:(u32,u32),ext:&std::collections::HashSet<String>){
            GL_FEATURES.set(Features { $($slot: $value(version,ext),)+ });
        }
    }
}
features!(
    global_gl_amd_debug_output => |_,e:&std::collections::HashSet<String>| e.contains("GL_AMD_debug_output"),
    global_gl_arb_debug_output => |_,e:&std::collections::HashSet<String>| e.contains("GL_ARB_debug_output"),
    global_gl_arb_fragment_program => |_,e:&std::collections::HashSet<String>| e.contains("GL_ARB_fragment_program"),
    global_gl_arb_framebuffer_object => |_,e:&std::collections::HashSet<String>| e.contains("GL_ARB_framebuffer_object"),
    global_gl_arb_instanced_arrays => |_,e:&std::collections::HashSet<String>| e.contains("GL_ARB_instanced_arrays"),
    global_gl_arb_sample_shading => |_,e:&std::collections::HashSet<String>| e.contains("GL_ARB_sample_shading"),
    global_gl_arb_seamless_cube_map => |_,e:&std::collections::HashSet<String>| e.contains("GL_ARB_seamless_cube_map"),
    global_gl_arb_seamless_cubemap_per_texture => |_,e:&std::collections::HashSet<String>| e.contains("GL_ARB_seamless_cubemap_per_texture"),
    global_gl_arb_shader_texture_lod => |_,e:&std::collections::HashSet<String>| e.contains("GL_ARB_shader_texture_lod"),
    global_gl_arb_tessellation_shader => |_,e:&std::collections::HashSet<String>| e.contains("GL_ARB_tessellation_shader"),
    global_gl_arb_texture_cube_map_array => |_,e:&std::collections::HashSet<String>| e.contains("GL_ARB_texture_cube_map_array"),
    global_gl_arb_texture_float => |_,e:&std::collections::HashSet<String>| e.contains("GL_ARB_texture_float"),
    global_gl_arb_timer_query => |_,e:&std::collections::HashSet<String>| e.contains("GL_ARB_timer_query"),
    global_gl_ati_meminfo => |_,e:&std::collections::HashSet<String>| e.contains("GL_ATI_meminfo"),
    global_gl_ext_framebuffer_multisample => |_,e:&std::collections::HashSet<String>| e.contains("GL_EXT_framebuffer_multisample"),
    global_gl_ext_framebuffer_object => |_,e:&std::collections::HashSet<String>| e.contains("GL_EXT_framebuffer_object"),
    global_gl_ext_texture_compression_s3tc => |_,e:&std::collections::HashSet<String>| e.contains("GL_EXT_texture_compression_s3tc"),
    global_gl_ext_texture_filter_anisotropic => |_,e:&std::collections::HashSet<String>| e.contains("GL_EXT_texture_filter_anisotropic"),
    global_gl_ext_texture_s_rgb => |_,e:&std::collections::HashSet<String>| e.contains("GL_EXT_texture_sRGB"),
    global_gl_khr_debug => |_,e:&std::collections::HashSet<String>| e.contains("GL_KHR_debug"),
    global_gl_nv_gpu_program4 => |_,e:&std::collections::HashSet<String>| e.contains("GL_NV_gpu_program4"),
    global_gl_nv_vertex_program3 => |_,e:&std::collections::HashSet<String>| e.contains("GL_NV_vertex_program3"),
    global_gl_nvx_gpu_memory_info => |_,e:&std::collections::HashSet<String>| e.contains("GL_NVX_gpu_memory_info"),
    global_gl_version_3_0 => |v,_| v>=(3,0),
    global_gl_version_3_2 => |v,_| v>=(3,2),
    global_gl_version_3_3 => |v,_| v>=(3,3),
    global_gl_version_4_0 => |v,_| v>=(4,0),
    global_gl_version_4_3 => |v,_| v>=(4,3),
    global_gl_version_4_6 => |v,_| v>=(4,6),
);
// ash owns the loader handle for the entire life of the process. Instance
// and device functions are reloaded on graphics reset. No loader is opened
// if this is an OpenGL session.
static ENTRY: OnceLock<Option<ash::Entry>> = OnceLock::new();
pub(super) fn entry() -> Option<&'static ash::Entry> {
    ENTRY
        .get_or_init(|| unsafe { ash::Entry::load().ok() })
        .as_ref()
}
