//! A mixer link owns a copy of its source and play parameters. Static
//! effects retain a single buffer. Music links own the queued buffers
//! and stop their OpenAL source before their last release.
use super::*;
use crate::{
    sound::descriptors,
    view::{allocations, counted, handles},
};

unsafe extern "C" {

    #[link_name = "_ZN13SoundPlayInfoC1Ev"]
    fn default_play_info(p: Ptr);
}
crate::class::root_class!("N7alAudio9basicLinkE";std::ptr::null::<()>(),std::ptr::null::<()>(),
    lichenthrope_storage::abstract_method,lichenthrope_storage::abstract_method,lichenthrope_storage::abstract_method,transient,lichenthrope_storage::abstract_method);
const BYTES: usize = 200;
unsafe extern "C" fn transient(p: Ptr) -> bool {
    unsafe {
        let object = ffi::basic_link_get_audio_emitter(p);
        crate::dispatch::audio::audio_emitter_is_transient(object)
    }
}
unsafe fn init(p: Ptr, src: Ptr, methods: *const ()) {
    unsafe {
        p.write_bytes(0, BYTES);
        p.cast::<*const ()>().write(methods);
        counted::copy(p.add(BASIC_LINK_M_SOURCE), src);
        default_play_info(p.add(BASIC_LINK_SPI));
    }
}
unsafe fn release(p: Ptr) {
    unsafe {
        p.cast::<*const ()>().write(VIRTUALS);
        descriptors::destroy(p.add(BASIC_LINK_SPI));
        handles::source::destroy(p.add(BASIC_LINK_M_SOURCE));
    }
}
unsafe fn with_source(source: Ptr, invoke: impl FnOnce(Ptr) -> Ptr) -> Ptr {
    let local = std::pin::pin!(Storage::<16>::new(Some(handles::source::destroy)));
    unsafe { invoke(local.create(|dst| counted::copy(dst, source))) }
}
pub(crate) mod stream {
    use super::*;
    crate::class::derived_class!("N7alAudio12streamerLinkE","N7alAudio9basicLinkE";
        complete,delete,streamer_link_update_2,streamer_link_update_position,streamer_link_stop,transient,get);
    pub(crate) unsafe fn create(src: Ptr, emitter: Ptr) -> Ptr {
        unsafe {
            with_source(src, |source| {
                let p = allocations::new_scalar::<BYTES>();
                init(p, source, VIRTUALS);
                initialize_streamer_link_streamer_link(p, source, emitter);
                p
            })
        }
    }
    unsafe extern "C" fn get(p: Ptr) -> Ptr {
        unsafe { p.add(STREAMER_LINK_M_STREAMER).cast::<Ptr>().read() }
    }
    unsafe extern "C" fn complete(p: Ptr) {
        unsafe {
            destroy_streamer_link_streamer_link(p);
            handles::BUFFERS.free(p.add(STREAMER_LINK_M_BUFFERS));
            release(p);
        }
    }
    unsafe extern "C" fn delete(p: Ptr) {
        unsafe {
            complete(p);
            allocations::delete_scalar::<BYTES>(p)
        }
    }
}

pub(crate) mod effect {
    use super::*;
    crate::class::derived_class!("N7alAudio10staticLinkE","N7alAudio9basicLinkE";
        complete,delete,static_link_update,static_link_update_position,static_link_stop,transient,get);
    pub(crate) unsafe fn create(src: Ptr, emitter: Ptr, buf: Ptr, info: Ptr) -> Ptr {
        unsafe {
            with_source(src, |source| {
                let local = std::pin::pin!(Storage::<16>::new(Some(handles::buffer::destroy)));
                let buffer = local.create(|dst| counted::copy(dst, buf));
                let p = allocations::new_scalar::<BYTES>();
                init(p, source, VIRTUALS);
                counted::copy(p.add(STATIC_LINK_M_BUFFER), buffer);
                initialize_static_link_static_link(p, source, emitter, buffer, info);
                p
            })
        }
    }
    unsafe extern "C" fn get(p: Ptr) -> Ptr {
        unsafe { p.add(STATIC_LINK_M_EMITTER).cast::<Ptr>().read() }
    }
    unsafe extern "C" fn complete(p: Ptr) {
        unsafe {
            handles::buffer::destroy(p.add(STATIC_LINK_M_BUFFER));
            release(p);
        }
    }
    unsafe extern "C" fn delete(p: Ptr) {
        unsafe {
            complete(p);
            allocations::delete_scalar::<BYTES>(p)
        }
    }
}
