pub(crate) mod attach_to_message;
pub(crate) mod camera_transform_message;
pub(crate) mod character_snapshots;
pub mod delivery;
pub(crate) mod handler;
pub(crate) mod kind;
pub(crate) mod outgoing;
pub(crate) mod ownership;
pub(crate) mod player_input_message;
mod receivers;
pub(crate) mod wire;
mod verification {
    use super::handler::joiners_receive_the_latest_state_for_each_character;
    use super::wire::checks::*;
    use crate::online::online::lifetime::repeated_startup_releases_shared_packets;
    use crate::online::online::session_storage::restarting_after_an_unconsumed_backlog_resets_all_owners;
    crate::diagnostics::suite!(
        "NetworkScheduling",
        input_matches_the_original_binn_message_byte_for_byte,
        attachment_fields_match_the_original_nested_packet,
        compressed_packet_roundtrip_rejects_truncation_and_oversize_before_resizing,
        compact_and_legacy_cameras_and_record_payloads,
        controls_stay_with_the_remote_owner_and_preserve_press_edges,
        route_separates_state_audio_and_urgent_actions,
        worker_exits_before_reusing_a_disconnected_socket,
        greeting_round_trip_and_bounds,
        joiners_receive_the_latest_state_for_each_character,
        repeated_startup_releases_shared_packets,
        restarting_after_an_unconsumed_backlog_resets_all_owners,
    );
}
pub use verification::CHECKS;
