use lichenthrope::{
    import::load,
    model::{Gear, M, V},
};
use std::{fs, path::PathBuf};

struct Fixtures(PathBuf);
impl Fixtures {
    fn new(tag: &str) -> Self {
        let root =
            std::env::temp_dir().join(format!("lichenthrope-fixture-{}-{tag}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let data = root.join("Data");
        for d in ["Levels", "Objects", "Models", "Textures"] {
            fs::create_dir_all(data.join(d)).unwrap();
        }
        Self(data)
    }
    fn file(&self, path: &str, data: &str) -> PathBuf {
        let path = self.0.join(path);
        fs::write(&path, data).unwrap();
        path
    }
    fn terrain(&self) {
        let output = fs::File::create(self.0.join("Textures/h.png")).unwrap();
        let mut encoder = png::Encoder::new(output, 1024, 1024);
        encoder.set_color(png::ColorType::Grayscale);
        encoder.set_depth(png::BitDepth::Sixteen);
        let mut writer = encoder.write_header().unwrap();
        let mut pixels = Vec::with_capacity(1024 * 1024 * 2);
        for y in 0..1024 {
            for _ in 0..1024 {
                let height: u16 = if y >= 512 { 141 } else { 140 };
                pixels.extend_from_slice(&(160 * height).to_be_bytes());
            }
        }
        writer.write_image_data(&pixels).unwrap();
    }
}
impl Drop for Fixtures {
    fn drop(&mut self) {
        fs::remove_dir_all(self.0.parent().unwrap()).unwrap();
    }
}

#[test]
fn terrain_uses_native_z_and_height_scale() {
    use lichenthrope::import::heightmap_texel;
    assert_eq!(heightmap_texel(-512, -512, 1024, 1024), (0, 0));
    assert_eq!(heightmap_texel(511, 511, 1024, 1024), (1023, 1023));
    assert_eq!(heightmap_texel(0, 0, 2048, 2048), (1024, 1025));
    assert_eq!(heightmap_texel(190, 61, 512, 512), (351, 286));
    let data = Fixtures::new("height");
    data.terrain();
    let level = data.file(
        "Levels/fixture.xml",
        r#"
        <Name>Sun &amp; Rain</Name>
        <Terrain><Heightmap>Data/Textures/h.png</Heightmap></Terrain>
        <ActorObjects>
            <ActorObject is_player="1" t0="0" t1="1" t2="-1e1"/>
            <PlaceholderObject t0="1" t1="2" t2="10">
                 <parameters><parameter name="Name" val="arena_spawn"/></parameters>
            </PlaceholderObject>
            <Hotspot type_file="Data/Objects/pvp/zone.xml" t0="2" t1="1" t2="6"/>
            <ItemObject type_file="Data/Items/staffbasic.xml" t0="2.25" t1="1" t2="-6"/>
        </ActorObjects>"#,
    );
    let map = load(&level).unwrap();
    assert_eq!(map, load(&level).unwrap());
    assert_eq!(map.name, "Sun & Rain");
    let section = lichenthrope::import::load_focus(&level, V::new(200 * M, 0, -200 * M)).unwrap();
    assert_eq!(section.blocks.len(), 1);
    assert_eq!(section.blocks[0].min, V::new(152 * M, -4 * M, -248 * M));
    assert_eq!(section.blocks[0].max, V::new(248 * M, 0, -152 * M));
    assert!(section.pickups.is_empty());
    assert_eq!(map.blocks.len(), 3);
    assert_eq!(map.spawn(1).y, 0);
    assert_eq!(map.spawn(2).y, M);
    assert_eq!(map.goals.len(), 1);
    assert_eq!(map.goals[0].y, M);
    assert_eq!(map.pickups, [(V::new(9 * M / 4, 0, -6 * M), Gear::Staff)]);
    assert!(
        map.spawns
            .iter()
            .chain(&map.goals)
            .all(|&p| map.floor(p) == Some(p.y) && map.headroom(p))
    );
}

#[test]
fn rotated_collision_mesh_and_center_are_order_independent() {
    let data = Fixtures::new("obj");
    data.file(
        "Objects/box.xml",
        "<Object><Model>Data/Models/box.obj</Model></Object>",
    );
    data.file(
        "Objects/ghost.xml",
        r#"<Object><flags no_collision="true"/><Model>Data/Models/box.obj</Model></Object>"#,
    );
    data.file("Models/box.obj", "v 1 1 1\nv 19 3 7\n");
    data.file(
        "Models/box_col.obj",
        "v 2 3 2\nv 18 3 2\nv 18 3 6\nv 2 3 6\nf -4 -3 -2 -1\n",
    );
    let a = r#"<EnvObject type_file="Data/Objects/box.xml" s0="2" t0="1" t1="4" q1=".707107" q3=".707107"/>"#;
    let b = r#"<EnvObject type_file="Data/Objects/ghost.xml" t0="0" t1="7"/>"#;
    let c = r#"<EnvObject type_file="Data/Objects/box.xml" t0="1" t1="2" s0="2" r0="0" r2="-1" r8="1" r10="0"/>"#;
    let level = data.file("Levels/a.xml", &format!("<Name>Quay</Name>{a}{b}{c}"));
    let map = load(&level).unwrap();
    assert_eq!(map.source, "Levels/a.xml");
    let reverse = data.file("Levels/a.xml", &format!("<Name>Quay</Name>{c}{b}{a}"));
    assert_eq!(map, load(&reverse).unwrap());
    assert_eq!(map.blocks.len(), 1);
    let block = &map.blocks[0];
    assert_eq!((block.min.x, block.min.z), (-M, -16 * M));
    assert_eq!(block.max, V::new(3 * M, 5 * M, 16 * M));
}

#[test]
fn rejects_invalid_maps() {
    let data = Fixtures::new("invalid");
    for xml in [
        "<ActorObjects>",
        "<Heightmap>Data/../../missing.png</Heightmap>",
        r#"<ActorObject is_player="1" t0="NaN"/>"#,
        r#"<EnvObject t0="123e+99999"/>"#,
    ] {
        assert!(load(&data.file("Levels/a.xml", xml)).is_err());
    }
}

#[test]
#[ignore = "requires OVERGROWTH_DATA set to an installed game's Data directory"]
fn installed_levels() {
    let dir = lichenthrope::scenery::data()
        .expect("Install Overgrowth or set OVERGROWTH_DATA")
        .join("Levels");
    for file in [
        "starters/scrubby_hills_fall",
        "arenas/Magma_Arena",
        "Project60/4_red_hills",
        "og_story/01_Slaver_Camp_Landing",
    ] {
        let path = dir.join(format!("{file}.xml"));
        let map = load(&path).unwrap();
        assert_eq!(map, load(&path).unwrap());
        assert!((1..=2304).contains(&map.blocks.len()));
        assert!(map.spawns.len() >= 2);
        assert!(
            map.spawns
                .iter()
                .chain(&map.goals)
                .all(|&p| map.floor(p) == Some(p.y) && map.headroom(p))
        );
    }
}

#[test]
fn separate_decks_preserve_lower_spawns_and_solid_pillars() {
    let data = Fixtures::new("bands");
    for obj in ["panel", "pillar"] {
        data.file(
            &format!("Objects/{obj}.xml"),
            &format!("<Object><Model>Data/Models/{obj}.obj</Model></Object>"),
        );
    }
    data.file(
        "Models/panel.obj",
        "v -16 0 -16\nv 16 0 -16\nv 16 0 16\nv -16 0 16\nf 1 2 3 4\n",
    );
    data.file("Models/pillar.obj", "v -2 -5 -2\nv 2 -5 -2\nv 2 -5 2\nv -2 -5 2\nv -2 5 -2\nv 2 5 -2\nv 2 5 2\nv -2 5 2\nf 1 2 3 4\nf 5 6 7 8\n");
    let base = r#"<EnvObject t0="0" type_file="Data/Objects/panel.xml"/>"#;
    let deck = r#"<EnvObject t0="0" type_file="Data/Objects/panel.xml" t1="7" s0=".3" s2=".65"/>"#;
    let column = r#"<EnvObject type_file="Data/Objects/pillar.xml" t0="9" t1="5"/>"#;
    let points = r#"
        <ActorObject t0="0" is_player="1" t1="1"/>
        <Hotspot t0="0" type_file="Data/Objects/pvp/zone.xml" t1="7" t2="3"/>
        <ItemObject t0="0" type_file="Data/Items/staffbasic.xml" t1="1"/>
        <ItemObject t0="0" type_file="Data/Items/staffbasic.xml" t1="8"/>"#;
    let parse = |xml: &str| load(&data.file("Levels/layers.xml", xml)).unwrap();
    let map = parse(&format!("{base}{column}{deck}{points}"));
    assert_eq!(map, parse(&format!("{deck}{column}{base}{points}")));
    assert_eq!(map.floor(V::new(0, M, 0)), Some(0));
    assert_eq!(map.floor(V::new(0, 7 * M, 0)), Some(7 * M));
    assert_eq!(map.spawn(1).y, 0);
    assert!(map.spawns.iter().all(|&p| map.headroom(p)));
    assert_eq!(map.goals[0].y, 7 * M);
    assert_eq!(
        map.pickups,
        [
            (V::new(0, 0, 0), Gear::Staff),
            (V::new(0, 7 * M, 0), Gear::Staff)
        ]
    );
    assert!(map.sight(V::new(-7 * M, M, 0), V::new(6 * M, M, 0)));
    assert!(!map.sight(V::new(0, M, 0), V::new(0, 8 * M, 0)));
    assert!(!map.sight(V::new(6 * M, M, 0), V::new(12 * M, M, 0)));

    // Open-bottom rocks still reach the foot of their vertical faces.
    data.file("Models/pillar.obj", "v -2 -5 -2\nv 2 -5 -2\nv 2 -5 2\nv -2 -5 2\nv -2 5 -2\nv 2 5 -2\nv 2 5 2\nv -2 5 2\nf 1 2 6 5\nf 5 6 7 8\n");
    assert_eq!(map, parse(&format!("{base}{column}{deck}{points}")));
    // At 2 metres the underside of this deck is lower than a standing actor.
    let low = deck.replace(r#"t1="7""#, r#"t1="2""#);
    let blocked = parse(&format!("{base}{low}"));
    assert!(!blocked.headroom(V::ZERO));
    assert_eq!(blocked.floor(V::new(0, M, 0)), None);
}
