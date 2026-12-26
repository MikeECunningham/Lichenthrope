//! PvP settings and lobby options share one schema. Mode cache entries own
//! their SDK menu rows. They never borrow a live category or mod after build.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

#[rustfmt::skip]
#[path = "bindings/pvp_settings.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, text, view};
use std::{
    cell::RefCell,
    collections::BTreeMap,
    sync::atomic::{AtomicUsize, Ordering},
};

mod schema;
pub(super) use schema::title;
use schema::{Catalog, Extra, Schema};
use std::rc::Rc;

unsafe fn string<'a>(s: Ptr) -> &'a str {
    unsafe { std::str::from_utf8(text::bytes(s)).unwrap_or_default() }
}

unsafe fn build(mode: &str) -> Schema {
    unsafe {
        let mut data = Catalog::default();
        let categories = view::elements::<136>(ffi::weapon_categories_catalog());
        for i in 0..categories.len() {
            let cat = categories.get(i);
            if *cat.add(CATEGORY_SHOP).cast::<bool>()
                && !view::elements::<136>(cat.add(CATEGORY_SKINS)).is_empty()
            {
                // Preserve original category numbers even if an earlier item is hidden.
                data.items.push((
                    i as i32 + 1,
                    string(cat.add(CATEGORY_LABEL)),
                    *cat.add(CATEGORY_CAN_SHEATHE).cast::<bool>(),
                ));
            }
        }
        let mods = view::elements::<8>(ffi::mod_loading_get_mods(ffi::mod_loading_instance()));
        for &item in mods.read_slice::<Ptr>() {
            if !ffi::mod_instance_is_active(item) {
                continue;
            }
            let fields = view::elements::<280>(
                item.add(MOD_INSTANCE_SESSION)
                    .add(SESSION_CONTRACT_LOBBY_SETTINGS),
            );
            for i in 0..fields.len() {
                let field = fields.get(i);
                if !*field.add(LOBBY_SETTING_TRAIT).cast::<bool>() {
                    continue;
                }
                let choices = view::elements::<32>(field.add(LOBBY_SETTING_CHOICES));
                let n = *field.add(LOBBY_SETTING_ALL_MODE_CHOICES).cast::<u64>();
                if n == 0 || n > choices.len() {
                    continue;
                }
                data.register(
                    mode,
                    Extra {
                        key: string(field.add(LOBBY_SETTING_KEY)),
                        label: string(field.add(LOBBY_SETTING_LABEL)),
                        modes: string(field.add(LOBBY_SETTING_MODES)),
                        path: string(field.add(LOBBY_SETTING_PATH)),
                        help: string(field.add(LOBBY_SETTING_DESCRIPTION)),
                        labels: (0..n).map(|j| string(choices.get(j))).collect(),
                        default: *field.add(LOBBY_SETTING_DEFAULT_VALUE).cast::<i32>(),
                    },
                );
            }
        }
        Schema::build(mode, &data)
    }
}

unsafe fn init_text(out: Ptr, value: &str) {
    unsafe { text::from_bytes(out, value.as_ptr().cast_mut(), value.len() as u64) }
}

struct Form {
    schema: Schema,
    // Three-word libstdc++ vector header. Each option is initialized in
    // its final place so inline string buffers never change address.
    rows: [usize; 3],
}

impl Form {
    unsafe fn new(mode: &str) -> Box<Self> {
        unsafe {
            let schema = if title(mode).is_some() {
                build(mode)
            } else {
                Schema::default()
            };
            let mut form = Box::new(Self {
                schema,
                rows: [0; 3],
            });
            view::vector::collect::<280, _>(
                form.rows.as_mut_ptr().cast(),
                &form.schema.fields,
                |field, f| {
                    ffi::init_lobby_setting(field);
                    for (offset, value) in [
                        (LOBBY_SETTING_KEY, f.key.as_str()),
                        (LOBBY_SETTING_LABEL, &f.label),
                        (LOBBY_SETTING_PATH, &f.path),
                        (LOBBY_SETTING_DESCRIPTION, &f.help),
                        (LOBBY_SETTING_MODES, mode),
                    ] {
                        text::assign_n(
                            field.add(offset),
                            value.as_ptr().cast_mut(),
                            value.len() as u64,
                        );
                    }
                    *field.add(LOBBY_SETTING_DEFAULT_VALUE).cast::<i32>() =
                        f.default_index() as i32;
                    *field.add(LOBBY_SETTING_ALL_MODE_CHOICES).cast::<usize>() = f.labels.len();
                    view::vector::collect::<32, _>(
                        field.add(LOBBY_SETTING_CHOICES),
                        &f.labels,
                        |row, label| init_text(row, label),
                    );
                },
            );
            form
        }
    }

    fn fields(&self) -> Ptr {
        self.rows.as_ptr().cast_mut().cast()
    }
}
impl Drop for Form {
    fn drop(&mut self) {
        unsafe {
            ffi::free_rows(self.rows.as_mut_ptr().cast());
        }
    }
}

// Field pointers stay stable while additional forms are built. Invalidation
// happens on mod reload. A reader on another thread retires its own old
// forms before the next lookup, never from inside a different thread.
static GENERATION: AtomicUsize = AtomicUsize::new(1);
#[derive(Default)]
struct Cache {
    generation: usize,
    entries: BTreeMap<String, Rc<Form>>,
}
thread_local! {
    static FORMS:RefCell<Cache>=RefCell::new(Cache::default());
}

unsafe fn form(mode: &str) -> Rc<Form> {
    FORMS.with_borrow_mut(|cache| {
        let generation = GENERATION.load(Ordering::Acquire);
        if cache.generation != generation {
            cache.entries.clear();
            cache.generation = generation;
        }
        let key = if title(mode).is_some() { mode } else { "" };
        if let Some(form) = cache.entries.get(key) {
            return Rc::clone(form);
        }
        let form = unsafe { Form::new(key) };
        Rc::clone(
            cache
                .entries
                .entry(key.to_owned())
                .or_insert_with(|| Rc::from(form)),
        )
    })
}

/// Read a lobby value without inserting a default in the settings map.
/// Legacy keys go through the registered deathmatch/CTF mod options.
unsafe fn selection(net: Ptr, mode: Ptr, key: &str, legacy: bool) -> i32 {
    unsafe {
        if legacy {
            let name = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
            return ffi::online_mode_setting(net, name.create(|dst| init_text(dst, key)));
        }
        let Some(settings) =
            view::tree::lookup::Key::Text.pair(net.add(ONLINE_MODE_SETTINGS), mode)
        else {
            return -1;
        };
        view::tree::lookup::Key::text_pair(settings.add(PAIR_SECOND), key.as_bytes())
            .map_or(-1, |slot| *slot.add(PAIR_SECOND_2).cast::<i32>())
    }
}

pub(crate) unsafe fn rule(key: &str) -> i32 {
    unsafe {
        let net = ffi::online_instance();
        let mode = ffi::online_lobby_mode(net);
        let game = string(mode);
        if title(game).is_none() {
            return 0;
        }
        let form = form(game);
        form.schema.rule(
            key,
            ffi::online_is_deathmatch(net),
            ffi::online_is_ctf(net),
            |name, legacy| selection(net, mode, name, legacy),
        )
    }
}
const CATEGORY_SHOP: usize = 100;
const CATEGORY_SKINS: usize = 112;
const CATEGORY_LABEL: usize = 32;
const CATEGORY_CAN_SHEATHE: usize = 108;
const MOD_INSTANCE_SESSION: usize = 0;
const SESSION_CONTRACT_LOBBY_SETTINGS: usize = 120;
const LOBBY_SETTING_TRAIT: usize = 272;
const LOBBY_SETTING_ALL_MODE_CHOICES: usize = 216;
const LOBBY_SETTING_CHOICES: usize = 192;
const LOBBY_SETTING_KEY: usize = 0;
const LOBBY_SETTING_LABEL: usize = 32;
const LOBBY_SETTING_PATH: usize = 240;
const LOBBY_SETTING_DESCRIPTION: usize = 64;
const LOBBY_SETTING_MODES: usize = 96;
const LOBBY_SETTING_DEFAULT_VALUE: usize = 224;
const ONLINE_MODE_SETTINGS: usize = 5832;
const PAIR_SECOND: usize = 32;
const PAIR_SECOND_2: usize = 32;
const SKIN_PATH: usize = 96;

// PvPRules::IsMode
pub(crate) unsafe extern "C" fn pv_p_rules_is_mode(id: Ptr) -> bool {
    unsafe { is_mode(string(id)) }
}

// PvPRules::Active
pub(crate) unsafe extern "C" fn pv_p_rules_active() -> bool {
    unsafe {
        let net = ffi::online_instance();
        ffi::online_is_active(net) && online_is_competitive(net) && !ffi::online_lobby_build(net)
    }
}

// PvPRules::Title
pub(crate) unsafe extern "C" fn pv_p_rules_title(output: Ptr, id: Ptr) -> Ptr {
    unsafe {
        init_text(output, title(string(id)).unwrap_or("Standard"));
    }
    output
}

// PvPRules::Invalidate
pub(crate) unsafe extern "C" fn pv_p_rules_invalidate() {
    GENERATION.fetch_add(1, Ordering::Release);
    FORMS.with_borrow_mut(|cache| cache.entries.clear());
}

// PvPRules::Fields
pub(crate) unsafe extern "C" fn pv_p_rules_fields(mode: Ptr) -> Ptr {
    unsafe { form(string(mode)).fields() }
}

// PvPRules::Find
pub(crate) unsafe extern "C" fn pv_p_rules_find(key_value: Ptr) -> Ptr {
    unsafe {
        let Some((mode, key)) = string(key_value)
            .strip_prefix("pvp.")
            .and_then(|p| p.split_once('.'))
        else {
            return NULL;
        };
        if title(mode).is_none() {
            return NULL;
        }
        let form = form(mode);
        form.schema.index.get(key).map_or(NULL, |&index| {
            view::elements::<280>(form.fields()).get(index as u64)
        })
    }
}

pub(super) unsafe fn choice_index(mode: &str, key: &str, value: i32) -> i32 {
    unsafe {
        form(mode)
            .schema
            .choice(key, value)
            .map_or(-1, |i| i as i32)
    }
}
pub(crate) fn is_mode(mode: &str) -> bool {
    title(mode).is_some()
}

// PvPRules::Rule
pub(crate) unsafe extern "C" fn pv_p_rules_rule(key_value: Ptr) -> i32 {
    unsafe { rule(string(key_value)) }
}

// PvPRules::Weapon
pub(crate) unsafe extern "C" fn pv_p_rules_weapon(output: Ptr, index: i32) -> Ptr {
    unsafe {
        let categories = view::elements::<136>(ffi::weapon_categories_catalog());
        if index > 0 && index as u64 <= categories.len() {
            let skins = view::elements::<136>(categories.get(index as u64 - 1).add(CATEGORY_SKINS));
            if !skins.is_empty() {
                text::copy(output, skins.first.add(SKIN_PATH));
                return output;
            }
        }
        init_text(output, "");
        output
    }
}

// Online::IsCompetitive
pub(crate) unsafe extern "C" fn online_is_competitive(this: Ptr) -> bool {
    unsafe { pv_p_rules_is_mode(ffi::online_lobby_mode(this)) }
}

// Online::IsFreeForAll
pub(crate) unsafe extern "C" fn online_is_free_for_all(this: Ptr) -> bool {
    unsafe {
        let mode = ffi::online_lobby_mode(this);
        text::bytes(mode) == b"juggernaut"
            || (online_is_competitive(this) && rule("teams") == 1)
            || (ffi::online_is_deathmatch(this)
                && selection(this, mode, "og-online-deathmatch.ffa", true) != 0)
    }
}

/// Apply one resolved trait to this frame. Lookup borrows one stable
/// schema for the whole inheritance chain. Absent fields are unchanged.
pub(crate) unsafe fn trait_value(actor: i32, now: f32, key: &str, policy: i32) -> i32 {
    unsafe {
        let net = ffi::online_instance();
        let mode = ffi::online_lobby_mode(net);
        let form = form(string(mode));
        let mut suffix = String::with_capacity(key.len() + 16);
        let mut get = |layer: &str, default: i32| {
            suffix.clear();
            suffix.push_str(layer);
            suffix.push('.');
            suffix.push_str(key);
            match form.schema.field(&suffix) {
                Some(field) => field.lookup(selection(net, mode, &field.key, false)),
                None => default,
            }
        };
        let base = get("base", 0);
        super::pvp_rules::runtime::resolve(actor, now, base, policy, |layer| get(layer, i32::MIN))
    }
}
