//! Playback owns a deep copy of each song description. Decoders and queued
//! songs are counted separately, so a queued transition can outlive the
//! library entry and a promoted segment can outlive the queue.
use super::*;
use crate::{
    class::{derived_class, root_class},
    sound::{
        al_audio::{audio_emitter_unsubscribe, emitter},
        loader::void_loader,
    },
    view::{
        allocations, counted,
        handles::soundtrack,
        nodes::{Field, Ordered, Text, Word},
        records::sound::{SEGMENTS, SONGS},
    },
    xml::parsers::musicxmlparser::{self as music, library},
};

unsafe extern "C" {

    #[link_name = "_ZN15TransitionMixerC1ENS_14TransitionTypeEf"]
    fn mixer(p: Ptr, curve: i32, seconds: f32);
    #[link_name = "_ZN18LimiterAudioFilterC1Ev"]
    fn limiter(p: Ptr);
}

macro_rules! destructor {
    ($class:literal,$size:literal, $p:ident $body:block) => {
        #[unsafe(export_name=concat!("_ZN",$class,"D1Ev"))]
        pub(crate) unsafe extern "C" fn complete($p:Ptr) $body
        #[unsafe(export_name=concat!("_ZN",$class,"D2Ev"))]
        unsafe extern "C" fn base_release(p:Ptr){ unsafe { complete(p) } }
        #[unsafe(export_name=concat!("_ZN",$class,"D0Ev"))]
        unsafe extern "C" fn delete(p:Ptr){ unsafe { complete(p); allocations::delete_scalar::<$size>(p); } }
    }
}

unsafe fn silent_loader(p: Ptr) {
    unsafe {
        let loader = allocations::new_scalar::<8>();
        void_loader::init(loader);
        counted::adopt(p, loader);
    }
}

mod played {
    use super::*;
    root_class!("15PlayedInterface"; std::ptr::null::<()>(), std::ptr::null::<()>(),
        lichenthrope_storage::abstract_method,lichenthrope_storage::abstract_method,lichenthrope_storage::abstract_method,lichenthrope_storage::abstract_method,
        lichenthrope_storage::abstract_method,lichenthrope_storage::abstract_method);
    pub(crate) unsafe fn create(p: Ptr, owner: Ptr) {
        unsafe {
            p.cast::<*const ()>().write(VIRTUALS);
            initialize_played_interface_played_interface(p, owner);
        }
    }
    pub(super) unsafe fn release(p: Ptr) {
        unsafe { p.cast::<*const ()>().write(VIRTUALS) }
    }
}

mod song {
    use super::*;
    derived_class!("19PlayedSongInterface","15PlayedInterface";std::ptr::null::<()>(), std::ptr::null::<()>(),
        lichenthrope_storage::abstract_method,lichenthrope_storage::abstract_method,lichenthrope_storage::abstract_method,lichenthrope_storage::abstract_method,
        lichenthrope_storage::abstract_method,lichenthrope_storage::abstract_method,lichenthrope_storage::abstract_method,lichenthrope_storage::abstract_method,
        lichenthrope_storage::abstract_method,lichenthrope_storage::abstract_method);
    pub(crate) unsafe fn create(p: Ptr, owner: Ptr) {
        unsafe {
            played::create(p, owner);
            p.cast::<*const ()>().write(VIRTUALS);
            music::initialize_song_song(p.add(PLAYED_SONG_INTERFACE_SONG));
        }
    }
    pub(crate) unsafe fn load(p: Ptr, owner: Ptr, data: Ptr) {
        unsafe {
            played::create(p, owner);
            p.cast::<*const ()>().write(VIRTUALS);
            library::copy_song(p.add(PLAYED_SONG_INTERFACE_SONG), data);
        }
    }
    pub(super) unsafe fn release(p: Ptr) {
        unsafe {
            p.cast::<*const ()>().write(VIRTUALS);
            view::release::song(p.add(PLAYED_SONG_INTERFACE_SONG));
            played::release(p);
        }
    }
}

mod segment {
    use super::*;
    derived_class!("N10Soundtrack13PlayedSegmentE","15PlayedInterface";complete,delete,played_segment_update,played_segment_get_pcm_pos,played_segment_set_pcm_pos,played_segment_get_pcm_count,played_segment_sample_rate,played_segment_channels);
    unsafe fn prepare(p: Ptr, owner: Ptr) {
        unsafe {
            played::create(p, owner);
            p.cast::<*const ()>().write(VIRTUALS);
            silent_loader(p.add(PLAYED_SEGMENT_DATA));
        }
    }
    pub(crate) unsafe fn create(p: Ptr, owner: Ptr) {
        unsafe {
            prepare(p, owner);
            music::initialize_segment_segment(p.add(PLAYED_SEGMENT_SEGMENT));
            initialize_played_segment_played_segment(p, owner);
        }
    }
    pub(crate) unsafe fn load(p: Ptr, owner: Ptr, data: Ptr, overlap: bool) {
        unsafe {
            prepare(p, owner);
            p.add(PLAYED_SEGMENT_SEGMENT)
                .copy_from_nonoverlapping(data, 288);
            initialize_played_segment_played_segment_2(p, owner, data, overlap);
        }
    }
    destructor!("10Soundtrack13PlayedSegment",328,p {
        unsafe {
            soundtrack::destroy(p.add(PLAYED_SEGMENT_DATA));
            played::release(p);
        }
    });
}

mod segmented {
    use super::*;
    derived_class!("N10Soundtrack19PlayedSegmentedSongE","19PlayedSongInterface";complete,delete,played_segmented_song_update,played_segmented_song_get_pcm_pos,played_segmented_song_set_pcm_pos,played_segmented_song_get_pcm_count,played_segmented_song_sample_rate,played_segmented_song_channels,played_segmented_song_rewind,played_segmented_song_is_at_end,played_segmented_song_set_gain,played_segmented_song_get_gain);
    pub(crate) unsafe fn load(p: Ptr, owner: Ptr, data: Ptr) {
        unsafe {
            song::load(p, owner, data);
            p.cast::<*const ()>().write(VIRTUALS);
            let mut start = [0u64; 36];
            let first = music::song_get_start_segment(start.as_mut_ptr().cast(), data);
            segment::load(
                p.add(PLAYED_SEGMENTED_SONG_CURRENT_SEGMENT),
                owner,
                first,
                false,
            );
            SEGMENTS.deque_init(p.add(PLAYED_SEGMENTED_SONG_SEGMENT_QUEUE));
            mixer(p.add(PLAYED_SEGMENTED_SONG_MIXER), 0, 1.0);
        }
    }
    destructor!("10Soundtrack19PlayedSegmentedSong",840,p {
        unsafe {
            SEGMENTS.deque_release(p.add(PLAYED_SEGMENTED_SONG_SEGMENT_QUEUE));
            segment::complete(p.add(PLAYED_SEGMENTED_SONG_CURRENT_SEGMENT));
            song::release(p);
        }
    });
}

mod single {
    use super::*;
    derived_class!("N10Soundtrack16PlayedSingleSongE","19PlayedSongInterface";complete,delete,played_single_song_update,played_single_song_get_pcm_pos,played_single_song_set_pcm_pos,played_single_song_get_pcm_count,played_single_song_sample_rate,played_single_song_channels,played_single_song_rewind,played_single_song_is_at_end,played_single_song_set_gain,played_single_song_get_gain);
    pub(crate) unsafe fn create(p: Ptr, owner: Ptr) {
        unsafe {
            song::create(p, owner);
            p.cast::<*const ()>().write(VIRTUALS);
            silent_loader(p.add(PLAYED_SINGLE_SONG_DATA));
            initialize_played_single_song_played_single_song(p, owner);
        }
    }
    pub(crate) unsafe fn load(p: Ptr, owner: Ptr, data: Ptr) {
        unsafe {
            song::load(p, owner, data);
            p.cast::<*const ()>().write(VIRTUALS);
            silent_loader(p.add(PLAYED_SINGLE_SONG_DATA));
            initialize_played_single_song_played_single_song_2(p, owner, data);
        }
    }
    destructor!("10Soundtrack16PlayedSingleSong",456,p {
        unsafe {
            soundtrack::destroy(p.add(PLAYED_SINGLE_SONG_DATA));
            song::release(p);
        }
    });
}

mod layered {
    use super::*;
    derived_class!("N10Soundtrack17PlayedLayeredSongE","19PlayedSongInterface";complete,delete,played_layered_song_update,played_layered_song_get_pcm_pos,played_layered_song_set_pcm_pos,played_layered_song_get_pcm_count,played_layered_song_sample_rate,played_layered_song_channels,played_layered_song_rewind,played_layered_song_is_at_end,played_layered_song_set_gain,played_layered_song_get_gain);
    pub(crate) unsafe fn create(p: Ptr, owner: Ptr) {
        unsafe {
            song::create(p, owner);
            p.cast::<*const ()>().write(VIRTUALS);
            view::owners::vector(p.add(PLAYED_LAYERED_SONG_SUBSONGS));
            initialize_played_layered_song_played_layered_song(p, owner);
        }
    }
    pub(crate) unsafe fn load(p: Ptr, owner: Ptr, data: Ptr) {
        unsafe {
            song::load(p, owner, data);
            p.cast::<*const ()>().write(VIRTUALS);
            view::owners::vector(p.add(PLAYED_LAYERED_SONG_SUBSONGS));
            initialize_played_layered_song_played_layered_song_2(p, owner, data);
        }
    }
    destructor!("10Soundtrack17PlayedLayeredSong",472,p {
        unsafe {
            SONGS.free(p.add(PLAYED_LAYERED_SONG_SUBSONGS));
            song::release(p);
        }
    });
}

mod transition {
    use super::*;
    derived_class!("N10Soundtrack16TransitionPlayerE","15PlayedInterface";complete,delete,transition_player_update,transition_player_get_pcm_pos,transition_player_set_pcm_pos,transition_player_get_pcm_count,transition_player_sample_rate,transition_player_channels);
    pub(crate) unsafe fn create(p: Ptr, owner: Ptr) {
        unsafe {
            played::create(p, owner);
            p.cast::<*const ()>().write(VIRTUALS);
            Ordered::<Text, Word>::init(p.add(TRANSITION_PLAYER_STORED_PCM_POS));
            mixer(p.add(TRANSITION_PLAYER_MIXER), 1, 2.0);
            let silent = allocations::new_scalar::<456>();
            single::create(silent, owner);
            counted::adopt(p.add(TRANSITION_PLAYER_CURRENT_SONG), silent);
            SONGS.deque_init(p.add(TRANSITION_PLAYER_SONG_QUEUE));
            initialize_transition_player_transition_player(p, owner);
        }
    }
    destructor!("10Soundtrack16TransitionPlayer",184,p {
        unsafe {
            SONGS.deque_release(p.add(TRANSITION_PLAYER_SONG_QUEUE));
            soundtrack::destroy(p.add(TRANSITION_PLAYER_CURRENT_SONG));
            Ordered::<Text,Word>::release(p.add(TRANSITION_PLAYER_STORED_PCM_POS));
            played::release(p);
        }
    });
}

derived_class!("10Soundtrack","13audioStreamer";
    complete,delete,soundtrack_keep_playing,soundtrack_get_position,soundtrack_get_direction,
    soundtrack_get_velocity,soundtrack_get_position_2,soundtrack_get_occlusion_position,
    emitter::zero,emitter::one,emitter::one,audio_emitter_unsubscribe,soundtrack_get_priority,
    emitter::ignore_scalar,soundtrack_set_volume,emitter::ignore_scalar,
    emitter::ignore_position,emitter::ignore_position,emitter::ignore_position,emitter::set_flags,
    soundtrack_is_transient,soundtrack_update,soundtrack_required_buffers,soundtrack_stop);
pub(crate) unsafe fn create(p: Ptr, volume: f32) {
    unsafe {
        emitter::streamed::create(p);
        p.cast::<*const ()>().write(VIRTUALS);
        view::owners::tree(p.add(SOUNDTRACK_MUSIC));
        limiter(p.add(SOUNDTRACK_LIMITER));
        transition::create(p.add(SOUNDTRACK_TRANSITION_PLAYER), p);
        initialize_soundtrack_soundtrack(p, volume);
    }
}
destructor!("10Soundtrack",65928,p {
    unsafe {
        p.cast::<*const ()>().write(VIRTUALS);
        transition::complete(p.add(SOUNDTRACK_TRANSITION_PLAYER));
        library::LIBRARY.free(p.add(SOUNDTRACK_MUSIC));
        emitter::streamed::release(p);
    }
});

#[path = "verify.rs"]
pub(crate) mod verify;

pub(crate) use {
    layered::load as load_layered, segment::load as load_segment,
    segmented::load as load_segmented, single::load as load_single,
    transition::create as new_transition,
};
