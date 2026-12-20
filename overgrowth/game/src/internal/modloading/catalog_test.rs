use super::*;
use crate::{ai::pathfind, runtime::c_string::copy_terminated};

#[test]
fn levels_and_paths() {
    let Some(path) = std::env::var_os("LICH_LEVEL_RECORDS") else {
        return;
    };
    type Generate = unsafe extern "C" fn(Ptr, Ptr, u32);
    type Check = unsafe extern "C" fn(Ptr, Ptr, u32) -> u32;
    type End = unsafe extern "C" fn(Ptr, Ptr);
    type Bounded = unsafe extern "C" fn(Ptr, Ptr, usize) -> i32;
    unsafe {
        let lib = libloading::Library::new(path).unwrap();
        let populate = lib.get::<Generate>(b"populate").unwrap();
        let inspect = lib.get::<Check>(b"inspect").unwrap();
        let retire = lib.get::<End>(b"retire").unwrap();
        let bounded = lib.get::<Bounded>(b"bounded").unwrap();
        let mut comparisons = 0;
        for len in [0usize, 1, 17, 33, 65, 129, 257, 8000] {
            for n in [0, 1, len.saturating_sub(1), len, len + 1, len + 4096] {
                let mut source = vec![b'x'; n + 1];
                source[n] = 0;
                for raw in [source.as_mut_ptr(), std::ptr::null_mut()] {
                    let mut ours = vec![0xcd; len + 12];
                    let mut other = ours.clone();
                    let a = copy_terminated(ours.as_mut_ptr(), raw, len as u64);
                    let b = bounded(other.as_mut_ptr(), raw, len);
                    assert_eq!(a, b);
                    assert_eq!(ours, other);
                    comparisons += 1;
                }
            }
        }
        let mut current = [0u64; 103];
        let mut route = [0u64; 7];
        let dest = current.as_mut_ptr().cast::<u8>();
        let path = route.as_mut_ptr().cast::<u8>();
        level(dest);
        assert_eq!(inspect(dest, path, 0), 1);
        for i in 0..4096 {
            let mut original = [0u64; 103];
            let mut original_path = [0u64; 7];
            let src = original.as_mut_ptr().cast::<u8>();
            let src_path = original_path.as_mut_ptr().cast::<u8>();
            populate(src, src_path, i);
            let mut temporary = [0u64; 103];
            let mut temp_path = [0u64; 7];
            let tmp = temporary.as_mut_ptr().cast::<u8>();
            let tmp_path = temp_path.as_mut_ptr().cast::<u8>();
            copy_level(tmp, src);
            pathfind::copy_path(tmp_path, src_path);
            assert_eq!(inspect(tmp, tmp_path, i), 0);
            // Reuse destination allocations across a growing and shrinking tree.
            if i % 2 == 0 {
                assign_level(dest, tmp);
                pathfind::assign_path(path, tmp_path);
            } else {
                take_level(dest, tmp);
                view::release::nav_path(path);
                pathfind::take_path(path, tmp_path);
            }
            assign_level(dest, dest);
            pathfind::assign_path(path, path);
            retire(tmp, tmp_path);
            drop_level(src);
            view::release::nav_path(src_path);
            assert_eq!(inspect(dest, path, i), 0);
            let mut row = [0u64; 3];
            let row = row.as_mut_ptr().cast::<u8>();
            LEVELS.push(row, dest);
            LEVELS.push(row, dest);
            LEVELS.resize(row, 6);
            assert_eq!(inspect(LEVELS.at(row, 0), path, i), 0);
            assert_eq!(inspect(LEVELS.at(row, 1), path, i), 0);
            LEVELS.free(row);
        }
        retire(dest, path);
        type Make = unsafe extern "C" fn(Ptr, u32);
        type Verify = unsafe extern "C" fn(Ptr, u32) -> u32;
        let generate = lib.get::<Make>(b"make_campaign").unwrap();
        let compare = lib.get::<Verify>(b"check_campaign").unwrap();
        let destroy = lib
            .get::<unsafe extern "C" fn(Ptr)>(b"drop_campaign")
            .unwrap();
        let mut data = [[0u64; 146]; 3];
        let [source, survivor, copy] = data.each_mut().map(|x| x.as_mut_ptr().cast::<u8>());
        campaign::empty(survivor);
        for i in 0..1024 {
            generate(source, i);
            campaign::copy(copy, source);
            campaign::assign(survivor, copy);
            campaign::assign(survivor, survivor);
            let mut row = [0u64; 3];
            let row = row.as_mut_ptr().cast::<u8>();
            campaign::CAMPAIGNS.push(row, source);
            campaign::CAMPAIGNS.push(row, survivor);
            campaign::CAMPAIGNS.resize(row, 5);
            campaign::destroy(source);
            destroy(copy);
            assert_eq!(compare(survivor, i), 0);
            for idx in 0..2 {
                assert_eq!(compare(campaign::CAMPAIGNS.at(row, idx), i), 0);
            }
            campaign::CAMPAIGNS.free(row);
        }
        destroy(survivor);
        println!(
            "Compared 1024 campaigns, 4096 nested levels and navigation paths plus {comparisons} mod string boundaries against Overdone"
        );
    }
}
