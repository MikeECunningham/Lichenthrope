// Copyright 2022 Wolfire Games LLC. Apache-2.0.
use super::*;

// Script records contain inline, address-dependent strings. Copy only the
// path bytes and plain fields to the mixer. Both representations share the
// same field list, so a new property must be handled by both conversions.
pub(crate) type ClipName = smallvec::SmallVec<[u8; 48]>;

impl<T> Filter<T> {
    fn map<U>(&self, f: &mut impl FnMut(&T) -> U) -> Filter<U> {
        Filter {
            path: f(&self.path),
            wet: self.wet,
            kind: self.kind,
        }
    }
}

impl<T> Sound<T> {
    fn map<U>(&self, mut f: impl FnMut(&T) -> U) -> Sound<U> {
        Sound {
            position: self.position,
            occlusion: self.occlusion,
            pitch: self.pitch,
            volume: self.volume,
            multiplier: self.multiplier,
            max_gain: self.max_gain,
            distance: self.distance,
            looping: self.looping,
            flags: self.flags,
            priority: self.priority,
            path: f(&self.path),
            creator: self.creator,
            filter: self.filter.map(&mut f),
            after: self.after,
        }
    }
}

impl<T> Group<T> {
    fn map<U>(&self, mut f: impl FnMut(&T) -> U) -> Group<U> {
        Group {
            position: self.position,
            occlusion: self.occlusion,
            gain: self.gain,
            max_gain: self.max_gain,
            multiplier: self.multiplier,
            pitch: self.pitch,
            path: f(&self.path),
            last: self.last,
            specific: f(&self.specific),
            prefix: f(&self.prefix),
            creator: self.creator,
            flags: self.flags,
            priority: self.priority,
            filter: self.filter.map(&mut f),
            volume: self.volume,
            distance: self.distance,
            after: self.after,
            variants: self.variants,
        }
    }
}

impl Sound {
    pub(crate) fn snapshot(&self) -> Box<Sound<ClipName>> {
        Box::new(self.map(|s| ClipName::from_slice(s.bytes())))
    }
}

impl Group {
    pub(crate) fn snapshot(&self) -> Box<Group<ClipName>> {
        Box::new(self.map(|s| ClipName::from_slice(s.bytes())))
    }
}

impl Sound<ClipName> {
    pub(crate) fn with_clip(&self, play: impl FnOnce(Ptr)) {
        let storage = std::pin::pin!(crate::Storage::<{ size_of::<Sound>() }>::new(Some(
            crate::sound::descriptors::destroy
        )));
        // SAFETY: all strings are placed only after the record reaches its
        // pinned address. Storage drops them once, after the synchronous call.
        let clip = unsafe {
            storage.create(|dst| {
                let out = dst.cast::<Sound>();
                out.write(self.map(|_| Text::vacant()));
                Text::create(addr_of_mut!((*out).path), &self.path);
                Text::create(addr_of_mut!((*out).filter.path), &self.filter.path);
            })
        };
        play(clip);
    }
}

impl Group<ClipName> {
    pub(crate) fn with_group(&self, play: impl FnOnce(Ptr)) {
        let storage = std::pin::pin!(crate::Storage::<{ size_of::<Group>() }>::new(Some(
            crate::sound::descriptors::destroy_group
        )));
        // SAFETY: as for individual clips. The mixer may modify the choice
        // of variant within this call, never the queued snapshot.
        let group = unsafe {
            storage.create(|dst| {
                let out = dst.cast::<Group>();
                out.write(self.map(|_| Text::vacant()));
                Text::create(addr_of_mut!((*out).path), &self.path);
                Text::create(addr_of_mut!((*out).specific), &self.specific);
                Text::create(addr_of_mut!((*out).prefix), &self.prefix);
                Text::create(addr_of_mut!((*out).filter.path), &self.filter.path);
            })
        };
        play(group);
    }
}
