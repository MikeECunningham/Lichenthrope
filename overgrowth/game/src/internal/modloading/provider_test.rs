use super::*;

#[test]
fn sorted_exemption_has_multiplicity_one() {
    let row = [
        b"Mod.xml".as_slice(),
        b"a",
        b"mod.xml",
        b"mod.xml",
        b"z",
        b"z",
    ];
    let other = [b"Mod.xml".as_slice(), b"mod.xml", b"mod.xml", b"z"];
    assert_eq!(
        collisions(row.into_iter(), other.into_iter()).collect::<Vec<_>>(),
        [b"Mod.xml".as_slice(), b"mod.xml", b"z"]
    );
    assert_eq!(
        collisions([b"mod.xml".as_slice()].into_iter(), row.into_iter()).count(),
        0
    );
}

// This test is opt-in. Load the Overdone queries in a local test-only library.
// Returned records and SDK containers live until the next catalog_case call.
#[test]
fn reference_catalogs() {
    let Some(root) = std::env::var_os("LICH_CONTRACT_REFERENCE") else {
        return;
    };
    type Fixture = unsafe extern "C" fn(u32) -> Ptr;
    type Compare = unsafe extern "C" fn(
        Ptr,
        Ptr,
        *const i32,
        usize,
        *const i32,
        usize,
        Ptr,
        Ptr,
        bool,
        bool,
        *const *const u8,
        *const usize,
        usize,
    ) -> u32;
    let mut total = 0;
    unsafe {
        let oracle =
            libloading::Library::new(std::path::Path::new(&root).join("reference.so")).unwrap();
        let fixture = oracle.get::<Fixture>(b"catalog_case").unwrap();
        let compare = oracle.get::<Compare>(b"catalog_expect").unwrap();
        for seed in 0..4096 {
            let loader = fixture(seed);
            let mods = catalog(loader);
            for (i, &item) in mods.iter().enumerate() {
                let other = mods[(i + 1) % mods.len()];
                let mut names = Vec::new();
                let mut paths = Vec::new();
                visit::<true>(item, mods, |id| {
                    names.push(id);
                    false
                });
                visit::<false>(item, mods, |id| {
                    paths.push(id);
                    false
                });
                assert_eq!(visit::<true>(item, mods, |_| true), !names.is_empty());
                assert_eq!(visit::<false>(item, mods, |_| true), !paths.is_empty());
                let (files, sizes): (Vec<_>, Vec<_>) = collisions(manifest(item), manifest(other))
                    .map(|p| (p.as_ptr(), p.len()))
                    .unzip();
                let s = item.add(MOD_INSTANCE_SESSION);
                let feature = s.add(SESSION_CONTRACT_FEATURE);
                let id = field(item, MOD_INSTANCE_ID);
                let status = compare(
                    item,
                    other,
                    names.as_ptr(),
                    names.len(),
                    paths.as_ptr(),
                    paths.len(),
                    adapter(loader, item),
                    mod_loading_get_session_feature(loader, feature),
                    active(loader, |m| field(m, MOD_INSTANCE_ID) == id),
                    mod_loading_is_active(loader, mod_instance_get_sid(item)),
                    files.as_ptr(),
                    sizes.as_ptr(),
                    files.len(),
                );
                assert_eq!(status, 0, "catalog {seed} instance {i}");
                total += 1;
            }
        }
    }
    println!("Compared {total} loader queries against 4096 Overdone catalogs");
}
