//! Frame ownership for Bevy's render world. The frame takes the driver
//! from the simulation and returns it after all views and HUD draws. Display
//! poses, camera remapping and time interpolation cannot leak into the next
//! simulation step, including frames that only draw menus.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
use super::*;
use crate::graphics::frame_timers::GpuZone;
use crate::main::{platform::Runtime, scenegraph::effects};

/// Immutable per-viewport data. Targets are indices, never actor pointers:
/// seeks, level changes and rollbacks can replace an entire scene.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Screen {
    pub index: u32,
    count: u32,
    source: i32,
}

struct WorldViews {
    meshes: Option<crate::main::scenegraph::meshes::Lease>,
    count: u32,
    previous_water: bool,
    _mapping: crate::timeline::views::Present,
}
impl Drop for WorldViews {
    fn drop(&mut self) {
        // SAFETY: only created on the graphics owner after pushing "Draw".
        unsafe {
            ffi::active_cameras_set(0);
            ffi::pop_gpu_profile_range();
            *ffi::global_g_simple_water().cast::<bool>() = self.previous_water;
        }
    }
}

/// Main-thread only. Fields are deliberately in release order, so the engine
/// and its scene outlive every temporary pose and profiling scope.
pub struct RenderFrame {
    world: Option<WorldViews>,
    menu_pointer: bool,
    _gpu: GpuZone,
    _mounts: Option<crate::main::scenegraph::placements::Drawing>,
    _phase: Option<crate::internal::timer::DrawPhase>,
    _effects: effects::Drawing,
    runtime: Runtime,
}

/// The display projection is sampled on the graphics thread, once per
/// character before drawing any shadow pass or split-screen view.
pub(crate) unsafe fn proxy_time(online: Ptr) -> Option<f64> {
    unsafe {
        let engine = engine_instance();
        if engine.add(ENGINE_PAUSED).cast::<bool>().read() || ffi::online_time_frozen(online) {
            None
        } else {
            Some(crate::online::clock_sync::online_clock_ms())
        }
    }
}

pub(crate) unsafe fn displayed_frame() -> u64 {
    unsafe {
        engine_instance()
            .add(ENGINE_DRAW_FRAME)
            .cast::<u64>()
            .read()
    }
}

/// Match the time interval consumed by the motion post-pass.
pub(crate) unsafe fn display_delta() -> f32 {
    unsafe {
        ffi::timer_get_render_time(ffi::global_game_timer())
            - ffi::global_prev_view_time().cast::<f32>().read()
    }
}

// One source of truth for the menu branch and the menu-only frame cap.
unsafe fn draws_menu(this: Ptr) -> bool {
    unsafe {
        this.add(ENGINE_CHECK_SAVE_LEVEL_CHANGES_DIALOG_IS_SHOWING)
            .cast::<bool>()
            .read()
            || this.add(ENGINE_SCENEGRAPH).cast::<Ptr>().read().is_null()
    }
}

impl Runtime {
    /// Requested presentation rate and whether this frame draws a menu.
    /// The owner of the window calls this before handing us to RenderApp.
    pub fn frame_limit(&self) -> (i32, bool) {
        unsafe {
            let cfg = ffi::graphics_instance().add(GRAPHICS_CONFIG);
            let menu = draws_menu(self.engine.as_ptr());
            let enabled = !ffi::graphics_config_v_sync(cfg)
                && (menu || ffi::graphics_config_limit_fps_in_game(cfg));
            let fps = if enabled {
                ffi::graphics_config_max_frame_rate(cfg)
            } else {
                0
            };
            (fps, menu)
        }
    }
}

impl Runtime {
    pub fn begin_frame(self) -> RenderFrame {
        let this = self.engine.as_ptr();
        let _effects = effects::Drawing::enter();
        // SAFETY: this moves exclusive ownership of the live graphics context
        // and engine to the frame until finish() or orderly destruction.
        unsafe {
            let _phase = crate::internal::timer::DrawPhase::enter(
                ffi::global_game_timer(),
                crate::spectator::display_phase(),
            );
            let _mounts = crate::main::scenegraph::placements::Drawing::enter(
                this.add(ENGINE_SCENEGRAPH).cast::<Ptr>(),
            );
            ffi::difficulty_hud_begin_frame();
            let graphics: Ptr = ffi::graphics_instance();
            let _keyboard: Ptr = ffi::input_get_keyboard(ffi::input_instance());
            {
                let place = this.add(ENGINE_DRAW_FRAME);
                *place.cast::<u64>() = (*place.cast::<u64>()).wrapping_add(1u64);
            };
            *ffi::global_num_detail_object_draw_calls().cast::<i32>() = 0i32;
            ffi::frame_timers_begin_frame();
            let _gpu = crate::graphics::frame_timers::gpu_frame(
                *this.add(ENGINE_DRAW_FRAME).cast::<u64>() as i32,
            );
            if *this.add(ENGINE_USER_PAUSED).cast::<bool>()
                && !(*this.add(ENGINE_VIEW_OVERRIDE).cast::<bool>())
            {
                let k_buf_size: i32 = 512i32;
                let buf_storage = std::pin::pin!(Storage::<512>::new(None));
                let buf = buf_storage.zeroed();
                {
                    let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::format_string(
                        buf,
                        k_buf_size,
                        c_text(c"Time is currently paused, press %s to unpause"),
                        view::characters(tmp_2.create(|dst| {
                            ffi::string_variant_str(
                                dst,
                                ffi::config_at(
                                    ffi::global_config(),
                                    tmp.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"bind[pause]"));
                                    }),
                                ),
                            );
                        }))
                        .first,
                    );
                }
                {
                    let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::gui_add_debug_text(
                        this.add(ENGINE_GUI),
                        tmp_3.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"paused"));
                        }),
                        tmp_4.create(|dst| {
                            ffi::init_basic_string(dst, buf);
                        }),
                        0.0f32,
                    );
                }
            }
            if *this.add(ENGINE_SLOW_MOTION).cast::<bool>() {
                let k_buf_size_2: i32 = 512i32;
                let buf_2_storage = std::pin::pin!(Storage::<512>::new(None));
                let buf_2 = buf_2_storage.zeroed();
                {
                    let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::format_string(
                        buf_2,
                        k_buf_size_2,
                        c_text(c"Time is currently slowed down, press %s to speed back up"),
                        view::characters(tmp_6.create(|dst| {
                            ffi::string_variant_str(
                                dst,
                                ffi::config_at(
                                    ffi::global_config(),
                                    tmp_5.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"key[slow]"));
                                    }),
                                ),
                            );
                        }))
                        .first,
                    );
                }
                {
                    let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::gui_add_debug_text(
                        this.add(ENGINE_GUI),
                        tmp_7.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"slow"));
                        }),
                        tmp_8.create(|dst| {
                            ffi::init_basic_string(dst, buf_2);
                        }),
                        0.0f32,
                    );
                }
            }
            // Free menus share the desktop pointer. Its hotspot and visibility remain
            // under the window system's control during captured drags across an edge.
            let menu_pointer = crate::user_input::input::viewer_cursor()
                || (!ffi::input_get_grab_mouse(ffi::input_instance())
                    && (!this
                        .add(ENGINE_SCRIPTABLE_MENU)
                        .cast::<Ptr>()
                        .read()
                        .is_null()
                        || ffi::engine_has_player_menus(this)
                        || ffi::friendly_progression_shop_open()
                        || *this
                            .add(ENGINE_CHECK_SAVE_LEVEL_CHANGES_DIALOG_IS_SHOWING)
                            .cast::<bool>()));
            let desktop_pointer: bool = (*this
                .add(ENGINE_CURSOR)
                .add(GAME_CURSOR_VISIBLE)
                .cast::<bool>()
                && menu_pointer)
                || crate::user_input::input::viewer_cursor()
                || ffi::graphics_media_mode(graphics);
            if (ffi::ui_cursor_visible() as i32) != (desktop_pointer as i32) {
                ffi::ui_show_cursor(desktop_pointer);
            }
            ffi::draw_im_gui(
                graphics,
                *this.add(ENGINE_SCENEGRAPH).cast::<Ptr>(),
                this.add(ENGINE_GUI),
                ffi::engine_get_asset_manager(this),
                ffi::engine_instance(),
                *this
                    .add(ENGINE_CURSOR)
                    .add(GAME_CURSOR_VISIBLE)
                    .cast::<bool>()
                    && !menu_pointer,
            );
            ffi::frame_timers_draw_overlay();

            let world = if draws_menu(this) {
                None
            } else {
                Some(world_views(this))
            };
            RenderFrame {
                runtime: self,
                _effects,
                _phase,
                _mounts,
                _gpu,
                world,
                menu_pointer,
            }
        }
    }
}

unsafe fn world_views(this: Ptr) -> WorldViews {
    unsafe {
        ffi::timer_report_frame_for_fps_count(ffi::global_game_timer());
        ffi::push_gpu_profile_range(c_text(c"Draw"));
        crate::graphics::lightprobecollection::ensure(
            (*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION),
        );
        // Get number of screens that we need
        ffi::scene_graph_get_player_character_i_ds(
            *this.add(ENGINE_SCENEGRAPH).cast::<Ptr>(),
            this.add(ENGINE_AVATAR_IDS),
        );
        *this.add(ENGINE_NUM_AVATARS).cast::<i32>() =
            view::elements::<4>(this.add(ENGINE_AVATAR_IDS)).len() as i32;
        let mut num_screens: u32 = {
            crate::math::scalar::maximum::<i32>(
                (this.add(ENGINE_NUM_AVATARS)).cast::<i32>().read(),
                1i32,
            ) as u32
        };
        // Screens belong to this client; remote player units do not add views.
        if ffi::online_is_active(ffi::online_instance()) {
            {
                num_screens = crate::math::scalar::maximum::<u32>(
                    1u32,
                    ffi::online_local_lobby_player_count(ffi::online_instance()),
                );
            }
        }
        if !(ffi::engine_get_split_screen(ffi::engine_instance()))
            || ((*((*((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
                .cast::<Ptr>())
            .add(MAP_EDITOR_STATE))
            .cast::<u32>() as i32)
                != (K_IN_GAME as i32))
        {
            num_screens = 1i32 as u32;
        }
        // Dialogue scripts animate camera zero. Present that authored camera
        // once across the window without changing player/screen ownership.
        let dialogue = ffi::level_dialogue_camera_control(
            *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_LEVEL)).cast::<Ptr>(),
        ) || ffi::online_remote_cutscene_active(ffi::online_instance());
        let _present = crate::timeline::views::present(ffi::active_cameras_num_cameras(), dialogue);
        if dialogue {
            num_screens = 1;
        } else if let Some(local) = crate::timeline::views::display() {
            num_screens = local.count;
        }
        if crate::spectator::active() {
            // Actors can be created, dropped and recreated by a seek.
            // Snapshot IDs and positions once per display, never pointers.
            let graph = *this.add(ENGINE_SCENEGRAPH).cast::<Ptr>();
            let actors = view::elements::<8>(graph.add(SCENE_GRAPH_MOVEMENT_OBJECTS));
            let cameras = ffi::active_cameras_num_cameras();
            let mut targets = Vec::with_capacity(actors.len() as usize);
            for i in 0..actors.len() {
                let mo = actors.get(i).cast::<Ptr>().read();
                if mo.is_null() || !mo.add(OBJECT_ENABLED).cast::<bool>().read() {
                    continue;
                }
                let id = ffi::object_get_id(mo);
                let player = mo.add(MOVEMENT_OBJECT_CONTROLLED).cast::<bool>().read();
                let screen = mo.add(MOVEMENT_OBJECT_CAMERA_ID).cast::<i32>().read();
                let mut center = mo.add(MOVEMENT_OBJECT_POSITION).cast::<[f32; 3]>().read();
                center[1] += 0.35;
                if center.iter().all(|x| x.is_finite()) {
                    targets.push(crate::spectator::Target {
                        id,
                        center,
                        camera: (player && (0..cameras).contains(&screen)).then_some(screen),
                    });
                }
            }
            num_screens = crate::spectator::frame(targets, dialogue);
        }
        *this.add(ENGINE_RENDERED_VIEW_COUNT).cast::<u32>() = num_screens;
        let old_simple_water: bool = *ffi::global_g_simple_water().cast::<bool>();
        if num_screens > (1i32 as u32) {
            *ffi::global_g_simple_water().cast::<bool>() = true;
        }
        *ffi::global_temporal_one_screen().cast::<bool>() = num_screens == (1i32 as u32);
        if !(*ffi::global_temporal_one_screen().cast::<bool>()) {
            ffi::raytrace_release_targets();
        }

        WorldViews {
            meshes: None,
            count: num_screens,
            previous_water: old_simple_water,
            _mapping: _present,
        }
    }
}

impl RenderFrame {
    pub fn screens(&self) -> impl Iterator<Item = Screen> + '_ {
        let count = self.world.as_ref().map_or(0, |v| v.count);
        (0..count).map(move |index| Screen {
            index,
            count,
            source: crate::spectator::source(index)
                .unwrap_or_else(|| crate::timeline::views::camera(index as i32)),
        })
    }

    pub fn prepare_scene(&mut self) {
        if self.world.is_none() {
            return;
        }
        let this = self.runtime.engine.as_ptr();
        // PreDraw callbacks may append new objects. Reacquire the span after
        // every callback, and never hide these mutations in a parallel loop.
        unsafe {
            let _zone = crate::graphics::frame_timers::gpu_zone(c"Pre-draw frame");
            let time = ffi::timer_get_render_time(ffi::global_game_timer());
            let mut i = 0;
            loop {
                let graph = this.add(ENGINE_SCENEGRAPH).cast::<Ptr>().read();
                if graph.is_null() {
                    break;
                }
                let objects = view::elements::<8>(graph.add(SCENE_GRAPH_OBJECTS));
                if i >= objects.len() {
                    break;
                }
                let object = objects.get(i).cast::<Ptr>().read();
                if !object.is_null() && object.add(OBJECT_PARENT).cast::<Ptr>().read().is_null() {
                    ffi::object_pre_draw_frame(object, time);
                }
                i += 1;
            }
        }
    }

    fn scene(&self) -> Ptr {
        if self.world.is_none() {
            return NULL;
        }
        // SAFETY: Runtime is exclusively held until the frame is submitted.
        unsafe {
            self.runtime
                .engine
                .as_ptr()
                .add(ENGINE_SCENEGRAPH)
                .cast::<Ptr>()
                .read()
        }
    }

    /// Extract immutable light samples while the scene is exclusively
    /// held. GI is a single-view pass. No engine references escape to ECS.
    pub fn prepare_irradiance(&self, lights: &mut crate::ViewLighting) -> Option<crate::ProbeBake> {
        // SAFETY: the frame owns any active scene on the render thread.
        unsafe { lights.rays.prepare_grid(self.scene()) }
    }

    pub fn extract_meshes(&self, input: &mut crate::MeshInput) {
        unsafe {
            input.gather(self.scene());
        }
    }

    pub fn prepare_meshes(&mut self, pages: std::sync::Arc<Vec<crate::MeshPage>>) {
        let scene = self.scene();
        if !scene.is_null()
            && let Some(world) = &mut self.world
        {
            world.meshes.take();
            // SAFETY: the frame releases the lease before returning the engine.
            world.meshes =
                Some(unsafe { crate::main::scenegraph::meshes::Lease::attach(scene, pages) });
        }
    }

    pub fn reflections(&mut self) {
        let Some(world) = self.world.as_ref() else {
            return;
        };
        let this = self.runtime.engine.as_ptr();
        unsafe {
            let graphics = ffi::graphics_instance();
            {
                if (*((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                    .add(SCENE_GRAPH_REFLECTION_DATA_LOADED))
                .cast::<bool>() as i32)
                    == (false as i32)
                {
                    ffi::scene_graph_load_reflection_capture_cubemaps(
                        *this.add(ENGINE_SCENEGRAPH).cast::<Ptr>(),
                    );
                }
                let _p4875 = crate::graphics::frame_timers::gpu_zone(
                    c"Updating reflection capture cubemaps",
                );
                let textures_storage =
                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_16)));
                let textures = textures_storage.create(|dst| {
                    ffi::init_vector_16(dst);
                });
                {
                    let range2: Ptr =
                        (*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_OBJECTS);
                    let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                    let begin2 = begin2_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<8>(range2).first);
                    });
                    let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                    let end2 = end2_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<8>(range2).last);
                    });
                    while view::cursor(begin2) != view::cursor(end2) {
                        {
                            let obj_2: Ptr = *view::cursor(begin2).cast::<Ptr>();
                            {
                                let reflection_obj: Ptr = obj_2;
                                if (ffi::object_get_type(obj_2) as i32)
                                    == (REFLECTION_CAPTURE_OBJECT as i32)
                                {
                                    if ffi::texture_ref_valid(
                                        reflection_obj.add(REFLECTION_CAPTURE_OBJECT_CUBE_MAP_REF),
                                    ) {
                                        if {
                                            let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            ffi::script_params_as_get_int(
                                                ffi::object_get_script_params(reflection_obj),
                                                tmp_13.create(|dst| {
                                                    ffi::init_basic_string(dst, c_text(c"Global"));
                                                }),
                                            ) == 1i32
                                        } {
                                            {
                                                let tmp_14 = std::pin::pin!(Storage::<4>::new(
                                                    Some(ffi::drop_texture_ref)
                                                ));
                                                ffi::sky_set_specular_cube_map_texture(
                                                    *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_SKY)).cast::<Ptr>(),
                                                     tmp_14.create(|dst|{
                                                        ffi::init_texture_ref(dst, reflection_obj.add(REFLECTION_CAPTURE_OBJECT_CUBE_MAP_REF));
                                                    })
                                                );
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        view::advance_cursor(begin2, 8);
                    }
                }
                {
                    let tmp_15 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                    ffi::vector_push_back_9(
                        textures,
                        tmp_15.create(|dst| {
                            ffi::sky_get_specular_cube_map_texture(
                                dst,
                                *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                                    .add(SCENE_GRAPH_SKY))
                                .cast::<Ptr>(),
                            );
                        }),
                    );
                }
                ffi::vector_clear_4(
                    (*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_REF_CAP_MATRIX),
                );
                ffi::vector_clear_4(
                    (*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                        .add(SCENE_GRAPH_REF_CAP_MATRIX_INVERSE),
                );
                {
                    let range2_2: Ptr =
                        (*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_OBJECTS);
                    let begin2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                    let begin2_2 = begin2_2_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<8>(range2_2).first);
                    });
                    let end2_2_storage = std::pin::pin!(Storage::<8>::new(None));
                    let end2_2 = end2_2_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<8>(range2_2).last);
                    });
                    while view::cursor(begin2_2) != view::cursor(end2_2) {
                        {
                            let obj_3: Ptr = *view::cursor(begin2_2).cast::<Ptr>();
                            {
                                let reflection_obj_2: Ptr = obj_3;
                                if (ffi::object_get_type(obj_3) as i32)
                                    == (REFLECTION_CAPTURE_OBJECT as i32)
                                {
                                    if ffi::texture_ref_valid(
                                        reflection_obj_2
                                            .add(REFLECTION_CAPTURE_OBJECT_CUBE_MAP_REF),
                                    ) {
                                        if {
                                            let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            ffi::script_params_as_get_int(
                                                ffi::object_get_script_params(reflection_obj_2),
                                                tmp_16.create(|dst| {
                                                    ffi::init_basic_string(dst, c_text(c"Global"));
                                                }),
                                            ) != 1i32
                                        } {
                                            ffi::vector_push_back_10(
                                                textures,
                                                reflection_obj_2
                                                    .add(REFLECTION_CAPTURE_OBJECT_CUBE_MAP_REF),
                                            );
                                            let refmat: Ptr = ffi::object_get_transform(obj_3);
                                            ffi::vector_push_back_11(
                                                (*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                                                    .add(SCENE_GRAPH_REF_CAP_MATRIX),
                                                refmat,
                                            );
                                            {
                                                let tmp_17 =
                                                    std::pin::pin!(Storage::<64>::new(None));
                                                ffi::vector_push_back_12(
                                                    (*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                                                        .add(SCENE_GRAPH_REF_CAP_MATRIX_INVERSE),
                                                    tmp_17.create(|dst| {
                                                        ffi::invert(dst, refmat);
                                                    }),
                                                );
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        view::advance_cursor(begin2_2, 8);
                    }
                }
                if (*ffi::global_g_no_reflection_capture().cast::<bool>() as i32) == (false as i32)
                {
                    if view::elements::<4>(textures).len() > (6i32 as u64) {
                        ffi::vector_resize_8(textures, 6i32 as u64);
                        if view::elements::<64>(
                            (*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                                .add(SCENE_GRAPH_REF_CAP_MATRIX),
                        )
                        .len()
                            > (6i32 as u64)
                        {
                            ffi::vector_resize_9(
                                (*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                                    .add(SCENE_GRAPH_REF_CAP_MATRIX),
                                6i32 as u64,
                            );
                            ffi::vector_resize_9(
                                (*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                                    .add(SCENE_GRAPH_REF_CAP_MATRIX_INVERSE),
                                6i32 as u64,
                            );
                        }
                        {
                            crate::logging::Line::new(INFO, b"__", b"engine.cpp", 4911)
                                .bytes(b"Clamping number of cubemaps to 6")
                                .newline();
                        }
                    }
                    let mut different: bool = false;
                    if view::elements::<4>(textures).len()
                        != view::elements::<4>(
                            (*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                                .add(SCENE_GRAPH_SUB_CUBEMAPS),
                        )
                        .len()
                    {
                        different = true;
                    } else {
                        {
                            let mut i_2: u64 = 0i32 as u64;
                            let len: u64 = view::elements::<4>(textures).len();
                            while i_2 < len {
                                {
                                    if ffi::texture_ref_different(
                                        view::elements::<4>(textures).get(i_2),
                                        view::elements::<4>(
                                            (*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                                                .add(SCENE_GRAPH_SUB_CUBEMAPS),
                                        )
                                        .get(i_2),
                                    ) {
                                        different = true;
                                    }
                                }
                                i_2 = i_2.wrapping_add(1u64);
                            }
                        }
                    }
                    if different
                        || *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                            .add(SCENE_GRAPH_CUBEMAPS_NEED_REFRESH))
                        .cast::<bool>()
                    {
                        *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                            .add(SCENE_GRAPH_CUBEMAPS_NEED_REFRESH))
                        .cast::<bool>() = false;
                        {
                            {
                                crate::logging::Line::new(INFO, b"__", b"engine.cpp", 4927)
                                    .bytes(b"Creating cubemaps texture")
                                    .newline();
                            }
                            let _p4928 =
                                crate::graphics::frame_timers::gpu_zone(c"Create cubemaps texture");
                            ffi::textures_set_filters(
                                ffi::textures_instance(),
                                9987i32 as u32,
                                9729i32 as u32,
                            );
                            ffi::textures_set_wrap(
                                ffi::textures_instance(),
                                33071i32 as u32,
                                33071i32 as u32,
                            );
                            {
                                let tmp_20 =
                                    std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                                ffi::texture_ref_assign(
                                    (*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                                        .add(SCENE_GRAPH_CUBEMAPS),
                                    tmp_20.create(|dst| {
                                        ffi::textures_make_flat_cubemap_array_texture(
                                            dst,
                                            ffi::textures_instance(),
                                            6i32,
                                            128i32,
                                            128i32,
                                            34842i32,
                                            6408i32,
                                            0i32 as u8,
                                        );
                                    }),
                                );
                            }
                            ffi::textures_set_texture_name(
                                ffi::textures_instance(),
                                (*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                                    .add(SCENE_GRAPH_CUBEMAPS),
                                c_text(c"Reflection Capture Cubemap Array"),
                            );
                            ffi::textures_delete_unused_textures(ffi::textures_instance());
                        }
                        let graphics_2: Ptr = ffi::graphics_instance();
                        ffi::graphics_push_render_target(graphics_2);
                        ffi::graphics_set_color_mask(
                            ffi::graphics_instance(),
                            true,
                            true,
                            true,
                            true,
                        );
                        ffi::graphics_set_viewport(
                            graphics_2,
                            0i32,
                            0i32,
                            128i32.wrapping_mul(6i32),
                            128i32,
                        );
                        {
                            let mut tex_index: u64 = 0i32 as u64;
                            let num_tex: u64 = view::elements::<4>(textures).len();
                            while tex_index < num_tex {
                                {
                                    let tex_storage = std::pin::pin!(Storage::<4>::new(Some(
                                        ffi::drop_texture_ref
                                    )));
                                    let tex = tex_storage.create(|dst| {
                                        ffi::init_texture_ref(
                                            dst,
                                            view::elements::<4>(textures).get(tex_index),
                                        );
                                    });
                                    ffi::textures_ensure_in_vram(ffi::textures_instance(), tex);
                                    let mut width: i32 = 128i32;
                                    let mut height: i32 = 128i32;
                                    let mut level: i32 = 0i32;
                                    while (width >= 1i32) && (height >= 1i32) {
                                        {
                                            let mut i_3: i32 = 0i32;
                                            while i_3 < 6i32 {
                                                {
                                                    // (Overgrowth Online stage 5.0: face i into the layer's i-th slot, BlitRenderTarget)
                                                    ffi::graphics_set_scissor_test(
                                                        ffi::graphics_instance(),
                                                        false,
                                                    );
                                                    {
                                                        let tmp_21 =
                                                            std::pin::pin!(Storage::<112>::new(
                                                                Some(ffi::drop_render_target,)
                                                            ));
                                                        let tmp_22 = std::pin::pin!(
                                                            Storage::<16>::new(None)
                                                        );
                                                        let tmp_23 =
                                                            std::pin::pin!(Storage::<112>::new(
                                                                Some(ffi::drop_render_target,)
                                                            ));
                                                        let tmp_24 = std::pin::pin!(
                                                            Storage::<16>::new(None)
                                                        );
                                                        ffi::graphics_blit_render_target_2(
                                                            graphics_2,
                                                            ffi::render_target_color_2(
                                                                tmp_21.create(|dst| {
                                                                    ffi::init_render_target(dst);
                                                                }),
                                                                tex,
                                                                level,
                                                                i_3,
                                                            ),
                                                            0i32,
                                                            tmp_22.create(|dst| {
                                                                ffi::init_pixel_rect(
                                                                    dst, 0i32, 0i32, width, height,
                                                                );
                                                            }),
                                                            ffi::render_target_color_2(
                                                                tmp_23.create(|dst| {
                                                                    ffi::init_render_target(dst);
                                                                }),
                                                                (*this
                                                                    .add(ENGINE_SCENEGRAPH)
                                                                    .cast::<Ptr>())
                                                                .add(SCENE_GRAPH_CUBEMAPS),
                                                                level,
                                                                tex_index as i32,
                                                            ),
                                                            0i32,
                                                            tmp_24.create(|dst| {
                                                                ffi::init_pixel_rect(
                                                                    dst,
                                                                    width.wrapping_mul(i_3),
                                                                    0i32,
                                                                    width,
                                                                    height,
                                                                );
                                                            }),
                                                        );
                                                    }
                                                }
                                                i_3 = i_3.wrapping_add(1i32);
                                            }
                                        }
                                        level = level.wrapping_add(1i32);
                                        width = width.wrapping_div(2i32);
                                        height = height.wrapping_div(2i32);
                                    }
                                }
                                tex_index = tex_index.wrapping_add(1u64);
                            }
                        }
                        ffi::graphics_pop_render_target(graphics_2);
                        ffi::vector_assign_6(
                            (*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                                .add(SCENE_GRAPH_SUB_CUBEMAPS),
                            textures,
                        );
                    }
                } else {
                    ffi::texture_ref_clear(
                        (*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_CUBEMAPS),
                    );
                    *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                        .add(SCENE_GRAPH_CUBEMAPS_NEED_REFRESH))
                    .cast::<bool>() = true;
                }
            }
        }
    }
    pub fn shadows(&mut self) {
        let Some(world) = self.world.as_ref() else {
            return;
        };
        let this = self.runtime.engine.as_ptr();
        unsafe {
            let graphics = ffi::graphics_instance();
            if *ffi::global_shadow_cache_dirty().cast::<bool>() {
                let _p4969 = crate::graphics::frame_timers::gpu_zone(c"Update shadow cache");
                if ffi::update_shadow_cache(*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()) {
                    *ffi::global_shadow_cache_dirty().cast::<bool>() = false;
                }
                *ffi::global_shadow_cache_dirty_sun_moved().cast::<bool>() = false;
                *ffi::global_shadow_cache_dirty_level_loaded().cast::<bool>() = false;
            }
            if !(*ffi::global_g_simple_shadows().cast::<bool>())
                && *ffi::global_g_level_shadows().cast::<bool>()
            {
                ffi::update_shadow_cascades(*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>());
            }
        }
    }
    pub fn dynamic_probes(&mut self) {
        let Some(world) = self.world.as_ref() else {
            return;
        };
        let this = self.runtime.engine.as_ptr();
        unsafe {
            let graphics = ffi::graphics_instance();
            let graphics_config = graphics.add(GRAPHICS_CONFIG);
            // Updated dynamic character cubemap if that is enabled
            if *this.add(ENGINE_NUM_AVATARS).cast::<i32>() != 0i32 {
                let _p4983 = crate::graphics::frame_timers::gpu_zone(c"Update dynamic cubemap");
                let player_obj: Ptr = ffi::scene_graph_get_object_from_id(
                    *this.add(ENGINE_SCENEGRAPH).cast::<Ptr>(),
                    *(view::elements::<4>(this.add(ENGINE_AVATAR_IDS)).get(0i32 as u64))
                        .cast::<i32>(),
                );
                if *graphics_config
                    .add(GRAPHICS_CONFIG_DYNAMIC_CHARACTER_CUBEMAP)
                    .cast::<bool>()
                {
                    if !player_obj.is_null() {
                        let temp_visible: bool =
                            *player_obj.add(MOVEMENT_OBJECT_VISIBLE).cast::<bool>();
                        *player_obj.add(MOVEMENT_OBJECT_VISIBLE).cast::<bool>() = false;
                        let media_mode: bool = ffi::graphics_media_mode(graphics);
                        ffi::graphics_set_media_mode(graphics, true);
                        static ONCE_CUBE_MAP: OnceValue<4> =
                            OnceValue::new(Some(ffi::drop_texture_ref));
                        let cube_map = ONCE_CUBE_MAP.get(|dst| {
                            ffi::init_texture_ref_2(dst);
                        });
                        if !ffi::texture_ref_valid(cube_map) {
                            {
                                let tmp_25 =
                                    std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                                ffi::texture_ref_assign(
                                    cube_map,
                                    tmp_25.create(|dst| {
                                        ffi::textures_make_cubemap_texture(
                                            dst,
                                            ffi::textures_instance(),
                                            128i32,
                                            128i32,
                                            34842i32,
                                            6408i32,
                                            MIPMAPS,
                                        );
                                    }),
                                );
                            }
                            ffi::textures_set_texture_name(
                                ffi::textures_instance(),
                                cube_map,
                                c_text(c"Dynamic Character Cubemap"),
                            );
                        }
                        ffi::texture_ref_assign(
                            ffi::movement_object_rigged_object(player_obj)
                                .add(RIGGED_OBJECT_CUBE_MAP),
                            cube_map,
                        );
                        {
                            let tmp_26 =
                                std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                            ffi::engine_draw_cube_map(
                                this,
                                tmp_26.create(|dst| {
                                    ffi::init_texture_ref(dst, cube_map);
                                }),
                                player_obj.add(MOVEMENT_OBJECT_POSITION),
                                K_STATIC_AND_DYNAMIC,
                            );
                        }
                        {
                            let tmp_27 =
                                std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                            ffi::cubemap_mip_chain(
                                tmp_27.create(|dst| {
                                    ffi::init_texture_ref(dst, cube_map);
                                }),
                                SPHERE,
                                NULL,
                            );
                        }
                        ffi::graphics_set_media_mode(graphics, media_mode);
                        *player_obj.add(MOVEMENT_OBJECT_VISIBLE).cast::<bool>() = temp_visible;
                    }
                } else {
                    ffi::texture_ref_clear(
                        ffi::movement_object_rigged_object(player_obj).add(RIGGED_OBJECT_CUBE_MAP),
                    );
                }
            }
            if true
                && !(ffi::queue_empty_3(
                    ((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                        .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION))
                    .add(LIGHT_PROBE_COLLECTION_TO_PROCESS),
                ))
            {
                let entry_storage = std::pin::pin!(Storage::<8>::new(None));
                let entry = entry_storage.create(|dst| {
                    copy_bytes(
                        ffi::queue_front_3(
                            ((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                                .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION))
                            .add(LIGHT_PROBE_COLLECTION_TO_PROCESS),
                        ),
                        dst,
                        8,
                    );
                });
                ffi::queue_pop_3(
                    ((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                        .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION))
                    .add(LIGHT_PROBE_COLLECTION_TO_PROCESS),
                );
                let probe: Ptr = ffi::light_probe_collection_get_probe_from_id(
                    (*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                        .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION),
                    *entry.add(LIGHT_PROBE_UPDATE_ENTRY_ID).cast::<i32>(),
                );
                if !probe.is_null() {
                    let _p5015 =
                        crate::graphics::frame_timers::gpu_zone(c"Render light probe cubemap");
                    let media_mode_2: bool = ffi::graphics_media_mode(graphics);
                    ffi::graphics_set_media_mode(graphics, true);
                    // Increase light intensity to make shadows pure black
                    let temp_intensity: f32 = *(((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                        .add(SCENE_GRAPH_PRIMARY_LIGHT))
                    .add(SCENE_LIGHT_INTENSITY))
                    .cast::<f32>();
                    if *entry.add(LIGHT_PROBE_UPDATE_ENTRY_PASS).cast::<i32>() == 0i32 {
                        *(((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                            .add(SCENE_GRAPH_PRIMARY_LIGHT))
                        .add(SCENE_LIGHT_INTENSITY))
                        .cast::<f32>() = 3.0f32;
                    } else {
                        *(((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                            .add(SCENE_GRAPH_PRIMARY_LIGHT))
                        .add(SCENE_LIGHT_INTENSITY))
                        .cast::<f32>() = 1.5f32;
                    }
                    // Draw scene from light probe perspective
                    {
                        let tmp_28 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                        ffi::engine_draw_cube_map(
                            this,
                            tmp_28.create(|dst| {
                                ffi::init_texture_ref(
                                    dst,
                                    ((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                                        .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION))
                                    .add(LIGHT_PROBE_COLLECTION_CUBE_MAP),
                                );
                            }),
                            probe.add(LIGHT_PROBE_POS),
                            K_STATIC_ONLY,
                        );
                    }
                    // Blur cubemap to represent different levels of roughness
                    {
                        let tmp_29 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                        ffi::cubemap_mip_chain(
                            tmp_29.create(|dst| {
                                ffi::init_texture_ref(
                                    dst,
                                    ((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                                        .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION))
                                    .add(LIGHT_PROBE_COLLECTION_CUBE_MAP),
                                );
                            }),
                            SPHERE,
                            NULL,
                        );
                    }
                    // Reset the light intensity
                    *(((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                        .add(SCENE_GRAPH_PRIMARY_LIGHT))
                    .add(SCENE_LIGHT_INTENSITY))
                    .cast::<f32>() = temp_intensity;
                    ffi::graphics_set_media_mode(graphics, media_mode_2);
                    // Read pixels from roughest level of cubemap to get ambient cube
                    let avg_color_storage = std::pin::pin!(Storage::<72>::new(None));
                    let avg_color =
                        avg_color_storage.create(|dst| crate::math::values::clear::<18>(dst));
                    {
                        let tmp_30 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                        ffi::read_average_colors_from_cubemap(
                            avg_color,
                            tmp_30.create(|dst| {
                                ffi::init_texture_ref(
                                    dst,
                                    ((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                                        .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION))
                                    .add(LIGHT_PROBE_COLLECTION_CUBE_MAP),
                                );
                            }),
                        );
                    }
                    {
                        let mut i_4: i32 = 0i32;
                        while i_4 < 6i32 {
                            {
                                if *entry.add(LIGHT_PROBE_UPDATE_ENTRY_PASS).cast::<i32>() == 0i32 {
                                    view::Components::<3>::load(array_element::<12>(
                                        avg_color,
                                        i_4 as isize,
                                    ))
                                    .store(
                                        array_element::<12>(
                                            probe.add(LIGHT_PROBE_AMBIENT_CUBE_COLOR),
                                            i_4 as isize,
                                        ),
                                    );
                                } else {
                                    if *entry.add(LIGHT_PROBE_UPDATE_ENTRY_PASS).cast::<i32>()
                                        == 1i32
                                    {
                                        view::Components::<3>::load(array_element::<12>(
                                            avg_color,
                                            i_4 as isize,
                                        ))
                                        .store(
                                            array_element::<12>(
                                                probe.add(LIGHT_PROBE_AMBIENT_CUBE_COLOR_BUF),
                                                i_4 as isize,
                                            ),
                                        );
                                    }
                                }
                            }
                            i_4 = i_4.wrapping_add(1i32);
                        }
                    }
                }
                // Finalize second bounce light probes
                if *ffi::global_k_light_probe2pass().cast::<bool>()
                    && ffi::queue_empty_3(
                        ((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                            .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION))
                        .add(LIGHT_PROBE_COLLECTION_TO_PROCESS),
                    )
                {
                    {
                        let range4: Ptr = ((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                            .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION))
                        .add(LIGHT_PROBE_COLLECTION_LIGHT_PROBES);
                        let begin4_storage = std::pin::pin!(Storage::<8>::new(None));
                        let begin4 = begin4_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<164>(range4).first);
                        });
                        let end4_storage = std::pin::pin!(Storage::<8>::new(None));
                        let end4 = end4_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<164>(range4).last);
                        });
                        while view::cursor(begin4) != view::cursor(end4) {
                            {
                                let light_probe: Ptr = view::cursor(begin4);
                                {
                                    {
                                        let mut j: i32 = 0i32;
                                        while j < 6i32 {
                                            {
                                                view::Components::<3>::load(array_element::<12>(
                                                    light_probe
                                                        .add(LIGHT_PROBE_AMBIENT_CUBE_COLOR_BUF),
                                                    j as isize,
                                                ))
                                                .store(array_element::<12>(
                                                    light_probe.add(LIGHT_PROBE_AMBIENT_CUBE_COLOR),
                                                    j as isize,
                                                ));
                                            }
                                            j = j.wrapping_add(1i32);
                                        }
                                    }
                                }
                            }
                            view::advance_cursor(begin4, 164);
                        }
                    }
                    *ffi::global_k_light_probe2pass().cast::<bool>() = false;
                }
                ffi::light_probe_collection_update_texture_buffer(
                    (*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                        .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION),
                    *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_BULLET_WORLD))
                        .cast::<Ptr>(),
                );
            }
        }
    }
    pub fn world_debug(&mut self) {
        let Some(world) = self.world.as_ref() else {
            return;
        };
        let this = self.runtime.engine.as_ptr();
        unsafe {
            let num_screens = world.count;
            let graphics = ffi::graphics_instance();
            // Clear background if we have more than one screen, since the screens might not
            // completely cover everything
            if ((num_screens > (1i32 as u32))
                || (*graphics.add(GRAPHICS_RENDER_OUTPUT_DIMS).cast::<i32>()
                    != *graphics.add(GRAPHICS_WINDOW_DIMS).cast::<i32>()))
                || (*graphics
                    .add(GRAPHICS_RENDER_OUTPUT_DIMS)
                    .wrapping_add(4)
                    .cast::<i32>()
                    != *graphics
                        .add(GRAPHICS_WINDOW_DIMS)
                        .wrapping_add(4)
                        .cast::<i32>())
            {
                {
                    let tmp_31 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_32 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::graphics_start_draw(
                        graphics,
                        crate::view::Components::<2>::load(tmp_31.create(|dst| {
                            (view::Components::<2>([0.0f32, 0.0f32])).store(dst);
                        })),
                        crate::view::Components::<2>::load(tmp_32.create(|dst| {
                            (view::Components::<2>([1.0f32, 1.0f32])).store(dst);
                        })),
                        K_WINDOW,
                    );
                }
                {
                    let tmp_33 = std::pin::pin!(Storage::<16>::new(None));
                    ffi::graphics_set_clear_color(
                        graphics,
                        tmp_33.create(|dst| {
                            (view::Components::<4>::splat(0.0f32)).store(dst);
                        }),
                    );
                }
                ffi::graphics_clear(graphics, true);
            }
            // Draw voxel spans
            static mut k_draw_spans: bool = false;
            if k_draw_spans {
                {
                    let mut span_index: i32 = 0i32;
                    let len_2: i32 =
                        view::elements::<24>(ffi::global_g_voxel_field().add(VOXEL_FIELD_SPANS))
                            .len() as i32;
                    while span_index < len_2 {
                        {
                            let span_list: Ptr = view::elements::<24>(
                                ffi::global_g_voxel_field().add(VOXEL_FIELD_SPANS),
                            )
                            .get(span_index as u64);
                            {
                                let range4_2: Ptr = span_list;
                                let begin4_2_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin4_2 = begin4_2_storage.create(|dst| {
                                    ffi::list_begin(dst, range4_2);
                                });
                                let end4_2_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end4_2 = end4_2_storage.create(|dst| {
                                    ffi::list_end(dst, range4_2);
                                });
                                while ffi::std_different_2(begin4_2, end4_2) {
                                    {
                                        let span_storage = std::pin::pin!(Storage::<8>::new(None));
                                        let span = span_storage.create(|dst| {
                                            copy_bytes(ffi::list_iterator_star(begin4_2), dst, 8);
                                        });
                                        {
                                            let voxel_x: i32 = span_index.wrapping_div(
                                                *ffi::global_g_voxel_field()
                                                    .add(VOXEL_FIELD_VOXEL_FIELD_DIMS)
                                                    .wrapping_add(8)
                                                    .cast::<i32>(),
                                            );
                                            let voxel_z: i32 = span_index.wrapping_rem(
                                                *ffi::global_g_voxel_field()
                                                    .add(VOXEL_FIELD_VOXEL_FIELD_DIMS)
                                                    .wrapping_add(8)
                                                    .cast::<i32>(),
                                            );
                                            let pos_storage =
                                                std::pin::pin!(Storage::<12>::new(None));
                                            let pos = pos_storage.create(|dst| {
                                                (view::Components::<3>([
                                                    (*(ffi::global_g_voxel_field()
                                                        .add(VOXEL_FIELD_VOXEL_FIELD_BOUNDS)
                                                        .wrapping_offset(
                                                            (0i32 as isize).wrapping_mul(4),
                                                        ))
                                                    .cast::<f32>()
                                                        + (((voxel_x as f32) + 0.5f32)
                                                            * *ffi::global_g_voxel_field()
                                                                .add(VOXEL_FIELD_VOXEL_SIZE)
                                                                .cast::<f32>())),
                                                    ((((*span.add(VOXEL_SPAN_HEIGHT).cast::<i32>())
                                                        .wrapping_add(
                                                            *span
                                                                .add(VOXEL_SPAN_HEIGHT)
                                                                .wrapping_add(4)
                                                                .cast::<i32>(),
                                                        )
                                                        as f32)
                                                        * 0.5f32)
                                                        * *ffi::global_g_voxel_field()
                                                            .add(VOXEL_FIELD_VOXEL_SIZE)
                                                            .cast::<f32>()),
                                                    (*(ffi::global_g_voxel_field()
                                                        .add(VOXEL_FIELD_VOXEL_FIELD_BOUNDS)
                                                        .wrapping_offset(
                                                            (2i32 as isize).wrapping_mul(4),
                                                        ))
                                                    .cast::<f32>()
                                                        + (((voxel_z as f32) + 0.5f32)
                                                            * *ffi::global_g_voxel_field()
                                                                .add(VOXEL_FIELD_VOXEL_SIZE)
                                                                .cast::<f32>())),
                                                ]))
                                                .store(dst);
                                            });
                                            let box_size_storage =
                                                std::pin::pin!(Storage::<12>::new(None));
                                            let box_size = box_size_storage.create(|dst| {
                                                (view::Components::<3>([
                                                    (*ffi::global_g_voxel_field()
                                                        .add(VOXEL_FIELD_VOXEL_SIZE)
                                                        .cast::<f32>()
                                                        * 0.5f32),
                                                    ((((*span.add(VOXEL_SPAN_HEIGHT).cast::<i32>())
                                                        .wrapping_sub(
                                                            *span
                                                                .add(VOXEL_SPAN_HEIGHT)
                                                                .wrapping_add(4)
                                                                .cast::<i32>(),
                                                        )
                                                        as f32)
                                                        * 0.5f32)
                                                        * *ffi::global_g_voxel_field()
                                                            .add(VOXEL_FIELD_VOXEL_SIZE)
                                                            .cast::<f32>()),
                                                    (*ffi::global_g_voxel_field()
                                                        .add(VOXEL_FIELD_VOXEL_SIZE)
                                                        .cast::<f32>()
                                                        * 0.5f32),
                                                ]))
                                                .store(dst);
                                            });
                                            {
                                                let tmp_34 =
                                                    std::pin::pin!(Storage::<16>::new(None));
                                                ffi::debug_draw_add_wire_box(
                                                    ffi::debug_draw_instance(),
                                                    pos,
                                                    box_size,
                                                    tmp_34.create(|dst| {
                                                        (view::Components::<4>::splat(1.0f32))
                                                            .store(dst);
                                                    }),
                                                    DELETE_ON_DRAW,
                                                );
                                            }
                                        }
                                    }
                                    ffi::list_iterator_next(begin4_2);
                                }
                            }
                        }
                        span_index = span_index.wrapping_add(1i32);
                    }
                }
            }
            if *(((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION))
            .add(LIGHT_PROBE_COLLECTION_LIGHT_VOLUME_ENABLED))
            .cast::<bool>()
            {
                let _p5088 =
                    crate::graphics::frame_timers::gpu_zone(c"Update light volume objects");
                let mut lvo: Ptr = NULL;
                {
                    let range3: Ptr = (*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                        .add(SCENE_GRAPH_LIGHT_VOLUME_OBJECTS);
                    let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let begin3 = begin3_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<8>(range3).first);
                    });
                    let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let end3 = end3_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<8>(range3).last);
                    });
                    while view::cursor(begin3) != view::cursor(end3) {
                        {
                            let light_volume_object: Ptr = view::cursor(begin3);
                            {
                                lvo = *light_volume_object.cast::<Ptr>();
                            }
                        }
                        view::advance_cursor(begin3, 8);
                    }
                }
                if (!lvo.is_null() && *lvo.add(LIGHT_VOLUME_OBJECT_DIRTY).cast::<bool>())
                    && !(ffi::is_being_moved(
                        *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
                            .cast::<Ptr>(),
                        lvo,
                    ))
                {
                    let dims_storage = std::pin::pin!(Storage::<12>::new(None));
                    let dims = dims_storage.create(|dst| {
                        {
                            zero_bytes(dst, 12);
                            *dst.add(0).cast::<i32>() = 600i32;
                            *dst.add(4).cast::<i32>() = 100i32;
                            *dst.add(8).cast::<i32>() = 100i32;
                        };
                    });
                    let pixels: Ptr = ffi::stack_allocator_alloc(
                        ffi::global_alloc().add(ALLOCATION_STACK),
                        ((((*dims.cast::<i32>()).wrapping_mul(*dims.wrapping_add(4).cast::<i32>()))
                            .wrapping_mul(*dims.wrapping_add(8).cast::<i32>()))
                        .wrapping_mul(4i32) as u64)
                            .wrapping_mul(4u64),
                    );
                    {
                        let mut x: i32 = 0i32;
                        while x < (*dims.cast::<i32>()).wrapping_div(6i32) {
                            {
                                {
                                    let mut y: i32 = 0i32;
                                    while y < *dims.wrapping_add(4).cast::<i32>() {
                                        {
                                            {
                                                let mut z: i32 = 0i32;
                                                while z < *dims.wrapping_add(8).cast::<i32>() {
                                                    {
                                                        let pos_2_storage = std::pin::pin!(
                                                            Storage::<12>::new(None)
                                                        );
                                                        let pos_2 = pos_2_storage.create(|dst| {
                                                            (view::Components::<3>([
                                                                ((x as f32)
                                                                    / ((*dims.cast::<i32>()
                                                                        as f32)
                                                                        / 6.0f32)),
                                                                ((y as f32)
                                                                    / (*dims
                                                                        .wrapping_add(4)
                                                                        .cast::<i32>()
                                                                        as f32)),
                                                                ((z as f32)
                                                                    / (*dims
                                                                        .wrapping_add(8)
                                                                        .cast::<i32>()
                                                                        as f32)),
                                                            ]))
                                                            .store(dst);
                                                        });
                                                        {
                                                            let tmp_35 =
                                                                std::pin::pin!(Storage::<12>::new(
                                                                    None
                                                                ));
                                                            {
                                                                let target = pos_2;
                                                                view::Components::<3>::load(target).sub(view::Components::<3>::load(
                                                                    tmp_35.create(|dst|{(view::Components::<3>::splat(0.5f32)).store(dst);})
                                                                )).store(target)
                                                            };
                                                        }
                                                        {
                                                            let target = pos_2;
                                                            view::Components::<3>::load(target)
                                                                .mul(view::Components::<3>::splat(
                                                                    2.0f32,
                                                                ))
                                                                .store(target)
                                                        };
                                                        {
                                                            let tmp_36 =
                                                                std::pin::pin!(Storage::<12>::new(
                                                                    None
                                                                ));
                                                            view::Components::<3>::load(
                                                                tmp_36.create(|dst| {
                                                                    ffi::mat4_star_2(
                                                                        ffi::object_get_transform(
                                                                            lvo,
                                                                        ),
                                                                        pos_2,
                                                                    )
                                                                    .store(dst);
                                                                }),
                                                            )
                                                            .store(pos_2);
                                                        }
                                                        let color_storage = std::pin::pin!(
                                                            Storage::<72>::new(None)
                                                        );
                                                        let color = color_storage.create(|dst| {
                                                            crate::math::values::clear::<18>(dst)
                                                        });
                                                        let tet:i32=ffi::light_probe_collection_get_tetrahedron(
                                                            (*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION),
                                                             pos_2,
                                                             color,
                                                             1i32.wrapping_neg()
                                                        );
                                                        {
                                                            let mut i_5: i32 = 0i32;
                                                            while i_5 < 6i32 {
                                                                {
                                                                    let avg_storage = std::pin::pin!(
                                                                        Storage::<12>::new(None)
                                                                    );
                                                                    let avg=avg_storage.create(|dst|{(view::Components::<3>::splat(0.0)).store(dst);});
                                                                    let mut opac: f32 = 1.0f32;
                                                                    if tet != 1i32.wrapping_neg() {
                                                                        view::Components::<3>::load(array_element::<12>(color, i_5 as isize)).store(avg);
                                                                    } else {
                                                                        {
                                                                            let tmp_37 = std::pin::pin!(
                                                                                Storage::<12>::new(
                                                                                    None,
                                                                                )
                                                                            );
                                                                            view::Components::<3>::load(
                                                                                tmp_37.create(|dst|{
                                                                                    (view::Components::<3>([0.0f32, 0.0f32, 0.0f32])).store(dst);
                                                                                })
                                                                            ).store(avg);
                                                                        }
                                                                        opac = 0.0f32;
                                                                    }
                                                                    let index: i32 = ((((z
                                                                        .wrapping_mul(
                                                                            (*dims.cast::<i32>())
                                                                                .wrapping_mul(
                                                                                *dims
                                                                                    .wrapping_add(4)
                                                                                    .cast::<i32>(),
                                                                            ),
                                                                        ))
                                                                    .wrapping_add(y.wrapping_mul(
                                                                        *dims.cast::<i32>(),
                                                                    )))
                                                                    .wrapping_add(x))
                                                                    .wrapping_add(
                                                                        (i_5.wrapping_mul(
                                                                            *dims.cast::<i32>(),
                                                                        ))
                                                                        .wrapping_div(6i32),
                                                                    ))
                                                                    .wrapping_mul(4i32);
                                                                    *(array_element::<4>(
                                                                        pixels,
                                                                        index.wrapping_add(0i32)
                                                                            as isize,
                                                                    ))
                                                                    .cast::<f32>() = *(avg
                                                                        .wrapping_offset(
                                                                            (2i32 as isize)
                                                                                .wrapping_mul(4),
                                                                        ))
                                                                    .cast::<f32>();
                                                                    *(array_element::<4>(
                                                                        pixels,
                                                                        index.wrapping_add(1i32)
                                                                            as isize,
                                                                    ))
                                                                    .cast::<f32>() = *(avg
                                                                        .wrapping_offset(
                                                                            (1i32 as isize)
                                                                                .wrapping_mul(4),
                                                                        ))
                                                                    .cast::<f32>();
                                                                    *(array_element::<4>(
                                                                        pixels,
                                                                        index.wrapping_add(2i32)
                                                                            as isize,
                                                                    ))
                                                                    .cast::<f32>() = *(avg
                                                                        .wrapping_offset(
                                                                            (0i32 as isize)
                                                                                .wrapping_mul(4),
                                                                        ))
                                                                    .cast::<f32>();
                                                                    *(array_element::<4>(
                                                                        pixels,
                                                                        index.wrapping_add(3i32)
                                                                            as isize,
                                                                    ))
                                                                    .cast::<f32>() = opac;
                                                                }
                                                                i_5 = i_5.wrapping_add(1i32);
                                                            }
                                                        }
                                                    }
                                                    z = z.wrapping_add(1i32);
                                                }
                                            }
                                        }
                                        y = y.wrapping_add(1i32);
                                    }
                                }
                            }
                            x = x.wrapping_add(1i32);
                        }
                    }
                    {
                        let tmp_38 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                        ffi::texture_ref_assign(
                            ((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                                .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION))
                            .add(LIGHT_PROBE_COLLECTION_AMBIENT_3D_TEX),
                            tmp_38.create(|dst| {
                                ffi::textures_make3_d_texture(
                                    dst,
                                    ffi::textures_instance(),
                                    *dims.cast::<i32>(),
                                    *dims.wrapping_add(4).cast::<i32>(),
                                    *dims.wrapping_add(8).cast::<i32>(),
                                    34842i32,
                                    32993i32,
                                    false,
                                    pixels,
                                );
                            }),
                        );
                    }
                    ffi::textures_set_texture_name(
                        ffi::textures_instance(),
                        ((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                            .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION))
                        .add(LIGHT_PROBE_COLLECTION_AMBIENT_3D_TEX),
                        c_text(c"Ambient Light Volume"),
                    );
                    ffi::stack_allocator_free(ffi::global_alloc().add(ALLOCATION_STACK), pixels);
                    ffi::textures_delete_unused_textures(ffi::textures_instance());
                    *lvo.add(LIGHT_VOLUME_OBJECT_DIRTY).cast::<bool>() = false;
                }
            }
            {
                if (*ffi::global_g_no_reflection_capture().cast::<bool>() as i32) == (false as i32)
                {
                    let _p5134 = crate::graphics::frame_timers::gpu_zone(
                        c"Update reflection capture objects",
                    );
                    {
                        let range3_2: Ptr =
                            (*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_OBJECTS);
                        let begin3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                        let begin3_2 = begin3_2_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<8>(range3_2).first);
                        });
                        let end3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                        let end3_2 = end3_2_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<8>(range3_2).last);
                        });
                        while view::cursor(begin3_2) != view::cursor(end3_2) {
                            {
                                let object: Ptr = view::cursor(begin3_2);
                                {
                                    let obj_4: Ptr = *object.cast::<Ptr>();
                                    let reflection_obj_3: Ptr = obj_4;
                                    if ((ffi::object_get_type(obj_4) as i32)
                                        == (REFLECTION_CAPTURE_OBJECT as i32))
                                        && *reflection_obj_3
                                            .add(REFLECTION_CAPTURE_OBJECT_DIRTY)
                                            .cast::<bool>()
                                    {
                                        let media_mode_3: bool = ffi::graphics_media_mode(graphics);
                                        ffi::graphics_set_media_mode(graphics, true);
                                        // Draw scene from light probe perspective
                                        if !(ffi::texture_ref_valid(
                                            reflection_obj_3
                                                .add(REFLECTION_CAPTURE_OBJECT_CUBE_MAP_REF),
                                        )) {
                                            {
                                                let tmp_39 = std::pin::pin!(Storage::<4>::new(
                                                    Some(ffi::drop_texture_ref)
                                                ));
                                                ffi::texture_ref_assign(
                                                    reflection_obj_3.add(
                                                        REFLECTION_CAPTURE_OBJECT_CUBE_MAP_REF,
                                                    ),
                                                    tmp_39.create(|dst| {
                                                        ffi::textures_make_cubemap_texture(
                                                            dst,
                                                            ffi::textures_instance(),
                                                            128i32,
                                                            128i32,
                                                            34842i32,
                                                            6408i32,
                                                            MIPMAPS,
                                                        );
                                                    }),
                                                );
                                            }
                                            ffi::textures_set_texture_name(
                                                ffi::textures_instance(),
                                                reflection_obj_3
                                                    .add(REFLECTION_CAPTURE_OBJECT_CUBE_MAP_REF),
                                                c_text(c"Reflection Capture Cubemap"),
                                            );
                                        }
                                        {
                                            let tmp_40 = std::pin::pin!(Storage::<4>::new(Some(
                                                ffi::drop_texture_ref
                                            )));
                                            ffi::engine_draw_cube_map(
                                                this,
                                                tmp_40.create(|dst| {
                                                    ffi::init_texture_ref(
                                                        dst,
                                                        reflection_obj_3.add(
                                                            REFLECTION_CAPTURE_OBJECT_CUBE_MAP_REF,
                                                        ),
                                                    );
                                                }),
                                                ffi::object_get_translation(*object.cast::<Ptr>()),
                                                K_STATIC_ONLY,
                                            );
                                        }
                                        // Blur cubemap to represent different levels of roughness
                                        {
                                            let tmp_41 = std::pin::pin!(Storage::<4>::new(Some(
                                                ffi::drop_texture_ref
                                            )));
                                            ffi::cubemap_mip_chain(
                                                tmp_41.create(|dst| {
                                                    ffi::init_texture_ref(
                                                        dst,
                                                        reflection_obj_3.add(
                                                            REFLECTION_CAPTURE_OBJECT_CUBE_MAP_REF,
                                                        ),
                                                    );
                                                }),
                                                SPHERE,
                                                NULL,
                                            );
                                        }
                                        ffi::graphics_set_media_mode(graphics, media_mode_3);
                                        {
                                            let tmp_42 = std::pin::pin!(Storage::<4>::new(Some(
                                                ffi::drop_texture_ref
                                            )));
                                            ffi::read_average_colors_from_cubemap(
                                                reflection_obj_3
                                                    .add(REFLECTION_CAPTURE_OBJECT_AVG_COLOR),
                                                tmp_42.create(|dst| {
                                                    ffi::init_texture_ref(
                                                        dst,
                                                        reflection_obj_3.add(
                                                            REFLECTION_CAPTURE_OBJECT_CUBE_MAP_REF,
                                                        ),
                                                    );
                                                }),
                                            );
                                        }
                                        *((*object.cast::<Ptr>())
                                            .add(REFLECTION_CAPTURE_OBJECT_DIRTY))
                                        .cast::<bool>() = false;
                                        *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                                            .add(SCENE_GRAPH_CUBEMAPS_NEED_REFRESH))
                                        .cast::<bool>() = true;
                                    }
                                }
                            }
                            view::advance_cursor(begin3_2, 8);
                        }
                    }
                }
            }
        }
    }

    pub fn render_view(
        &mut self,
        view: Screen,
        lighting: &mut crate::ViewLighting,
        temporal: &mut crate::ViewTemporal,
    ) {
        if self.world.as_ref().is_none_or(|w| w.count != view.count) || view.index >= view.count {
            return;
        }
        lighting.rays.select(view.source);
        let _history = temporal.attach(view.source, view.count);
        let this = self.runtime.engine.as_ptr();
        unsafe {
            let graphics = ffi::graphics_instance();
            let _p5161 = crate::graphics::frame_timers::gpu_zone(c"Draw screen");
            ffi::push_gpu_profile_range(c_text(c"Draw Screen"));
            ffi::engine_set_viewport_for_camera(
                this,
                view.index as i32,
                view.count as i32,
                K_RENDER,
            );
            if (*graphics
                .add(GRAPHICS_VIEWPORT_DIM)
                .wrapping_add(8)
                .cast::<i32>()
                <= 0i32)
                || (*graphics
                    .add(GRAPHICS_VIEWPORT_DIM)
                    .wrapping_add(12)
                    .cast::<i32>()
                    <= 0i32)
            {
                // More cells than drawable pixels: keep the player, but do not
                // feed an empty viewport into projection or render passes.
                ffi::pop_gpu_profile_range();
                return;
            }
            ffi::active_cameras_set(view.source);
            let _view = crate::spectator::apply(view.index, ffi::active_cameras_get());
            {
                ffi::camera_set_auto_camera(
                    ffi::active_cameras_get(),
                    crate::internal::config::lookup::boolean("auto_camera"),
                );
            }
            if *this.add(ENGINE_LEVEL_LOADED).cast::<bool>() {
                super::draw_lit_scene(this, K_SCREEN, K_FINAL, K_STATIC_AND_DYNAMIC, lighting);
            }
            ffi::pop_gpu_profile_range();
        }
    }

    pub fn menu(&mut self) {
        if self.world.is_some() {
            return;
        }
        let this = self.runtime.engine.as_ptr();
        let menu_pointer = self.menu_pointer;
        unsafe {
            let graphics = ffi::graphics_instance();
            // No level loaded, so draw menu instead
            ffi::graphics_vulkan_menu_warm_up(graphics);
            ffi::draw_shader_notice(graphics);
            ffi::graphics_set_viewport(
                graphics,
                0i32,
                0i32,
                *graphics.add(GRAPHICS_WINDOW_DIMS).cast::<i32>(),
                *graphics
                    .add(GRAPHICS_WINDOW_DIMS)
                    .wrapping_add(4)
                    .cast::<i32>(),
            );
            {
                let tmp_9 = std::pin::pin!(Storage::<16>::new(None));
                ffi::graphics_set_clear_color(
                    graphics,
                    tmp_9.create(|dst| {
                        (view::Components::<4>::splat(0.0f32)).store(dst);
                    }),
                );
            }
            ffi::graphics_clear(graphics, true);
            if !(*this.add(ENGINE_SCRIPTABLE_MENU).cast::<Ptr>()).is_null() {
                let _p4796 = crate::graphics::frame_timers::gpu_zone(c"Draw scriptable menu");
                ffi::scriptable_ui_draw(*this.add(ENGINE_SCRIPTABLE_MENU).cast::<Ptr>());
            }
            ffi::render_im_gui();
            ffi::draw_interface();
            if !menu_pointer && !ffi::want_mouse_im_gui() {
                ffi::game_cursor_draw(this.add(ENGINE_CURSOR));
            }
        }
    }

    pub fn overlays(&mut self) {
        let Some(world) = self.world.as_ref() else {
            return;
        };
        let this = self.runtime.engine.as_ptr();
        unsafe {
            let graphics = ffi::graphics_instance();
            let menu_pointer = self.menu_pointer;
            ffi::session_saves_capture_frame();
            // Draw GUI layer
            ffi::active_cameras_set(0i32);
            {
                let _p5183 = crate::graphics::frame_timers::gpu_zone(c"Draw GUI screen");
                ffi::push_gpu_profile_range(c_text(c"Draw GUI Screen"));
                ffi::graphics_set_viewport(
                    graphics,
                    0i32,
                    0i32,
                    *graphics.add(GRAPHICS_WINDOW_DIMS).cast::<i32>(),
                    *graphics
                        .add(GRAPHICS_WINDOW_DIMS)
                        .wrapping_add(4)
                        .cast::<i32>(),
                );
                if !(*this.add(ENGINE_VIEW_OVERRIDE).cast::<bool>())
                    || *this.add(ENGINE_VIEW_OVERRIDE_GUI).cast::<bool>()
                {
                    ffi::waypoint_hud_begin_frame();
                    ffi::level_draw(
                        *((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_LEVEL))
                            .cast::<Ptr>(),
                    );
                    ffi::difficulty_hud_draw(this);
                    ffi::match_score_draw();
                    ffi::player_sight_draw();
                    if ffi::unique_ptr_as_bool(this.add(ENGINE_PLAYER_MENUS)) {
                        ffi::local_player_menus_draw(ffi::unique_ptr_get(
                            this.add(ENGINE_PLAYER_MENUS),
                        ));
                    }
                    ffi::progression_ui_draw(this);
                    if crate::gui::controls::initialized() {
                        let dims_2_storage = std::pin::pin!(Storage::<8>::new(None));
                        let dims_2 = dims_2_storage.create(|dst| {
                            dst.cast::<[f32; 2]>()
                                .write(crate::gui::controls::display());
                        });
                        ffi::lich_viewer_draw(
                            *dims_2.add(IM_VEC2_X).cast::<f32>(),
                            *dims_2.add(IM_VEC2_Y).cast::<f32>(),
                        );
                    }
                }
                if !ffi::graphics_media_mode(graphics) {
                    {
                        if (*((*((*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                            .add(SCENE_GRAPH_MAP_EDITOR))
                        .cast::<Ptr>())
                        .add(MAP_EDITOR_STATE))
                        .cast::<u32>() as i32)
                            != (K_IN_GAME as i32)
                        {
                            if ffi::path_is_valid(
                                (*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                                    .add(SCENE_GRAPH_LEVEL_PATH),
                            ) {
                                {
                                    let tmp_44 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_45 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::gui_add_debug_text(
                                        this.add(ENGINE_GUI),
                                        tmp_44.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c"_level"));
                                        }),
                                        tmp_45.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                ffi::path_get_original_path(
                                                    (*this.add(ENGINE_SCENEGRAPH).cast::<Ptr>())
                                                        .add(SCENE_GRAPH_LEVEL_PATH),
                                                ),
                                            );
                                        }),
                                        0.5f64 as f32,
                                    );
                                }
                            }
                            if *graphics.add(GRAPHICS_NAV_MESH_OUT_OF_DATE).cast::<bool>() {
                                {
                                    let tmp_46 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_47 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::gui_add_debug_text(
                                        this.add(ENGINE_GUI),
                                        tmp_46.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c"_nav_update"));
                                        }),
                                        tmp_47.create(|dst| {
                                            ffi::init_basic_string(
                                                dst,
                                                c_text(c"Nav mesh needs update"),
                                            );
                                        }),
                                        0.5f64 as f32,
                                    );
                                }
                            }
                            if ffi::online_is_active(ffi::online_instance()) {
                                if ffi::online_build_session(ffi::online_instance()) {
                                    {
                                        let tmp_48 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_49 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::gui_add_debug_text(
                                            this.add(ENGINE_GUI),
                                            tmp_48.create(|dst| {
                                                ffi::init_basic_string(dst, c_text(c"_mp_saved"));
                                            }),
                                            tmp_49.create(|dst| {
                                                ffi::online_save_state_text(
                                                    dst,
                                                    ffi::online_instance(),
                                                );
                                            }),
                                            0.5f64 as f32,
                                        );
                                    }
                                } else {
                                    {
                                        let tmp_50 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        let tmp_51 = std::pin::pin!(Storage::<32>::new(Some(
                                            ffi::drop_basic_string
                                        )));
                                        ffi::gui_add_debug_text(
                                            this.add(ENGINE_GUI),
                                             tmp_50.create(|dst|{ffi::init_basic_string(dst, c_text(c"_mp_saved"));}),
                                             tmp_51.create(|dst|{
                                                ffi::init_basic_string(
                                                    dst,
                                                     c_text(
                                                        c"Building is off in this session: edits here aren't shared (Windows > Multiplayer settings)"
                                                    )
                                                );
                                            }),
                                             0.5f64 as f32
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
                let show_stats = crate::internal::config::lookup::boolean("fps_label")
                    && !ffi::graphics_media_mode(graphics);
                if let Some((mut rates, [mean, fastest, slowest])) =
                    crate::traffic::sample(show_stats)
                {
                    let fps = |ms: f64| {
                        if ms > 0.0 {
                            (1000.0 / ms).round() as i32
                        } else {
                            0
                        }
                    };
                    let (frames, times) = if mean > 0.0 {
                        ffi::format_string_4(
                            this.add(ENGINE_FPS_LABEL_STR),
                            64,
                            c_text(c"FPS: [%d, %d] avg: %d"),
                            fps(slowest),
                            fps(fastest),
                            fps(mean),
                        );
                        ffi::format_string_5(
                            this.add(ENGINE_FRAME_TIME_LABEL_STR),
                            64,
                            c_text(c"Frame time: [%.3f, %.3f] ms avg: %.3f ms"),
                            fastest,
                            slowest,
                            mean,
                        );
                        (
                            std::ffi::CStr::from_ptr(this.add(ENGINE_FPS_LABEL_STR).cast())
                                .to_bytes(),
                            std::ffi::CStr::from_ptr(this.add(ENGINE_FRAME_TIME_LABEL_STR).cast())
                                .to_bytes(),
                        )
                    } else {
                        (
                            "FPS: sampling".as_bytes(),
                            "Frame time: sampling".as_bytes(),
                        )
                    };
                    crate::online::online::add_link_rates(ffi::online_instance(), &mut rates);
                    let network = rates.label();
                    for (key, bytes) in [
                        (c"_framerate", frames),
                        (c"_frametime", times),
                        (c"_network", network.as_bytes()),
                    ] {
                        let name = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let line = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::gui_add_debug_text(
                            this.add(ENGINE_GUI),
                            name.create(|dst| ffi::init_basic_string(dst, c_text(key))),
                            line.create(|dst| {
                                crate::text::from_bytes(
                                    dst,
                                    bytes.as_ptr().cast_mut(),
                                    bytes.len() as u64,
                                );
                            }),
                            1.5,
                        );
                    }
                }
                // Make sure glActiveTexture is synced up -- not sure why this should be necessary but it seems to be
                // Otherwise character shadows break in game mode
                ffi::textures_invalidate_bind_cache(ffi::textures_instance());
                if false {
                    ffi::draw_histogram();
                }
                ffi::pop_gpu_profile_range();
            }
            // Draw camera preview
            if *this.add(ENGINE_LEVEL_LOADED).cast::<bool>() {
                ffi::draw_im_gui_camera_preview(
                    this,
                    *this.add(ENGINE_SCENEGRAPH).cast::<Ptr>(),
                    graphics,
                );
            }
            if !ffi::graphics_media_mode(graphics) {
                ffi::graphics_set_viewport(
                    graphics,
                    0i32,
                    0i32,
                    *graphics.add(GRAPHICS_WINDOW_DIMS).cast::<i32>(),
                    *graphics
                        .add(GRAPHICS_WINDOW_DIMS)
                        .wrapping_add(4)
                        .cast::<i32>(),
                );
                {
                    let _p5263 =
                        crate::graphics::frame_timers::gpu_zone(c"Render Dear ImGui screen");
                    ffi::render_im_gui();
                    ffi::draw_interface();
                }
                if !menu_pointer && !ffi::want_mouse_im_gui() {
                    let _p5268 = crate::graphics::frame_timers::gpu_zone(c"Draw cursor");
                    ffi::game_cursor_draw(this.add(ENGINE_CURSOR));
                }
            }
        }
    }
    pub fn fade(&mut self) {
        let Some(world) = self.world.as_ref() else {
            return;
        };
        let this = self.runtime.engine.as_ptr();
        unsafe {
            let fade_ticks: f32 = 300.0f32;
            if *this.add(ENGINE_LEVEL_HAS_SCREENSHOT).cast::<bool>()
                && ((*this.add(ENGINE_FIRST_LEVEL_DRAWN).cast::<u32>()
                    == ((2147483647i32 as u32).wrapping_mul(2u32)).wrapping_add(1u32))
                    || ((ffi::sdl_ts_get_ticks() as f32)
                        < ((*this.add(ENGINE_FIRST_LEVEL_DRAWN).cast::<u32>() as f32)
                            + fade_ticks)))
            {
                if (*this.add(ENGINE_FIRST_LEVEL_DRAWN).cast::<u32>()
                    == ((2147483647i32 as u32).wrapping_mul(2u32)).wrapping_add(1u32))
                    && !(*this.add(ENGINE_WAITING_FOR_INPUT).cast::<bool>())
                {
                    *this.add(ENGINE_FIRST_LEVEL_DRAWN).cast::<u32>() = ffi::sdl_ts_get_ticks();
                }
                // no coloring
                let graphics_3: Ptr = ffi::graphics_instance();
                let shaders: Ptr = ffi::shaders_instance();
                let shader_id: i32 = {
                    let tmp_57 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::shaders_return_program(
                        shaders,
                        tmp_57.create(|dst| {
                            ffi::init_basic_string(
                                dst,
                                c_text(c"simple_2d #TEXTURE #FLIPPED #LEVEL_SCREENSHOT"),
                            );
                        }),
                    )
                };
                ffi::shaders_create_program(shaders, shader_id);
                let uniform_mvp_mat: i32 = {
                    let tmp_58 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::shaders_return_shader_variable(
                        shaders,
                        tmp_58.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"mvp_mat"));
                        }),
                        shader_id,
                    )
                };
                let uniform_color: i32 = {
                    let tmp_59 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::shaders_return_shader_variable(
                        shaders,
                        tmp_59.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"color"));
                        }),
                        shader_id,
                    )
                };
                ffi::shaders_set_program(shaders, shader_id);
                let gl_state_storage = std::pin::pin!(Storage::<20>::new(None));
                let gl_state = gl_state_storage.create(|dst| {
                    ffi::init_gl_state(dst);
                });
                *gl_state.add(GL_STATE_BLEND).cast::<bool>() = true;
                *gl_state.add(GL_STATE_CULL_FACE).cast::<bool>() = false;
                *gl_state.add(GL_STATE_DEPTH_WRITE).cast::<bool>() = false;
                *gl_state.add(GL_STATE_DEPTH_TEST).cast::<bool>() = false;
                ffi::graphics_set_gl_state(graphics_3, gl_state);
                let proj_mat_storage = std::pin::pin!(Storage::<64>::new(None));
                let proj_mat = proj_mat_storage.create(|dst| {
                    ffi::init_tmat4x4(dst);
                });
                {
                    let tmp_60 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_61 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_62 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_63 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_64 = std::pin::pin!(Storage::<64>::new(None));
                    let tmp_65 = std::pin::pin!(Storage::<64>::new(None));
                    ffi::tmat4x4_assign(
                        proj_mat,
                        tmp_65.create(|dst| {
                            ffi::reverse_z(
                                dst,
                                tmp_64.create(|dst| {
                                    ffi::glm_ortho(
                                        dst,
                                        tmp_60.put(0.0f32),
                                        tmp_61.put(
                                            *graphics_3.add(GRAPHICS_WINDOW_DIMS).cast::<i32>()
                                                as f32,
                                        ),
                                        tmp_62.put(0.0f32),
                                        tmp_63.put(
                                            *graphics_3
                                                .add(GRAPHICS_WINDOW_DIMS)
                                                .wrapping_add(4)
                                                .cast::<i32>()
                                                as f32,
                                        ),
                                    );
                                }),
                            );
                        }),
                    );
                }
                let modelview_mat_storage = std::pin::pin!(Storage::<64>::new(None));
                let modelview_mat = {
                    let tmp_66 = std::pin::pin!(Storage::<4>::new(None));
                    modelview_mat_storage.create(|dst| {
                        ffi::init_tmat4x4_3(dst, tmp_66.put(1.0f32));
                    })
                };
                let where_value_storage = std::pin::pin!(Storage::<8>::new(None));
                let where_value = where_value_storage.create(|dst| {
                    (view::Components::<2>::splat(0.0)).store(dst);
                });
                let size_storage = std::pin::pin!(Storage::<8>::new(None));
                let size = {
                    let tmp_67 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                    let tmp_68 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                    size_storage.create(|dst| {
                        (view::Components::<2>([
                            ffi::textures_get_width(
                                ffi::textures_instance(),
                                tmp_67.create(|dst| {
                                    ffi::texture_asset_get_texture_ref(
                                        dst,
                                        ffi::asset_ref_get(this.add(ENGINE_LEVEL_SCREENSHOT)),
                                    );
                                }),
                            ) as f32,
                            ffi::textures_get_height(
                                ffi::textures_instance(),
                                tmp_68.create(|dst| {
                                    ffi::texture_asset_get_texture_ref(
                                        dst,
                                        ffi::asset_ref_get(this.add(ENGINE_LEVEL_SCREENSHOT)),
                                    );
                                }),
                            ) as f32,
                        ]))
                        .store(dst);
                    })
                };
                {
                    let target = size;
                    view::Components::<2>::load(target)
                        .div(view::Components::<2>::splat(
                            *(size.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>(),
                        ))
                        .store(target)
                };
                {
                    let target = size;
                    view::Components::<2>::load(target)
                        .mul(view::Components::<2>::splat(
                            *graphics_3
                                .add(GRAPHICS_WINDOW_DIMS)
                                .wrapping_add(4)
                                .cast::<i32>() as f32,
                        ))
                        .store(target)
                };
                {
                    let tmp_69 = std::pin::pin!(Storage::<8>::new(None));
                    view::Components::<2>::load(tmp_69.create(|dst| {
                        (view::Components::<2>([
                            ((*graphics_3.add(GRAPHICS_WINDOW_DIMS).cast::<i32>() as f32) * 0.5f32),
                            ((*graphics_3
                                .add(GRAPHICS_WINDOW_DIMS)
                                .wrapping_add(4)
                                .cast::<i32>() as f32)
                                * 0.5f32),
                        ]))
                        .store(dst);
                    }))
                    .store(where_value);
                }
                {
                    let tmp_70 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_71 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_72 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_73 = std::pin::pin!(Storage::<12>::new(None));
                    let tmp_74 = std::pin::pin!(Storage::<64>::new(None));
                    ffi::tmat4x4_assign(
                        modelview_mat,
                        tmp_74.create(|dst| {
                            ffi::glm_translate(
                                dst,
                                modelview_mat,
                                tmp_73.create(|dst| {
                                    ffi::init_tvec3(
                                        dst,
                                        tmp_70.put(
                                            *(where_value
                                                .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                            .cast::<f32>()
                                                - (*(size.wrapping_offset(
                                                    (0i32 as isize).wrapping_mul(4),
                                                ))
                                                .cast::<f32>()
                                                    * 0.5f32),
                                        ),
                                        tmp_71.put(
                                            *(where_value
                                                .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                            .cast::<f32>()
                                                - (*(size.wrapping_offset(
                                                    (1i32 as isize).wrapping_mul(4),
                                                ))
                                                .cast::<f32>()
                                                    * 0.5f32),
                                        ),
                                        tmp_72.put(0i32),
                                    );
                                }),
                            );
                        }),
                    );
                }
                {
                    let tmp_75 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_76 = std::pin::pin!(Storage::<12>::new(None));
                    let tmp_77 = std::pin::pin!(Storage::<64>::new(None));
                    ffi::tmat4x4_assign(
                        modelview_mat,
                        tmp_77.create(|dst| {
                            ffi::glm_scale(
                                dst,
                                modelview_mat,
                                tmp_76.create(|dst| {
                                    ffi::init_tvec3_2(
                                        dst,
                                        size.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                                        size.wrapping_offset((1i32 as isize).wrapping_mul(4)),
                                        tmp_75.put(1.0f32),
                                    );
                                }),
                            );
                        }),
                    );
                }
                {
                    let tmp_78 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_79 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_80 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_81 = std::pin::pin!(Storage::<12>::new(None));
                    let tmp_82 = std::pin::pin!(Storage::<64>::new(None));
                    ffi::tmat4x4_assign(
                        modelview_mat,
                        tmp_82.create(|dst| {
                            ffi::glm_translate(
                                dst,
                                modelview_mat,
                                tmp_81.create(|dst| {
                                    ffi::init_tvec3_2(
                                        dst,
                                        tmp_78.put(0.5f32),
                                        tmp_79.put(0.5f32),
                                        tmp_80.put(0.5f32),
                                    );
                                }),
                            );
                        }),
                    );
                }
                {
                    let tmp_83 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_84 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_85 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_86 = std::pin::pin!(Storage::<12>::new(None));
                    let tmp_87 = std::pin::pin!(Storage::<64>::new(None));
                    ffi::tmat4x4_assign(
                        modelview_mat,
                        tmp_87.create(|dst| {
                            ffi::glm_translate(
                                dst,
                                modelview_mat,
                                tmp_86.create(|dst| {
                                    ffi::init_tvec3_2(
                                        dst,
                                        tmp_83.put(-0.5f32),
                                        tmp_84.put(-0.5f32),
                                        tmp_85.put(-0.5f32),
                                    );
                                }),
                            );
                        }),
                    );
                }
                let mvp_mat_storage = std::pin::pin!(Storage::<64>::new(None));
                let mvp_mat = mvp_mat_storage.create(|dst| {
                    ffi::glm_detail_star(dst, proj_mat, modelview_mat);
                });
                static ONCE_VERTS: OnceValue<64> = OnceValue::new(None);
                let verts = ONCE_VERTS.get(|dst| {
                    {
                        zero_bytes(dst, 64);
                        *dst.add(0).cast::<f32>() = 0i32 as f32;
                        *dst.add(4).cast::<f32>() = 0i32 as f32;
                        *dst.add(8).cast::<f32>() = 0i32 as f32;
                        *dst.add(12).cast::<f32>() = 0i32 as f32;
                        *dst.add(16).cast::<f32>() = 1_f32;
                        *dst.add(20).cast::<f32>() = 0i32 as f32;
                        *dst.add(24).cast::<f32>() = 1_f32;
                        *dst.add(28).cast::<f32>() = 0i32 as f32;
                        *dst.add(32).cast::<f32>() = 1_f32;
                        *dst.add(36).cast::<f32>() = 1_f32;
                        *dst.add(40).cast::<f32>() = 1_f32;
                        *dst.add(44).cast::<f32>() = 1_f32;
                        *dst.add(48).cast::<f32>() = 0i32 as f32;
                        *dst.add(52).cast::<f32>() = 1_f32;
                        *dst.add(56).cast::<f32>() = 0i32 as f32;
                        *dst.add(60).cast::<f32>() = 1_f32;
                    };
                });
                static ONCE_INDICES: OnceValue<24> = OnceValue::new(None);
                let indices = ONCE_INDICES.get(|dst| {
                    {
                        zero_bytes(dst, 24);
                        *dst.add(0).cast::<u32>() = 0i32 as u32;
                        *dst.add(4).cast::<u32>() = 1i32 as u32;
                        *dst.add(8).cast::<u32>() = 2i32 as u32;
                        *dst.add(12).cast::<u32>() = 0i32 as u32;
                        *dst.add(16).cast::<u32>() = 2i32 as u32;
                        *dst.add(20).cast::<u32>() = 3i32 as u32;
                    };
                });
                static ONCE_VERT_VBO: OnceValue<20> = OnceValue::new(Some(ffi::drop_vbo_container));
                let vert_vbo = ONCE_VERT_VBO.get(|dst| {
                    ffi::init_vbo_container(dst);
                });
                static ONCE_INDEX_VBO: OnceValue<20> =
                    OnceValue::new(Some(ffi::drop_vbo_container));
                let index_vbo = ONCE_INDEX_VBO.get(|dst| {
                    ffi::init_vbo_container(dst);
                });
                static mut vbo_filled: bool = false;
                if !vbo_filled {
                    ffi::vbo_container_fill(
                        vert_vbo,
                        ((K_VBO_FLOAT as i32) | (K_VBO_STATIC as i32)) as i8,
                        64u64 as u32,
                        verts,
                    );
                    ffi::vbo_container_fill(
                        index_vbo,
                        ((K_VBO_ELEMENT as i32) | (K_VBO_STATIC as i32)) as i8,
                        24u64 as u32,
                        indices,
                    );
                    vbo_filled = true;
                }
                ffi::begin_textured_quad(shader_id, vert_vbo, index_vbo);
                let num_indices: i32 = 6i32;
                ffi::shaders_set_uniform_mat4(ffi::shaders_instance(), uniform_mvp_mat, mvp_mat);
                let color_2_storage = std::pin::pin!(Storage::<16>::new(None));
                let color_2 = color_2_storage.create(|dst| {
                    (view::Components::<4>::splat(1.0f32)).store(dst);
                });
                if !(*this.add(ENGINE_WAITING_FOR_INPUT).cast::<bool>()) {
                    *(color_2.wrapping_offset((3i32 as isize).wrapping_mul(4))).cast::<f32>() =
                        1.0f32
                            - ((ffi::sdl_ts_get_ticks()
                                .wrapping_sub(*this.add(ENGINE_FIRST_LEVEL_DRAWN).cast::<u32>())
                                as f32)
                                / fade_ticks);
                }
                ffi::shaders_set_uniform_vec4(
                    ffi::shaders_instance(),
                    uniform_color,
                    color_2.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                );
                ffi::textures_bind_texture_3(
                    ffi::textures_instance(),
                    this.add(ENGINE_LEVEL_SCREENSHOT),
                    0i32,
                );
                ffi::graphics_draw_elements(
                    graphics_3,
                    4i32 as u32,
                    num_indices as u32,
                    5125i32 as u32,
                    NULL,
                );
                ffi::graphics_end_vertex_layout(graphics_3);
                ffi::graphics_bind_element_vbo(graphics_3, 0i32);
                ffi::graphics_bind_array_vbo(graphics_3, 0i32);
                ffi::graphics_reset_vertex_attrib_arrays(graphics_3);
                if *this.add(ENGINE_WAITING_FOR_INPUT).cast::<bool>() {
                    // Draw loading screen tip
                    let font_size: i32 = {
                        crate::math::scalar::maximum::<i32>(
                            18i32,
                            crate::math::scalar::minimum::<i32>(
                                (*ffi::graphics_instance()
                                    .add(GRAPHICS_WINDOW_DIMS)
                                    .wrapping_add(4)
                                    .cast::<i32>())
                                .wrapping_div(30i32),
                                (*ffi::graphics_instance()
                                    .add(GRAPHICS_WINDOW_DIMS)
                                    .cast::<i32>())
                                .wrapping_div(50i32),
                            ),
                        )
                    };
                    let metrics_storage = std::pin::pin!(Storage::<28>::new(None));
                    let metrics = {
                        let tmp_91 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_92 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        metrics_storage.create(|dst| {
                            ffi::as_text_context_as_get_text_atlas_metrics(
                                dst,
                                ffi::global_g_as_text_context(),
                                tmp_91.create(|dst| {
                                    ffi::init_basic_string(
                                        dst,
                                        *ffi::global_font_path().cast::<Ptr>(),
                                    );
                                }),
                                font_size,
                                0i32,
                                tmp_92.create(|dst| {
                                    ffi::init_basic_string(dst, this.add(ENGINE_LOAD_SCREEN_TIP));
                                }),
                            );
                        })
                    };
                    let pos_3_storage = std::pin::pin!(Storage::<8>::new(None));
                    let pos_3 = pos_3_storage.create(|dst| {
                        {
                            zero_bytes(dst, 8);
                            *dst.add(0).cast::<i32>() =
                                ((*graphics_3.add(GRAPHICS_WINDOW_DIMS).cast::<i32>())
                                    .wrapping_div(2i32))
                                .wrapping_sub(
                                    (*metrics
                                        .add(TEXT_METRICS_BOUNDS)
                                        .wrapping_add(8)
                                        .cast::<i32>())
                                    .wrapping_div(2i32),
                                );
                            *dst.add(4).cast::<i32>() = ((*graphics_3
                                .add(GRAPHICS_WINDOW_DIMS)
                                .wrapping_add(4)
                                .cast::<i32>())
                            .wrapping_div(2i32))
                            .wrapping_sub(font_size.wrapping_div(2i32));
                        };
                    });
                    {
                        let tmp_93 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_94 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_95 = std::pin::pin!(Storage::<16>::new(None));
                        ffi::as_text_context_as_draw_text_atlas(
                            ffi::global_g_as_text_context(),
                            tmp_93.create(|dst| {
                                ffi::init_basic_string(dst, *ffi::global_font_path().cast::<Ptr>());
                            }),
                            font_size,
                            0i32,
                            tmp_94.create(|dst| {
                                ffi::init_basic_string(dst, this.add(ENGINE_LOAD_SCREEN_TIP));
                            }),
                            *pos_3.cast::<i32>(),
                            *pos_3.wrapping_add(4).cast::<i32>(),
                            crate::view::Components::<4>::load(tmp_95.create(|dst| {
                                (view::Components::<4>::splat(1.0f32)).store(dst);
                            })),
                        );
                    }
                    // Add spacing
                    {
                        let place = pos_3.wrapping_add(4);
                        *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(
                            (*metrics
                                .add(TEXT_METRICS_BOUNDS)
                                .wrapping_add(12)
                                .cast::<i32>())
                            .wrapping_add(font_size),
                        );
                    };
                    // Draw button prompt text
                    let pulse_while_waiting_for_input: f32 = (ffi::powf(
                        ffi::sinf(
                            ((ffi::sdl_ts_get_ticks() as f32)
                                - *this.add(ENGINE_FINISHED_LOADING_TIME).cast::<f32>())
                                / (0.5f32 * 1000.0f32),
                        ),
                        2.0f32,
                    ) / 2.0f32)
                        + 0.5f32;
                    let button_prompt_text_storage =
                        std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let button_prompt_text = button_prompt_text_storage.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Press any key to continue"));
                    });
                    if ffi::online_is_active(ffi::online_instance()) {
                        if ffi::online_is_hosting(ffi::online_instance()) {
                            if ffi::online_get_player_count(ffi::online_instance()) > (0i32 as u32)
                            {
                                if ffi::online_all_clients_ready(ffi::online_instance()) {
                                    ffi::basic_string_assign_2(
                                        button_prompt_text,
                                        c_text(
                                            c"All clients are ready. \x0aPress any key to continue",
                                        ),
                                    );
                                } else {
                                    ffi::basic_string_assign_2(
                                        button_prompt_text,
                                        c_text(c"Waiting for all clients to load"),
                                    );
                                }
                            } else {
                                ffi::basic_string_assign_2(
                                    button_prompt_text,
                                    c_text(c"Press any key to continue"),
                                );
                            }
                        } else {
                            ffi::basic_string_assign_2(
                                button_prompt_text,
                                c_text(c"Waiting for the host to start the game"),
                            );
                        }
                    }
                    if (*this.add(ENGINE_LOAD_SCREEN_TIP).cast::<i8>() as i32) == (0i8 as i32) {
                        let prompt_metrics_storage = std::pin::pin!(Storage::<28>::new(None));
                        let prompt_metrics = {
                            let tmp_96 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            prompt_metrics_storage.create(|dst| {
                                ffi::as_text_context_as_get_text_atlas_metrics(
                                    dst,
                                    ffi::global_g_as_text_context(),
                                    tmp_96.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            *ffi::global_font_path().cast::<Ptr>(),
                                        );
                                    }),
                                    font_size,
                                    0i32,
                                    button_prompt_text,
                                );
                            })
                        };
                        *pos_3.cast::<i32>() =
                            ((*graphics_3.add(GRAPHICS_WINDOW_DIMS).cast::<i32>())
                                .wrapping_div(2i32))
                            .wrapping_sub(
                                (*prompt_metrics
                                    .add(TEXT_METRICS_BOUNDS)
                                    .wrapping_add(8)
                                    .cast::<i32>())
                                .wrapping_div(2i32),
                            );
                    }
                    {
                        let tmp_97 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_98 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_99 = std::pin::pin!(Storage::<16>::new(None));
                        ffi::as_text_context_as_draw_text_atlas(
                            ffi::global_g_as_text_context(),
                            tmp_97.create(|dst| {
                                ffi::init_basic_string(dst, *ffi::global_font_path().cast::<Ptr>());
                            }),
                            font_size,
                            0i32,
                            button_prompt_text,
                            *pos_3.cast::<i32>(),
                            *pos_3.wrapping_add(4).cast::<i32>(),
                            crate::view::Components::<4>::load(tmp_99.create(|dst| {
                                ({
                                    let v = view::Components::<3>::load(tmp_98.create(|dst| {
                                        (view::Components::<3>::splat(
                                            pulse_while_waiting_for_input,
                                        ))
                                        .store(dst);
                                    }))
                                    .0;
                                    view::Components::<4>([v[0], v[1], v[2], 1.0f32])
                                })
                                .store(dst);
                            })),
                        );
                    }
                    ffi::textures_invalidate_bind_cache(ffi::textures_instance());
                }
            }
        }
    }

    pub fn finish(mut self) -> Runtime {
        drop(self.world.take());
        let this = self.runtime.engine.as_ptr();
        unsafe {
            ffi::decal_textures_draw(ffi::decal_textures_instance());
            ffi::active_cameras_update_prev_view_mats(ffi::active_cameras_instance());
            *ffi::global_prev_view_time().cast::<f32>() =
                *ffi::global_game_timer().add(TIMER_GAME_TIME).cast::<f32>()
                    + (ffi::timer_get_interp_weight(ffi::global_game_timer()) / 120.0f32);
            {
                let _p5409 = crate::graphics::frame_timers::gpu_zone(c"Error check");
                if (*this
                    .add(ENGINE_PRINTED_RENDERING_ERROR_MESSAGE)
                    .cast::<bool>() as i32)
                    == (false as i32)
                {
                    if ffi::check_gl_error(
                    0i32,
                     c_text(c""),
                     c_text(
                        c"General error in OpenGL rendering context. Please report with logfile to bugs@wolfire.com"
                    )
                ) {
                    *this.add(ENGINE_PRINTED_RENDERING_ERROR_MESSAGE).cast::<bool>() = true;
                }
                } else {
                    let err_storage = std::pin::pin!(Storage::<512>::new(None));
                    let err = err_storage.zeroed();
                    if ffi::check_gl_error_str(err, 512i32 as u32) {
                        {
                            crate::logging::Line::new(INFO, b"__", b"engine.cpp", 5417)
                                .bytes(b"OpenGL Error: ")
                                .c_string(err)
                                .newline();
                        }
                    }
                }
            }
        }
        self.runtime
    }
}
