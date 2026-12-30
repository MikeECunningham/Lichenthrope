//! Runtime level storage. Dispose scripts while the HUD and collision
//! objects still exist. Only the outer record owns the collision service.
//! Based on Source/Game/level.h, Copyright 2022 Wolfire Games LLC.
//! SPDX-License-Identifier: Apache-2.0
use super::*;
use crate::{
    ai::navmeshparameters,
    asset::{assetmanager::sync, assetref},
    graphics::{hudimage, text as canvas},
    scripting::scriptparams::owned as parameters,
    view::{
        allocations,
        nodes::{Array, Field, Int, Ordered, Text, Word},
        records::{assets, editor},
    },
};

const LEVEL_BYTES: usize = 1624;
const EXIT_QUEUE: usize = 144;
const ENTER_QUEUE: usize = 168;
const OLD_PTRS: usize = 1568;
const NUM_ELEMENTS: usize = 40;
const ELEMENT_SIZE: usize = 24;
const CHAR_ITEMS: usize = LEVEL_CHARACTER_SCRIPT_GETTER + 16;
const OVERRIDES: usize = LEVEL_CHARACTER_SCRIPT_GETTER + 40;
type Overrides = Ordered<Text, Text>;
type Contacts = Ordered<Int, Ordered<Int>>;
type Objects = Ordered<Word, Ordered<Word>>;

mod callback {
    crate::class::root_class!("17ASNetworkCallback";lichenthrope_storage::abstract_method);
    pub(super) const CALLBACK: *const () = VIRTUALS;
}
crate::class::derived_class!("5Level", crate::game::level::lifetime::callback::INFO;
    level_incoming_tcp_data, destroy_level_level, delete);

pub(crate) unsafe extern "C" fn init_hooked_as_context(ptr: Ptr) {
    unsafe { assets::HookedContext::init(ptr) }
}
pub(crate) unsafe extern "C" fn drop_hooked_as_context(ptr: Ptr) {
    unsafe { assets::HookedContext::release(ptr) }
}

// A script destructor may remove map objects, sending notify_deleted back
// into this level. Keep the hooks alive but unreachable during teardown.
pub(super) unsafe fn retire_scripts(level: Ptr) {
    unsafe {
        let owner = std::pin::pin!(Storage::<24>::new(None));
        let retired = owner.create(|dst| view::owners::take(dst, level.add(LEVEL_AS_CONTEXTS)));
        ffi::vector_resize(level.add(LEVEL_LEVEL_EVENT_RECEIVERS), 0);
        ffi::as_network_de_register_as_network_callback(
            ffi::engine_get_as_network(ffi::engine_instance()),
            level,
        );
        let hooks = view::elements::<4280>(retired);
        let context = |i| hooks.get(i).add(HOOKED_AS_CONTEXT_CTX).cast::<Ptr>().read();
        for i in 0..hooks.len() {
            let ctx = context(i);
            if !ctx.is_null() {
                ffi::as_i_script_context_set_user_data(
                    ctx.add(AS_CONTEXT_CTX).cast::<Ptr>().read(),
                    NULL,
                    1,
                );
            }
        }
        for i in 0..hooks.len() {
            ffi::delete_as_context(context(i));
        }
        assets::CONTEXTS.free(retired);
    }
}

pub(super) unsafe fn initialize(p: Ptr) {
    unsafe {
        p.write_bytes(0, LEVEL_BYTES);
        p.cast::<*const ()>().write(VIRTUALS);
        navmeshparameters::initialize_nav_mesh_parameters_nav_mesh_parameters(
            p.add(LEVEL_NAV_MESH_PARAMETERS),
        );
        Text::init(p.add(LEVEL_LOADING_SCREEN));
        Text::init(p.add(LEVEL_OWN_SKY_DOME));
        parameters::init_params(p.add(LEVEL_SP));
        Text::init(p.add(LEVEL_LEVEL_SPECIFIC_SCRIPT));
        Text::init(p.add(LEVEL_PC_SCRIPT));
        Text::init(p.add(LEVEL_NPC_SCRIPT));
        for i in 0..NUM_ELEMENTS {
            let texture =
                p.add(LEVEL_TEXT_ELEMENTS + i * ELEMENT_SIZE + TEXT_ELEMENT_TEXT_CANVAS_TEXTURE);
            canvas::initialize_text_canvas_texture_text_canvas_texture(texture);
        }
        sync::character::init(p.add(LEVEL_CHARACTER_SCRIPT_GETTER));
        Overrides::init(p.add(OVERRIDES));
        Contacts::init(p.add(LEVEL_OLD_COL_MAP));
        hudimage::create_images(p.add(LEVEL_HUD_IMAGES));
        Overrides::init(p.add(LEVEL_LEVEL_SCRIPT_PATHS));
        Objects::init(p.add(OLD_PTRS));
    }
}

pub(super) unsafe fn release(p: Ptr) {
    unsafe {
        allocations::collisions::destroy(p.add(LEVEL_AS_COLLISIONS));
        Objects::release(p.add(OLD_PTRS));
        Overrides::release(p.add(LEVEL_LEVEL_SCRIPT_PATHS));
        hudimage::release_images(p.add(LEVEL_HUD_IMAGES));
        Contacts::release(p.add(LEVEL_OLD_COL_MAP));
        Overrides::release(p.add(OVERRIDES));
        assetref::ITEMS.free(p.add(CHAR_ITEMS));
        assetref::release(p.add(LEVEL_CHARACTER_SCRIPT_GETTER));
        for i in (0..NUM_ELEMENTS).rev() {
            let texture =
                p.add(LEVEL_TEXT_ELEMENTS + i * ELEMENT_SIZE + TEXT_ELEMENT_TEXT_CANVAS_TEXTURE);
            canvas::destroy_text_canvas_texture_text_canvas_texture(texture);
        }
        Array::<4>::release(p.add(LEVEL_LEVEL_EVENT_RECEIVERS));
        editor::SPAWNERS.free(p.add(LEVEL_RECENTLY_CREATED_ITEMS));
        Text::release(p.add(LEVEL_NPC_SCRIPT));
        Text::release(p.add(LEVEL_PC_SCRIPT));
        Text::release(p.add(LEVEL_LEVEL_SPECIFIC_SCRIPT));
        parameters::drop_params(p.add(LEVEL_SP));
        Array::<16>::release(p.add(ENTER_QUEUE));
        Array::<16>::release(p.add(EXIT_QUEUE));
        Text::release(p.add(LEVEL_OWN_SKY_DOME));
        Text::release(p.add(LEVEL_LOADING_SCREEN));
        assets::CONTEXTS.free(p.add(LEVEL_AS_CONTEXTS));
        p.cast::<*const ()>().write(callback::CALLBACK);
    }
}
unsafe extern "C" fn delete(p: Ptr) {
    unsafe {
        destroy_level_level(p);
        allocations::delete_scalar::<LEVEL_BYTES>(p);
    }
}
