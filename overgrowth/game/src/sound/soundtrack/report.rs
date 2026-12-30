//! Read the mixer thread's stable player once. Layer names come from the
//! playlist while gains come from live tracks, which may be a subset.
use super::*;
use crate::sound::threaded_sound_wrapper::bridge::{Music, Name, Track};

// Song, SongRef and Segment use 32-byte, NUL-terminated fields. Do not
// inspect the unused bytes past a short name.
unsafe fn name(field: Ptr) -> Name {
    // SAFETY: each caller selects a 32-byte name field on a live track.
    unsafe { crate::text::with_fixed::<32, _>(field, Name::from_slice) }
}

unsafe fn track(player: Ptr) -> Track {
    // SAFETY: The active player embeds a Song with two inline names. The mixer thread owns
    // it throughout this read.
    unsafe {
        let song = player.add(PLAYED_SONG_INTERFACE_SONG);
        Track {
            name: name(song.add(SONG_NAME)),
            kind: name(song.add(SONG_TYPE)),
        }
    }
}

/// The current song supplies segment information. During a transition,
/// prefer an incoming layered song over the current one for layer controls.
pub(in crate::sound) unsafe fn collect(soundtrack: Ptr, out: &mut Music) {
    // SAFETY: Only the mixer accesses its transition deque and tracks here. Each subtype is
    // read only after checking its kind, and the output owns all names.
    unsafe {
        let player = soundtrack.add(SOUNDTRACK_TRANSITION_PLAYER);
        let current = ffi::reference_counter_get_const(player.add(TRANSITION_PLAYER_CURRENT_SONG));
        out.current = track(current);
        out.segment.clear();
        if out.current.kind.as_slice() == b"segmented" {
            out.segment = name(
                current
                    .add(PLAYED_SEGMENTED_SONG_CURRENT_SEGMENT)
                    .add(PLAYED_SEGMENT_SEGMENT)
                    .add(SEGMENT_NAME),
            );
        }

        let queue = player.add(TRANSITION_PLAYER_SONG_QUEUE);
        let mut layered = (out.current.kind.as_slice() == b"layered").then_some(current);
        if ffi::deque_size_2(queue) > 0 {
            let next = ffi::reference_counter_get_const(ffi::deque_at(queue, 0));
            out.next = track(next);
            if out.next.kind.as_slice() == b"layered" {
                layered = Some(next);
            }
        } else {
            out.next = Track::default();
        }

        out.clear_layers();
        if let Some(layered) = layered {
            let names = layered.add(PLAYED_SONG_INTERFACE_SONG).add(SONG_SONGREFS);
            out.layers.extend(
                view::elements::<32>(names)
                    .iter()
                    .map(|r| name(r.add(SONG_REF_NAME))),
            );
            for layer in view::elements::<16>(layered.add(PLAYED_LAYERED_SONG_SUBSONGS)).iter() {
                let song = ffi::reference_counter_get_const(layer);
                let key = name(song.add(PLAYED_SONG_INTERFACE_SONG).add(SONG_NAME));
                out.set_gain(&key, ffi::played_song_interface_get_gain(song));
            }
        }
    }
}
