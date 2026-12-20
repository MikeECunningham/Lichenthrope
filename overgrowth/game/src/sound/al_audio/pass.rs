//! Arguments passed by value to the mixer. ReferenceCounter copies take
//! another count. Only a whole queue transfers its allocation. The caller
//! destroys the temporary after the receiver returns, including early exits.
use super::{BASIC_LINK_M_SOURCE, streamer_link_update};
use crate::{
    Ptr, Storage,
    sound::al_audio_source,
    view::{
        counted,
        handles::{self, Buffer},
        nodes::{Field, Pair, Text},
        owners,
    },
};

type CacheKey = Pair<Text, Text>;
type CacheEntry = Pair<CacheKey, Buffer>;

pub(crate) unsafe fn cache_entry(dst: Ptr, key: Ptr, buffer: Ptr) {
    unsafe {
        CacheKey::take(dst, key);
        counted::copy(dst.add(64), buffer);
    }
}
pub(crate) unsafe extern "C" fn drop_entry(dst: Ptr) {
    unsafe { CacheEntry::release(dst) }
}

pub(crate) unsafe fn subscriber(dst: Ptr, emitter: Ptr, link: Ptr) {
    unsafe {
        dst.cast::<Ptr>().write(emitter.cast::<Ptr>().read());
        dst.add(8).cast::<Ptr>().write(link.cast::<Ptr>().read());
    }
}

pub(crate) unsafe fn source(dst: Ptr, link: Ptr) {
    unsafe { counted::copy(dst, link.add(BASIC_LINK_M_SOURCE)) }
}

unsafe fn with_buffer(p: Ptr, invoke: impl FnOnce(Ptr)) {
    let temp = std::pin::pin!(Storage::<16>::new(Some(handles::buffer::destroy)));
    unsafe { invoke(temp.create(|dst| counted::copy(dst, p))) }
}
pub(crate) unsafe fn set(source: Ptr, buffer: Ptr) {
    unsafe {
        with_buffer(buffer, |arg| {
            al_audio_source::al_audio_source_set_buffer(source, arg)
        })
    }
}
pub(crate) unsafe fn update_link(link: Ptr, buffer: Ptr) {
    unsafe { with_buffer(buffer, |arg| streamer_link_update(link, arg)) }
}
pub(crate) unsafe fn update(stream: Ptr, buffer: Ptr) {
    unsafe {
        with_buffer(buffer, |arg| {
            crate::dispatch::audio::audio_streamer_update(stream, arg)
        })
    }
}
unsafe extern "C" fn free_queue(p: Ptr) {
    unsafe { handles::BUFFERS.free(p) }
}
unsafe fn with_queue(p: Ptr, invoke: impl FnOnce(Ptr)) {
    let temp = std::pin::pin!(Storage::<24>::new(Some(free_queue)));
    unsafe { invoke(temp.create(|dst| owners::take(dst, p))) }
}
pub(crate) unsafe fn queue(source: Ptr, buffers: Ptr) {
    unsafe {
        with_queue(buffers, |arg| {
            al_audio_source::al_audio_source_queue_buffers(source, arg)
        })
    }
}

crate::diagnostics::suite!(
    "AudioBuffers",
    counts_survive_argument_copies_and_queue_transfer
);
fn counts_survive_argument_copies_and_queue_transfer() {
    unsafe {
        let root = std::pin::pin!(Storage::<16>::new(Some(handles::buffer::destroy)));
        let owner = root.create(|p| handles::buffer::new(p));
        let storage = std::pin::pin!(Storage::<24>::new(Some(free_queue)));
        let list = storage.zeroed();
        assert_eq!(counted::count(owner), 1);
        with_buffer(owner, |p| {
            assert_eq!(counted::count(owner), 2);
            handles::BUFFERS.push(list, p);
            assert_eq!(counted::count(owner), 3);
        });
        assert_eq!(counted::count(owner), 2);
        with_queue(list, |p| {
            assert_eq!(crate::view::elements::<16>(list).len(), 0);
            assert_eq!(crate::view::elements::<16>(p).len(), 1);
            assert_eq!(counted::count(owner), 2);
        });
        assert_eq!(counted::count(owner), 1);
    }
}
