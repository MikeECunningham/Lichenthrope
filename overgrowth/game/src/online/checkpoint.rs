//! Deterministic snapshots of the online rule tables. The archive owns the
//! format and bounds. The game owns the record layout, member order and
//! constructors. Neither a node address nor padding ever reaches the tape.
use crate::{Ptr, parameters};
use std::marker::PhantomData;

pub use crate::json::jsonhelper::checkpoint::json;
mod events;
pub mod scene;
pub(crate) use events::EventQueue;
mod sequence;
mod table;
#[cfg(test)]
mod tests;
pub use super::campaign_difficulty::checkpoint::director;
pub use super::campaign_factions::visit as factions;
pub use super::friendly_progression::checkpoint::{accounts, progression};
pub use super::regroup::with_regroup;
pub use super::match_score::checkpoint::{points, score};
pub use super::pvp_rules::runtime::{Runtime as Traits, with_traits};
pub(crate) use sequence::List;

pub(crate) struct Unsigned;
impl Format for Unsigned {
    const SIZE: usize = 4;
    const ALIGN: usize = 4;
    unsafe fn visit(p: Ptr, a: &mut impl Archive) -> Result<()> {
        unsafe { a.region(p, 4) }
    }
}
pub use super::challenge_runtime::checkpoint::challenge;
pub use super::player_sight::checkpoint::loadouts;
pub use super::player_sight::tracker::{Tracker as Sight, with_sight};
pub(crate) use table::Map;

pub type Result<T> = std::result::Result<T, &'static str>;

pub trait Archive: parameters::Archive {
    /// Copy the specified initialized, pointer-free fields in archive order.
    ///
    /// # Safety
    /// Storage must be live and writable when loading. No byte range passed
    /// here may contain a value with an invalid bit pattern.
    unsafe fn region(&mut self, field: *mut u8, len: usize) -> Result<()>;
    fn flag(&mut self, input: bool) -> Result<bool>;
}

// A type argument describes the external storage at p. Its Rust size is
// deliberately irrelevant. init is for blank, exclusively owned storage
// before a full restore and must construct every member requiring cleanup.
pub(crate) trait Format {
    const SIZE: usize;
    const ALIGN: usize;
    unsafe fn init(p: Ptr) {
        unsafe { p.write_bytes(0, Self::SIZE) };
    }
    unsafe fn release(_p: Ptr) {}
    unsafe fn visit(p: Ptr, archive: &mut impl Archive) -> Result<()>;
}

pub(crate) struct Words<const N: usize>;
impl<const N: usize> Format for Words<N> {
    const SIZE: usize = N * 4;
    const ALIGN: usize = 4;
    unsafe fn visit(p: Ptr, archive: &mut impl Archive) -> Result<()> {
        unsafe { archive.region(p, Self::SIZE) }
    }
}
pub(crate) type Word = Words<1>;

pub(crate) struct Flag;
impl Flag {
    pub(crate) fn switch(value: &crate::switch::Switch, archive: &mut impl Archive) -> Result<()> {
        let stored = archive.flag(value.get())?;
        if archive.reading() {
            value.set(stored);
        }
        Ok(())
    }
}
impl Format for Flag {
    const SIZE: usize = 1;
    const ALIGN: usize = 1;
    unsafe fn visit(p: Ptr, archive: &mut impl Archive) -> Result<()> {
        let flag = archive.flag(unsafe { p.read() } != 0)?;
        if archive.reading() {
            unsafe { p.write(u8::from(flag)) };
        }
        Ok(())
    }
}

macro_rules! record {
    ($vis:vis $name:ident ($size:expr, $align:expr) { $($at:expr => $ty:ty),+ $(,)? }) => {
        $vis struct $name;
        const _: () = {
            $(
                let end = $at + <$ty as $crate::online::checkpoint::Format>::SIZE;
                assert!(end <= $size);
                assert!(usize::is_multiple_of($at, <$ty as $crate::online::checkpoint::Format>::ALIGN));
            )+
        };
        impl $crate::online::checkpoint::Format for $name {
            const SIZE: usize = $size;
            const ALIGN: usize = $align;
            unsafe fn init(p: $crate::Ptr) {
                unsafe { $(<$ty as $crate::online::checkpoint::Format>::init(p.add($at));)+ }
            }
            unsafe fn release(p: $crate::Ptr) {
                unsafe { $(<$ty as $crate::online::checkpoint::Format>::release(p.add($at));)+ }
            }
            unsafe fn visit(p: $crate::Ptr, archive: &mut impl $crate::online::checkpoint::Archive)
                -> $crate::online::checkpoint::Result<()>
            {
                unsafe { $(<$ty as $crate::online::checkpoint::Format>::visit(p.add($at), archive)?;)+ }
                Ok(())
            }
        }
    };
}
pub(crate) use record;
pub(crate) struct Byte;
impl Format for Byte {
    const SIZE: usize = 1;
    const ALIGN: usize = 1;
    unsafe fn visit(p: Ptr, a: &mut impl Archive) -> Result<()> {
        unsafe { a.region(p, 1) }
    }
}

pub(crate) type IntegerPair = Words<2>;
record!(pub(crate) NumberName(40,8) {0 => Unsigned, 8 => Name});

pub(crate) struct Wide;
impl Format for Wide {
    const SIZE: usize = 8;
    const ALIGN: usize = 8;
    unsafe fn visit(p: Ptr, archive: &mut impl Archive) -> Result<()> {
        unsafe { archive.region(p, 8) }
    }
}

pub(crate) struct Name;
impl Format for Name {
    const SIZE: usize = 32;
    const ALIGN: usize = 8;
    unsafe fn init(p: Ptr) {
        unsafe { crate::text::empty(p) }
    }
    unsafe fn release(p: Ptr) {
        unsafe { crate::text::destroy(p) }
    }
    unsafe fn visit(p: Ptr, archive: &mut impl Archive) -> Result<()> {
        let loading = archive.reading();
        unsafe {
            let bytes = archive.string(crate::text::bytes(p))?;
            if loading {
                crate::text::assign_n(p, bytes.as_ptr().cast_mut(), bytes.len() as u64);
            }
        }
        Ok(())
    }
}

pub(crate) type Set<K> = Map<K, Words<0>>;

// An optional mode record has a shared owner and a non-owning scene link.
// Construct the correct subtype only when a previously absent record is
// needed. The scene link is represented by one bit, not its address.
pub(crate) unsafe fn optional<T: Format>(
    slot: Ptr,
    create: impl FnOnce(),
    archive: &mut impl Archive,
) -> Result<Ptr> {
    unsafe {
        let mut value = slot.cast::<Ptr>().read();
        let present = archive.flag(!value.is_null())?;
        if archive.reading() {
            if !present {
                crate::view::shared::reset(slot);
                return Ok(crate::NULL);
            }
            if value.is_null() {
                create();
                value = slot.cast::<Ptr>().read();
                if value.is_null() {
                    return Err("game rule initialization failed");
                }
            }
        }
        if !value.is_null() {
            T::visit(value, archive)?;
        }
        Ok(value)
    }
}

pub(crate) unsafe fn scene_record<T: Format>(
    slot: Ptr,
    scene: Ptr,
    graph: usize,
    create: impl FnOnce(),
    archive: &mut impl Archive,
) -> Result<()> {
    unsafe {
        let value = optional::<T>(slot, create, archive)?;
        if !value.is_null() {
            let link = value.add(graph).cast::<Ptr>();
            let attached = archive.flag(!link.read().is_null())?;
            if archive.reading() {
                if attached && scene.is_null() {
                    return Err("game rule scene missing");
                }
                link.write(if attached { scene } else { crate::NULL });
            }
        }
    }
    Ok(())
}
