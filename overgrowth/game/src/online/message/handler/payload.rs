// SPDX-License-Identifier: Apache-2.0
//! The message store owns the slot throughout a payload's lifetime.
use crate::{
    Ptr,
    online::message::wire::{Reader, Writer},
};

pub(in crate::online::message) trait Payload: Sized {
    /// Initialize the aligned, unoccupied slot owned by the message store.
    unsafe fn initialize(slot: *mut Self);
    fn retire(&mut self);
    fn serialize(&self) -> Writer;
    fn deserialize(&mut self, data: Reader<'_>);
    fn dispatch(&mut self, reference: Ptr, peer: u8);
}
