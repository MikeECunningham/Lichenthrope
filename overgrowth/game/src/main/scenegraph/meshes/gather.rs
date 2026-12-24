// SPDX-License-Identifier: Apache-2.0
//! Only this boundary walks the live scene. No engine pointer is extracted
//! into the parallel render world, nor does any widget own a borrowed slice.
use super::{super::*, ACTIVE, DrawList, Instance, MeshInput, POOL, changes};

static VALIDATE: std::sync::LazyLock<bool> =
    std::sync::LazyLock::new(|| std::env::var_os("LICH_CHECK_CULLING").is_some());

pub(super) unsafe fn object_count(scene: Ptr) -> usize {
    unsafe { view::elements::<8>(scene.add(SCENE_GRAPH_VISIBLE_STATIC_MESHES)).len() as usize }
}

/// Resolve only changed rows through the live scene. Edits, including
/// same-sized replacement, force reindexing even if slot counts match.
pub(super) unsafe fn refresh(scene: Ptr, input: &mut MeshInput) {
    unsafe {
        let slots =
            view::elements::<8>(scene.add(SCENE_GRAPH_VISIBLE_STATIC_MESHES)).read_slice::<Ptr>();
        let dirty = scene
            .add(SCENE_GRAPH_VISIBLE_OBJECTS_NEED_SORT)
            .cast::<bool>()
            .read();
        if dirty
            || !changes::refresh(
                input.serial,
                scene.addr(),
                slots.len(),
                &mut input.objects,
                &mut input.dirty,
                |index| {
                    let obj = slots[index];
                    (
                        obj.add(ENV_OBJECT_SPHERE_CENTER).cast::<[f32; 3]>().read(),
                        obj.add(ENV_OBJECT_SPHERE_RADIUS).cast::<f32>().read(),
                    )
                },
            )
        {
            collect(scene, &mut input.objects);
            input.serial = changes::track(
                scene.addr(),
                slots.len(),
                input.objects.iter().map(|r| slots[r.slot as usize].addr()),
            );
            input.dirty.resize(input.pages(), true);
            input.dirty.fill(true);
        }
        // Opt-in differential check covers script callbacks, preview meshes,
        // split viewports, rewinds and item attachment lifetimes.
        if *VALIDATE {
            let mut expected = Vec::new();
            collect(scene, &mut expected);
            assert_eq!(input.objects.len(), expected.len(), "visible mesh count");
            for (index, (cached, live)) in input.objects.iter().zip(&expected).enumerate() {
                assert_eq!(cached, live, "stale mesh bounds or material at row {index}");
            }
        }
    }
}

// SAFETY: caller owns the scene on the context thread and is outside callbacks.
// Object slots and asset names remain live until the sort and gather finish.
unsafe fn collect(scene: Ptr, dst: &mut Vec<Instance>) {
    dst.clear();
    unsafe {
        let objects =
            view::elements::<8>(scene.add(SCENE_GRAPH_VISIBLE_STATIC_MESHES)).read_slice::<Ptr>();
        let order = view::elements::<4>(scene.add(SCENE_GRAPH_VISIBLE_STATIC_MESH_INDICES))
            .write_slice::<u32>();
        let dirty = scene
            .add(SCENE_GRAPH_VISIBLE_OBJECTS_NEED_SORT)
            .cast::<bool>();
        if dirty.read() {
            // Keep the sequence available to the later back-to-front glass pass.
            order.sort_by_key(|&index| {
                let obj = objects[index as usize];
                let file = ffi::asset_ref_get(obj.add(ENV_OBJECT_OFR));
                (
                    obj.add(OBJECT_TRANSPARENT).cast::<bool>().read(),
                    crate::text::bytes(file.add(OBJECT_FILE_SHADER_NAME)),
                    crate::text::bytes(file.add(ASSET_PATH)),
                    obj.add(ENV_OBJECT_WINDING_FLIP).cast::<bool>().read(),
                )
            });
            dirty.write(false);
        }
        dst.reserve(order.len());
        let mut previous: Option<(Ptr, bool)> = None;
        let mut group = 0;
        for &slot in order.iter() {
            let Some(&obj) = objects.get(slot as usize) else {
                continue;
            };
            if obj.add(OBJECT_TRANSPARENT).cast::<bool>().read()
                || !obj.add(OBJECT_ENABLED).cast::<bool>().read()
            {
                continue;
            }
            let file = ffi::asset_ref_get(obj.add(ENV_OBJECT_OFR));
            let flip = obj.add(ENV_OBJECT_WINDING_FLIP).cast::<bool>().read();
            if let Some((last, winding)) = previous {
                if winding != flip
                    || (last != file
                        && crate::text::bytes(file.add(ASSET_PATH))
                            != crate::text::bytes(last.add(ASSET_PATH)))
                {
                    group += 1;
                }
            }
            previous = Some((file, flip));
            dst.push(Instance {
                center: obj.add(ENV_OBJECT_SPHERE_CENTER).cast::<[f32; 3]>().read(),
                radius: obj.add(ENV_OBJECT_SPHERE_RADIUS).cast::<f32>().read(),
                slot: u32::from(slot),
                batch: group,
                distance_squared: crate::asset::asset::objectfile::draw_range(file).map(|d| d * d),
            });
        }
    }
}

// Previews during loading and callbacks that move geometry after extraction
// cannot consume the current viewport's pages. Re-read their current scene.
pub(super) unsafe fn visible(
    scene: Ptr,
    planes: &[[f32; 4]],
    eye: [f32; 3],
    kind: u32,
) -> DrawList {
    let mut list = POOL.take();
    unsafe {
        let slots =
            view::elements::<8>(scene.add(SCENE_GRAPH_VISIBLE_STATIC_MESHES)).read_slice::<Ptr>();
        let blend = crate::main::scenegraph::generated_scenery(scene)
            && crate::internal::config::lookup::boolean("custom_level_shaders");
        let prepared = ACTIVE.with_borrow(|prepared| {
            if prepared.scene != scene
                || prepared.count != slots.len()
                || prepared.epoch != changes::epoch()
                || scene
                    .add(SCENE_GRAPH_VISIBLE_OBJECTS_NEED_SORT)
                    .cast::<bool>()
                    .read()
            {
                return false;
            }
            let Some(pages) = &prepared.pages else {
                return false;
            };
            let Some(revision) = changes::late(scene.addr(), slots.len(), &mut list.bounds.rows)
            else {
                return false;
            };
            let view = planes.try_into().ok().map(|planes| super::View {
                planes,
                eye,
                blend,
                revision,
            });
            if kind == K_FULL_DRAW && view.is_some() && list.prepass == view {
                list.prepass = None;
                crate::graphics::frame_timers::batches::reuse(list.instances.len());
                return true;
            }
            list.clear();
            if kind == K_DRAW_DEPTH_ONLY {
                list.prepass = view;
            }
            let mut bounds = std::mem::take(&mut list.bounds);
            bounds.cull(
                pages,
                planes,
                |slot| {
                    let obj = slots[slot];
                    (
                        obj.add(ENV_OBJECT_SPHERE_CENTER).cast::<[f32; 3]>().read(),
                        obj.add(ENV_OBJECT_SPHERE_RADIUS).cast::<f32>().read(),
                    )
                },
                |item| {
                    if !item.in_range(eye, blend) {
                        return;
                    }
                    if let Some(&obj) = slots.get(item.slot as usize) {
                        list.add(item.batch, obj);
                    }
                },
            );
            list.bounds = bounds;
            true
        });
        if !prepared {
            list.clear();
        }
        if !prepared || *VALIDATE {
            let mut reference = DrawList::default();
            let output = if prepared { &mut reference } else { &mut list };
            let mut current = std::mem::take(&mut output.fallback);
            collect(scene, &mut current);
            for item in &current {
                let [x, y, z] = item.center;
                if item.in_range(eye, blend)
                    && !planes
                        .iter()
                        .any(|[a, b, c, d]| a * x + b * y + c * z + d <= -item.radius)
                {
                    output.add(item.batch, slots[item.slot as usize]);
                }
            }
            output.fallback = current;
            if prepared {
                assert_eq!(list.instances, reference.instances, "late mesh visibility");
                assert_eq!(list.ends, reference.ends, "late material batches");
            }
        }
    }
    list
}
