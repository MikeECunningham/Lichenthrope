//! Short forms of engine calls. Keep omitted arguments at the Rust call
//! boundary. Each overload supplies the defaults of the upstream declaration.
//! The number after `default` counts the omitted trailing parameters.
#![allow(clippy::too_many_arguments)]
use crate::{NULL, Ptr};

#[inline]
pub(crate) unsafe extern "C" fn actors_editor_add_entity_default3(scenegraph: Ptr, o: Ptr) -> bool {
    unsafe {
        crate::editors::actors_editor::actors_editor_add_entity(scenegraph, o, NULL, false, false)
    }
}

#[inline]
pub(crate) unsafe extern "C" fn actors_editor_add_entity_default1(
    scenegraph: Ptr,
    o: Ptr,
    id_remap: Ptr,
    group_addition: bool,
) -> bool {
    unsafe {
        crate::editors::actors_editor::actors_editor_add_entity(
            scenegraph,
            o,
            id_remap,
            group_addition,
            false,
        )
    }
}

#[inline]
pub(crate) unsafe extern "C" fn al_audio_play_default1(this: Ptr, handle: Ptr, spi: Ptr) {
    unsafe { crate::sound::al_audio::al_audio_play(this, handle, spi, NULL) }
}

#[inline]
pub(crate) unsafe extern "C" fn animation_client_swap_animation_default1(this: Ptr, path: Ptr) {
    unsafe { crate::graphics::animationclient::animation_client_swap_animation(this, path, 0) }
}

#[inline]
pub(crate) unsafe extern "C" fn anonymous_namespace_add_armor_piece_default1(
    online: Ptr,
    graph: Ptr,
    actor: Ptr,
    piece: Ptr,
) -> i32 {
    unsafe {
        crate::online::campaign_difficulty::anonymous_namespace_add_armor_piece(
            online, graph, actor, piece, 0,
        )
    }
}

#[inline]
pub(crate) unsafe extern "C" fn anonymous_namespace_allowed_default3(
    action: u32,
    session: Ptr,
    slots: Ptr,
    roles: Ptr,
    actor: u32,
    target: u32,
    active: bool,
    waiting: bool,
    migrating: bool,
) -> bool {
    unsafe {
        crate::online::lobby::anonymous_namespace_allowed(
            action, session, slots, roles, actor, target, active, waiting, migrating, false, false,
            -1,
        )
    }
}

#[inline]
pub(crate) unsafe extern "C" fn anonymous_namespace_authored_piece_regions_default1(
    actor: Ptr,
    object: Ptr,
    attachment: Ptr,
    depth: i32,
    coverage: Ptr,
) -> i32 {
    unsafe {
        crate::online::campaign_difficulty::anonymous_namespace_authored_piece_regions(
            actor, object, attachment, depth, coverage, false,
        )
    }
}

#[inline]
pub(crate) unsafe extern "C" fn anonymous_namespace_authored_piece_regions_default3(
    actor: Ptr,
    object: Ptr,
    attachment: Ptr,
) -> i32 {
    unsafe {
        crate::online::campaign_difficulty::anonymous_namespace_authored_piece_regions(
            actor, object, attachment, 0, NULL, false,
        )
    }
}

#[inline]
pub(crate) unsafe extern "C" fn anonymous_namespace_nearest_main_party_default1(
    online: Ptr,
    graph: Ptr,
    position: Ptr,
) -> f32 {
    unsafe {
        crate::online::campaign_difficulty::anonymous_namespace_nearest_main_party(
            online, graph, position, false,
        )
    }
}

#[inline]
pub(crate) unsafe extern "C" fn anonymous_namespace_wearable_item_regions_default1(
    connection: Ptr,
) -> i32 {
    unsafe {
        crate::online::campaign_difficulty::anonymous_namespace_wearable_item_regions(
            connection, false,
        )
    }
}

#[inline]
pub(crate) unsafe extern "C" fn anonymous_namespace_worn_item_regions_default1(actor: Ptr) -> i32 {
    unsafe {
        crate::online::campaign_difficulty::anonymous_namespace_worn_item_regions(actor, NULL)
    }
}

#[inline]
pub(crate) unsafe extern "C" fn campaign_difficulty_armor_protection_material_tier_default1(
    name: Ptr,
) -> i32 {
    unsafe { crate::online::campaign_difficulty::armor_protection_material_tier(name, 3) }
}

#[inline]
pub(crate) unsafe extern "C" fn attach_to_message_armor_protection_material_tier_default1(
    name: Ptr,
) -> i32 {
    unsafe { crate::online::message::attach_to_message::armor_protection_material_tier(name, 3) }
}

#[inline]
pub(crate) unsafe extern "C" fn as_context_execute_default1(this: Ptr, code: Ptr) {
    unsafe { crate::scripting::angelscript::ascontext::as_context_execute(this, code, false) }
}

#[inline]
pub(crate) unsafe extern "C" fn blood_surface_update_default1(
    this: Ptr,
    scenegraph: Ptr,
    timestep: f32,
) {
    unsafe {
        crate::graphics::bloodsurface::blood_surface_update(this, scenegraph, timestep, false)
    }
}

#[inline]
pub(crate) unsafe extern "C" fn bullet_world_check_ray_tri_collision_info_default1(
    this: Ptr,
    start: Ptr,
    end: Ptr,
    cb: Ptr,
) {
    unsafe {
        crate::physics::bulletworld::bullet_world_check_ray_tri_collision_info(
            this, start, end, cb, true,
        )
    }
}

#[inline]
pub(crate) unsafe extern "C" fn bullet_world_create_convex_object_default1(
    this: Ptr,
    verts: Ptr,
    _faces: Ptr,
) -> Ptr {
    unsafe {
        crate::physics::bulletworld::bullet_world_create_convex_object(this, verts, _faces, false)
    }
}

#[inline]
pub(crate) unsafe extern "C" fn bullet_world_init_default1(this: Ptr) {
    unsafe { crate::physics::bulletworld::bullet_world_init(this, false) }
}

#[inline]
pub(crate) unsafe extern "C" fn config_load_default1(
    this: Ptr,
    filename: Ptr,
    just_filling_blanks: bool,
) -> bool {
    unsafe { crate::internal::config::config_load(this, filename, just_filling_blanks, false) }
}

#[inline]
pub(crate) unsafe extern "C" fn config_load_default2(this: Ptr, filename: Ptr) -> bool {
    unsafe { crate::internal::config::config_load(this, filename, false, false) }
}

#[inline]
pub(crate) unsafe extern "C" fn create_backup_default1(path: Ptr) {
    unsafe { crate::internal::filesystem::create_backup(path, 10) }
}

#[inline]
pub(crate) unsafe extern "C" fn debug_draw_add_circle_default1(
    this: Ptr,
    transform: Ptr,
    color: Ptr,
    lifespan: u32,
) -> i32 {
    let mut flags = 0u32;
    unsafe {
        crate::graphics::pxdebugdraw::debug_draw_add_circle(
            this,
            transform,
            color,
            lifespan,
            (&raw mut flags).cast(),
        )
    }
}

#[inline]
pub(crate) unsafe extern "C" fn debug_draw_add_ribbon_2_default1(this: Ptr, lifespan: u32) -> i32 {
    let mut flags = 0u32;
    unsafe {
        crate::graphics::pxdebugdraw::debug_draw_add_ribbon_2(
            this,
            lifespan,
            (&raw mut flags).cast(),
        )
    }
}

#[inline]
pub(crate) unsafe extern "C" fn debug_draw_add_ribbon_default1(
    this: Ptr,
    start: Ptr,
    end: Ptr,
    start_color: Ptr,
    end_color: Ptr,
    start_width: f32,
    end_width: f32,
    lifespan: u32,
) -> i32 {
    let mut flags = 0u32;
    unsafe {
        crate::graphics::pxdebugdraw::debug_draw_add_ribbon(
            this,
            start,
            end,
            start_color,
            end_color,
            start_width,
            end_width,
            lifespan,
            (&raw mut flags).cast(),
        )
    }
}

#[inline]
pub(crate) unsafe extern "C" fn draw_launch_custom_gui_button_default1(
    obj: Ptr,
    are_script_params_read_only: Ptr,
) {
    unsafe {
        crate::gui::dimgui::dimgui::draw_launch_custom_gui_button(
            obj,
            are_script_params_read_only,
            -1,
        )
    }
}

#[inline]
pub(crate) unsafe extern "C" fn edit_sync_scan_default1(this: Ptr, sg: Ptr) {
    unsafe { crate::online::edit_sync::edit_sync_scan(this, sg, true) }
}

#[inline]
pub(crate) unsafe extern "C" fn friendly_progression_act_default1(
    actor: u32,
    target: u32,
    action: Ptr,
    key_value: Ptr,
) -> bool {
    unsafe {
        crate::online::friendly_progression::friendly_progression_act(
            actor, target, action, key_value, 0,
        )
    }
}

#[inline]
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_assign_weapon_default1(
    target: u32,
    slot_2: i32,
    category: Ptr,
) {
    unsafe {
        crate::online::friendly_progression::friendly_progression_anonymous_namespace_assign_weapon(
            target,
            slot_2,
            category,
            u32::MAX,
        )
    }
}

#[inline]
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_authored_race_default1(
    avatar: Ptr,
) -> i32 {
    unsafe {
        crate::online::friendly_progression::friendly_progression_anonymous_namespace_authored_race(
            avatar, NULL,
        )
    }
}

#[inline]
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_catalog_default1(
    output: Ptr,
    buyer: Ptr,
    target: Ptr,
) {
    unsafe {
        crate::online::friendly_progression::friendly_progression_anonymous_namespace_catalog(
            output, buyer, target, false,
        );
    }
}

#[inline]
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_floor_trash_default1(
    output: Ptr,
) {
    unsafe {
        crate::online::friendly_progression::friendly_progression_anonymous_namespace_floor_trash(
            output, false,
        );
    }
}

#[inline]
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_floor_weapon_default1(
    item: Ptr,
) -> Ptr {
    unsafe {
        crate::online::friendly_progression::friendly_progression_anonymous_namespace_floor_weapon(
            item, NULL,
        )
    }
}

#[inline]
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_grant_restore_default1(
    buyer: Ptr,
    target: Ptr,
    offer: Ptr,
    hand: u32,
) -> bool {
    unsafe {
        crate::online::friendly_progression::friendly_progression_anonymous_namespace_grant_restore(
            buyer,
            target,
            offer,
            hand,
            u32::MAX,
        )
    }
}

#[inline]
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_members_default1(
    output: Ptr,
    team: i32,
) {
    unsafe {
        crate::online::friendly_progression::friendly_progression_anonymous_namespace_members(
            output, team, false,
        );
    }
}

#[inline]
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_reward_cards_default1(
    output: Ptr,
    buyer: Ptr,
    generation: Ptr,
) {
    unsafe {
        crate::online::friendly_progression::friendly_progression_anonymous_namespace_reward_cards(
            output, buyer, generation, NULL,
        );
    }
}

#[inline]
pub(crate) unsafe extern "C" fn friendly_progression_anonymous_namespace_roll_checkpoint_rewards_default1()
 {
    unsafe {
        crate::online::friendly_progression::friendly_progression_anonymous_namespace_roll_checkpoint_rewards(NULL)
    }
}

#[inline]
pub(crate) unsafe extern "C" fn friendly_progression_arena_win_default1(
    winners: Ptr,
    match_value: bool,
) {
    unsafe {
        crate::online::friendly_progression::friendly_progression_arena_win(
            winners,
            match_value,
            NULL,
        )
    }
}

#[inline]
pub(crate) unsafe extern "C" fn friendly_progression_begin_shop_default1() -> bool {
    unsafe { crate::online::friendly_progression::friendly_progression_begin_shop(false) }
}

#[inline]
pub(crate) unsafe extern "C" fn friendly_progression_checkpoint_default2() {
    unsafe { crate::online::friendly_progression::friendly_progression_checkpoint(0, -1) }
}

#[inline]
pub(crate) unsafe extern "C" fn friendly_progression_new_session_default1() {
    unsafe { crate::online::friendly_progression::friendly_progression_new_session(false) }
}

#[inline]
pub(crate) unsafe extern "C" fn friendly_progression_snapshot_default1(output: Ptr) {
    unsafe {
        crate::online::friendly_progression::friendly_progression_snapshot(output, false);
    }
}

#[inline]
pub(crate) unsafe extern "C" fn get_steer_target_default2(
    nav_query: Ptr,
    start_pos: Ptr,
    end_pos: Ptr,
    min_target_dist: f32,
    path: Ptr,
    path_size: i32,
    steer_pos: Ptr,
    steer_pos_flag: Ptr,
    steer_pos_ref: Ptr,
) -> bool {
    unsafe {
        crate::ai::tilemeshtestertool::get_steer_target(
            nav_query,
            start_pos,
            end_pos,
            min_target_dist,
            path,
            path_size,
            steer_pos,
            steer_pos_flag,
            steer_pos_ref,
            NULL,
            NULL,
        )
    }
}

#[inline]
pub(crate) unsafe extern "C" fn glyph_tri_default1(
    this: Ptr,
    x: f32,
    y: f32,
    u: f32,
    v: f32,
    a: f32,
    b: f32,
) {
    unsafe { crate::online::waypoint_hud::glyph_tri(this, x, y, u, v, a, b, 0) }
}

#[inline]
pub(crate) unsafe extern "C" fn graphics_blit_render_target_default1(
    this: Ptr,
    src_value: Ptr,
    src_color: i32,
    s: Ptr,
    dst_value: Ptr,
    dst_color: i32,
    d: Ptr,
    depth: bool,
) {
    unsafe {
        crate::graphics::graphics::graphics_blit_render_target(
            this, src_value, src_color, s, dst_value, dst_color, d, depth, false,
        )
    }
}

#[inline]
pub(crate) unsafe extern "C" fn graphics_blit_render_target_default2(
    this: Ptr,
    src_value: Ptr,
    src_color: i32,
    s: Ptr,
    dst_value: Ptr,
    dst_color: i32,
    d: Ptr,
) {
    unsafe {
        crate::graphics::graphics::graphics_blit_render_target(
            this, src_value, src_color, s, dst_value, dst_color, d, false, false,
        )
    }
}

#[inline]
pub(crate) unsafe extern "C" fn graphics_read_pixels_default1(
    this: Ptr,
    r: Ptr,
    format: u32,
    type_value: u32,
    out_value: Ptr,
) {
    unsafe {
        crate::graphics::graphics::graphics_read_pixels(this, r, format, type_value, out_value, 0)
    }
}

#[inline]
pub(crate) unsafe extern "C" fn graphics_set_from_config_default1(this: Ptr, config: Ptr) {
    unsafe { crate::graphics::graphics::graphics_set_from_config(this, config, false) }
}

#[inline]
pub(crate) unsafe extern "C" fn image_export_save_png_default1(
    file_path: Ptr,
    data: Ptr,
    width: u64,
    height: u64,
) {
    unsafe { crate::images::image_export::image_export_save_png(file_path, data, width, height, 0) }
}

#[inline]
pub(crate) unsafe extern "C" fn image_export_save_png_transparent_default1(
    file_path: Ptr,
    data: Ptr,
    width: u64,
    height: u64,
) {
    unsafe {
        crate::images::image_export::image_export_save_png_transparent(
            file_path, data, width, height, 0,
        )
    }
}

#[inline]
pub(crate) unsafe extern "C" fn imui_context_make_text_default1(
    output: Ptr,
    this: Ptr,
    font_name: Ptr,
    size: i32,
    font_flags: i32,
) {
    unsafe {
        crate::gui::imui::imui::imui_context_make_text(
            output, this, font_name, size, font_flags, 0,
        );
    }
}

#[inline]
pub(crate) unsafe extern "C" fn input_set_up_for_x_players_default1(this: Ptr, num_players: u32) {
    unsafe { crate::user_input::input::input_set_up_for_x_players(this, num_players, false) }
}

#[inline]
pub(crate) unsafe extern "C" fn map_editor_remove_object_default1(
    this: Ptr,
    o: Ptr,
    scenegraph: Ptr,
) {
    unsafe { crate::editors::map_editor::map_editor_remove_object(this, o, scenegraph, false) }
}

#[inline]
pub(crate) unsafe extern "C" fn map_editor_stop_rabbot_default1(this: Ptr) {
    unsafe { crate::editors::map_editor::map_editor_stop_rabbot(this, true) }
}

#[inline]
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_apply_default1(
    victim: i32,
    source: i32,
    contributors: Ptr,
) {
    unsafe {
        crate::online::match_score::match_score_anonymous_namespace_apply(
            victim,
            source,
            contributors,
            0,
        )
    }
}

#[inline]
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_best_default1(scores: Ptr) -> i32 {
    unsafe { crate::online::match_score::match_score_anonymous_namespace_best(scores, false) }
}

#[inline]
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_marker_default5(
    p: Ptr,
    caption: Ptr,
    team: i32,
) {
    unsafe {
        crate::online::match_score::match_score_anonymous_namespace_marker(
            p, caption, team, 0.0, 0.0, 0, -1, 0,
        )
    }
}

#[inline]
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_marker_default4(
    p: Ptr,
    caption: Ptr,
    team: i32,
    radius: f32,
) {
    unsafe {
        crate::online::match_score::match_score_anonymous_namespace_marker(
            p, caption, team, radius, 0.0, 0, -1, 0,
        )
    }
}

#[inline]
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_marker_default1(
    p: Ptr,
    caption: Ptr,
    team: i32,
    radius: f32,
    amount: f32,
    shape: i32,
    follow: i32,
) {
    unsafe {
        crate::online::match_score::match_score_anonymous_namespace_marker(
            p, caption, team, radius, amount, shape, follow, 0,
        )
    }
}

#[inline]
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_marker_default2(
    p: Ptr,
    caption: Ptr,
    team: i32,
    radius: f32,
    amount: f32,
    shape: i32,
) {
    unsafe {
        crate::online::match_score::match_score_anonymous_namespace_marker(
            p, caption, team, radius, amount, shape, -1, 0,
        )
    }
}

#[inline]
pub(crate) unsafe extern "C" fn match_score_anonymous_namespace_new_juggernaut_default1(seat: i32) {
    unsafe {
        crate::online::match_score::match_score_anonymous_namespace_new_juggernaut(seat, false)
    }
}

#[inline]
pub(crate) unsafe extern "C" fn model_line_check_no_backface_default1(
    this: Ptr,
    p1: Ptr,
    p2: Ptr,
    p: Ptr,
) -> i32 {
    unsafe { crate::graphics::model::model_line_check_no_backface(this, p1, p2, p, NULL) }
}

#[inline]
pub(crate) unsafe extern "C" fn morph_target_load_default1(
    this: Ptr,
    base_model_name: Ptr,
    base_model_id: i32,
    name: Ptr,
    parts: i32,
) {
    unsafe {
        crate::objects::riggedobject::morph_target_load(
            this,
            base_model_name,
            base_model_id,
            name,
            parts,
            false,
        )
    }
}

#[inline]
pub(crate) unsafe extern "C" fn morph_target_load_default2(
    this: Ptr,
    base_model_name: Ptr,
    base_model_id: i32,
    name: Ptr,
) {
    unsafe {
        crate::objects::riggedobject::morph_target_load(
            this,
            base_model_name,
            base_model_id,
            name,
            1,
            false,
        )
    }
}

#[inline]
pub(crate) unsafe extern "C" fn movement_object_apply_network_character_default1(
    this: Ptr,
    path: Ptr,
) {
    unsafe {
        crate::objects::movementobject::movement_object_apply_network_character(this, path, false)
    }
}

#[inline]
pub(crate) unsafe extern "C" fn movement_object_attach_item_to_slot_attachment_ref_default1(
    this: Ptr,
    which: i32,
    type_value: u32,
    mirrored: bool,
    ref_value: Ptr,
) {
    unsafe {
        crate::objects::movementobject::movement_object_attach_item_to_slot_attachment_ref(
            this, which, type_value, mirrored, ref_value, false,
        )
    }
}

#[inline]
pub(crate) unsafe extern "C" fn movement_object_attach_item_to_slot_editor_default1(
    this: Ptr,
    which: i32,
    type_value: u32,
    mirrored: bool,
    attachment_ref: Ptr,
) {
    unsafe {
        crate::objects::movementobject::movement_object_attach_item_to_slot_editor(
            this,
            which,
            type_value,
            mirrored,
            attachment_ref,
            false,
        )
    }
}

#[inline]
pub(crate) unsafe extern "C" fn movement_object_set_network_proxy_default1(this: Ptr, proxy: bool) {
    unsafe { crate::objects::movementobject::movement_object_set_network_proxy(this, proxy, true) }
}

#[inline]
pub(crate) unsafe extern "C" fn my_ifstream_open_default1(file: Ptr, path: Ptr) {
    unsafe { crate::compat::fileio::my_ifstream_open(file, path, 8) }
}

#[inline]
pub(crate) unsafe extern "C" fn object_disconnect_default1(
    this: Ptr,
    other: Ptr,
    _from_socket: bool,
) -> bool {
    unsafe { crate::objects::object::object_disconnect(this, other, _from_socket, false) }
}

#[inline]
pub(crate) unsafe extern "C" fn online_add_lobby_bot_default1(
    this: Ptr,
    name: Ptr,
    actor: u32,
) -> u32 {
    unsafe { crate::online::lobby::online_add_lobby_bot(this, name, actor, 0) }
}

#[inline]
pub(crate) unsafe extern "C" fn online_broadcast_owner_override_default1(
    this: Ptr,
    cid: i32,
    owner: u32,
    active: bool,
    max_seconds: f32,
    except: u8,
    peers_locked: bool,
) {
    unsafe {
        crate::online::online::online_broadcast_owner_override(
            this,
            cid,
            owner,
            active,
            max_seconds,
            except,
            peers_locked,
            -1,
        )
    }
}

#[inline]
pub(crate) unsafe extern "C" fn online_capture_enemy_difficulty_default1(this: Ptr) {
    unsafe { crate::online::challenge_runtime::online_capture_enemy_difficulty(this, false) }
}

#[inline]
pub(crate) unsafe extern "C" fn online_competitive_scaling_boundary_default1(
    this: Ptr,
    death: bool,
) {
    unsafe {
        crate::online::campaign_difficulty::online_competitive_scaling_boundary(this, death, -1)
    }
}

#[inline]
pub(crate) unsafe extern "C" fn online_find_safe_spot_default1(
    this: Ptr,
    base: Ptr,
    facing: Ptr,
    index: i32,
    spot: Ptr,
) -> bool {
    unsafe { crate::online::online::online_find_safe_spot(this, base, facing, index, spot, -1) }
}

#[inline]
pub(crate) unsafe extern "C" fn online_place_avatar_default1(
    this: Ptr,
    id: i32,
    pos: Ptr,
    facing: Ptr,
    course_anchor: i32,
) {
    unsafe {
        crate::online::online::online_place_avatar(this, id, pos, facing, course_anchor, NULL)
    }
}

#[inline]
pub(crate) unsafe extern "C" fn online_place_avatar_default2(
    this: Ptr,
    id: i32,
    pos: Ptr,
    facing: Ptr,
) {
    unsafe { crate::online::online::online_place_avatar(this, id, pos, facing, -1, NULL) }
}

#[inline]
pub(crate) unsafe extern "C" fn online_queue_stop_multiplayer_default1(this: Ptr) {
    unsafe { crate::online::online::online_queue_stop_multiplayer(this, false) }
}

#[inline]
pub(crate) unsafe extern "C" fn online_receive_lobby_mode_settings_default1(
    this: Ptr,
    modes: Ptr,
) -> bool {
    unsafe { crate::online::lobby_settings::online_receive_lobby_mode_settings(this, modes, false) }
}

#[inline]
pub(crate) unsafe extern "C" fn online_request_pause_default1(
    this: Ptr,
    local_index: u32,
    paused: bool,
) -> bool {
    unsafe { crate::online::lobby::online_request_pause(this, local_index, paused, false) }
}

#[inline]
pub(crate) unsafe extern "C" fn online_reset_campaign_difficulty_default1(this: Ptr) {
    unsafe { crate::online::campaign_difficulty::online_reset_campaign_difficulty(this, false) }
}

#[inline]
pub(crate) unsafe extern "C" fn online_send_message_to_connection_default1(
    this: Ptr,
    conn_id: u8,
    buffer: Ptr,
    bytes: u32,
    reliable: bool,
    flush: bool,
) {
    unsafe {
        crate::online::online::online_send_message_to_connection(
            this, conn_id, buffer, bytes, reliable, flush, 0,
        )
    }
}

#[inline]
pub(crate) unsafe extern "C" fn online_set_lobby_team_default1(
    this: Ptr,
    id: u32,
    team: i32,
    actor: u32,
) -> bool {
    unsafe { crate::online::lobby::online_set_lobby_team(this, id, team, actor, false) }
}

#[inline]
pub(crate) unsafe extern "C" fn online_start_multiplayer_default1(this: Ptr, multiplayer_mode: u8) {
    unsafe { crate::online::online::online_start_multiplayer(this, multiplayer_mode, false) }
}

#[inline]
pub(crate) unsafe extern "C" fn online_take_over_default1(
    this: Ptr,
    id: i32,
    max_seconds: f32,
) -> bool {
    unsafe { crate::online::online::online_take_over(this, id, max_seconds, -1) }
}

#[inline]
pub(crate) unsafe extern "C" fn progression_ui_anonymous_namespace_gameplay_stats_default1(
    output: Ptr,
    area: Ptr,
    scale: f32,
) {
    unsafe {
        crate::gui::progression_ui::progression_ui_anonymous_namespace_gameplay_stats(
            output, area, scale, 21,
        );
    }
}

#[inline]
pub(crate) unsafe extern "C" fn progression_ui_anonymous_namespace_label_default1(
    draw: Ptr,
    box_value: Ptr,
    s: Ptr,
    size: f32,
    color: u32,
    heading: bool,
) {
    unsafe {
        crate::gui::progression_ui::progression_ui_anonymous_namespace_label(
            draw, box_value, s, size, color, heading, false,
        )
    }
}

#[inline]
pub(crate) unsafe extern "C" fn progression_ui_anonymous_namespace_label_default2(
    draw: Ptr,
    box_value: Ptr,
    s: Ptr,
    size: f32,
    color: u32,
) {
    unsafe {
        crate::gui::progression_ui::progression_ui_anonymous_namespace_label(
            draw, box_value, s, size, color, false, false,
        )
    }
}

#[inline]
pub(crate) unsafe extern "C" fn scene_graph_get_material_friction_default1(
    this: Ptr,
    pos: Ptr,
) -> f32 {
    unsafe { crate::main::scenegraph::scene_graph_get_material_friction(this, pos, NULL) }
}

#[inline]
pub(crate) unsafe extern "C" fn scene_graph_get_material_hardness_default1(
    this: Ptr,
    pos: Ptr,
) -> f32 {
    unsafe { crate::main::scenegraph::scene_graph_get_material_hardness(this, pos, NULL) }
}

#[inline]
pub(crate) unsafe extern "C" fn scene_graph_line_check_collidable_default1(
    output: Ptr,
    this: Ptr,
    start: Ptr,
    end: Ptr,
) {
    unsafe {
        crate::main::scenegraph::scene_graph_line_check_collidable(output, this, start, end, NULL);
    }
}

#[inline]
pub(crate) unsafe extern "C" fn scriptable_ui_initialize_default1(
    this: Ptr,
    script_path: Ptr,
    as_data: Ptr,
    debug_break: bool,
) {
    unsafe {
        crate::gui::scriptable_ui::scriptable_ui_initialize(
            this,
            script_path,
            as_data,
            debug_break,
            false,
        )
    }
}

#[inline]
pub(crate) unsafe extern "C" fn scriptable_ui_reload_default1(this: Ptr) {
    unsafe { crate::gui::scriptable_ui::scriptable_ui_reload(this, false) }
}

#[inline]
pub(crate) unsafe extern "C" fn shaders_reload_default1(this: Ptr) {
    unsafe { crate::graphics::shaders::shaders_reload(this, false) }
}

#[inline]
pub(crate) unsafe extern "C" fn sphere_line_intersection_default1(
    a: Ptr,
    b: Ptr,
    center: Ptr,
    radius: Ptr,
) -> bool {
    unsafe {
        crate::internal::collisiondetection::sphere_line_intersection(a, b, center, radius, NULL)
    }
}

#[inline]
pub(crate) unsafe extern "C" fn textures_bind_blank_texture_default1(this: Ptr) {
    unsafe { crate::graphics::textures::textures_bind_blank_texture(this, 0) }
}

#[inline]
pub(crate) unsafe extern "C" fn textures_dispose_texture_default1(this: Ptr, which: i32) {
    unsafe { crate::graphics::textures::textures_dispose_texture(this, which, true) }
}

#[inline]
pub(crate) unsafe extern "C" fn textures_get_mip_view_default1(
    output: Ptr,
    this: Ptr,
    tex_ref: Ptr,
    level: i32,
) {
    unsafe {
        crate::graphics::textures::textures_get_mip_view(output, this, tex_ref, level, 1);
    }
}

#[inline]
pub(crate) unsafe extern "C" fn textures_make_array_texture_default1(
    output: Ptr,
    this: Ptr,
    num_slices: u32,
) {
    unsafe {
        crate::graphics::textures::textures_make_array_texture(output, this, num_slices, 0);
    }
}

#[inline]
pub(crate) unsafe extern "C" fn textures_make_buffer_texture_default1(
    output: Ptr,
    this: Ptr,
    size: u64,
    internal_format: i32,
) {
    unsafe {
        crate::graphics::textures::textures_make_buffer_texture(
            output,
            this,
            size,
            internal_format,
            NULL,
        );
    }
}

#[inline]
pub(crate) unsafe extern "C" fn textures_make_texture_2_default1(
    output: Ptr,
    this: Ptr,
    width: i32,
    height: i32,
    internal_format: i32,
    format: i32,
    mipmap: bool,
) {
    unsafe {
        crate::graphics::textures::textures_make_texture_2(
            output,
            this,
            width,
            height,
            internal_format,
            format,
            mipmap,
            NULL,
        );
    }
}

#[inline]
pub(crate) unsafe extern "C" fn textures_make_texture_2_default2(
    output: Ptr,
    this: Ptr,
    width: i32,
    height: i32,
    internal_format: i32,
    format: i32,
) {
    unsafe {
        crate::graphics::textures::textures_make_texture_2(
            output,
            this,
            width,
            height,
            internal_format,
            format,
            false,
            NULL,
        );
    }
}

#[inline]
pub(crate) unsafe extern "C" fn var_storage_get_string_default1(output: Ptr, this: Ptr) {
    unsafe {
        crate::scripting::angelscript::asmodule::var_storage_get_string(output, this, 0);
    }
}

#[inline]
pub(crate) unsafe extern "C" fn vbo_ring_container_set_hint_default1(
    this: Ptr,
    storage: u32,
    flags: i8,
) {
    unsafe {
        crate::graphics::vboringcontainer::vbo_ring_container_set_hint(this, storage, flags, false)
    }
}

#[inline]
pub(crate) unsafe extern "C" fn weapon_categories_for_item_default1(path: Ptr) -> Ptr {
    unsafe { crate::online::weapon_categories::weapon_categories_for_item(path, NULL) }
}

#[inline]
pub(crate) unsafe extern "C" fn xml_helper_find_node_default1(doc: Ptr, item: Ptr) -> Ptr {
    unsafe { crate::xml::xml_helper::xml_helper_find_node(doc, item, NULL) }
}
