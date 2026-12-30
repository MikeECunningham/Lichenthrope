//! These run inside the linked client. The silent loader exercises the
//! same dispatch and ownership as a decoded track without a sound device.
use super::*;

crate::diagnostics::suite!(
    "Soundtrack",
    queued_segments_keep_the_promoted_loader,
    shared_layer_survives_queue_release
);

fn queued_segments_keep_the_promoted_loader() {
    let mut soundtrack = [0u64; 65928 / 8];
    let owner = soundtrack.as_mut_ptr().cast();
    let mut source = [0u64; 400 / 8];
    let song = source.as_mut_ptr().cast::<u8>();
    let mut state = [0u64; 840 / 8];
    let player = state.as_mut_ptr().cast();
    let mut block = [0u64; 32800 / 8];
    let samples = block.as_mut_ptr().cast::<u8>();
    let mut section = [0u64; 288 / 8];
    let data = section.as_mut_ptr().cast::<u8>();
    unsafe {
        create(owner, 0.75);
        music::initialize_song_song(song);
        song.add(32).write(b'A');
        data.write(b'A');
        library::SEGMENTS.push(song.add(SONG_SEGMENTS), data);
        segmented::load(player, owner, song);
        view::release::song(song);
        let active = player.add(PLAYED_SEGMENTED_SONG_CURRENT_SEGMENT);
        let queue = player.add(PLAYED_SEGMENTED_SONG_SEGMENT_QUEUE);
        let name = active.add(PLAYED_SEGMENT_SEGMENT);
        let decoder = active.add(PLAYED_SEGMENT_DATA).cast::<Decoder>();
        assert_eq!(name.read(), b'A');
        assert!(!played_segmented_song_queue_segment(player, data));
        for next in b'B'..=b'Z' {
            data.write(next);
            assert!(played_segmented_song_queue_segment(player, data));
            assert!(!played_segmented_song_queue_segment(player, data));
        }
        assert_eq!(ffi::deque_size(queue), 2);
        // Keep the first request and replace only the pending follow-up.
        for &next in b"BZ" {
            let incoming = ffi::deque_front(queue)
                .add(PLAYED_SEGMENT_DATA)
                .cast::<Decoder>();
            assert!(matches!(&*incoming, Decoder::Silent));
            let held = (*incoming).clone();
            ffi::init_high_res_buffer_segment(&mut *samples.cast());
            ffi::played_segment_update(player, samples);
            assert_eq!(name.read(), next);
            assert!(matches!(&*decoder, Decoder::Silent));
            assert_eq!((*decoder).frames(), held.frames());
            assert_eq!(
                samples
                    .add(HIGH_RES_BUFFER_SEGMENT_DATA_SIZE)
                    .cast::<u64>()
                    .read(),
                32768
            );
        }
        assert!(ffi::deque_empty(queue));
        data.write(b'!');
        assert!(played_segmented_song_transition_into_segment(player, data));
        for _ in 0..32 {
            ffi::init_high_res_buffer_segment(&mut *samples.cast());
            ffi::played_segment_update(player, samples);
            if ffi::deque_empty(queue) {
                break;
            }
        }
        assert_eq!(name.read(), b'!');
        assert!(matches!(&*decoder, Decoder::Silent));
        segmented::complete(player);
        complete(owner);
    }
}

fn shared_layer_survives_queue_release() {
    let mut storage = [0u64; 65928 / 8];
    let owner = storage.as_mut_ptr().cast::<u8>();
    unsafe {
        for _ in 0..8 {
            create(owner, 1.0);
            let transition = owner.add(SOUNDTRACK_TRANSITION_PLAYER);
            let current = transition.add(TRANSITION_PLAYER_CURRENT_SONG);
            let queue = transition.add(TRANSITION_PLAYER_SONG_QUEUE);
            let mut held = [0u64; 2];
            let retained = held.as_mut_ptr().cast();
            let group = allocations::new_scalar::<472>();
            layered::create(group, owner);
            counted::adopt(retained, group);
            for _ in 0..65 {
                SONGS.push(group.add(PLAYED_LAYERED_SONG_SUBSONGS), current);
                ffi::deque_push_back_2(queue, retained);
            }
            // The queued song supplies the layers without displacing the
            // current title. Repeated layers appear once to scripts.
            let mut report = crate::sound::threaded_sound_wrapper::bridge::Music::default();
            let playing = crate::view::borrow::second(current);
            let details = group.add(PLAYED_SONG_INTERFACE_SONG);
            details
                .add(SONG_TYPE)
                .copy_from_nonoverlapping(b"layered\0".as_ptr(), 8);
            details
                .add(SONG_NAME)
                .copy_from_nonoverlapping(b"rain\0".as_ptr(), 5);
            let mut layer = [0u8; 32];
            layer[..4].copy_from_slice(b"wind");
            view::vector::Ops::plain(32).push(details.add(SONG_SONGREFS), layer.as_mut_ptr());
            playing
                .add(PLAYED_SONG_INTERFACE_SONG + SONG_NAME)
                .copy_from_nonoverlapping(b"wind\0".as_ptr(), 5);
            playing
                .add(PLAYED_SINGLE_SONG_CURRENT_GAIN)
                .cast::<f32>()
                .write(0.625);
            crate::sound::soundtrack::report::collect(owner, &mut report);
            assert_eq!(report.current.name.as_slice(), b"wind");
            assert_eq!(report.next.name.as_slice(), b"rain");
            assert_eq!(report.next.kind.as_slice(), b"layered");
            assert_eq!(report.layers.len(), 1);
            assert_eq!(report.layers[0].as_slice(), b"wind");
            assert_eq!(report.gain(b"wind"), 0.625);
            assert_eq!(counted::count(retained), 66);
            assert_eq!(counted::count(current), 66);
            complete(owner);
            assert_eq!(counted::count(retained), 1);
            let first = group.add(PLAYED_LAYERED_SONG_SUBSONGS).cast::<Ptr>().read();
            assert_eq!(counted::count(first), 65);
            soundtrack::destroy(retained);
        }
    }
}

#[test]
fn mixer_observations_survive_queue_release() {
    shared_layer_survives_queue_release();
}
