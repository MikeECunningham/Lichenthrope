//! Read-only observations. The mixer builds the next snapshot off-lock and
//! hands back the previous buffers for reuse. Querying a song or gain never
//! has to copy active emitters, device lists, or a script-compatible tree.
#![forbid(unsafe_code)]
use smallvec::SmallVec;
use std::{
    ffi::CString,
    sync::{Arc, LazyLock, Mutex},
};

pub(crate) type Name = SmallVec<[u8; 32]>;

#[derive(Clone, Default)]
pub(crate) struct Track {
    pub name: Name,
    pub kind: Name,
}

#[derive(Clone, Default)]
pub(crate) struct Music {
    pub current: Track,
    pub next: Track,
    pub segment: Name,
    // The UI displays the order in the song. The script API enumerates
    // unique names in byte order and reads the last gain per name.
    pub layers: Vec<Name>,
    gains: Vec<(Name, f32)>,
}
impl Music {
    pub(in crate::sound) fn clear_layers(&mut self) {
        self.layers.clear();
        self.gains.clear();
    }
    pub(in crate::sound) fn set_gain(&mut self, name: &[u8], gain: f32) {
        match self.gains.binary_search_by(|x| x.0.as_slice().cmp(name)) {
            Ok(i) => self.gains[i].1 = gain,
            Err(i) => self.gains.insert(i, (Name::from_slice(name), gain)),
        }
    }
    pub(crate) fn gain(&self, name: &[u8]) -> f32 {
        self.gains
            .binary_search_by(|x| x.0.as_slice().cmp(name))
            .map_or(0., |i| self.gains[i].1)
    }
}

#[derive(Clone)]
pub(crate) struct Source {
    pub position: [f32; 3],
    pub name: SmallVec<[u8; 128]>,
}

#[derive(Default)]
pub(crate) struct Snapshot {
    pub music: Music,
    pub sources: Vec<Source>,
    // Only paths are exported to the level writer. Handles, gain curves,
    // and directions remain on the audio thread.
    pub ambient: Vec<Name>,
}

#[derive(Default)]
pub(crate) struct Devices {
    pub available: Vec<CString>,
    pub used: CString,
}

static DEVICES: LazyLock<Mutex<Arc<Devices>>> = LazyLock::new(Default::default);
static LIVE: LazyLock<Mutex<Snapshot>> = LazyLock::new(Default::default);

pub(super) fn set_devices(devices: Devices) {
    let next = Arc::new(devices);
    // The last reader can drop several device strings. Keep that work out
    // of the critical section too when the mixer itself was the last owner.
    let _previous = std::mem::replace(&mut *DEVICES.lock().unwrap(), next);
}

pub(crate) fn devices() -> Arc<Devices> {
    DEVICES.lock().unwrap().clone()
}

pub(super) fn publish(next: &mut Snapshot) {
    exchange(&LIVE, next);
}

fn exchange(live: &Mutex<Snapshot>, next: &mut Snapshot) {
    std::mem::swap(next, &mut *live.lock().unwrap());
}

pub(crate) fn ambient_paths() -> Vec<Name> {
    LIVE.lock().unwrap().ambient.clone()
}

pub(crate) fn debug() -> (Music, Vec<Source>) {
    let snapshot = LIVE.lock().unwrap();
    (snapshot.music.clone(), snapshot.sources.clone())
}

pub(crate) fn song() -> Name {
    LIVE.lock().unwrap().music.current.name.clone()
}

pub(crate) fn segment() -> Name {
    LIVE.lock().unwrap().music.segment.clone()
}

pub(crate) fn layer_names() -> Vec<Name> {
    LIVE.lock()
        .unwrap()
        .music
        .gains
        .iter()
        .map(|(name, _)| name.clone())
        .collect()
}

pub(crate) fn gain(name: &[u8]) -> f32 {
    LIVE.lock().unwrap().music.gain(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixer_keeps_display_layers_and_script_order_distinct() {
        let mut song = Music::default();
        for (key, value) in [(b"wind".as_slice(), 0.1), (b"drums", 0.8), (b"wind", 0.4)] {
            song.layers.push(Name::from_slice(key));
            song.set_gain(key, value);
        }
        let snapshot = song.clone();
        song.clear_layers();
        assert_eq!(song.gain(b"drums"), 0.);
        assert_eq!(snapshot.gain(b"wind"), 0.4);
        assert_eq!(snapshot.gain(b"missing"), 0.);
        assert_eq!(snapshot.gains.len(), 2);
        assert_eq!(snapshot.layers[0].as_slice(), b"wind");
        assert_eq!(snapshot.gains[0].0.as_slice(), b"drums");
        assert_eq!(snapshot.gains[1].0.as_slice(), b"wind");
    }

    #[test]
    fn snapshot_buffers_are_reused_without_mixing_ticks() {
        let mut next = Snapshot::default();
        let public = Mutex::new(Snapshot::default());
        next.music.current.name.extend_from_slice(b"first");
        next.sources.push(Source {
            position: [2., 3., 4.],
            name: SmallVec::from_slice(b"rain"),
        });
        let ptr = next.sources.as_ptr();
        exchange(&public, &mut next);
        next.music.current.name.extend_from_slice(b"second");
        {
            let live = public.lock().unwrap();
            assert_eq!(live.sources.len(), 1);
            assert_eq!(live.music.current.name.as_slice(), b"first");
        }
        exchange(&public, &mut next);
        let live = public.lock().unwrap();
        assert!(live.sources.is_empty());
        assert_eq!(live.music.current.name.as_slice(), b"second");
        assert_eq!(next.sources.as_ptr(), ptr);
    }
}
