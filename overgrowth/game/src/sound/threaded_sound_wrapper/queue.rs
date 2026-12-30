//! The mixer is the only consumer. A producer can run during startup, before
//! a device exists, or while the mixer is updating the previous batch.
#![forbid(unsafe_code)]
use crate::{
    AssetPath,
    playback::{ClipName, Group, Sound},
    view::Components,
};
use smallvec::SmallVec;
use std::{collections::VecDeque, sync::Mutex};

pub(super) type Label = SmallVec<[u8; 32]>;
type Point = Components<3>;

// Keep high-frequency updates inline (including the four listener vectors).
// A queued clip never holds pointers into a script, an actor, or a mixer.
pub(super) enum Command {
    Timestep(f32),
    Timescale(f32),
    Whoosh(f32, f32),
    Listener(Point, Point, Point, Point),
    Create(u64),
    Play(u64, Box<Sound<ClipName>>),
    Group(u64, Box<Group<ClipName>>),
    Position(u64, Point),
    Translate(u64, Point),
    Velocity(u64, Point),
    Pitch(u64, f32),
    Volume(u64, f32),
    Stop(u64),
    AddMusic(Box<AssetPath>),
    RemoveMusic(Box<AssetPath>),
    QueueSegment(Label),
    TransitionToSegment(Label),
    TransitionToSong(Label),
    SetSegment(Label),
    SetLayerGain(Label, f32),
    SetSong(Label),
    Ambient(Label),
    ClearTransient,
    MusicVolume(f32),
    MasterVolume(f32),
    Occlusion(u64, Point),
    Load(Label),
    Limit(bool),
    Dispose,
}
const _: () = assert!(size_of::<Command>() <= 64);

pub(super) static INBOX: Mailbox = Mailbox(Mutex::new(VecDeque::new()));
#[derive(Default)]
pub(super) struct Mailbox(Mutex<VecDeque<Command>>);

impl Mailbox {
    #[inline]
    pub(super) fn send(&self, cmd: Command) {
        self.0.lock().unwrap().push_back(cmd);
    }

    // Swap two reusable buffers. Never hold the lock when calling the device,
    // resolving handles, dropping playback data or loading a file.
    pub(super) fn next(&self, pending: &mut VecDeque<Command>) -> Option<Command> {
        if pending.is_empty() {
            let mut inbox = self.0.lock().unwrap();
            if inbox.is_empty() {
                return None;
            }
            std::mem::swap(pending, &mut *inbox);
        }
        pending.pop_front()
    }

    // A device change can already have queued commands for the next mixer.
    pub(super) fn return_pending(&self, pending: &mut VecDeque<Command>) {
        if !pending.is_empty() {
            let mut inbox = self.0.lock().unwrap();
            pending.append(&mut *inbox);
            std::mem::swap(pending, &mut *inbox);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Command::*, *};

    #[test]
    fn commands_on_either_side_of_a_device_change_keep_their_order() {
        let queue = Mailbox::default();
        queue.send(Create(7));
        queue.send(Dispose);
        queue.send(Create(8));
        let mut batch = VecDeque::new();
        assert!(matches!(queue.next(&mut batch), Some(Create(7))));
        queue.send(Stop(8));
        assert!(matches!(queue.next(&mut batch), Some(Dispose)));
        queue.return_pending(&mut batch);
        assert!(batch.is_empty());
        let mut next = VecDeque::new();
        assert!(matches!(queue.next(&mut next), Some(Create(8))));
        assert!(matches!(queue.next(&mut next), Some(Stop(8))));
        assert!(queue.next(&mut next).is_none());
    }

    #[test]
    fn concurrent_producers_keep_their_own_handle_order() {
        let queue = Mailbox::default();
        std::thread::scope(|scope| {
            for actor in 0..4 {
                let queue = &queue;
                scope.spawn(move || {
                    for i in 0..512 {
                        queue.send(Create(actor + 4 * i));
                    }
                });
            }
        });
        let mut pending = VecDeque::new();
        let mut expected = [0, 1, 2, 3];
        while let Some(Create(id)) = queue.next(&mut pending) {
            let next = &mut expected[id as usize % 4];
            assert_eq!(id, *next);
            *next += 4;
        }
        assert_eq!(expected, [2048, 2049, 2050, 2051]);
    }
}
