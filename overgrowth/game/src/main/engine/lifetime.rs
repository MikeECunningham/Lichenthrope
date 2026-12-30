//! The engine's stable address is shared with the platform loop and script
//! callbacks. Establish its embedded records before registering the engine.
//! Based on Source/Main/engine.h, Copyright 2022 Wolfire Games LLC.
//! SPDX-License-Identifier: Apache-2.0
use super::*;
use crate::{
    asset::assetmanager::sync,
    graphics::{font_renderer, lipsyncsystem},
    sound::threaded_sound_wrapper as sound,
    view::{
        allocations,
        nodes::{Field, Int, Ordered, Pair, Text, Unassigned},
        records::online::Socket,
    },
};

const SIZE: usize = 20712;
const CURRENT_THUMBNAIL: usize = 96;
const SPAWNER_THUMBNAIL: usize = 128;
const INTERLEVEL_DATA: usize = 4536;
const CURSOR_TEXTURE: usize = 188;
const CURSOR_SIZE: usize = 196;
const CURSOR_WIDTH: usize = 200;
const CURSOR_HEIGHT: usize = 204;
const SAVE_FILENAME: usize = 24;
const SOCKET_MAP: usize = 32;
type DebugLabels = Ordered<Text, Pair<Text, Int>>;
type Interlevel = Ordered<Text, Text>;
type Network = Ordered<Int, Socket>;
type Slots = Ordered<Int, Pair<Unassigned, Unassigned>>;
const IMAGES: [usize; 7] = [
    SPAWNER_THUMBNAIL,
    ENGINE_LOADING_SCREEN_LOGO,
    ENGINE_LOADING_SCREEN_OG_LOGO,
    ENGINE_LOADING_SCREEN_OG_LOGO_CASUAL,
    ENGINE_LOADING_SCREEN_OG_LOGO_HARDCORE,
    ENGINE_LOADING_SCREEN_OG_LOGO_EXPERT,
    ENGINE_LEVEL_SCREENSHOT,
];

crate::class::derived_class!("6Engine", crate::internal::modloading::callback_base::INFO;engine_mod_activation_change,destroy,delete);

unsafe fn init_cursor(p: Ptr) {
    unsafe {
        p.cast::<bool>().write(true);
        for at in (8..184).step_by(16) {
            sync::texture_asset::init(p.add(at));
        }
        crate::graphics::textureref::initialize_texture_ref_texture_ref(p.add(CURSOR_TEXTURE));
        p.add(CURSOR_SIZE).cast::<f32>().write(40.0);
        p.add(CURSOR_WIDTH).cast::<i32>().write(32);
        p.add(CURSOR_HEIGHT).cast::<i32>().write(32);
    }
}

pub(crate) unsafe extern "C" fn new_engine() -> Ptr {
    unsafe {
        let p = allocations::new_scalar::<SIZE>();
        // The original value constructor zeroes plain members, vectors and
        // platform mutex storage first. Only the main thread publishes this.
        p.write_bytes(0, SIZE);
        p.cast::<*const ()>().write(VIRTUALS);
        Text::init(p.add(CURRENT_THUMBNAIL));
        for at in IMAGES {
            sync::texture_asset::init(p.add(at));
        }
        Text::init(p.add(ENGINE_SAVE_FILE + SAVE_FILENAME));
        DebugLabels::init(p.add(ENGINE_GUI));
        initialize_engine_state_engine_state_4(p.add(ENGINE_CURRENT_ENGINE_STATE));
        Interlevel::init(p.add(INTERLEVEL_DATA));
        state::HISTORY.deque_init(p.add(ENGINE_STATE_HISTORY));
        crate::AssetPath::init(p.add(ENGINE_LATEST_LEVEL_PATH));
        crate::AssetPath::init(p.add(ENGINE_LATEST_MENU_PATH));
        state::PENDING.deque_init(p.add(ENGINE_QUEUED_ENGINE_STATE));
        init_cursor(p.add(ENGINE_CURSOR));
        sound::initialize_threaded_sound_threaded_sound(p.add(ENGINE_SOUND));
        crate::asset::assetmanager::initialize_asset_manager_asset_manager(
            p.add(ENGINE_ASSET_MANAGER),
        );
        lipsyncsystem::initialize_lip_sync_system_lip_sync_system(p.add(ENGINE_LIP_SYNC_SYSTEM));
        Network::init(p.add(ENGINE_AS_NETWORK + SOCKET_MAP));
        font_renderer::initialize_font_renderer_font_renderer(p.add(ENGINE_FONT_RENDERER));
        crate::AssetPath::init(p.add(ENGINE_QUEUED_LEVEL));
        p.add(ENGINE_RENDERED_VIEW_COUNT).cast::<u32>().write(1);
        Slots::init(p.add(ENGINE_AVATAR_CONTROL_MANAGER));
        p
    }
}

unsafe fn release_cursor(p: Ptr) {
    unsafe {
        crate::graphics::textureref::destroy_texture_ref_texture_ref(p.add(CURSOR_TEXTURE));
        for at in (8..184).step_by(16).rev() {
            crate::asset::assetref::release(p.add(at));
        }
    }
}

// Runtime::drop has already stopped worker jobs and called Dispose. What
// remains here is owned member storage, in reverse construction order.
unsafe extern "C" fn destroy(p: Ptr) {
    use crate::view::records::{TEXT_PAIRS, WIDE, WORD, saved};
    unsafe {
        p.cast::<*const ()>().write(VIRTUALS);
        Slots::release(p.add(ENGINE_AVATAR_CONTROL_MANAGER));
        WORD.free(p.add(ENGINE_NPC_AVATAR_IDS));
        WORD.free(p.add(ENGINE_AVATAR_IDS));
        allocations::menus::destroy(p.add(ENGINE_PLAYER_MENUS));
        font_renderer::destroy_font_renderer_font_renderer(p.add(ENGINE_FONT_RENDERER));
        Network::release(p.add(ENGINE_AS_NETWORK + SOCKET_MAP));
        WIDE.free(p.add(ENGINE_AS_NETWORK));
        lipsyncsystem::release(p.add(ENGINE_LIP_SYNC_SYSTEM));
        crate::asset::assetmanager::destroy_asset_manager_asset_manager(
            p.add(ENGINE_ASSET_MANAGER),
        );
        sound::destroy_threaded_sound_threaded_sound(p.add(ENGINE_SOUND));
        release_cursor(p.add(ENGINE_CURSOR));
        TEXT_PAIRS.free(p.add(ENGINE_PENDING_POPUPS));
        state::PENDING.deque_release(p.add(ENGINE_QUEUED_ENGINE_STATE));
        state::HISTORY.deque_release(p.add(ENGINE_STATE_HISTORY));
        Interlevel::release(p.add(INTERLEVEL_DATA));
        state::destroy(p.add(ENGINE_CURRENT_ENGINE_STATE));
        DebugLabels::release(p.add(ENGINE_GUI));
        Text::release(p.add(ENGINE_SAVE_FILE + SAVE_FILENAME));
        saved::release_records(p.add(ENGINE_SAVE_FILE));
        for at in IMAGES.into_iter().rev() {
            crate::asset::assetref::release(p.add(at));
        }
        Text::release(p.add(CURRENT_THUMBNAIL));
        crate::view::nodes::Array::<4108>::release(p.add(ENGINE_CACHE_GENERATION_PATHS));
        crate::internal::modloading::callback_base::complete(p);
    }
}
unsafe extern "C" fn delete(p: Ptr) {
    unsafe {
        destroy(p);
        allocations::delete_scalar::<SIZE>(p)
    }
}
