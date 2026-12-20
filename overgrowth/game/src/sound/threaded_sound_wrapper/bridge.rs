//! The sound thread owns the live OpenAL sources. The game sees a
//! separately allocated snapshot and communicates through a FIFO.
//! A queued message must copy its payload, including when the payload
//! lives in the message's inline array.
use super::{
    destroy_threaded_sound_message_threaded_sound_message as drop_message,
    initialize_threaded_sound_data_bridge_threaded_sound_data_bridge as init_bridge,
    initialize_threaded_sound_message_threaded_sound_message as init_message,
    initialize_threaded_sound_message_threaded_sound_message_3 as copy_message,
};
use crate::{
    OnceValue, Ptr, text,
    view::{
        element::Ops,
        nodes::{
            Array, Entries, Field, Int, Ordered, Pair, Plain, Strings, Text, Word, elements, record,
        },
        records::TEXT,
        sync,
    },
};

pub(crate) type Instance = Plain<[u32; 15]>;
pub(crate) type Instances = Pair<Word, Instance>;
record!(Ambient,104,{path:Text,handles:Plain<[u64;3]>,directions:Plain<[u32;9]>,volume:Plain<[u32;3]>});
record!(Snapshot,280,{
    segment:Text,current_title:Text,current_type:Text,next_title:Text,next_type:Text,
    ambient:Entries<Ambient>,gains:Ordered<Text,Int>,layers:Strings,sources:Array<140>,
});
pub(crate) const TRIANGLES: Ops = elements::<Ambient>();
pub(crate) const SOURCES: Ops = Ops::plain(140);
pub(crate) const MESSAGES: Ops = Ops::copying(112, init_message, drop_message, copy_message);

pub(crate) unsafe extern "C" fn drop_snapshot(p: Ptr) {
    unsafe { Snapshot::release(p) }
}

pub(crate) unsafe extern "C" fn assign_snapshot(dst: Ptr, src: Ptr) -> Ptr {
    if dst != src {
        unsafe {
            // Reuse previously allocated storage on each audio callback.
            for i in 0..5 {
                text::assign(dst.add(32 * i), src.add(32 * i));
            }
            TRIANGLES.assign(dst.add(160), src.add(160));
            Pair::<Text, Int>::COPY.copy_assign(dst.add(184), src.add(184));
            TEXT.assign(dst.add(232), src.add(232));
            SOURCES.assign(dst.add(256), src.add(256));
        }
    }
    dst
}
unsafe extern "C" fn release_bridge(p: Ptr) {
    unsafe {
        text::destroy(p.add(480));
        text::destroy(p.add(448));
        TEXT.free(p.add(424));
        drop_snapshot(p.add(144));
        Instances::COPY.free(p.add(96));
        Pair::<Word, Word>::COPY.free(p.add(48));
        sync::destroy_mutex(p);
    }
}

pub(crate) unsafe extern "C" fn bridge() -> Ptr {
    static STATE: OnceValue<512> = OnceValue::new(Some(release_bridge));
    unsafe { STATE.get(|p| init_bridge(p)) }
}
unsafe extern "C" fn release_queue(p: Ptr) {
    unsafe {
        sync::destroy_mutex(p.add(80));
        MESSAGES.deque_release(p);
    }
}

pub(crate) unsafe extern "C" fn queue() -> Ptr {
    static QUEUE: OnceValue<120> = OnceValue::new(Some(release_queue));
    unsafe {
        QUEUE.get(|p| {
            MESSAGES.deque_init(p);
            sync::init_mutex(p.add(80))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::{
        initial,
        tree::lookup::{Key, bytes},
    };

    #[test]
    fn the_mixer_retains_its_own_layer_names_and_volumes() {
        let mut snapshots = [[0u64; 35]; 2];
        let [live, front] = snapshots.each_mut().map(|x| x.as_mut_ptr().cast());
        unsafe {
            initial::sound_data_copy(live);
            initial::sound_data_copy(front);
            text::assign_c(live, c"tension and percussion".as_ptr().cast_mut().cast());
            TEXT.push(live.add(232), live);
            let level = Pair::<Text, Int>::ACCESS.access(Key::Text, live.add(184), live);
            level.cast::<f32>().write(0.75);
            for _ in 0..3 {
                assign_snapshot(front, live);
            }
            drop_snapshot(live);
            assert_eq!(bytes(front), b"tension and percussion");
            assert_eq!(bytes(front.add(232).cast::<Ptr>().read()), bytes(front));
            let data = Pair::<Text, Int>::ACCESS.at(Key::Text, front.add(184), front);
            assert_eq!(data.cast::<f32>().read(), 0.75);
            drop_snapshot(front);
        }
    }
}
