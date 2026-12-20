// SPDX-License-Identifier: Apache-2.0
//! In isolated comparisons the receiver is in Overdone, while all message
//! construction, parsing and dispatch run the production Rust code.
pub mod main {
    pub mod scenegraph {
        use crate::Ptr;
        unsafe extern "C" {
            #[link_name = "_ZN10SceneGraph15GetObjectFromIDEi"]
            pub fn scene_graph_get_object_from_id(scene: Ptr, object: i32) -> Ptr;
        }
    }
}

pub mod online {
    use crate::Ptr;
    unsafe extern "C" {
        #[link_name = "_ZNK6Online9IsHostingEv"]
        pub fn online_is_hosting(net: Ptr) -> bool;
        #[link_name = "_ZNK6Online8IsClientEv"]
        pub fn online_is_client(net: Ptr) -> bool;
        #[link_name = "_ZNK6Online13PeerMayChangeEhi"]
        pub fn online_peer_may_change(net: Ptr, from: u8, id: i32) -> bool;
        #[link_name = "_ZN6Online14SessionStartedEb"]
        pub fn online_session_started(net: Ptr, started: bool);
    }
}

pub mod online_utility {
    use crate::Ptr;
    unsafe extern "C" {
        #[link_name = "_ZN13OnlineUtility15IsSafeAssetPathERKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE"]
        pub fn online_utility_is_safe_asset_path(name: Ptr) -> bool;
    }
}
