//! Optional end-to-end geometry check. Read the installed maps in place.
// SPDX-License-Identifier: Apache-2.0
#![forbid(unsafe_code)]
use super::{
    delaunay::{decode, encode},
    mesh::{Field, Probe},
};
use quick_xml::{Reader, events::Event};
use std::{fs, path::Path};

fn visit(directory: &Path, check: &mut impl FnMut(&Path)) {
    for entry in fs::read_dir(directory).unwrap() {
        let entry = entry.unwrap();
        let kind = entry.file_type().unwrap();
        let path = entry.path();
        if kind.is_dir() {
            visit(&path, check);
        } else if kind.is_file() && path.extension().is_some_and(|ext| ext == "xml") {
            check(&path);
        }
    }
}

fn read(map: &Path) -> Vec<Probe> {
    let bytes = fs::read(map).unwrap();
    let mut reader = Reader::from_reader(bytes.as_slice());
    // Some legacy levels (e.g. Kohlbrinia) have a stray Groups closing tag.
    // Match the lenient level reader when scanning for probe start tags.
    reader.config_mut().allow_unmatched_ends = true;
    reader.config_mut().check_end_names = false;
    let mut probes = Vec::new();
    loop {
        match reader
            .read_event()
            .unwrap_or_else(|e| panic!("{}: {e}", map.display()))
        {
            Event::Eof => break,
            Event::Empty(tag) | Event::Start(tag) if tag.name().as_ref() == b"LightProbeObject" => {
                let pos = ["t0", "t1", "t2"].map(|k| {
                    let value = tag.try_get_attribute(k).unwrap().unwrap();
                    std::str::from_utf8(&value.value).unwrap().parse().unwrap()
                });
                probes.push(Probe {
                    pos,
                    negative: false,
                    color: [[1.; 3]; 6],
                });
            }
            _ => (),
        }
    }
    probes
}

#[test]
fn installed_map_probes_roundtrip_through_the_shader_lattice() {
    let Some(path) = std::env::var_os("LICH_TEST_GAME") else {
        return;
    };
    let (mut maps, mut samples, mut cells) = (0, 0, 0);
    visit(&Path::new(&path).join("Data/Levels"), &mut |map| {
        let probes = read(map);
        if probes.len() < 4 {
            return;
        }
        let field =
            Field::build(probes).unwrap_or_else(|| panic!("No tetrahedra in {}", map.display()));
        maps += 1;
        cells += field.len();
        assert_eq!(field.packed().len(), 32 * field.len());
        for p in &field.probes {
            let pos = decode(encode(p.pos).unwrap());
            let mut light = [[0.; 3]; 6];
            assert!(
                field.sample(pos, &mut light, -1) >= 0,
                "{} {pos:?}",
                map.display()
            );
            assert!(
                light.iter().flatten().all(|v| (*v - 1.).abs() < 1e-4),
                "{} {pos:?}",
                map.display()
            );
            samples += 1;
        }
    });
    assert!(maps > 0, "No authored light probes in installed levels");
    eprintln!("{samples} probes, {cells} tetrahedra across {maps} maps");
}
