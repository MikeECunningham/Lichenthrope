//! Run against the linked game. Calling a typed constructor alone would
//! miss a mismatched factory, dispatch slot, or omitted in-place member.
use super::*;
use crate::{
    asset::{asset::particletype, assetbase},
    text,
};

struct Live(Ptr);
impl Drop for Live {
    fn drop(&mut self) {
        unsafe { ffi::delete_asset(self.0) }
    }
}
impl Live {
    fn new(factory: &Factory) -> Self {
        Self(unsafe { (factory.construct)(NULL, 0xf067) })
    }
    fn check_field(&self, offset: usize) {
        unsafe {
            let p = self.0.add(offset);
            let location = p.cast::<Ptr>().read();
            assert_eq!(location, p.add(16), "inline string at byte {offset}");
            assert!(text::bytes(p).is_empty());
            let content = b"long enough to require a separate allocation";
            text::assign_n(p, content.as_ptr().cast_mut(), content.len() as u64);
            assert_eq!(text::bytes(p), content);
        }
    }
}

fn catalogue() {
    let mut seen = [false; 29];
    let mut check = |factory: &Factory, expected: &CStr, fields: &[usize]| {
        let kind = factory.kind as usize;
        assert!(!std::mem::replace(&mut seen[kind], true));
        assert_eq!(factory.warns, !matches!(kind, 27 | 28));
        let asset = Live::new(factory);
        unsafe {
            assert_eq!(asset.0.add(8).cast::<u32>().read(), 0xf067);
            assert_eq!(CStr::from_ptr(assetbase::name(asset.0).cast()), expected);
            let loader = Loader(ffi::asset_new_loader(asset.0));
            assert!(!loader.0.is_null());
            assert_eq!(
                CStr::from_ptr(ffi::asset_loader_base_get_type_name(loader.0).cast()),
                factory.name
            );
        }
        asset.check_field(16);
        for &offset in fields {
            asset.check_field(offset)
        }
    };
    // All 28 concrete types. The offsets are the string members of the
    // source classes, including nested strings inside item attachments.
    check(&actor_file::KIND, c"9ActorFile", &[56, 88]);
    check(&ambient_sound::KIND, c"12AmbientSound", &[56]);
    check(&animation::KIND, c"9Animation", &[]);
    check(&animation_effect::KIND, c"15AnimationEffect", &[56]);
    check(&attachment::KIND, c"10Attachment", &[56, 88]);
    check(
        &attack::KIND,
        c"6Attack",
        &[56, 88, 120, 152, 184, 216, 264, 296, 376],
    );
    check(&average_color::KIND, c"12AverageColor", &[]);
    check(
        &character::KIND,
        c"9Character",
        &[152, 184, 216, 392, 424, 504, 536, 568, 600, 632, 664],
    );
    check(&decal_file::KIND, c"9DecalFile", &[56, 88, 120]);
    check(&fzx_asset::KIND, c"8FZXAsset", &[]);
    check(&file_hash_asset::KIND, c"13FileHashAsset", &[]);
    check(&hotspot_file::KIND, c"11HotspotFile", &[56, 88]);
    check(&image_sampler::KIND, c"12ImageSampler", &[]);
    check(
        &item::KIND,
        c"4Item",
        &[
            72, 104, 136, 176, 208, 240, 280, 312, 344, 384, 416, 448, 504, 848, 880, 912,
        ],
    );
    check(
        &level_info_asset::KIND,
        c"14LevelInfoAsset",
        &[64, 96, 128, 160, 192, 224, 256, 288, 320],
    );
    check(&level_set::KIND, c"8LevelSet", &[]);
    check(&lip_sync_file::KIND, c"11LipSyncFile", &[]);
    check(&material::KIND, c"8Material", &[]);
    check(
        &object_file::KIND,
        c"10ObjectFile",
        &[
            56, 88, 120, 152, 184, 216, 248, 280, 312, 344, 376, 408, 440, 472, 504, 536,
        ],
    );
    check(&particle_type::KIND, c"12ParticleType", &[720, 760]);
    check(&reaction::KIND, c"8Reaction", &[]);
    check(&skeleton_asset::KIND, c"13SkeletonAsset", &[400]);
    check(&sound_group::KIND, c"10SoundGroup", &[]);
    check(&sound_group_info::KIND, c"14SoundGroupInfo", &[]);
    check(
        &synced_animation_group::KIND,
        c"20SyncedAnimationGroup",
        &[80],
    );
    check(&texture_asset::KIND, c"12TextureAsset", &[]);
    check(&texture_dummy::KIND, c"12TextureDummy", &[]);
    check(&voice_file::KIND, c"9VoiceFile", &[104]);
    assert!(seen[1..].iter().all(|&found| found));
}

fn particle_contact_strings() {
    let asset = Live::new(&particle_type::KIND);
    for _ in 0..2 {
        for field in [720, 760] {
            unsafe {
                let p = asset.0.add(field);
                assert!(!p.cast::<Ptr>().read().is_null());
                assert!(text::bytes(p).is_empty());
                text::assign_c(p, c_text(c"Data/Particles/contact.xml"));
            }
        }
        unsafe {
            particletype::particle_type_clear(asset.0);
            assert!(text::bytes(asset.0.add(720)).is_empty());
            assert!(text::bytes(asset.0.add(760)).is_empty());
        }
    }
}

use crate::graphics::graphics::lifetime::graphics_targets_begin_detached;
use crate::graphics::textures::lifetime::cold_texture_service_has_no_live_ids_or_deletions;
crate::diagnostics::suite!(
    "Assets",
    catalogue,
    particle_contact_strings,
    cold_texture_service_has_no_live_ids_or_deletions,
    graphics_targets_begin_detached
);
