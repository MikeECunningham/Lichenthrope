//! Fast in-process diagnostics that exercise the same code as gameplay.
//! Share individual test bodies with cargo test. These groups do not need
//! a scene, the user's configuration, a network listener or a render target.
//! Independent comparisons live in game/checks and native.
pub(crate) type Suite = (&'static str, &'static [(&'static str, fn())]);
macro_rules! suite {
    ($name:literal, $($case:ident),+ $(,)?) => {
        pub(crate) const CHECKS:$crate::self_test::Suite = ($name,&[$((stringify!($case),$case)),+]);
    };
}
pub(crate) use suite;

const SUITES: &[Suite] = &[
    lichenthrope_game::ASSET_CHECKS,
    lichenthrope_game::SOUNDTRACK_CHECKS,
    lichenthrope_game::AUDIO_BUFFER_CHECKS,
    lichenthrope_game::clip_events::CHECKS,
    lichenthrope_game::clip_cache::CHECKS,
    crate::presentation::CHECKS,
    crate::awareness::CHECKS,
    crate::camera::CHECKS,
    crate::inventory::CHECKS,
    lichenthrope_game::FACTION_CHECKS,
    lichenthrope_game::CAMPAIGN_CHECKS,
    lichenthrope_game::snapshot::CHECKS,
    lichenthrope_game::snapshot::STORAGE_CHECKS,
    lichenthrope_game::streaming::CHECKS,
    lichenthrope_game::streaming::RECORD_CHECKS,
    lichenthrope_game::CLOCK_CHECKS,
    crate::combat::CHECKS,
    lichenthrope_game::SPAWN_CHECKS,
    lichenthrope_game::devices::CHECKS,
    lichenthrope_game::tactics::CHECKS,
    lichenthrope_game::TIMER_CHECKS,
    lichenthrope_game::traversal::CHECKS,
    lichenthrope_game::economy::CHECKS,
    lichenthrope_game::layers::CHECKS,
    lichenthrope_game::POSE_MATH,
    crate::ledge::CHECKS,
    crate::lobby::CHECKS,
    lichenthrope_game::actions::CHECKS,
    lichenthrope_game::AVATAR_CHECKS,
    lichenthrope_game::network_rig::CHECKS,
    lichenthrope_game::WIRE_CHECKS,
    lichenthrope_game::OBJECTIVE_CHECKS,
    crate::player::CHECKS,
    lichenthrope_game::pose::CHECKS,
    lichenthrope_game::ragdoll::CHECKS,
    lichenthrope_game::ragdoll::transition::CHECKS,
    lichenthrope_game::item_motion::CHECKS,
    lichenthrope_game::rig::CHECKS,
    lichenthrope_game::rig::draw::CHECKS,
    lichenthrope_game::rig::ik::CHECKS,
    lichenthrope_game::rig::morph::CHECKS,
    lichenthrope_game::config::CHECKS,
    lichenthrope_game::discovery::CHECKS,
    crate::shop::CHECKS,
    crate::byte_text::CHECKS,
    lichenthrope_game::SURVIVAL_CHECKS,
    lichenthrope_game::TERRAIN_CHECKS,
    lichenthrope_game::UI_CHECKS,
];

pub(super) fn run() -> i32 {
    let mut passed = 0usize;
    let mut failed = Vec::new();
    for &(group, cases) in SUITES {
        let mut marks = String::with_capacity(cases.len());
        for &(name, body) in cases {
            if std::panic::catch_unwind(body).is_ok() {
                marks.push('.');
                passed += 1;
            } else {
                marks.push('F');
                failed.push((group, name));
            }
        }
        println!("{group}: {marks}");
    }
    for (group, name) in &failed {
        eprintln!("--- failed {group} / {name}");
    }
    println!("tests summary: ok:{passed} failed:{}", failed.len());
    if !failed.is_empty() {
        return 1;
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn diagnostics_have_unambiguous_group_and_case_names() {
        let mut groups = std::collections::BTreeSet::new();
        for &(name, cases) in SUITES {
            assert!(groups.insert(name) && !cases.is_empty(), "{name}");
            let mut names = std::collections::BTreeSet::new();
            for &(case, _) in cases {
                assert!(names.insert(case), "{name} {case}");
            }
        }
    }
}

#[cfg(test)]
mod wire {
    macro_rules! verify {
        ($($function:ident),+ $(,)?) => { $(
            #[test]
            fn $function() {
                let suite=lichenthrope_game::WIRE_CHECKS;
                let case=suite.1.iter().find(|(name,_)|*name==stringify!($function)).unwrap();
                (case.1)();
            }
        )+};
    }
    verify!(
        input_matches_the_original_binn_message_byte_for_byte,
        attachment_fields_match_the_original_nested_packet,
        compressed_packet_roundtrip_rejects_truncation_and_oversize_before_resizing,
        compact_and_legacy_cameras_and_record_payloads,
        controls_stay_with_the_remote_owner_and_preserve_press_edges,
        route_separates_state_audio_and_urgent_actions,
        worker_exits_before_reusing_a_disconnected_socket,
        greeting_round_trip_and_bounds,
        repeated_startup_releases_shared_packets,
        restarting_after_an_unconsumed_backlog_resets_all_owners,
    );
}
