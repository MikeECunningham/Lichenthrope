// Only native comparison tests ask the reference game for sound groups.
pub mod asset {
    pub mod asset {
        pub mod soundgroup {
            use crate::Ptr;
            unsafe extern "C" {
                #[link_name = "_ZNK10SoundGroup7GetPathB5cxx11Ev"]
                pub(crate) fn sound_group_get_path(out: Ptr, asset: Ptr) -> Ptr;
                #[link_name = "_ZNK10SoundGroup14GetMaxDistanceEv"]
                pub(crate) fn sound_group_get_max_distance(asset: Ptr) -> f32;
                #[link_name = "_ZNK10SoundGroup14GetNumVariantsEv"]
                pub(crate) fn sound_group_get_num_variants(asset: Ptr) -> i32;
                #[link_name = "_ZNK10SoundGroup8GetDelayEv"]
                pub(crate) fn sound_group_get_delay(asset: Ptr) -> f32;
                #[link_name = "_ZNK10SoundGroup9GetVolumeEv"]
                pub(crate) fn sound_group_get_volume(asset: Ptr) -> f32;
            }
        }
    }
}
mod host_time {
    pub(crate) fn ticks() -> u32 {
        unsafe extern "C" {
            #[link_name = "_Z15SDL_TS_GetTicksv"]
            fn now() -> u32;
        }
        unsafe { now() }
    }
}
