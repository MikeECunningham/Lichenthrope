//! SDK member signatures for network. See the member constants in game/abi.
use crate::Ptr;

dispatch! {
    "network";
    as_network_callback_incoming_tcp_data[0](a0: u32, a1: Ptr, a2: u64);
}
