// SPDX-License-Identifier: Apache-2.0
//! Stress-test sequence from the engine. Keep the cursor bounded without a
//! sentinel or borrowing an array of mutable C strings.
#![forbid(unsafe_code)]
use std::{cell::Cell, ffi::CStr};

thread_local! {
    static NEXT: Cell<usize> = const { Cell::new(0) };
    static DELAY: Cell<u16> = const { Cell::new(0) };
}

pub(super) fn settling() -> bool {
    let frames = DELAY.get();
    if frames == 0 {
        return false;
    }
    DELAY.set(frames - 1);
    true
}

pub(super) fn wait_for_load() {
    DELAY.set(60 * 4);
}

pub(super) fn next() -> &'static CStr {
    let index = NEXT.get();
    NEXT.set((index + 1) % LEVELS.len());
    LEVELS[index]
}

#[test]
fn wraps_after_last_path_and_skips_exactly_four_seconds_at_sixty_hz() {
    wait_for_load();
    for _ in 0..240 {
        assert!(settling());
    }
    assert!(!settling());
    for &path in LEVELS {
        assert_eq!(next(), path);
    }
    assert_eq!(next(), LEVELS[0]);
}

const LEVELS: &[&CStr] = &[
    c"Data/Levels/og_story/19b_Magma_Arena.xml",
    c"Data/Levels/og_story/lukas-test05.xml",
    c"Data/Levels/og_story/lukas-test13.xml",
    c"Data/Levels/og_story/23a_barracks.xml",
    c"Data/Levels/og_story/23b_Rock_Arena_ffa.xml",
    c"Data/Levels/og_story/27_Sky_Ark.xml",
    c"Data/Levels/og_story/test10.xml",
    c"Data/Levels/og_story/lukas-test23.xml",
    c"Data/Levels/og_story/test13.xml",
    c"Data/Levels/og_story/22c_Waterfall_Arena_1v3.xml",
    c"Data/Levels/og_story/lukas-test36.xml",
    c"Data/Levels/og_story/test26.xml",
    c"Data/Levels/og_story/test25.xml",
    c"Data/Levels/og_story/lukas-test09.xml",
    c"Data/Levels/og_story/22b_Waterfall_Arena_1v4.xml",
    c"Data/Levels/og_story/lukas-test12.xml",
    c"Data/Levels/og_story/19_MagmaBarracks_Jill.xml",
    c"Data/Levels/og_story/lukas-test33.xml",
    c"Data/Levels/og_story/25_Garden_Duel.xml",
    c"Data/Levels/og_story/test06.xml",
    c"Data/Levels/og_story/11_Rebel_Base.xml",
    c"Data/Levels/og_story/test18.xml",
    c"Data/Levels/og_story/19c_Magma_Arena_1v1.xml",
    c"Data/Levels/og_story/01_Slaver_Camp_Landing.xml",
    c"Data/Levels/og_story/lukas-test27.xml",
    c"Data/Levels/og_story/23c_Rock_Arena_Wolves.xml",
    c"Data/Levels/og_story/cave_artPass.xml",
    c"Data/Levels/og_story/lukas-test01.xml",
    c"Data/Levels/og_story/14_The_Rats_Cache.xml",
    c"Data/Levels/og_story/test02.xml",
    c"Data/Levels/og_story/lukas-test32.xml",
    c"Data/Levels/og_story/lukas-test10.xml",
    c"Data/Levels/og_story/lukas-test03.xml",
    c"Data/Levels/og_story/test24.xml",
    c"Data/Levels/og_story/19_Magma_Barracks.xml",
    c"Data/Levels/og_story/test03.xml",
    c"Data/Levels/og_story/18_RudeAwakening_Jill.xml",
    c"Data/Levels/og_story/lukas-test02.xml",
    c"Data/Levels/og_story/18_RudeAwakening.xml",
    c"Data/Levels/og_story/lukas-test24.xml",
    c"Data/Levels/og_story/07_Beach_Boat_Assault.xml",
    c"Data/Levels/og_story/23_Rock_Arena.xml",
    c"Data/Levels/og_story/lukas-test08.xml",
    c"Data/Levels/og_story/27_Sky_Ark_David.xml",
    c"Data/Levels/og_story/test05.xml",
    c"Data/Levels/og_story/test15.xml",
    c"Data/Levels/og_story/22_Waterfall_Arena.xml",
    c"Data/Levels/og_story/test11.xml",
    c"Data/Levels/og_story/16_Tree_Rescue.xml",
    c"Data/Levels/og_story/test23.xml",
    c"Data/Levels/og_story/lukas-test17.xml",
    c"Data/Levels/og_story/12_Canyon_Ambush.xml",
    c"Data/Levels/og_story/test37.xml",
    c"Data/Levels/og_story/test04.xml",
    c"Data/Levels/og_story/lukas-test31.xml",
    c"Data/Levels/og_story/lukas-test26.xml",
    c"Data/Levels/og_story/20_Volcano_Mine.xml",
    c"Data/Levels/og_story/lukas-test16.xml",
    c"Data/Levels/og_story/13_Rat_Slavers.xml",
    c"Data/Levels/og_story/lukas-test15.xml",
    c"Data/Levels/og_story/lukas-test20.xml",
    c"Data/Levels/og_story/test14.xml",
    c"Data/Levels/og_story/test17.xml",
    c"Data/Levels/og_story/test32.xml",
    c"Data/Levels/og_story/lukas-test25.xml",
    c"Data/Levels/og_story/test09.xml",
    c"Data/Levels/og_story/test13_terrain.xml",
    c"Data/Levels/og_story/test19.xml",
    c"Data/Levels/og_story/21_Waterfall_Barracks.xml",
    c"Data/Levels/og_story/02_Slaver_Camp.xml",
    c"Data/Levels/og_story/lukas-test11.xml",
    c"Data/Levels/og_story/test12.xml",
    c"Data/Levels/og_story/test30.xml",
    c"Data/Levels/og_story/test16.xml",
    c"Data/Levels/og_story/lukas-test35.xml",
    c"Data/Levels/og_story/lukas-test04.xml",
    c"Data/Levels/og_story/test20.xml",
    c"Data/Levels/og_story/test01Stucco.xml",
    c"Data/Levels/og_story/test27.xml",
    c"Data/Levels/og_story/19e_Magma_Arena_Wolf.xml",
    c"Data/Levels/og_story/22b_Waterfall_Barracks_return.xml",
    c"Data/Levels/og_story/lukas-test21.xml",
    c"Data/Levels/og_story/lukas-test18.xml",
    c"Data/Levels/og_story/26_Sky_Ark_Cutscene.xml",
    c"Data/Levels/og_story/17_Rat_HQ.xml",
    c"Data/Levels/og_story/lukas-test29.xml",
    c"Data/Levels/og_story/lukas-test19.xml",
    c"Data/Levels/og_story/test35.xml",
    c"Data/Levels/og_story/24_Forced_Fight.xml",
    c"Data/Levels/og_story/13c_Rat_Slavers.xml",
    c"Data/Levels/og_story/test21.xml",
    c"Data/Levels/og_story/lukas-test14.xml",
    c"Data/Levels/og_story/test08.xml",
    c"Data/Levels/og_story/test29.xml",
    c"Data/Levels/og_story/09_Dog_Fort_Rescue.xml",
    c"Data/Levels/og_story/22_Waterfall_Arena_1v1.xml",
    c"Data/Levels/og_story/05_Watchtower_Build_Site_Rebuild.xml",
    c"Data/Levels/og_story/19d_Magma_Arena_ffa.xml",
    c"Data/Levels/og_story/lukas-test30.xml",
    c"Data/Levels/og_story/test22.xml",
    c"Data/Levels/og_story/23_Rock_Arena_2v2.xml",
    c"Data/Levels/og_story/test28.xml",
    c"Data/Levels/og_story/08_Ice_Cliff_Landing.xml",
    c"Data/Levels/og_story/13b_Rat_Slavers.xml",
    c"Data/Levels/og_story/08_Ice_Cliff_Landing_Crete.xml",
    c"Data/Levels/og_story/lukas-test28.xml",
    c"Data/Levels/og_story/test33.xml",
    c"Data/Levels/og_story/lukas-test07.xml",
    c"Data/Levels/og_story/test07.xml",
    c"Data/Levels/og_story/lukas-test34.xml",
    c"Data/Levels/og_story/test31.xml",
    c"Data/Levels/og_story/10_Storm_Troopers.xml",
    c"Data/Levels/og_story/test36.xml",
    c"Data/Levels/og_story/19b_Magma_Arena_2v2.xml",
    c"Data/Levels/og_story/test01.xml",
    c"Data/Levels/og_story/06_Occupied_Farm.xml",
    c"Data/Levels/og_story/lukas-test06.xml",
    c"Data/Levels/og_story/test34.xml",
    c"Data/Levels/og_story/04_Main_Slaver_Camp.xml",
    c"Data/Levels/og_story/05_Watchtower_Build_Site.xml",
    c"Data/Levels/og_story/15_Bayou.xml",
];
