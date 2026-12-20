use lichenthrope::{
    Timeline, import,
    model::*,
    modes::Mode,
    variant::{Preset, Variant, placement},
};
use std::{fs, path::PathBuf};
const PARENT: &str = "Data/Levels/base.xml";
struct Files(PathBuf);
impl Files {
    fn create(tag: &str) -> Self {
        let root = std::env::temp_dir().join(format!(
            "lichenthrope-variants-{}-{tag}",
            std::process::id()
        ));
        fs::create_dir(&root).unwrap();
        for sub in ["Levels", "Models", "Objects"] {
            fs::create_dir_all(root.join("Data").join(sub)).unwrap();
        }
        let f = Self(root);
        for (kind, w, d) in [("ground", 21, 21), ("terrace", 4, 2)] {
            f.put(
                &format!("Data/Objects/{kind}.xml"),
                &format!("<Object><Model>Data/Models/{kind}.obj</Model></Object>"),
            );
            f.put(
                &format!("Data/Models/{kind}.obj"),
                &format!("v -{w} 0 -{d}\nv -{w} 0 {d}\nv {w} 0 {d}\nv {w} 0 -{d}\nf 1 2 3 4\n"),
            );
        }
        f.put(
            PARENT,
            r#"<Name>Parent</Name>
       <EnvObject t0="0" t1="0" type_file="Data/Objects/ground.xml"/>
       <ActorObject is_player="1" t0="-10" t2="-4"/>
       <ActorObject t0="10" t2="4"/>
       <ItemObject t0="15" t2="12" type_file="Data/Items/sword.xml"/>"#,
        );
        f
    }
    fn put(&self, path: &str, data: &str) {
        fs::write(self.0.join(path), data).unwrap();
    }
    fn path(&self) -> PathBuf {
        self.0.join("Data/Variants/test.variant.json")
    }
    fn compile(&self, v: &Variant) -> Arena {
        v.write(&self.path()).unwrap();
        import::load(&self.path()).unwrap()
    }
}
impl Drop for Files {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn adding_rotating_and_removing_a_piece_changes_only_the_delta() {
    let f = Files::create("rotate");
    let mut v = Variant::new(PARENT, "Roof");
    let original = import::load(&f.0.join(PARENT)).unwrap();
    let id = v.next_id();
    let asset = "Data/Objects/terrace.xml";
    let p = V::new(0, 3 * M, 0);
    v.objects.insert(id, placement(asset, p, 0, M));
    let built = f.compile(&v);
    assert_eq!(built.source, "Levels/base.xml");
    assert_eq!(built.name, "Roof");
    assert_eq!(built.placements, [v.objects[&id].clone()]);
    let probe = V::new(3 * M + M / 2, 3 * M, M / 2);
    assert_eq!(built.floor(probe), Some(3 * M));
    assert_eq!(built.pickups, original.pickups);
    v.objects.insert(id, placement(asset, p, 1, M));
    let rotated = f.compile(&v);
    assert_eq!(rotated.floor(probe), Some(0));
    assert_eq!(
        rotated.floor(V::new(M / 2, 3 * M, 3 * M + M / 2)),
        Some(3 * M)
    );
    assert_eq!(rotated.placements.len(), 1);
    assert_eq!(Variant::read(&f.path()).unwrap(), v);
    let portable = fs::read_to_string(f.path()).unwrap();
    assert!(!portable.contains(f.0.to_str().unwrap()));
    assert!(!portable.contains("blocks"));
    v.objects.remove(&id);
    assert_eq!(f.compile(&v).blocks, original.blocks);
    assert_eq!(import::load(&f.0.join(PARENT)).unwrap(), original);
}

#[test]
fn authored_positions_are_ordered_by_id_and_projected_on_placed_geometry() {
    let f = Files::create("markers");
    let mut v = Variant::new(PARENT, "Markers");
    v.objects.insert(
        11,
        placement("Objects/terrace.xml", V::new(0, 3 * M, 0), 0, M),
    );
    v.spawns.insert(9, V::new(-8 * M, 0, 0));
    v.spawns.insert(7, V::new(8 * M, 0, 0));
    // A marker above the upper deck snaps down. A marker below the same
    // deck stays underneath it. Both have clearance here.
    v.goals.insert(4, V::new(M / 2, 4 * M, M / 2));
    v.goals.insert(8, V::new(M / 2, M / 2, M / 2));
    v.pickups.insert(5, (V::new(0, 3 * M, 0), Gear::Staff));
    v.pickups.insert(6, (V::ZERO, Gear::Dagger));
    v.preset = Preset::Clear;
    assert_eq!(v.next_id(), 12);
    let map = f.compile(&v);
    assert_eq!(map.spawns, [V::new(8 * M, 0, 0), V::new(-8 * M, 0, 0)]);
    assert_eq!(
        map.goals,
        [V::new(M / 2, 3 * M, M / 2), V::new(M / 2, 0, M / 2)]
    );
    assert_eq!(
        map.pickups,
        [(V::new(0, 3 * M, 0), Gear::Staff), (V::ZERO, Gear::Dagger)]
    );
    v.spawns.remove(&9);
    let one = f.compile(&v);
    assert_eq!(one.spawns[0], V::new(8 * M, 0, 0));
    assert!(one.spawns.len() >= 2);
    v.goals.insert(4, V::new(500 * M, 0, 0));
    v.write(&f.path()).unwrap();
    assert!(import::load(&f.path()).unwrap_err().contains("Goal 4"));
}

#[test]
fn seeded_presets_are_sparse_fixed_and_rebuild_from_parent() {
    let f = Files::create("preset");
    let mut v = Variant::new(PARENT, "Ledges");
    assert_eq!(f.compile(&v).pickups.len(), 1);
    v.preset = Preset::Clear;
    assert!(f.compile(&v).pickups.is_empty());
    v.preset = Preset::Sparse;
    v.seed = 42;
    let a = f.compile(&v);
    assert_eq!(a.pickups.len(), 5);
    assert_eq!(a, import::load(&f.path()).unwrap());
    assert_eq!(
        a.pickups
            .iter()
            .filter(|(_, item)| matches!(item, Gear::Sword | Gear::Spear))
            .count(),
        1
    );
    for (i, &(p, _)) in a.pickups.iter().enumerate() {
        assert_eq!(a.floor(p), Some(p.y));
        assert!(
            a.pickups[..i]
                .iter()
                .all(|&(q, _)| (q - p).flat().len() >= 5 * M)
        );
    }
    v.seed += 1;
    assert_ne!(a.pickups, f.compile(&v).pickups);
}

#[test]
fn bad_input_cannot_overwrite_the_parent_or_a_valid_delta() {
    let f = Files::create("validation");
    let mut v = Variant::new(PARENT, "OK");
    f.compile(&v);
    let path = f.path();
    let before = fs::read(&path).unwrap();
    assert!(v.write(&f.0.join(PARENT)).is_err());
    for parent in [
        "../outside.xml",
        "Data/../outside.xml",
        "/tmp/absolute.xml",
        "C:\\other.xml",
        "edit.variant.json",
    ] {
        v.parent = parent.into();
        assert!(v.write(&path).is_err());
    }
    v.parent = PARENT.into();
    v.objects
        .insert(1, placement("Objects/terrace.xml", V::ZERO, 0, 0));
    assert!(v.write(&path).is_err());
    v.objects
        .insert(1, placement("Data/../../outside.xml", V::ZERO, 0, M));
    assert!(v.write(&path).is_err());
    assert_eq!(before, fs::read(&path).unwrap());
    for malformed in [
        r#"{"name":"a","parent":"Levels/base.xml","version":8}"#,
        r#"{"name":"a","parent":"Levels/base.xml","goals":{"1":{"x":0,"y":0,"z":0},"1":{"x":1,"y":0,"z":0}}}"#,
        r#"{"name":"a","parent":"Levels/base.xml","spawns":{"1":{"x":0.2,"y":0,"z":0}}}"#,
        r#"{"name":"a","parent":"Levels/base.xml","seed":2,"bogus":3}"#,
    ] {
        fs::write(&path, malformed).unwrap();
        assert!(import::load(&path).is_err());
    }
}

#[test]
fn replay_never_rereads_the_variant_parent_or_collision_assets() {
    let f = Files::create("replay");
    let mut v = Variant::new(PARENT, "Checkpoint test");
    v.objects.insert(
        1,
        placement("Objects/terrace.xml", V::new(0, 2 * M, 0), 1, M),
    );
    v.preset = Preset::Sparse;
    let map = f.compile(&v);
    let mut t = Timeline::new(State::new(Mode::Sandbox, 77, map));
    for _ in 0..267 {
        t.step(Commands::new());
    }
    let final_hash = t.state().hash();
    let save = f.0.join("game.ltln");
    let file = save.to_str().unwrap();
    t.save(file).unwrap();
    fs::remove_dir_all(f.0.join("Data")).unwrap();
    let mut restored = Timeline::load(file).unwrap();
    restored.seek(12).unwrap();
    restored.seek(267).unwrap();
    assert_eq!(restored.state().hash(), final_hash);
    assert_eq!(restored.state().arena.placements[0], v.objects[&1]);
}

#[test]
#[ignore = "requires an installed Overgrowth, set OVERGROWTH_DATA"]
fn installed_editor_palette_rasterizes_in_parent_scene() {
    let mut v = Variant::new(lichenthrope::scenery::DEFAULT_MAP, "Workshop");
    let start = v.build().unwrap().spawn(1);
    for (i, asset) in [
        "Objects/therium/barrel.xml",
        "Objects/Buildings/basics/soft_platform.xml",
        "Objects/Buildings/Ruins/mysterious/ruin_pillar.xml",
        "Objects/Environment/Rocks/strata_rocks/strata_rock_pillar.xml",
        "Objects/bridge.xml",
    ]
    .iter()
    .enumerate()
    {
        let pos = start + V::new(i as i32 * 2 * M, M, 3 * M);
        v.objects
            .insert(v.next_id(), placement(asset, pos, i as u8, M));
    }
    v.preset = Preset::Sparse;
    let map = v.build().unwrap();
    assert_eq!(map.placements.len(), 5);
    assert!(!map.pickups.is_empty());
    assert_eq!(map, v.build().unwrap());
}

#[test]
#[ignore = "requires the installed Stucco Courtyard level"]
fn documented_example_rebuilds_from_installed_assets() {
    let text = include_str!("../docs/variants.md")
        .split_once("```json")
        .unwrap()
        .1
        .split_once("```")
        .unwrap()
        .0;
    let variant: Variant = serde_json::from_str(text).unwrap();
    let map = variant.build().unwrap();
    assert_eq!(map.name, "High Court");
    assert_eq!(map.goals.len(), 1);
    assert_eq!(map.spawns.len(), 2);
    assert_eq!(map.pickups.len(), 6);
}
