// SPDX-License-Identifier: Apache-2.0
//! Graphics startup is the only time the game can change devices without
//! losing live resource handles. Try each candidate at most once.
use super::{
    ERROR, GRAPHICS_CONFIG, GRAPHICS_GL_CONTEXT, GRAPHICS_SDL_WINDOW, GRAPHICS_WINDOW_DIMS, INFO,
    PRESENT_ATTEMPTED, SDL_WINDOW_OPENGL, SDL_WINDOW_VULKAN, ffi, graphics_init_screen_callback,
    save_renderer_fallback,
};
use crate::{
    NULL, Ptr, Storage, c_text,
    globals::{Renderer, select_renderer},
    graphics::{drivers, vulkan},
    internal::config::lookup,
    logging::Line,
    text, view,
};

fn candidates(requested: Renderer, windows: bool, interrupted: bool) -> &'static [Renderer] {
    use Renderer::*;
    let order: &[Renderer] = match (requested, windows) {
        (D3d12, true) => &[D3d12, D3d11, Gl],
        (D3d11, true) => &[D3d11, Gl],
        (Gl, true) => &[Gl, D3d12, D3d11],
        (Vulkan, true) => &[Vulkan, Gl, D3d12, D3d11],
        (Vulkan, false) => &[Vulkan, Gl],
        _ => &[Gl],
    };
    // The startup marker is set only for Vulkan and Direct3D. An old
    // marker must never skip a deliberate choice of OpenGL.
    if interrupted && order[0] != Gl {
        &order[1..]
    } else {
        order
    }
}

// SAFETY: called on the window thread during first load, before any game
// resources have been allocated. Failed attempts relinquish their window.
pub(super) unsafe fn open(graphics: Ptr, monitor: i32, flags: u32) -> bool {
    unsafe {
        let requested = Renderer::from_config(text::bytes(lookup::global_value("renderer")));
        let path = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let guard = view::characters(path.create(|dst| {
            ffi::vulkan_start_guard(dst);
        }))
        .first;
        let interrupted = requested != Renderer::Gl && ffi::fileexists(guard) == 0;
        #[cfg(windows)]
        let interrupted =
            interrupted || (requested == Renderer::D3d12 && vulkan::dx::dx_retrying());
        if interrupted {
            Line::new(ERROR, b"__", b"startup.rs", line!() as i32)
                .bytes(requested.name().as_bytes())
                .bytes(b" startup did not finish last time")
                .newline();
        }

        let [width, height] = graphics.add(GRAPHICS_WINDOW_DIMS).cast::<[i32; 2]>().read();
        let position = (536805376u32 | monitor as u32) as i32;
        let window = graphics.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>();
        let context = graphics.add(GRAPHICS_GL_CONTEXT).cast::<Ptr>();
        window.write(NULL);
        context.write(NULL);
        for &api in candidates(requested, cfg!(windows), interrupted) {
            let explicit = api != Renderer::Gl;
            select_renderer(api);
            if api != requested && (requested != Renderer::Vulkan || interrupted || explicit) {
                // Keep first-frame recovery (including a DX11 relaunch)
                // pointed at the device we are about to initialize.
                save_renderer_fallback(api, explicit);
            }
            Line::new(INFO, b"__", b"startup.rs", line!() as i32)
                .bytes(b"Starting ")
                .bytes(api.name().as_bytes())
                .newline();
            if explicit {
                PRESENT_ATTEMPTED.set(false);
                ffi::createfile(guard);
            } else if requested != Renderer::Gl {
                ffi::deletefile(guard);
            }
            if api == Renderer::Vulkan && !ffi::vk_backend_load_vulkan() {
                Line::new(ERROR, b"__", b"startup.rs", line!() as i32)
                    .bytes(b"Vulkan loader unavailable")
                    .newline();
                continue;
            }
            let api_flags = match api {
                Renderer::Gl => SDL_WINDOW_OPENGL,
                Renderer::Vulkan => SDL_WINDOW_VULKAN,
                _ => 0,
            };
            let handle = ffi::sdl_create_window(
                c_text(c"Lichenthrope"),
                position,
                position,
                width,
                height,
                flags | api_flags,
            );
            if handle.is_null() {
                Line::new(ERROR, b"__", b"startup.rs", line!() as i32)
                    .bytes(api.name().as_bytes())
                    .bytes(b" window creation failed. ")
                    .c_string(ffi::sdl_get_error())
                    .newline();
                continue;
            }
            window.write(handle);
            if explicit {
                if ffi::vk_backend_init(
                    handle,
                    ffi::graphics_config_v_sync(graphics.add(GRAPHICS_CONFIG)),
                    lookup::integer("vk_validation"),
                ) {
                    vulkan::vk_backend::hooks::on_fatal(graphics_init_screen_callback);
                    return true;
                }
            } else {
                // WGL creates the context as part of window creation. Check
                // the actual driver before committing the rest of the engine.
                let gl = ffi::sdl_gl_create_context(handle);
                if !gl.is_null() && drivers::attach_gl() && ffi::global_gl_version_4_6() {
                    context.write(gl);
                    return true;
                }
                drivers::detach_gl();
                Line::new(ERROR, b"__", b"startup.rs", line!() as i32)
                    .bytes(b"OpenGL 4.6 core is unavailable on this display")
                    .newline();
            }
            // A failed flip-model swap chain can still own its HWND.
            ffi::sdl_destroy_window(handle);
            window.write(NULL);
        }
        ffi::deletefile(guard);
        false
    }
}

#[cfg(test)]
mod tests {
    use super::{Renderer::*, candidates};

    #[test]
    fn failed_gl_window_can_use_either_directx_backend() {
        assert_eq!(candidates(Gl, true, false), [Gl, D3d12, D3d11]);
        assert_eq!(candidates(Gl, true, true), [Gl, D3d12, D3d11]);
        assert_eq!(candidates(Gl, false, false), [Gl]);
        assert_eq!(candidates(Vulkan, false, false), [Vulkan, Gl]);
    }

    #[test]
    fn failed_directx_never_cycles_back_through_gl() {
        assert_eq!(candidates(D3d12, true, false), [D3d12, D3d11, Gl]);
        assert_eq!(candidates(D3d12, true, true), [D3d11, Gl]);
        assert_eq!(candidates(D3d11, true, true), [Gl]);
        assert_eq!(candidates(Vulkan, true, true), [Gl, D3d12, D3d11]);
        for api in [D3d12, D3d11, Gl, Vulkan] {
            let order = candidates(api, true, false);
            for (i, entry) in order.iter().enumerate() {
                assert!(!order[..i].contains(entry));
            }
        }
    }
}
