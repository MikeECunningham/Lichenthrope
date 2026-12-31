//! Dynamic scene topology. A checkpoint stores the original creation request,
//! never an address, a native EntityDescription blob, or executable script.
//! File descriptors, nested groups and their authored children keep their IDs.
//! Original level entities must still match the source map.
mod patrol;
mod tree;
use super::*;
use crate::objects::movementobject::equipment;
use crate::objects::movementobject::{movement_object_apply_network_character, rig_asset};
use crate::scripting::angelscript::asfuncs::{as_delete_object_id, create_script_part};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;
pub(crate) use tree::{Part, Reservation, descriptors};

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub(crate) enum Factory {
    Editor,
    Script {
        exclude: bool,
    },
    // Armor is assembled from a local template and bound to a rig, not
    // spawned by a script. A material of zero denotes the enemy director.
    Armor {
        actor: i32,
        region: i32,
        material: i32,
    },
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct Source {
    path: String,
    kind: u32,
    factory: Factory,
    // Initial placement, not the current position. Character scripts see this
    // before the gameplay snapshot supplies their current transform.
    placement: Option<[u32; 3]>,
    #[serde(default)]
    part: Part,
    #[serde(default)]
    children: Vec<tree::Child>,
}

impl Source {
    fn validate(&self) -> Result<(), &'static str> {
        // The script object factory accepts authored character and prefab
        // descriptors too. Treat their child IDs like any other asset tree.
        if !(self.path.starts_with("Data/Objects/")
            || self.path.starts_with("Data/Items/")
            || (matches!(self.factory, Factory::Script { .. })
                && (self.path.starts_with("Data/Characters/")
                    || self.path.starts_with("Data/Prefabs/"))))
            || !self.path.ends_with(".xml")
            || self.path.len() > 1024
            || self.path.contains(['\\', ':', '#', '?'])
            || self.path.chars().any(char::is_control)
            || self.path.split('/').any(|c| matches!(c, "" | "." | ".."))
            || self
                .placement
                .is_some_and(|p| p.iter().any(|x| !f32::from_bits(*x).is_finite()))
        {
            return Err("unsupported dynamic object path or placement");
        }
        if let Factory::Armor {
            actor,
            region,
            material,
        } = self.factory
            && (self.kind != ENV_OBJECT
                || !self.children.is_empty()
                || self.placement.is_some()
                || actor < 0
                || !matches!(region, 1 | 2 | 4 | 8 | 16 | 32 | 64 | 128 | 256)
                || !(0..=4).contains(&material))
        {
            return Err("invalid armor descriptor");
        }
        self.validate_tree()
    }
}

#[derive(Default)]
struct Registry {
    sources: BTreeMap<(usize, i32), Source>,
    parents: BTreeMap<(usize, i32), i32>,
}
impl Registry {
    fn insert(&mut self, key: (usize, i32), source: Source) {
        let (graph, root) = key;
        self.remove_root(key);
        for id in source.ids(root).skip(1) {
            self.parents.insert((graph, id), root);
        }
        self.sources.insert(key, source);
    }

    fn remove_root(&mut self, key: (usize, i32)) {
        if let Some(source) = self.sources.remove(&key) {
            for id in source.ids(key.1).skip(1) {
                self.parents.remove(&(key.0, id));
            }
        }
    }

    fn forget(&mut self, graph: usize, id: i32) {
        let key = (graph, id);
        if let Some(root) = self.parents.remove(&key)
            && let Some(source) = self.sources.get_mut(&(graph, root))
        {
            source.forget_child(id);
        }
        self.remove_root(key);
    }
}

static SPAWNS: Mutex<Registry> = Mutex::new(Registry {
    sources: BTreeMap::new(),
    parents: BTreeMap::new(),
});
fn registry() -> std::sync::MutexGuard<'static, Registry> {
    SPAWNS.lock().unwrap_or_else(|e| e.into_inner())
}

// The asset loader tolerates repeated separators in a script's request.
// Canonicalize the successful request only. A supplied checkpoint must
// already be canonical and dot components are never resolved here.
fn recorded_path(name: &str) -> String {
    if name.starts_with("Data/") && name.contains("//") {
        name.split('/')
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join("/")
    } else {
        name.to_owned()
    }
}

pub(crate) unsafe fn note(
    graph: Ptr,
    object: Ptr,
    part: Part,
    path: Ptr,
    factory: Factory,
    initial: Ptr,
) {
    // The VM keeps its live blob shadow handles across restoration. Recording
    // shadow projectors here would retire a live projector when seeking to a
    // tick before its first draw, while the actor still references it.
    let id = unsafe { ffi::object_get_id(object) };
    // A terrain-free map can legitimately assign slot zero to the first
    // generated object. Restore still rejects any occupied authored ID.
    if !(0..effects::FIRST).contains(&id) {
        return;
    }
    unsafe {
        let data = view::characters(path);
        if data.is_empty() || data.len() > 1024 {
            return;
        }
        let Ok(name) =
            std::str::from_utf8(std::slice::from_raw_parts(data.first, data.len() as usize))
        else {
            return;
        };
        let kind = ffi::object_get_type(object);
        let Some(children) = tree::describe(object, kind) else {
            return;
        };
        let source = Source {
            children,
            part,
            path: recorded_path(name),
            kind,
            factory,
            placement: (!initial.is_null()).then(|| initial.cast::<[u32; 3]>().read_unaligned()),
        };
        if source.validate().is_ok() {
            // Armored props were first registered as scenery by SceneGraph.
            // Don't reclassify them as script placements in older movies.
            if !matches!(source.factory, Factory::Armor { .. }) {
                placements::link(graph, object, true);
            }
            registry().insert((graph as usize, id), source);
        }
    }
}
// Only a clone of a known, file-backed template can be recreated. Objects
// authored directly in the map remain part of the fixed roster.
pub(crate) unsafe fn note_duplicate(graph: Ptr, original: Ptr, copy: Ptr) {
    unsafe {
        let old = ffi::object_get_id(original);
        let id = ffi::object_get_id(copy);
        if !(0..effects::FIRST).contains(&id) || old == id {
            return;
        }
        let source = registry().sources.get(&(graph as usize, old)).cloned();
        let Some(source) = source else { return };
        let kind = source.kind;
        if matches!(source.factory, Factory::Armor { .. })
            || kind != ffi::object_get_type(copy)
            || kind != ffi::object_get_type(original)
        {
            return;
        }
        let Some(before) = tree::describe(original, kind) else {
            return;
        };
        let Some(after) = tree::describe(copy, kind) else {
            return;
        };
        if let Some(duplicate) = source.duplicated(&before, &after)
            && tree::intact(copy, id, &duplicate)
        {
            placements::link(graph, copy, true);
            registry().insert((graph as usize, id), duplicate);
        }
    }
}

pub(super) fn forget(graph: Ptr, id: i32) {
    placements::forget(graph, id);
    registry().forget(graph as usize, id);
}
pub(super) fn clear(graph: Ptr) {
    placements::clear(graph);
    let mut registry = registry();
    registry
        .sources
        .retain(|(scene, _), _| *scene != graph as usize);
    registry
        .parents
        .retain(|(scene, _), _| *scene != graph as usize);
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Roster {
    // Place the fallback layout before variable-size inventories and
    // costumes. A new character must not shift every authored prop.
    #[serde(default)]
    layout: placements::Layout,
    sources: BTreeMap<i32, Source>,
    actors: Vec<i32>,
    costumes: BTreeMap<i32, Vec<u8>>,
    mode_teams: BTreeMap<i32, i32>,
    items: Vec<i32>,
    gear: equipment::Gear,
    connections: equipment::Connections,
    triggers: Vec<i32>,
    patrol: patrol::Routes,
    #[serde(default)]
    team_changes: Option<crate::timeline::TeamChanges>,
    // Rebuilding input bindings and camera capacity belongs to seek only.
    // The simulation witness deliberately excludes device state.
    #[serde(default)]
    seats: crate::online::lobby::arrival::Seats,
}

type Reconcile<'a> = (Vec<i32>, Vec<(i32, &'a Source)>);
fn plan<'a>(have: &'a Roster, want: &'a Roster) -> Result<Reconcile<'a>, &'static str> {
    let collect = |roster: &Roster| {
        let mut ids = BTreeSet::new();
        for (&id, source) in &roster.sources {
            source.validate()?;
            if let Factory::Armor { actor, .. } = source.factory
                && !roster.actors.contains(&actor)
            {
                return Err("missing armor wearer");
            }
            for member in source.ids(id) {
                if !(0..=1_048_576).contains(&member) || !ids.insert(member) {
                    return Err("invalid or duplicate dynamic object ID");
                }
            }
        }
        Ok(ids)
    };
    let before = collect(have)?;
    let after = collect(want)?;
    let mut retire = vec![];
    let mut create = vec![];
    let rebound = |source: &Source| {
        if let Factory::Armor { actor, .. } = source.factory {
            have.costumes.get(&actor) != want.costumes.get(&actor)
                || have.sources.get(&actor) != want.sources.get(&actor)
        } else {
            false
        }
    };
    for (&id, old) in &have.sources {
        if want.sources.get(&id) != Some(old) || rebound(old) {
            retire.push(id);
        }
    }
    for (&id, s) in &want.sources {
        if have.sources.get(&id) != Some(s) || rebound(s) {
            create.push((id, s));
        }
    }
    // Validate the entire plan before changing a single object.
    for (kind, old, new) in [
        ("character", &have.actors, &want.actors),
        ("item", &have.items, &want.items),
        ("trigger", &have.triggers, &want.triggers),
        ("patrol point", &have.patrol.ids, &want.patrol.ids),
    ] {
        let fixed = |v: &[i32], r: &BTreeSet<i32>| {
            v.iter()
                .copied()
                .filter(|id| !r.contains(id))
                .collect::<BTreeSet<_>>()
        };
        let live = fixed(old, &before);
        let recorded = fixed(new, &after);
        if let Some(id) = live.symmetric_difference(&recorded).next() {
            eprintln!("Untracked {kind} {id} changed between the loaded scene and checkpoint");
            return Err("authored roster changed");
        }
    }
    retire.reverse();
    Ok((retire, create))
}

impl Roster {
    /// # Safety
    /// The engine thread owns the loaded graph at a simulation barrier.
    pub unsafe fn capture(
        graph: Ptr,
        cache: &mut placements::SceneryCache,
        pages: &mut Vec<std::sync::Arc<[u8]>>,
    ) -> Self {
        let mut roster = unsafe { Self::members(graph) };
        if !unsafe { cache.capture(graph, pages) } {
            roster.layout = unsafe { placements::Layout::capture(graph) };
        }
        roster
    }

    unsafe fn members(graph: Ptr) -> Self {
        unsafe {
            let scene = graph as usize;
            let sources = registry()
                .sources
                .range((scene, i32::MIN)..=(scene, i32::MAX))
                .map(|(&(_, id), s)| (id, s.clone()))
                .collect();
            let ids = |offset| {
                let v = view::elements::<8>(graph.add(offset));
                (0..v.len())
                    .map(|i| ffi::object_get_id(v.get(i).cast::<Ptr>().read()))
                    .collect()
            };
            let actors = view::elements::<8>(graph.add(SCENE_GRAPH_MOVEMENT_OBJECTS));
            let costumes = (0..actors.len())
                .map(|i| {
                    let actor = actors.get(i).cast::<Ptr>().read();
                    (ffi::object_get_id(actor), rig_asset(actor))
                })
                .collect();
            let mut connections = equipment::Connections::default();
            let gear = (0..actors.len())
                .map(|i| {
                    let actor = actors.get(i).cast::<Ptr>().read();
                    let id = ffi::object_get_id(actor);
                    connections.capture(id, actor);
                    (id, equipment::capture(actor))
                })
                .collect();
            Self {
                gear,
                connections,
                sources,
                costumes,
                patrol: patrol::Routes::capture(graph),
                mode_teams: crate::online::lobby::mode_teams(None),
                actors: ids(SCENE_GRAPH_MOVEMENT_OBJECTS),
                items: ids(SCENE_GRAPH_ITEM_OBJECTS),
                triggers: ids(SCENE_GRAPH_HOTSPOTS),
                team_changes: Some(crate::timeline::team_changes()),
                seats: crate::online::lobby::arrival::Seats::snapshot(),
                layout: placements::Layout::default(),
            }
        }
    }
    /// # Safety
    /// Same requirements as capture. Scene initialization is complete, no
    /// script is executing and no iterator or object handle is outstanding.
    pub unsafe fn restore(
        &self,
        graph: Ptr,
        cache: &mut placements::SceneryCache,
        pages: &[std::sync::Arc<[u8]>],
    ) -> Result<(), &'static str> {
        unsafe {
            let mut current = Vec::new();
            let have = Self::capture(graph, cache, &mut current);
            if have == *self && pages == current {
                return Ok(());
            }
            if self.mode_teams.values().any(|&n| n == 0 || n == i32::MIN) {
                return Err("invalid mode assignment");
            }
            if let (Some(choices), Some(current)) = (&self.team_changes, &have.team_changes)
                && !choices.compatible(current, &self.seats, &have.seats)
            {
                return Err("incompatible team choices");
            }
            equipment::validate(&self.gear, &self.actors, &self.items)?;
            self.connections.validate(&self.actors, &self.items)?;
            self.patrol.validate(&self.actors)?;
            let (retire, create) = plan(&have, self)?;
            let at = |id| get_id_to_object_map_value(graph.add(SCENE_GRAPH_OBJECT_FROM_ID_MAP), id);
            let freed = retire
                .iter()
                .flat_map(|&id| have.sources[&id].ids(id))
                .collect::<BTreeSet<_>>();
            for &id in &retire {
                let root = at(id);
                let src = &have.sources[&id];
                if root.is_null()
                    || ffi::object_get_type(root) != src.kind
                    || !tree::intact(root, id, src)
                {
                    return Err("dynamic scene hierarchy was edited");
                }
            }
            let reserved = create
                .iter()
                .flat_map(|&(id, s)| s.ids(id))
                .collect::<BTreeSet<_>>();
            for &id in &reserved {
                if !at(id).is_null() && !freed.contains(&id) {
                    return Err("checkpoint ID is in use");
                }
            }
            if std::env::var_os("LICH_CHECKPOINT_TEST").is_some() {
                eprintln!(
                    "Scene changes: retire {retire:?}, recreate {:?}",
                    create
                        .iter()
                        .map(|(id, s)| (id, &s.path))
                        .collect::<Vec<_>>()
                );
            }
            // Detach gear before deleting a character. Parent destruction
            // can also retire children and re-use their IDs.
            let mut retire = retire;
            retire.sort_by_key(|id| !matches!(have.sources[id].factory, Factory::Armor { .. }));
            for id in retire {
                if !at(id).is_null() {
                    as_delete_object_id(id);
                }
            }
            let mut armor = Vec::new();
            for (id, s) in create {
                if matches!(s.factory, Factory::Armor { .. }) {
                    armor.push((id, s));
                    continue;
                }
                if s.ids(id).any(|n| !at(n).is_null()) {
                    return Err("scene constructor took a reserved ID");
                }
                let name =
                    std::ffi::CString::new(s.path.as_str()).map_err(|_| "invalid scene asset")?;
                let path = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let asset =
                    path.create(|p| ffi::init_basic_string_2(p, name.as_ptr().cast_mut().cast()));
                let mut pos = s.placement.map(|p| p.map(f32::from_bits));
                let place = pos.as_mut().map_or(NULL, |p| p.as_mut_ptr().cast());
                let mut free =
                    (1..=1_048_576).filter(|n| !reserved.contains(n) && at(*n).is_null());
                let staged = s.stage(|| free.next())?;
                let source = staged.as_ref().map_or(s, |(full, _)| full);
                let binding = Some(Reservation { id, source });
                let created = match s.factory {
                    Factory::Armor { .. } => unreachable!(),
                    Factory::Script { exclude } => {
                        create_script_part(asset, exclude, place, binding)
                    }
                    Factory::Editor => crate::editors::map_editor::create_editor_part(
                        graph.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>().read(),
                        asset,
                        binding,
                    ),
                };
                if created != id {
                    return Err("could not recreate scene object");
                }
                if let Some((full, removed)) = staged {
                    if registry().sources.get(&(graph as usize, id)) != Some(&full) {
                        return Err("restored group has different children");
                    }
                    for child in removed {
                        if registry().parents.get(&(graph as usize, child)) != Some(&id) {
                            return Err("restored group lost a child");
                        }
                        as_delete_object_id(child);
                    }
                }
            }
            for (offset, ids) in [
                (SCENE_GRAPH_MOVEMENT_OBJECTS, &self.actors),
                (SCENE_GRAPH_ITEM_OBJECTS, &self.items),
                (SCENE_GRAPH_HOTSPOTS, &self.triggers),
                (SCENE_GRAPH_PATH_POINTS, &self.patrol.ids),
            ] {
                let v = view::elements::<8>(graph.add(offset));
                if v.len() != ids.len() as u64 {
                    return Err("scene population changed");
                }
                let mut objects = BTreeMap::new();
                for i in 0..v.len() {
                    let item = v.get(i).cast::<Ptr>().read();
                    objects.insert(ffi::object_get_id(item), item);
                }
                let order = ids
                    .iter()
                    .map(|id| objects.remove(id).ok_or("stale object ID"))
                    .collect::<Result<Vec<_>, _>>()?;
                for (i, ptr) in order.into_iter().enumerate() {
                    v.get(i as u64).cast::<Ptr>().write(ptr);
                }
            }
            // Only resolve assets on verified movement objects. The normal
            // character switch validates paths and rebuilds item readers,
            // the species script bindings, physics bones and retarget data.
            for &id in &self.actors {
                let actor = at(id);
                let requested = self.costumes.get(&id).ok_or("missing actor appearance")?;
                if actor.is_null() || ffi::object_get_type(actor) != MOVEMENT_OBJECT {
                    return Err("missing character");
                }
                if rig_asset(actor) == *requested {
                    continue;
                }
                let name = std::ffi::CString::new(requested.as_slice())
                    .map_err(|_| "bad character name")?;
                let path = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let asset =
                    path.create(|p| ffi::init_basic_string_2(p, name.as_ptr().cast_mut().cast()));
                movement_object_apply_network_character(actor, asset, false);
                if rig_asset(actor) != *requested {
                    return Err("character asset unavailable");
                }
            }
            for (id, source) in armor {
                let Factory::Armor {
                    actor,
                    region,
                    material,
                } = source.factory
                else {
                    return Err("invalid armor request");
                };
                if !at(id).is_null() {
                    return Err("armor ID already occupied");
                }
                let created = crate::online::campaign_difficulty::restore_armor(
                    graph,
                    at(actor),
                    source.path.as_bytes(),
                    region,
                    material,
                    Reservation { id, source },
                );
                if created != id {
                    return Err("could not restore fitted armor");
                }
            }
            let rebuilt = Self::members(graph);
            if rebuilt.sources != self.sources || rebuilt.actors != self.actors {
                return Err("scene construction changed object set");
            }
            self.patrol.check_targets(&rebuilt.patrol, &self.actors)?;
            drop(rebuilt);
            // Attachment callbacks can update scripts and the animation
            // reader. Run them before restoring the fields of either.
            equipment::restore(&self.gear, &self.actors, at)?;
            self.connections.restore(&self.actors, at)?;
            if pages.is_empty() {
                self.layout.restore(graph)?;
            } else {
                cache.restore(graph, pages)?;
            }
            self.patrol.restore(graph);
            if self.seats != have.seats {
                self.seats.restore()?;
            }
            if let Some(choices) = &self.team_changes
                && have.team_changes != self.team_changes
            {
                choices.restore()?;
            }
            if have.mode_teams != self.mode_teams {
                crate::online::lobby::mode_teams(Some(&self.mode_teams));
            }
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn dynamic(path: &str) -> Source {
        Source {
            path: path.into(),
            kind: MOVEMENT_OBJECT,
            factory: Factory::Script { exclude: true },
            placement: Some([0; 3]),
            part: Part::default(),
            children: Vec::new(),
        }
    }
    #[test]
    fn replacement_at_reused_index_precedes_deployment() {
        let have = Roster {
            sources: BTreeMap::from([
                (12, dynamic("Data/Objects/a.xml")),
                (37, dynamic("Data/Objects/b.xml")),
            ]),
            actors: vec![1, 12, 37],
            ..Default::default()
        };
        let want = Roster {
            sources: BTreeMap::from([
                (12, dynamic("Data/Objects/c.xml")),
                (39, dynamic("Data/Objects/d.xml")),
            ]),
            actors: vec![1, 39, 12],
            ..Default::default()
        };
        let (remove, add) = plan(&have, &want).unwrap();
        assert_eq!(remove, vec![37, 12]);
        assert_eq!(add.iter().map(|x| x.0).collect::<Vec<_>>(), vec![12, 39]);
        let mut edited = have.clone();
        edited.actors.push(100);
        assert!(plan(&edited, &want).is_err());
    }
    #[test]
    fn armor_tracks_the_wearer_across_seeks_and_costume_changes() {
        let plate = Source {
            kind: ENV_OBJECT,
            factory: Factory::Armor {
                actor: 1,
                region: 256,
                material: 0,
            },
            placement: None,
            ..dynamic("Data/Objects/Gear/rabbit_gear/large_wood_plate.xml")
        };
        let mut before = Roster {
            actors: vec![1],
            ..Default::default()
        };
        let mut after = before.clone();
        after.sources.insert(3, plate.clone());
        let (remove, create) = plan(&before, &after).unwrap();
        assert!(remove.is_empty());
        assert_eq!(create, vec![(3, &plate)]);
        assert_eq!(plan(&after, &before).unwrap(), (vec![3], vec![]));
        before = after.clone();
        assert_eq!(plan(&before, &after).unwrap(), (vec![], vec![]));
        after.costumes.insert(1, b"changed".to_vec());
        assert_eq!(plan(&before, &after).unwrap(), (vec![3], vec![(3, &plate)]));
        after.actors.clear();
        assert_eq!(plan(&before, &after).unwrap_err(), "missing armor wearer");
        let mut invalid = plate;
        invalid.factory = Factory::Armor {
            actor: 1,
            region: 3,
            material: 2,
        };
        assert_eq!(invalid.validate(), Err("invalid armor descriptor"));
    }

    #[test]
    fn checkpoint_does_not_manage_projectors() {
        let mut want = Roster::default();
        let mut projector = dynamic(effects::SHADOW_PATH);
        projector.kind = DECAL_OBJECT;
        want.sources.insert(effects::SHADOWS, projector);
        assert!(plan(&Roster::default(), &want).is_err());
    }
    #[test]
    fn a_script_spawned_character_can_be_recreated_across_rollback() {
        let actor = dynamic(&recorded_path("Data//Characters/pack//scout.xml"));
        assert_eq!(actor.path, "Data/Characters/pack/scout.xml");
        let spawned = Roster {
            sources: BTreeMap::from([(42, actor.clone())]),
            actors: vec![42],
            ..Default::default()
        };
        let blank = Roster::default();
        assert_eq!(
            plan(&blank, &spawned).unwrap(),
            (vec![], vec![(42, &actor)])
        );
        assert_eq!(plan(&spawned, &blank).unwrap(), (vec![42], vec![]));
        assert!(dynamic("Data/Prefabs/camp.xml").validate().is_ok());
        assert!(
            dynamic(&recorded_path("Data//Characters/../a.xml"))
                .validate()
                .is_err()
        );
    }

    #[test]
    fn scene_assets_cannot_escape_mount_or_inject_options() {
        for path in [
            "Data/Objects/../B.xml",
            "/tmp/abc.xml",
            "Data/Items/..\\x.xml",
            "Data/Objects/y.as",
            "Data/Objects//z.xml",
            "Data/Characters/#arg.xml",
            "Data/Prefabs/start\nend.xml",
            "Data/Characters/../../escape.xml",
            "Data/Levels/test.xml",
        ] {
            assert!(dynamic(path).validate().is_err(), "{path}");
        }
        assert!(
            dynamic("Data/Objects/Decals/blob_shadow.xml")
                .validate()
                .is_ok()
        );
    }
}
