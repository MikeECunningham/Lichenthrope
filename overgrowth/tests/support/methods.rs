// SPDX-License-Identifier: Apache-2.0
// The C++ oracle calls these static methods on its own slot storage. Build
// adapters exclusively in the fixture, one per actual packet table entry.
use wire::messages::{self, *};
macro_rules! compare_packet {
    ($class:literal, $module:ident, $name:ident) => {
        const _: () = {
            use super::message::handler::Payload;
            use crate::Ptr;
            type T = $module::$name;
            #[unsafe(export_name = concat!("_ZN14OnlineMessages", $class, "9ConstructEPv"))]
            unsafe extern "C" fn construct(slot: Ptr) -> Ptr {
                unsafe { T::initialize(slot.cast()) };
                slot
            }
            #[unsafe(export_name = concat!("_ZN14OnlineMessages", $class, "7DestroyEPv"))]
            extern "C" fn destroy(value: &mut T) { value.retire() }
            #[unsafe(export_name = concat!("_ZN14OnlineMessages", $class, "9SerializeEPv"))]
            extern "C" fn serialize(value: &T) -> Ptr { bridge::into_raw(value.serialize()) }
            #[unsafe(export_name = concat!("_ZN14OnlineMessages", $class, "11DeserializeEPvP11binn_struct"))]
            extern "C" fn deserialize(value: &mut T, payload: Ptr) { if let Some(body) = unsafe{bridge::group(payload)}{value.deserialize(body)} }
            #[unsafe(export_name = concat!("_ZN14OnlineMessages", $class, "7ExecuteERK16OnlineMessageRefPvh"))]
            extern "C" fn execute(reference: Ptr, value: &mut T, peer: u8) {
                value.dispatch(reference, peer)
            }
        };
    };
}
