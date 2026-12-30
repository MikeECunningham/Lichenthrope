//! Rust virtual calls for the engine interfaces. The script compiler
//! shares the same member pointer decoding and signature checks.
#[macro_use]
#[path = "member.rs"]
mod member;
use member::Member;

#[path = "dispatch/audio.rs"]
pub(crate) mod audio;
#[path = "dispatch/debug.rs"]
pub(crate) mod debug;
#[path = "dispatch/network.rs"]
pub(crate) mod network;
#[path = "dispatch/object.rs"]
pub(crate) mod object;
#[path = "dispatch/resources.rs"]
pub(crate) mod resources;
#[path = "dispatch/script.rs"]
pub(crate) mod script;
#[path = "dispatch/tools.rs"]
pub(crate) mod tools;
#[path = "dispatch/values.rs"]
pub(crate) mod values;
#[path = "dispatch/widget.rs"]
pub(crate) mod widget;
#[path = "dispatch/world.rs"]
pub(crate) mod world;
#[cfg(not(any(lich_addon_fixture, lich_dispatch_fixture)))]
#[path = "dispatch/xml.rs"]
pub(crate) mod xml;
