//! Ownership of playback descriptions. A queued sound must own its paths
//! even if the calling script and the audio thread run on different ticks.
use super::{sound::sound_play, threaded_sound_wrapper::threaded_sound_play};
use crate::{Ptr, Storage, text, view::strings::Record};

// Offsets include the inline FilterInfo impulse response path.
const VOICE: Record = Record::new(136, &[48, 88]);
const GROUP: Record = Record::new(208, &[40, 80, 112, 152]);
const FILTER: Record = Record::new(40, &[0]);

pub(crate) unsafe extern "C" fn init_filter(dst: Ptr) {
    unsafe {
        text::empty(dst);
        // Start dry. Select the simple filter until a specific one is supplied.
        dst.add(32).write_bytes(0, 8);
    }
}

pub(crate) unsafe extern "C" fn assign_filter(dst: Ptr, src: Ptr) -> Ptr {
    unsafe { FILTER.assign(dst, src) }
}

pub(crate) unsafe extern "C" fn drop_filter(dst: Ptr) {
    unsafe { FILTER.destroy(dst) }
}

pub(crate) unsafe extern "C" fn copy(dst: Ptr, src: Ptr) {
    unsafe { VOICE.copy(dst, src) }
}

pub(crate) unsafe extern "C" fn assign(dst: Ptr, src: Ptr) -> Ptr {
    unsafe { VOICE.assign(dst, src) }
}

pub(crate) unsafe extern "C" fn destroy(p: Ptr) {
    unsafe { VOICE.destroy(p) }
}

pub(crate) unsafe extern "C" fn create(src: Ptr) -> Ptr {
    unsafe { VOICE.allocate_copy(src) }
}

pub(crate) unsafe extern "C" fn delete(p: Ptr) {
    unsafe { VOICE.delete(p) }
}

pub(crate) unsafe extern "C" fn destroy_group(p: Ptr) {
    unsafe { GROUP.destroy(p) }
}

pub(crate) unsafe extern "C" fn create_group(src: Ptr) -> Ptr {
    unsafe { GROUP.allocate_copy(src) }
}

pub(crate) unsafe extern "C" fn delete_group(p: Ptr) {
    unsafe { GROUP.delete(p) }
}

unsafe extern "C" {
    #[link_name = "_ZN18SoundGroupPlayInfo26GetARandomOrderedSoundPathB5cxx11EP19pcg_state_setseq_64"]
    fn choose(out: Ptr, group: Ptr, rng: Ptr) -> Ptr;
}

pub(crate) unsafe extern "C" fn next_clip(out: Ptr, group: Ptr, rng: Ptr) {
    unsafe {
        choose(out, group, rng);
    }
}

unsafe fn pass(sound: Ptr, handle: Ptr, src: Ptr, f: unsafe extern "C" fn(Ptr, Ptr, Ptr)) {
    // Both play methods consume a moved by-value argument. The caller owns
    // the untouched scalars and empty strings after this call.
    let param = std::pin::pin!(Storage::<136>::new(Some(destroy)));
    unsafe {
        let moved = param.create(|p| VOICE.take(p, src));
        f(sound, handle, moved);
    }
}

pub(crate) unsafe extern "C" fn play(sound: Ptr, handle: Ptr, src: Ptr) {
    unsafe { pass(sound, handle, src, sound_play) }
}
pub(crate) unsafe extern "C" fn queue(sound: Ptr, handle: Ptr, src: Ptr) {
    unsafe { pass(sound, handle, src, threaded_sound_play) }
}
