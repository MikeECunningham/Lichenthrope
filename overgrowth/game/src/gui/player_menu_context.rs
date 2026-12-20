//! GUI/player_menu_context from Overdone. Modified and translated to Rust.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

#[rustfmt::skip]
#[path = "bindings/player_menu_context.rs"]
mod ffi;
use crate::{Ptr, Storage, c_text, copy_bytes, view};

const CONTEXT_WIDTH: usize = 16;
const GRAPHICS_WINDOW_DIMS: usize = 1748;
const CONTEXT_HEIGHT: usize = 20;
const CONTEXT_MOUSE_ENABLED: usize = 24;
const CONTEXT_LOCAL_INDEX: usize = 4;
const CONTEXT_X: usize = 8;
const CONTEXT_Y: usize = 12;
const MOUSE_POS: usize = 144;
const SAVED_PREVIOUS: usize = 0;
const SAVED_HAD_OWNER: usize = 136;
const SAVED_HAD_PROFILE: usize = 137;
const SAVED_OWNER: usize = 56;
const CONFIG_MAP: usize = 0;
const SAVED_PROFILE: usize = 96;
const SCOPE_SAVED: usize = 0;
const SCOPE_CONTEXT: usize = 8;
const CONFIG_VAL_DATA: usize = 0;
const SCREEN_METRICS_MAIN_SIZE: usize = 0;
const SCREEN_METRICS_GUI_SPACE: usize = 16;
const SAVED_METRICS: usize = 8;

// PlayerMenuUI::Current
pub(crate) unsafe extern "C" fn player_menu_ui_current() -> Ptr {
    unsafe { *ffi::global_current().cast::<Ptr>() }
}

// PlayerMenuUI::Width
pub(crate) unsafe extern "C" fn player_menu_ui_width() -> i32 {
    unsafe {
        if !(*ffi::global_current().cast::<Ptr>()).is_null() {
            *((*ffi::global_current().cast::<Ptr>()).add(CONTEXT_WIDTH)).cast::<i32>()
        } else {
            *ffi::graphics_instance()
                .add(GRAPHICS_WINDOW_DIMS)
                .cast::<i32>()
        }
    }
}

// PlayerMenuUI::Height
pub(crate) unsafe extern "C" fn player_menu_ui_height() -> i32 {
    unsafe {
        if !(*ffi::global_current().cast::<Ptr>()).is_null() {
            *((*ffi::global_current().cast::<Ptr>()).add(CONTEXT_HEIGHT)).cast::<i32>()
        } else {
            *ffi::graphics_instance()
                .add(GRAPHICS_WINDOW_DIMS)
                .wrapping_add(4)
                .cast::<i32>()
        }
    }
}

// PlayerMenuUI::AllowsMouse
pub(crate) unsafe extern "C" fn player_menu_ui_allows_mouse() -> bool {
    unsafe {
        (*ffi::global_current().cast::<Ptr>()).is_null()
            || *((*ffi::global_current().cast::<Ptr>()).add(CONTEXT_MOUSE_ENABLED)).cast::<bool>()
    }
}

// PlayerMenuUI::AllowsKeyboard
pub(crate) unsafe extern "C" fn player_menu_ui_allows_keyboard() -> bool {
    unsafe {
        (*ffi::global_current().cast::<Ptr>()).is_null()
            || (*((*ffi::global_current().cast::<Ptr>()).add(CONTEXT_LOCAL_INDEX)).cast::<i32>()
                == ffi::input_local_keyboard_player_index(ffi::input_instance()))
    }
}

// PlayerMenuUI::LocalMousePosition
pub(crate) unsafe extern "C" fn player_menu_ui_local_mouse_position(
    viewport: Ptr,
    window_height: i32,
    position: Ptr,
    dragging: bool,
) -> bool {
    unsafe {
        if (!(*viewport.add(CONTEXT_MOUSE_ENABLED).cast::<bool>())
            || (*viewport.add(CONTEXT_WIDTH).cast::<i32>() <= 0i32))
            || (*viewport.add(CONTEXT_HEIGHT).cast::<i32>() <= 0i32)
        {
            return false;
        }
        {
            let place = position.wrapping_add(0);
            *place.cast::<f32>() =
                *place.cast::<f32>() - (*viewport.add(CONTEXT_X).cast::<i32>() as f32);
        };
        {
            let place = position.wrapping_add(4);
            *place.cast::<f32>() = *place.cast::<f32>()
                - ((window_height.wrapping_sub(*viewport.add(CONTEXT_Y).cast::<i32>()))
                    .wrapping_sub(*viewport.add(CONTEXT_HEIGHT).cast::<i32>())
                    as f32);
        };
        if dragging {
            // Keep the crossed axis just outside its edge for hit testing. A slider
            // still tracks motion along the other axis as the pointer travels past it.
            {
                *position.wrapping_add(0).cast::<f32>() = crate::math::scalar::maximum::<f32>(
                    -1.0f32,
                    crate::math::scalar::minimum::<f32>(
                        (position.wrapping_add(0)).cast::<f32>().read(),
                        *viewport.add(CONTEXT_WIDTH).cast::<i32>() as f32,
                    ),
                );
            }
            {
                *position.wrapping_add(4).cast::<f32>() = crate::math::scalar::maximum::<f32>(
                    -1.0f32,
                    crate::math::scalar::minimum::<f32>(
                        (position.wrapping_add(4)).cast::<f32>().read(),
                        *viewport.add(CONTEXT_HEIGHT).cast::<i32>() as f32,
                    ),
                );
            }
            return true;
        }
        (((*position.wrapping_add(0).cast::<f32>() >= (0i32 as f32))
            && (*position.wrapping_add(0).cast::<f32>()
                < (*viewport.add(CONTEXT_WIDTH).cast::<i32>() as f32)))
            && (*position.wrapping_add(4).cast::<f32>() >= (0i32 as f32)))
            && (*position.wrapping_add(4).cast::<f32>()
                < (*viewport.add(CONTEXT_HEIGHT).cast::<i32>() as f32))
    }
}

// PlayerMenuUI::MouseTopLeft
pub(crate) unsafe extern "C" fn player_menu_ui_mouse_top_left(
    position: Ptr,
    dragging: bool,
) -> bool {
    unsafe {
        if !ffi::player_menu_ui_allows_mouse() {
            return false;
        }
        let input: Ptr = ffi::input_instance();
        if ffi::input_get_grab_mouse(input) {
            let mouse: Ptr = ffi::input_get_mouse(input);
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                view::Components::<2>::load(tmp.create(|dst| {
                    (view::Components::<2>([
                        (*mouse.add(MOUSE_POS).cast::<i32>() as f32),
                        (*mouse.add(MOUSE_POS).wrapping_add(4).cast::<i32>() as f32),
                    ]))
                    .store(dst);
                }))
                .store(position);
            }
        } else {
            if !ffi::read_window_pointer().menu_position(position) {
                return false;
            }
        }
        (*ffi::global_current().cast::<Ptr>()).is_null()
            || ffi::player_menu_ui_local_mouse_position(
                *ffi::global_current().cast::<Ptr>(),
                *ffi::graphics_instance()
                    .add(GRAPHICS_WINDOW_DIMS)
                    .wrapping_add(4)
                    .cast::<i32>(),
                position,
                dragging,
            )
    }
}

// PlayerMenuUI::Scope::Saved::Saved
pub(crate) unsafe extern "C" fn initialize_saved_saved(this: Ptr) {
    unsafe {
        *this.add(SAVED_PREVIOUS).cast::<Ptr>() = *ffi::global_current().cast::<Ptr>();
        *this.add(SAVED_HAD_OWNER).cast::<bool>() =
            ffi::config_has_key(ffi::global_config(), c_text(c"controller_menu_owner"));
        *this.add(SAVED_HAD_PROFILE).cast::<bool>() =
            ffi::config_has_key(ffi::global_config(), c_text(c"menu_player_config"));
        if *this.add(SAVED_HAD_OWNER).cast::<bool>() {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::config_val_assign(
                    this.add(SAVED_OWNER),
                    ffi::map_at(
                        ffi::global_config().add(CONFIG_MAP),
                        tmp.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"controller_menu_owner"));
                        }),
                    ),
                );
            }
        }
        if *this.add(SAVED_HAD_PROFILE).cast::<bool>() {
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::config_val_assign(
                    this.add(SAVED_PROFILE),
                    ffi::map_at(
                        ffi::global_config().add(CONFIG_MAP),
                        tmp_2.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"menu_player_config"));
                        }),
                    ),
                );
            }
        }
    }
}

// PlayerMenuUI::Scope::Scope
pub(crate) unsafe extern "C" fn initialize_scope_scope(this: Ptr, context: Ptr) {
    unsafe {
        ffi::init_unique_ptr(this.add(SCOPE_SAVED), ffi::new_saved());
        copy_bytes(context, this.add(SCOPE_CONTEXT), 28);
        if (*this.add(SCOPE_CONTEXT).add(CONTEXT_WIDTH).cast::<i32>() <= 0i32)
            || (*this.add(SCOPE_CONTEXT).add(CONTEXT_HEIGHT).cast::<i32>() <= 0i32)
        {
            *this
                .add(SCOPE_CONTEXT)
                .add(CONTEXT_MOUSE_ENABLED)
                .cast::<bool>() = false;
        }
        {
            *this.add(SCOPE_CONTEXT).add(CONTEXT_WIDTH).cast::<i32>() =
                crate::math::scalar::maximum::<i32>(
                    1i32,
                    (this.add(SCOPE_CONTEXT).add(CONTEXT_WIDTH))
                        .cast::<i32>()
                        .read(),
                );
        }
        {
            *this.add(SCOPE_CONTEXT).add(CONTEXT_HEIGHT).cast::<i32>() =
                crate::math::scalar::maximum::<i32>(
                    1i32,
                    (this.add(SCOPE_CONTEXT).add(CONTEXT_HEIGHT))
                        .cast::<i32>()
                        .read(),
                );
        }
        *ffi::global_current().cast::<Ptr>() = this.add(SCOPE_CONTEXT);
        // These are temporary call metadata, not persistent settings edits. GetRef
        // would mark the config dirty on every Update/Draw of every open menu.
        {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::string_variant_assign(
                (ffi::map_at_2(
                    ffi::global_config().add(CONFIG_MAP),
                    tmp_3.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"controller_menu_owner"));
                    }),
                ))
                .add(CONFIG_VAL_DATA),
                *this
                    .add(SCOPE_CONTEXT)
                    .add(CONTEXT_LOCAL_INDEX)
                    .cast::<i32>(),
            );
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::string_variant_assign(
                (ffi::map_at_2(
                    ffi::global_config().add(CONFIG_MAP),
                    tmp_4.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"menu_player_config"));
                    }),
                ))
                .add(CONFIG_VAL_DATA),
                *this
                    .add(SCOPE_CONTEXT)
                    .add(CONTEXT_LOCAL_INDEX)
                    .cast::<i32>(),
            );
        }
        ffi::screen_metrics_compute_factors(ffi::global_screen_metrics());
        view::Components::<2>::load(ffi::global_screen_metrics().add(SCREEN_METRICS_GUI_SPACE))
            .store(ffi::global_screen_metrics().add(SCREEN_METRICS_MAIN_SIZE));
    }
}

// PlayerMenuUI::Scope::~Scope
pub(crate) unsafe extern "C" fn destroy_scope_scope(this: Ptr) {
    unsafe {
        *ffi::global_current().cast::<Ptr>() =
            *((ffi::unique_ptr_get(this.add(SCOPE_SAVED))).add(SAVED_PREVIOUS)).cast::<Ptr>();
        ffi::screen_metrics_assign(
            ffi::global_screen_metrics(),
            (ffi::unique_ptr_get(this.add(SCOPE_SAVED))).add(SAVED_METRICS),
        );
        if *((ffi::unique_ptr_get(this.add(SCOPE_SAVED))).add(SAVED_HAD_OWNER)).cast::<bool>() {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::config_val_assign(
                    ffi::map_at_2(
                        ffi::global_config().add(CONFIG_MAP),
                        tmp.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"controller_menu_owner"));
                        }),
                    ),
                    (ffi::unique_ptr_get(this.add(SCOPE_SAVED))).add(SAVED_OWNER),
                );
            }
        } else {
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::map_erase(
                    ffi::global_config().add(CONFIG_MAP),
                    tmp_2.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"controller_menu_owner"));
                    }),
                );
            }
        }
        if *((ffi::unique_ptr_get(this.add(SCOPE_SAVED))).add(SAVED_HAD_PROFILE)).cast::<bool>() {
            {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::config_val_assign(
                    ffi::map_at_2(
                        ffi::global_config().add(CONFIG_MAP),
                        tmp_3.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"menu_player_config"));
                        }),
                    ),
                    (ffi::unique_ptr_get(this.add(SCOPE_SAVED))).add(SAVED_PROFILE),
                );
            }
        } else {
            {
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::map_erase(
                    ffi::global_config().add(CONFIG_MAP),
                    tmp_4.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"menu_player_config"));
                    }),
                );
            }
        }
        let saved = ffi::unique_ptr_get(this.add(SCOPE_SAVED));
        crate::text::destroy(saved.add(SAVED_PROFILE));
        crate::text::destroy(saved.add(SAVED_OWNER));
        crate::view::allocations::delete_scalar::<144>(saved);
    }
}

// The scoped menu temporarily changes the active player, menu controls,
// and viewport. Capture the original screen metrics before the first write.
unsafe fn new_saved() -> Ptr {
    unsafe {
        let p = crate::view::allocations::new_scalar::<144>();
        p.write_bytes(0, 144);
        ffi::screen_metrics_assign(p.add(SAVED_METRICS), ffi::global_screen_metrics());
        crate::text::empty(p.add(SAVED_OWNER));
        crate::text::empty(p.add(SAVED_PROFILE));
        initialize_saved_saved(p);
        p
    }
}
