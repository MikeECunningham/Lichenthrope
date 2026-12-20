use super::*;
use crate::Storage;

#[test]
fn reference_samples() {
    let Some(library) = std::env::var_os("LICH_SAMPLE_REFERENCE") else {
        return;
    };
    type Create = unsafe extern "C" fn(Ptr, u32);
    type Check = unsafe extern "C" fn(Ptr, u32) -> u32;
    type Delete = unsafe extern "C" fn(Ptr);
    unsafe {
        let oracle = libloading::Library::new(library).unwrap();
        let create = oracle.get::<Create>(b"sample_init").unwrap();
        let check = oracle.get::<Check>(b"sample_read").unwrap();
        let release = *oracle.get::<Delete>(b"sample_drop").unwrap();
        let dst = std::pin::pin!(Storage::<376>::new(Some(release)));
        let dst = dst.create(|p| view::initial::anim_output(p));
        assert_eq!(check(dst, 0), 0);
        for seed in 1..=4096 {
            let source = std::pin::pin!(Storage::<376>::new(Some(release)));
            let source = source.create(|p| create(p, seed));
            let cloned = std::pin::pin!(Storage::<376>::new(Some(destroy)));
            let cloned = cloned.create(|p| copy(p, source));
            let moved = std::pin::pin!(Storage::<376>::new(Some(release)));
            let moved = moved.create(|p| take(p, cloned));
            assert_eq!(check(moved, seed), 0, "move #{seed}");
            replace(dst, moved);
            assert_eq!(check(dst, seed), 0, "replace #{seed}");
        }
    }
    println!("Compared 4096 animation samples across copy, move and replacement");
}
