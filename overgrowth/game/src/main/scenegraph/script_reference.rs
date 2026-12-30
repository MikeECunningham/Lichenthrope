//! Borrowed scene handles in AngelScript are asOBJ_NOCOUNT. Checkpoint a
//! live object by scene ID and concrete class, never by address. Both
//! reading a script field and replacing it happen at a tick boundary.
use super::{
    ENV_OBJECT, HOTSPOT_OBJECT, ITEM_OBJECT, MOVEMENT_OBJECT, PATH_POINT_OBJECT, SCENE_GRAPH_LEVEL,
    SCENE_GRAPH_OBJECT_FROM_ID_MAP, SCENE_GRAPH_OBJECTS, ffi, get_id_to_object_map_value,
};
use crate::{
    Ptr,
    main::engine::{engine_get_scene_graph, engine_instance},
    objects::{
        movementobject::movement_object_rigged_object,
        riggedobject::{rigged_object_get_anim_client, rigged_object_skeleton},
    },
    view,
};
use std::ffi::c_void;

#[derive(Clone, Copy)]
pub struct SceneReference(Option<u32>, Member);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Member {
    Owner,
    Rig,
    Skeleton,
    Animation,
    Parameters,
    Level,
}

// Both sentinels are outside the signed object-ID range. u32::MAX by
// itself denotes a null reference in the VM.
const LEVEL: u32 = u32::MAX - 1;

impl SceneReference {
    pub fn for_script(name: &[u8]) -> Option<Self> {
        let concrete = match name {
            b"Level" => return Some(Self(None, Member::Level)),
            b"ScriptParams" => return Some(Self(None, Member::Parameters)),
            b"Object" => None,
            b"MovementObject" => Some(MOVEMENT_OBJECT),
            b"EnvObject" => Some(ENV_OBJECT),
            b"Hotspot" => Some(HOTSPOT_OBJECT),
            b"ItemObject" => Some(ITEM_OBJECT),
            b"PathPointObject" => Some(PATH_POINT_OBJECT),
            b"PlaceholderObject" => Some(35),
            b"RiggedObject" => return Some(Self(Some(MOVEMENT_OBJECT), Member::Rig)),
            b"Skeleton" => return Some(Self(Some(MOVEMENT_OBJECT), Member::Skeleton)),
            b"AnimationClient" => return Some(Self(Some(MOVEMENT_OBJECT), Member::Animation)),
            _ => return None,
        };
        Some(Self(concrete, Member::Owner))
    }

    // These three borrowed subobjects are not in the scene index. Their
    // addresses change when an actor is rebuilt even if its ID is unchanged.
    // Always walk from a live, type-checked MovementObject to the member.
    unsafe fn target(self, owner: Ptr, kind: u32) -> Option<Ptr> {
        if self.0.is_some_and(|expected| expected != kind) {
            return None;
        }
        if self.1 == Member::Owner {
            return Some(owner);
        }
        if self.1 == Member::Parameters {
            return Some(unsafe { crate::view::fields::object_get_script_params(owner) });
        }
        let rig = unsafe { movement_object_rigged_object(owner) };
        if rig.is_null() {
            return None;
        }
        Some(match self.1 {
            Member::Rig => rig,
            Member::Skeleton => unsafe { rigged_object_skeleton(rig) },
            Member::Animation => unsafe { rigged_object_get_anim_client(rig) },
            Member::Owner | Member::Parameters | Member::Level => unreachable!(),
        })
    }

    unsafe fn level_member(self, graph: Ptr) -> Result<Ptr, &'static str> {
        let level = unsafe { graph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>().read() };
        if level.is_null() {
            return Err("missing level for script parameters");
        }
        if self.1 == Member::Level {
            return Ok(level);
        }
        Ok(unsafe { crate::game::level::level_script_params(level) })
    }

    /// Resolve an initialized parameter table on its first write during
    /// export. Object IDs are hints only. Level parameters, copied props and
    /// temporary tables may have a missing or stale owner ID.
    pub(crate) unsafe fn parameter_owner(params: Ptr) -> Option<(u32, u32)> {
        unsafe {
            let graph = Self::graph().ok()?;
            let id = crate::scripting::scriptparams::script_params_get_object_id(params);
            if let Ok(id) = i32::try_from(id) {
                let p = get_id_to_object_map_value(graph.add(SCENE_GRAPH_OBJECT_FROM_ID_MAP), id);
                if !p.is_null()
                    && crate::view::fields::object_get_script_params(p) == params
                    && ffi::object_get_id(p) == id
                {
                    return Some((id as u32, ffi::object_get_type(p)));
                }
            }
            Self(None, Member::Parameters)
                .identify(params.cast())
                .ok()
                .flatten()
        }
    }

    /// Borrow the loaded graph for a synchronous script visit.
    ///
    /// # Safety
    /// Use the scene thread outside traversal and discard this pointer before
    /// running any script or allowing the scene to be replaced.
    pub unsafe fn graph() -> Result<Ptr, &'static str> {
        unsafe {
            let engine = engine_instance();
            if !engine.is_null() {
                let graph = engine_get_scene_graph(engine);
                if !graph.is_null() {
                    return Ok(graph);
                }
            }
            Err("script object outside the active scene")
        }
    }

    /// A script can keep an uncounted reference after a deferred deletion.
    /// Compare addresses against owned objects before dereferencing anything.
    /// A retired object restores as null.
    ///
    /// # Safety
    /// Call on the owning engine thread outside scene updates. The script
    /// pointer may be null or stale and must belong to this reference type.
    pub unsafe fn identify(self, pointer: *mut c_void) -> Result<Option<(u32, u32)>, &'static str> {
        if pointer.is_null() {
            return Ok(None);
        }
        unsafe {
            let graph = Self::graph()?;
            if matches!(self.1, Member::Level | Member::Parameters) {
                if self.level_member(graph)? == pointer.cast() {
                    return Ok(Some((LEVEL, LEVEL)));
                }
                if self.1 == Member::Level {
                    return Ok(None);
                }
            }
            let objects = view::elements::<8>(graph.add(SCENE_GRAPH_OBJECTS));
            for i in 0..objects.len() {
                let p = objects.get(i).cast::<Ptr>().read();
                if p.is_null() || (self.1 == Member::Owner && p != pointer.cast()) {
                    continue;
                }
                let kind = ffi::object_get_type(p);
                if self.target(p, kind) != Some(pointer.cast()) {
                    continue;
                }
                let id = ffi::object_get_id(p);
                if id < 0
                    || get_id_to_object_map_value(graph.add(SCENE_GRAPH_OBJECT_FROM_ID_MAP), id)
                        != p
                {
                    return Err("unindexed scene reference");
                }
                return Ok(Some((id as u32, kind)));
            }
        }
        Ok(None)
    }

    /// # Safety
    /// The active graph must already have its restored membership, on the
    /// engine thread. Hold the result only as long as the scene owns it.
    pub unsafe fn resolve(self, id: u32, kind: u32) -> Result<*mut c_void, &'static str> {
        if matches!(self.1, Member::Level | Member::Parameters) && (id, kind) == (LEVEL, LEVEL) {
            return Ok(unsafe { self.level_member(Self::graph()?)?.cast() });
        }
        if self.1 == Member::Level {
            return Err("game object used as level");
        }
        let id = i32::try_from(id).map_err(|_| "invalid script object ID")?;
        if self.0.is_some_and(|wanted| wanted != kind) {
            return Err("incompatible script object type");
        }
        unsafe {
            let graph = Self::graph()?;
            let p = get_id_to_object_map_value(graph.add(SCENE_GRAPH_OBJECT_FROM_ID_MAP), id);
            if p.is_null() || ffi::object_get_id(p) != id || ffi::object_get_type(p) != kind {
                return Err("script object missing or changed during restore");
            }
            self.target(p, kind)
                .map(|value| value.cast())
                .ok_or("actor rig missing during restore")
        }
    }
}

// Unlike actors and items, triggers, groups and scenery haven't all got a
// per-tick physics record. A script can still modify any one's parameter
// table. Transfer the nonempty tables by ID, independent of insertion order.
impl SceneReference {
    /// Add the parameter tables visible to scripts to the post-tick digest.
    /// Only the scene owner may inspect the live graph. No script callbacks
    /// or actor updates run while its parameter objects are borrowed.
    ///
    /// # Safety
    /// Call on the simulation thread before EndTick with the level live.
    pub unsafe fn observe_parameters(
        archive: &mut impl crate::parameters::Archive,
    ) -> Result<(), &'static str> {
        if archive.reading() {
            return Err("cannot restore through a parameter observer");
        }
        unsafe {
            let graph = Self::graph()?;
            let params = Self(None, Member::Parameters).level_member(graph)?;
            crate::parameters::transfer(params.cast(), archive)?;
            Self::parameters(graph.cast(), archive)
        }
    }

    /// # Safety
    /// The roster must be restored before reading. The graph and parameter
    /// tables are exclusive to the engine thread, including during callbacks.
    pub unsafe fn parameters(
        scene: *mut c_void,
        archive: &mut impl crate::parameters::Archive,
    ) -> Result<(), &'static str> {
        use crate::{parameters, view::fields::object_get_script_params};
        unsafe {
            let graph = scene.cast::<u8>();
            let objects = view::elements::<8>(graph.add(SCENE_GRAPH_OBJECTS));
            let mut tables = Vec::new();
            for i in 0..objects.len() {
                let p = objects.get(i).cast::<Ptr>().read();
                if p.is_null() {
                    continue;
                }
                let params = object_get_script_params(p);
                if parameters::empty(params) {
                    continue;
                }
                let id = ffi::object_get_id(p);
                // Renderer-owned temporary shadow and particle IDs are local.
                if (0..super::effects::FIRST).contains(&id) {
                    tables.push((id, p, params));
                }
            }
            if !archive.reading() {
                tables.sort_unstable_by_key(|row| row.0);
                archive.word(
                    tables
                        .len()
                        .try_into()
                        .map_err(|_| "too many parameter owners")?,
                )?;
                let mut last = -1;
                for (id, owner, params) in tables {
                    if id <= last {
                        return Err("duplicate script parameter owner");
                    }
                    last = id;
                    archive.word(id as u32)?;
                    archive.word(ffi::object_get_type(owner))?;
                    parameters::transfer(params.cast(), archive)?;
                }
                return Ok(());
            }
            let count = archive.word(0)? as usize;
            if count as u64 > objects.len() {
                return Err("missing script parameter owners");
            }
            let mut restored = Vec::with_capacity(count);
            for _ in 0..count {
                let id = archive.word(0)? as i32;
                let kind = archive.word(0)?;
                if !(0..super::effects::FIRST).contains(&id)
                    || restored.last().is_some_and(|&last| last >= id)
                {
                    return Err("invalid script parameter owner");
                }
                let owner =
                    get_id_to_object_map_value(graph.add(SCENE_GRAPH_OBJECT_FROM_ID_MAP), id);
                if owner.is_null() || ffi::object_get_type(owner) != kind {
                    return Err("script parameter owner missing or changed");
                }
                parameters::transfer(object_get_script_params(owner).cast(), archive)?;
                restored.push(id);
            }
            // A previously empty table might have acquired its first entry
            // during the interval we're rolling back.
            for (id, _, params) in tables {
                if restored.binary_search(&id).is_err() {
                    parameters::clear(params);
                }
            }
            Ok(())
        }
    }
}
