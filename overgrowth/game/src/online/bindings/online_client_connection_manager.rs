// Imports for Online/online_client_connection_manager. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::online::online_connection_states::lich_pending as lich_pending;

pub(super) use crate::sdk::drop_lock_guard as drop_lock_guard;
pub(super) use crate::sdk::init_lock_guard as init_lock_guard;
pub(super) use crate::online::online::online_get_player_states as online_get_player_states;
pub(super) use crate::services::online_instance;
unsafe extern "C" {
    #[link_name = "lich_connect_initial"] pub(super) fn anonymous_namespace_lich_connect_initial(a0: bool, a1: bool, a2: u8, a3: Ptr, a4: u64, a5: Ptr) -> i32;
}
pub(super) use crate::view::owners::vector as init_vector;

pub(super) use crate::online::player_state::free as drop_vector;
