//! TerrainInfo values are copied into the editor, the scene, and undo
//! snapshots. Preserve layer order and keep the two arrays independent.
use super::*;
use crate::{
    game::detailobjectlayer,
    text,
    view::{element::Ops, initial, release, strings::Record},
};

const SURFACES: Record = Record::new(96, &[0, 32, 64]);
const LAYERS: Record = Record::new(112, &[0, 32]);
const FIELDS: Record = Record::new(
    TERRAIN_INFO_DETAIL_MAP_INFO,
    &[
        TERRAIN_INFO_HEIGHTMAP,
        TERRAIN_INFO_COLORMAP,
        TERRAIN_INFO_WEIGHTMAP,
        TERRAIN_INFO_MODEL_OVERRIDE,
        TERRAIN_INFO_SHADER_EXTRA,
    ],
);
pub(crate) const MAPS: Ops = Ops::owned(
    96,
    initial::detail_map_info,
    release::detail_map_info,
    copy_map,
    take_map,
)
.assignments(assign_map, shift_map);
pub(crate) const OBJECTS: Ops = Ops::owned(
    112,
    detailobjectlayer::initialize_detail_object_layer_detail_object_layer,
    release::detail_object_layer,
    copy_layer,
    take_layer,
)
.assignments(assign_layer, shift_layer);

unsafe extern "C" fn copy_map(dst: Ptr, src: Ptr) {
    unsafe { SURFACES.copy(dst, src) }
}
unsafe extern "C" fn take_map(dst: Ptr, src: Ptr) {
    unsafe { SURFACES.take(dst, src) }
}
unsafe extern "C" fn assign_map(dst: Ptr, src: Ptr) {
    unsafe {
        SURFACES.assign(dst, src);
    }
}
unsafe extern "C" fn shift_map(dst: Ptr, src: Ptr) {
    if dst != src {
        unsafe {
            for i in [0, 32, 64] {
                text::replace(dst.add(i), src.add(i));
            }
        }
    }
}
unsafe extern "C" fn copy_layer(dst: Ptr, src: Ptr) {
    unsafe { LAYERS.copy(dst, src) }
}
pub(crate) unsafe extern "C" fn take_layer(dst: Ptr, src: Ptr) {
    unsafe { LAYERS.take(dst, src) }
}
unsafe extern "C" fn assign_layer(dst: Ptr, src: Ptr) {
    unsafe {
        LAYERS.assign(dst, src);
    }
}
unsafe extern "C" fn shift_layer(dst: Ptr, src: Ptr) {
    if dst != src {
        unsafe {
            for i in [0, 32] {
                text::replace(dst.add(i), src.add(i));
            }
            dst.add(64).copy_from_nonoverlapping(src.add(64), 48);
        }
    }
}
pub(crate) unsafe extern "C" fn copy(dst: Ptr, src: Ptr) {
    unsafe {
        FIELDS.copy(dst, src);
        MAPS.init_copy(
            dst.add(TERRAIN_INFO_DETAIL_MAP_INFO),
            src.add(TERRAIN_INFO_DETAIL_MAP_INFO),
        );
        OBJECTS.init_copy(
            dst.add(TERRAIN_INFO_DETAIL_OBJECT_INFO),
            src.add(TERRAIN_INFO_DETAIL_OBJECT_INFO),
        );
    }
}
pub(crate) unsafe extern "C" fn assign(dst: Ptr, src: Ptr) -> Ptr {
    if dst != src {
        unsafe {
            FIELDS.assign(dst, src);
            MAPS.assign(
                dst.add(TERRAIN_INFO_DETAIL_MAP_INFO),
                src.add(TERRAIN_INFO_DETAIL_MAP_INFO),
            );
            OBJECTS.assign(
                dst.add(TERRAIN_INFO_DETAIL_OBJECT_INFO),
                src.add(TERRAIN_INFO_DETAIL_OBJECT_INFO),
            );
        }
    }
    dst
}
pub(crate) unsafe extern "C" fn release(dst: Ptr) {
    unsafe {
        OBJECTS.free(dst.add(TERRAIN_INFO_DETAIL_OBJECT_INFO));
        MAPS.free(dst.add(TERRAIN_INFO_DETAIL_MAP_INFO));
        FIELDS.destroy(dst);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Storage;

    #[test]
    fn editor_and_scene_do_not_share_terrain_layers() {
        let source = std::pin::pin!(Storage::<216>::new(Some(release)));
        let editor = std::pin::pin!(Storage::<216>::new(Some(release)));
        let scene = std::pin::pin!(Storage::<216>::new(Some(release)));
        unsafe {
            let source = source.create(|p| initial::terrain_info(p));
            let mut name = b"Data/Objects/vegetation/larger-meadow.xml".to_vec();
            let objects = source.add(TERRAIN_INFO_DETAIL_OBJECT_INFO);
            let surfaces = source.add(TERRAIN_INFO_DETAIL_MAP_INFO);
            OBJECTS.resize(objects, 3);
            MAPS.resize(surfaces, 1);
            let layer = OBJECTS.at(objects, 2);
            assert_eq!(*layer.add(88).cast::<f32>(), 30.);
            text::assign_n(layer, name.as_mut_ptr(), name.len() as u64);
            text::assign(MAPS.at(surfaces, 0).add(64), layer);
            let editor = editor.create(|p| copy(p, source));
            let scene = scene.create(|p| initial::terrain_info(p));
            OBJECTS.resize(scene.add(TERRAIN_INFO_DETAIL_OBJECT_INFO), 40);
            assign(scene, editor);
            assign(editor, editor);
            OBJECTS.clear(objects);
            MAPS.clear(surfaces);
            let retained = OBJECTS.at(scene.add(TERRAIN_INFO_DETAIL_OBJECT_INFO), 2);
            assert_ne!(retained, layer);
            assert_eq!(text::bytes(retained), name);
            assert_eq!(
                text::bytes(MAPS.at(editor.add(TERRAIN_INFO_DETAIL_MAP_INFO), 0).add(64)),
                name
            );
        }
    }
}
