pub(crate) mod ambientsoundobject;
pub(crate) mod cameraobject;
pub(crate) mod decalobject;
pub(crate) mod dynamiclightobject;
pub(crate) mod editorcameraobject;
pub(crate) mod envobject;
pub(crate) mod envobjectattach;
pub(crate) mod group;
pub(crate) mod hotspot;
pub(crate) mod itemobject;
pub(crate) mod itemobjectscriptreader;
pub(crate) mod lightprobeobject;
pub(crate) mod lightvolume;
pub(crate) mod message;
pub(crate) mod movementobject;
pub(crate) mod navmeshconnectionobject;
pub(crate) mod navmeshhintobject;
pub(crate) mod navmeshregionobject;
pub(crate) mod object;
pub(crate) mod pathpointobject;
pub(crate) mod placeholderobject;
pub(crate) mod prefab;
pub(crate) mod reflectioncaptureobject;
pub(crate) mod riggedobject;
pub(crate) mod terrainobject;

mod prototype;

// Restrict access to the in-place base constructors. A scene factory
// always returns the whole allocated object.
pub(crate) mod create {
    pub(crate) use {
        super::ambientsoundobject::lifetime::create as ambient_sound_object,
        super::decalobject::lifetime::create as decal_object,
        super::dynamiclightobject::lifetime::create as dynamic_light_object,
        super::envobject::lifetime::create as env_object, super::group::lifetime::create as group,
        super::hotspot::lifetime::create as hotspot,
        super::itemobject::lifetime::create as item_object,
        super::lightprobeobject::lifetime::create as light_probe_object,
        super::lightvolume::lifetime::create as light_volume_object,
        super::movementobject::lifetime::create as movement_object,
        super::navmeshconnectionobject::lifetime::create as navmesh_connection_object,
        super::navmeshhintobject::lifetime::create as navmesh_hint_object,
        super::navmeshregionobject::lifetime::create as navmesh_region_object,
        super::pathpointobject::lifetime::create as path_point_object,
        super::placeholderobject::lifetime::create as placeholder_object,
        super::prefab::lifetime::create as prefab,
        super::reflectioncaptureobject::lifetime::create as reflection_capture_object,
        super::riggedobject::lifetime::create as rigged_object,
        super::terrainobject::lifetime::create as terrain_object,
    };
}
