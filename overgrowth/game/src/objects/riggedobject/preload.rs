// SPDX-License-Identifier: Apache-2.0
//! Optional spawn hints. During level initialization we can build complete
//! mesh caches and compile controllers without initializing globals.
//! During play, resolve a body on one tick, then open a few expressions
//! per tick. Hints never add actors or items to the scene.
use super::*;
use crate::{asset::assetmanager::sync, graphics::model::MorphBase, text};
use std::{cell::RefCell, collections::VecDeque};

#[derive(Default)]
struct Queue {
    scene: Ptr,
    pending: VecDeque<Vec<u8>>,
    items: VecDeque<Vec<u8>>,
    active: Option<Expressions>,
    jobs: Vec<lod::Pending>,
}

thread_local! {
    static QUEUE: RefCell<Queue> = RefCell::default();
}

pub(crate) fn hint(scene: Ptr, path: &[u8], item: bool) {
    if scene.is_null()
        || path.is_empty()
        || path.len() >= 2048
        || path.contains(&0)
        || std::env::var_os("LICH_DISABLE_ACTOR_PREFETCH").is_some()
    {
        return;
    }
    QUEUE.with_borrow_mut(|q| {
        if q.scene != scene {
            *q = Queue {
                scene,
                ..Queue::default()
            };
        }
        let queue = if item { &mut q.items } else { &mut q.pending };
        if queue.len() < 12 && !queue.iter().any(|p| p == path) {
            queue.push_back(path.to_vec());
        }
    });
}

pub(crate) fn clear(scene: Ptr) {
    QUEUE.with_borrow_mut(|q| {
        if scene.is_null() || q.scene == scene {
            *q = Queue::default();
        }
    });
}

// A script can ask for an actor earlier than anticipated. Finish normally
// without doing the rest of the expression batch twice.
pub(super) unsafe fn take(scene: Ptr, id: i32, path: Ptr) -> lod::Request {
    QUEUE.with_borrow_mut(|q| unsafe {
        if q.scene == scene && q.active.as_ref().is_some_and(|v| v.id == id) {
            q.active = None;
        }
        lod::Request::start(
            ffi::models_get_model(ffi::models_instance(), id),
            path,
            &mut q.jobs,
        )
    })
}

// The asset manager may issue callbacks. Never keep the thread-local borrow
// over a load, and don't invalidate pending hints issued during a callback.
pub(crate) unsafe fn pump(scene: Ptr) {
    let work = QUEUE.with_borrow_mut(|q| {
        if q.scene != scene {
            return None;
        }
        q.active
            .take()
            .map(Ok)
            .or_else(|| q.pending.pop_front().map(Err))
    });
    let Some(work) = work else {
        let item =
            QUEUE.with_borrow_mut(|q| (q.scene == scene).then(|| q.items.pop_front()).flatten());
        if let Some(path) = item {
            with_name(&path, |name| unsafe { item_assets(name) });
        }
        return;
    };
    let batch = unsafe {
        match work {
            Ok(mut batch) => {
                batch.advance();
                Some(batch)
            }
            Err(actor) => with_name(&actor, |name| Expressions::begin(name)),
        }
    };
    if let Some(batch) = batch
        && (!batch.paths.is_empty() || batch.fur.is_some() || batch.coat.is_some())
    {
        QUEUE.with_borrow_mut(|q| {
            if q.scene == scene {
                q.active = Some(batch);
            }
        });
    }
}

fn with_name<R>(bytes: &[u8], f: impl FnOnce(Ptr) -> R) -> R {
    // SAFETY: the borrowed string is only used for the duration of f.
    unsafe { crate::calls::with_text(bytes, f) }
}

unsafe fn exists(name: Ptr) -> bool {
    unsafe {
        !text::bytes(name).is_empty()
            && ffi::file_exists(
                view::characters(name).first,
                (K_DATA_PATHS | K_MOD_PATHS) as i32,
            )
    }
}

pub(super) unsafe fn model(object: Ptr) -> (i32, bool) {
    unsafe {
        let shader = object.add(OBJECT_FILE_SHADER_NAME);
        let tangent = text::bytes(shader) == b"cubemap"
            || ffi::basic_string_find(shader, c_text(c"#TANGENT")) != u64::MAX;
        let flags = MDL_CENTER | if tangent { MDL_USE_TANGENT } else { 0 };
        (
            ffi::models_load_model(
                ffi::models_instance(),
                object.add(OBJECT_FILE_MODEL_NAME),
                flags as i8,
            ),
            tangent,
        )
    }
}

struct Expressions {
    id: i32,
    character: Vec<u8>,
    controller: Vec<u8>,
    name: Vec<u8>,
    paths: VecDeque<Vec<u8>>,
    source: MorphBase,
    fur: Option<(Vec<u8>, i8)>,
    coat: Option<i32>,
}

impl Expressions {
    unsafe fn begin(name: Ptr) -> Option<Self> {
        unsafe {
            if !exists(name) {
                return None;
            }
            let manager = ffi::engine_get_asset_manager(ffi::engine_instance());
            let actor = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
            let a = actor
                .create(|p| crate::asset::assetmanager::sync::actor_file::open(p, manager, name));
            if !ffi::asset_ref_valid(a) {
                return None;
            }
            let path =
                ffi::asset_ref_get(a).add(crate::objects::movementobject::ACTOR_FILE_CHARACTER);
            if !exists(path) {
                return None;
            }
            let body = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
            let b = body.create(|p| ffi::asset_manager_load_sync_2(p, manager, path));
            if !ffi::asset_ref_valid(b) {
                return None;
            }
            let character = ffi::asset_ref_get(b);
            let object_path = ffi::character_get_obj_path(character);
            if !exists(object_path) {
                return None;
            }
            let object = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
            let o = object.create(|p| ffi::asset_manager_load_sync_4(p, manager, object_path));
            if !ffi::asset_ref_valid(o) {
                return None;
            }
            let file = ffi::asset_ref_get(o);
            let mesh = file.add(OBJECT_FILE_MODEL_NAME);
            if !exists(mesh) {
                return None;
            }
            let (id, tangent) = model(file);
            let original = ffi::models_get_model(ffi::models_instance(), id);
            QUEUE.with_borrow_mut(|q| {
                lod::Pending::prepare(
                    &mut q.jobs,
                    original,
                    text::bytes(character.add(ASSET_PATH)),
                )
            });
            let mut paths = VecDeque::new();
            for morph in view::elements::<40>(ffi::character_get_morphs(character)).iter() {
                let count = morph.add(MORPH_INFO_NUM_STEPS).cast::<i32>().read();
                let label = text::bytes(morph.add(MORPH_INFO_LABEL));
                for part in 0..count {
                    if paths.len() >= 256 {
                        break;
                    }
                    let mut part_name = label.to_vec();
                    if count > 1 {
                        part_name.extend_from_slice(part.to_string().as_bytes());
                    }
                    with_name(&part_name, |label| {
                        let s = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
                        let p = s.create(|p| {
                            ffi::get_morph_path(p, mesh, label);
                        });
                        paths.push_back(text::bytes(p).to_vec());
                    });
                }
            }
            let permanent = ffi::character_get_permanent_morph_path(character);
            if exists(permanent) {
                paths.push_back(text::bytes(permanent).to_vec());
            }
            if std::env::var_os("LICH_TRACE_SPAWN").is_some() {
                eprintln!(
                    "Spawn mesh preloading {} expressions for {}",
                    paths.len(),
                    String::from_utf8_lossy(text::bytes(name))
                );
            }
            let coat = ffi::character_get_fur_path(character);
            let fur = exists(coat).then(|| {
                (
                    text::bytes(coat).to_vec(),
                    if tangent { MDL_USE_TANGENT as i8 } else { 0 },
                )
            });
            Some(Self {
                id,
                character: text::bytes(path).to_vec(),
                controller: text::bytes(
                    ffi::asset_ref_get(a).add(crate::objects::movementobject::ACTOR_FILE_SCRIPT),
                )
                .to_vec(),
                fur,
                coat: None,
                name: text::bytes(mesh).to_vec(),
                paths,
                source: MorphBase::default(),
            })
        }
    }

    unsafe fn advance(&mut self) {
        if let Some((path, flags)) = self.fur.take() {
            self.coat = with_name(&path, |name| unsafe {
                exists(name).then(|| ffi::models_load_model(ffi::models_instance(), name, flags))
            });
            return;
        }
        if let Some(coat) = self.coat.take() {
            unsafe { fur::prepare(self.id, coat) };
            return;
        }
        with_name(&self.name, |mesh| {
            for _ in 0..3 {
                let Some(path) = self.paths.pop_front() else {
                    break;
                };
                with_name(&path, |name| unsafe {
                    if exists(name) {
                        ffi::models_load_model_as_morph(
                            ffi::models_instance(),
                            name,
                            self.id,
                            mesh,
                            &mut self.source,
                        );
                    }
                });
            }
        });
    }
}

// Hold these like an entry in preload.xml. The next level releases this
// mask. Only read the selected item's CPU assets. Applying its sharpness
// to a model early could affect a different weapon sharing that model.
const LEVEL: u32 = 1;
unsafe fn item_assets(name: Ptr) {
    unsafe {
        if !exists(name) {
            return;
        }
        let manager = ffi::engine_get_asset_manager(ffi::engine_instance());
        let item = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
        let i = item.create(|p| sync::item::with_options(p, manager, name, 0, LEVEL));
        if !ffi::asset_ref_valid(i) {
            return;
        }
        let path = crate::asset::asset::item::item_get_obj_path(ffi::asset_ref_get(i));
        if !exists(path) {
            return;
        }
        let object = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
        let o = object.create(|p| sync::object_file::with_options(p, manager, path, 0, LEVEL));
        if !ffi::asset_ref_valid(o) {
            return;
        }
        let image =
            ffi::asset_ref_get(o).add(crate::objects::itemobject::OBJECT_FILE_SHARPNESS_MAP);
        if exists(image) {
            let sampler = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
            sampler.create(|p| sync::image_sampler::with_options(p, manager, image, 0, LEVEL));
        }
    }
}

// Storage for the ordinary mesh builder. Do not instantiate a RiggedObject:
// it would have renderer state, object registration and a physics skeleton.
struct Scratch {
    ids: [i32; 4],
    targets: [usize; 3],
}
impl Drop for Scratch {
    fn drop(&mut self) {
        unsafe {
            let targets = self.targets.as_mut_ptr().cast();
            for part in view::elements::<496>(targets).iter() {
                morph_target_dispose(part);
            }
            view::records::animation::MORPHS.free(targets);
            for id in self.ids {
                if id >= 0 {
                    ffi::models_delete_model(ffi::models_instance(), id);
                }
            }
        }
    }
}

unsafe fn build(scene: Ptr, name: Ptr, source: i32) -> bool {
    unsafe {
        let manager = ffi::engine_get_asset_manager(ffi::engine_instance());
        let body = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
        let b = body.create(|p| sync::character::with_options(p, manager, name, 0, LEVEL));
        if !ffi::asset_ref_valid(b) {
            return false;
        }
        let character = ffi::asset_ref_get(b);
        let skeleton_path = ffi::character_get_skeleton_path(character);
        if !exists(skeleton_path) {
            return false;
        }
        let asset = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
        let s = asset
            .create(|p| sync::skeleton_asset::with_options(p, manager, skeleton_path, 0, LEVEL));
        if !ffi::asset_ref_valid(s) {
            return false;
        }
        let skeleton = ffi::asset_ref_get(s);
        let data = ffi::skeleton_asset_get_data(skeleton);
        let object = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
        let o = object.create(|p| {
            sync::object_file::with_options(
                p,
                manager,
                ffi::character_get_obj_path(character),
                0,
                LEVEL,
            )
        });
        if !ffi::asset_ref_valid(o) {
            return false;
        }
        let models = ffi::models_instance();
        let base = ffi::models_get_model(models, source);
        let n = view::elements::<4>(base.add(MODEL_VERTICES)).len() / 3;
        if n == 0
            || view::elements::<4>(base.add(MODEL_FACES)).len() > 100_000
            || view::elements::<16>(data.add(SKELETON_FILE_DATA_MODEL_BONE_WEIGHTS)).len() != n
            || view::elements::<16>(data.add(SKELETON_FILE_DATA_MODEL_BONE_IDS)).len() != n
        {
            return false;
        }
        let mut scratch = Scratch {
            ids: [ffi::models_copy_model(models, source), -1, -1, -1],
            targets: [0; 3],
        };
        let model = ffi::models_get_model(models, scratch.ids[0]);
        ffi::vector_assign_4(
            model.add(MODEL_BONE_WEIGHTS),
            data.add(SKELETON_FILE_DATA_MODEL_BONE_WEIGHTS),
        );
        ffi::vector_assign_4(
            model.add(MODEL_BONE_IDS),
            data.add(SKELETON_FILE_DATA_MODEL_BONE_IDS),
        );
        let request = take(scene, source, character.add(ASSET_PATH));
        detail::prepare(
            detail::Binding {
                ids: scratch.ids.as_mut_ptr().cast(),
                targets: scratch.targets.as_mut_ptr().cast(),
            },
            character,
            ffi::asset_ref_get(o),
            source,
            ffi::skeleton_asset_checksum(skeleton),
            request,
        );
        scratch.ids.iter().all(|&id| id >= 0)
    }
}

/// Drain only declarations already submitted by Init. Later hints retain
/// their incremental semantics. Neither disk contents nor worker completion
/// can modify the director's orders or the tick on which they are deployed.
pub(crate) unsafe fn level(scene: Ptr, mut redraw: impl FnMut()) {
    if std::env::var_os("LICH_DISABLE_LEVEL_PREFETCH").is_some() {
        return;
    }
    let Some((actors, items)) = QUEUE.with_borrow_mut(|q| {
        (q.scene == scene && (!q.pending.is_empty() || !q.items.is_empty()))
            .then(|| (std::mem::take(&mut q.pending), std::mem::take(&mut q.items)))
    }) else {
        return;
    };
    let begin = std::time::Instant::now();
    let mut display = begin;
    let mut update = || {
        if display.elapsed().as_millis() >= 80 {
            redraw();
            display = std::time::Instant::now();
        }
    };
    let mut count = 0;
    let mut controllers = Vec::new();
    let mut roster = actors
        .iter()
        .filter_map(|p| with_name(p, |path| unsafe { Expressions::begin(path) }));
    let mut batches = VecDeque::new();
    // Keep two independent mesh jobs in flight while reading item and fur data.
    batches.extend(roster.by_ref().take(2));
    for item in &items {
        with_name(item, |path| unsafe { item_assets(path) });
        update();
    }
    while let Some(mut batch) = batches.pop_front() {
        unsafe {
            // The running game may still choose an object or level override.
            // Only an exact source match can use this immutable program.
            if controllers.len() < 4
                && !batch.controller.is_empty()
                && !controllers.contains(&batch.controller)
            {
                with_name(&batch.controller, |path| {
                    crate::objects::movementobject::reserve::preload_controller(scene, path)
                });
                controllers.push(std::mem::take(&mut batch.controller));
                update();
            }
            while batch.fur.is_some() || batch.coat.is_some() {
                batch.advance();
            }
            // A missing optional part must not fail a level before the actor
            // has even been requested. Leave it to the normal spawn path.
            if batch.paths.iter().all(|p| with_name(p, |s| exists(s)))
                && with_name(&batch.character, |name| build(scene, name, batch.id))
            {
                count += 1;
            }
        }
        batches.extend(roster.by_ref().take(1));
        update();
    }
    if std::env::var_os("LICH_TRACE_SPAWN").is_some() {
        eprintln!(
            "Spawn level prepared {count}/{} bodies {} items in {} us",
            actors.len(),
            items.len(),
            begin.elapsed().as_micros()
        );
    }
}
