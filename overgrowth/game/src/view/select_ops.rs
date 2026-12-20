//! Predicate signatures for script, lobby, match and rendering ranges.
use super::{cursor, scan, set_pointer, tree};
use crate::Ptr;
pub(crate) unsafe extern "C" fn editors_map_editor_std_find_if(
    out: Ptr,
    first: Ptr,
    last: Ptr,
    _arg: Ptr,
) {
    unsafe {
        set_pointer(
            out,
            scan::find(
                cursor(first),
                cursor(last),
                crate::view::records::ENTITY.stride,
                |p| {
                    crate::editors::map_editor::map_editor_create_object_from_host_callback(
                        crate::NULL,
                        p,
                    )
                },
            ),
        );
    }
}

pub(crate) unsafe extern "C" fn online_campaign_difficulty_std_find_if(
    out: Ptr,
    first: Ptr,
    last: Ptr,
    _arg: Ptr,
) {
    unsafe {
        set_pointer(
            out,
            scan::find(
                cursor(first),
                cursor(last),
                crate::online::campaign_difficulty::equipment::ARMOR.stride,
                |p| crate::online::campaign_difficulty::invoke_callback(crate::NULL, p),
            ),
        );
    }
}

pub(crate) unsafe extern "C" fn online_campaign_difficulty_std_find_if_2(
    out: Ptr,
    first: Ptr,
    last: Ptr,
    arg: Ptr,
) {
    unsafe {
        set_pointer(
            out,
            scan::find(
                cursor(first),
                cursor(last),
                crate::online::campaign_difficulty::equipment::ARMOR.stride,
                |p| {
                    crate::online::campaign_difficulty::anonymous_namespace_update_equipment_callback(arg,p)
                },
            ),
        );
    }
}

pub(crate) unsafe extern "C" fn online_campaign_difficulty_std_find_if_3(
    out: Ptr,
    first: Ptr,
    last: Ptr,
    arg: Ptr,
) {
    unsafe {
        set_pointer(
            out,
            scan::find(
                cursor(first),
                cursor(last),
                crate::online::campaign_difficulty::equipment::ARMOR.stride,
                |p| {
                    crate::online::campaign_difficulty::online_apply_progression_equipment_callback_2(arg,p)
                },
            ),
        );
    }
}

pub(crate) unsafe extern "C" fn online_friendly_progression_std_find_if(
    out: Ptr,
    first: Ptr,
    last: Ptr,
    arg: Ptr,
) {
    unsafe {
        set_pointer(
            out,
            scan::find(
                cursor(first),
                cursor(last),
                crate::online::friendly_progression::state::OFFERS.stride,
                |p| {
                    crate::online::friendly_progression::friendly_progression_anonymous_namespace_buy_callback(arg,p)
                },
            ),
        );
    }
}

pub(crate) unsafe extern "C" fn online_friendly_progression_std_find_if_2(
    out: Ptr,
    first: Ptr,
    last: Ptr,
    _arg: Ptr,
) {
    unsafe {
        set_pointer(
            out,
            scan::find(
                cursor(first),
                cursor(last),
                crate::online::friendly_progression::state::OFFERS.stride,
                |p| {
                    crate::online::friendly_progression::friendly_progression_anonymous_namespace_reward_pool_callback(crate::NULL,p)
                },
            ),
        );
    }
}

pub(crate) unsafe extern "C" fn online_friendly_progression_std_find_if_3(
    out: Ptr,
    first: Ptr,
    last: Ptr,
    arg: Ptr,
) {
    unsafe {
        set_pointer(
            out,
            scan::find(
                cursor(first),
                cursor(last),
                crate::online::friendly_progression::state::OFFERS.stride,
                |p| crate::online::friendly_progression::invoke_callback(arg, p),
            ),
        );
    }
}

pub(crate) unsafe extern "C" fn online_friendly_progression_std_find_if_4(
    out: Ptr,
    first: Ptr,
    last: Ptr,
    arg: Ptr,
) {
    unsafe {
        set_pointer(
            out,
            scan::find(
                cursor(first),
                cursor(last),
                crate::online::friendly_progression::state::OFFERS.stride,
                |p| {
                    crate::online::friendly_progression::friendly_progression_receive_action_callback(arg,p)
                },
            ),
        );
    }
}

pub(crate) unsafe extern "C" fn online_lobby_std_find_if(
    out: Ptr,
    first: Ptr,
    last: Ptr,
    arg: Ptr,
) {
    unsafe {
        set_pointer(
            out,
            scan::find(
                cursor(first),
                cursor(last),
                crate::view::records::online::PLAYERS.stride,
                |p| crate::online::lobby::online_request_pause_callback(arg, p),
            ),
        );
    }
}

pub(crate) unsafe extern "C" fn online_match_score_std_find_if(
    out: Ptr,
    first: Ptr,
    last: Ptr,
    arg: Ptr,
) {
    unsafe {
        set_pointer(
            out,
            scan::find(
                cursor(first),
                cursor(last),
                crate::view::records::online::ZONES.stride,
                |p| {
                    crate::online::match_score::match_score_anonymous_namespace_start_objectives_callback(arg,p)
                },
            ),
        );
    }
}

pub(crate) unsafe extern "C" fn online_match_score_std_find_if_2(
    out: Ptr,
    first: Ptr,
    last: Ptr,
    _arg: Ptr,
) {
    unsafe {
        set_pointer(
            out,
            scan::find(
                cursor(first),
                cursor(last),
                crate::view::records::online::ZONES.stride,
                |p| {
                    crate::online::match_score::match_score_anonymous_namespace_start_objectives_callback_2(crate::NULL,p)
                },
            ),
        );
    }
}

pub(crate) unsafe extern "C" fn online_message_attach_to_message_std_find_if(
    out: Ptr,
    first: Ptr,
    last: Ptr,
    arg: Ptr,
) {
    unsafe {
        set_pointer(
            out,
            scan::find(
                cursor(first),
                cursor(last),
                crate::view::records::connections::ATTACHED.stride,
                |p| {
                    crate::online::message::attach_to_message::attach_to_message_execute_callback(
                        arg, p,
                    )
                },
            ),
        );
    }
}

pub(crate) unsafe extern "C" fn scripting_angelscript_lobby_bindings_std_find_if(
    out: Ptr,
    first: Ptr,
    last: Ptr,
    arg: Ptr,
) {
    unsafe {
        set_pointer(
            out,
            scan::find(
                cursor(first),
                cursor(last),
                crate::view::records::assets::SETTINGS.stride,
                |p| {
                    crate::scripting::angelscript::lobby_bindings::anonymous_namespace_lobby_options_for_callback(arg,p)
                },
            ),
        );
    }
}

pub(crate) unsafe extern "C" fn scripting_angelscript_lobby_bindings_std_find_if_2(
    out: Ptr,
    first: Ptr,
    last: Ptr,
    arg: Ptr,
) {
    unsafe {
        set_pointer(
            out,
            scan::find(
                cursor(first),
                cursor(last),
                crate::view::records::online::PLAYERS.stride,
                |p| {
                    crate::scripting::angelscript::lobby_bindings::anonymous_namespace_player_array_callback(arg,p)
                },
            ),
        );
    }
}

pub(crate) unsafe extern "C" fn testing_test_bridge_std_find_if(
    out: Ptr,
    first: Ptr,
    last: Ptr,
    arg: Ptr,
) {
    unsafe {
        set_pointer(
            out,
            scan::find(
                cursor(first),
                cursor(last),
                crate::view::records::connections::ATTACHED.stride,
                |p| crate::testing::test_bridge::test_bridge_dispatch_callback(arg, p),
            ),
        );
    }
}

pub(crate) unsafe extern "C" fn gui_progression_ui_std_any_of(
    first: Ptr,
    last: Ptr,
    arg: Ptr,
) -> bool {
    unsafe {
        scan::any_node(first, last, |p| {
            crate::gui::progression_ui::progression_ui_anonymous_namespace_checkpoint_reward_callback(arg,p)
        })
    }
}

pub(crate) unsafe extern "C" fn online_campaign_difficulty_std_any_of(
    first: Ptr,
    last: Ptr,
    _arg: Ptr,
) -> bool {
    unsafe {
        scan::find(first, last, 4, |p| {
            crate::online::campaign_difficulty::online_apply_progression_equipment_callback(
                crate::NULL,
                p.cast::<i32>().read(),
            )
        }) != last
    }
}

pub(crate) unsafe extern "C" fn online_friendly_progression_std_any_of(
    first: Ptr,
    last: Ptr,
    _arg: Ptr,
) -> bool {
    unsafe {
        scan::find(first, last, 4, |p| {
            crate::online::friendly_progression::friendly_progression_anonymous_namespace_player_stats_callback(crate::NULL,p.cast::<i32>().read())
        }) != last
    }
}

pub(crate) unsafe extern "C" fn online_friendly_progression_std_any_of_2(
    first: Ptr,
    last: Ptr,
    _arg: Ptr,
) -> bool {
    unsafe {
        scan::any_node(first, last, |p| {
            crate::online::friendly_progression::friendly_progression_restore_callback(
                crate::NULL,
                p,
            )
        })
    }
}

pub(crate) unsafe extern "C" fn online_match_score_std_any_of(
    first: Ptr,
    last: Ptr,
    arg: Ptr,
) -> bool {
    unsafe {
        scan::find(
            cursor(first),
            cursor(last),
            crate::view::records::online::BLADES.stride,
            |p| crate::online::match_score::match_score_anonymous_namespace_blades_callback(arg, p),
        ) != cursor(last)
    }
}

pub(crate) unsafe extern "C" fn online_match_score_std_any_of_2(
    first: Ptr,
    last: Ptr,
    _arg: Ptr,
) -> bool {
    unsafe {
        scan::find(
            cursor(first),
            cursor(last),
            crate::view::records::online::ZONES.stride,
            |p| {
                crate::online::match_score::match_score_anonymous_namespace_update_objectives_callback(crate::NULL,p)
            },
        ) != cursor(last)
    }
}

pub(crate) unsafe extern "C" fn online_waypoint_hud_std_any_of(
    first: Ptr,
    last: Ptr,
    arg: Ptr,
) -> bool {
    unsafe {
        scan::find(
            cursor(first),
            cursor(last),
            crate::view::records::online::PINS.stride,
            |p| crate::online::waypoint_hud::waypoint_hud_tracks_callback(arg, p),
        ) != cursor(last)
    }
}

pub(crate) unsafe extern "C" fn online_match_score_std_all_of(
    first: Ptr,
    last: Ptr,
    _arg: Ptr,
) -> bool {
    unsafe {
        !(scan::find(
            cursor(first),
            cursor(last),
            crate::view::records::WORD.stride,
            |p| {
                !crate::online::match_score::match_score_anonymous_namespace_score_defeat_callback(
                    crate::NULL,
                    p.cast::<i32>().read(),
                )
            },
        ) != cursor(last))
    }
}

pub(crate) unsafe extern "C" fn user_input_input_std_all_of(
    first: Ptr,
    last: Ptr,
    _arg: Ptr,
) -> bool {
    unsafe {
        !(scan::find(cursor(first), cursor(last), 1, |p| {
            !(crate::user_input::input::anonymous_namespace_is_player_gamepad_category_callback(
                crate::NULL,
                p.read(),
            ) != 0)
        }) != cursor(last))
    }
}

pub(crate) unsafe extern "C" fn online_friendly_progression_std_none_of(
    first: Ptr,
    last: Ptr,
    arg: Ptr,
) -> bool {
    unsafe {
        !(scan::any_node(first, last, |p| {
            crate::online::friendly_progression::friendly_progression_survival_clear_callback(
                arg, p,
            )
        }))
    }
}

pub(crate) unsafe extern "C" fn online_match_score_std_none_of(
    first: Ptr,
    last: Ptr,
    arg: Ptr,
) -> bool {
    unsafe {
        !(scan::find(
            cursor(first),
            cursor(last),
            crate::view::records::WORD.stride,
            |p| {
                crate::online::match_score::match_score_anonymous_namespace_score_defeat_callback_2(
                    arg,
                    p.cast::<i32>().read(),
                )
            },
        ) != cursor(last))
    }
}

pub(crate) unsafe extern "C" fn online_match_score_std_none_of_2(
    first: Ptr,
    last: Ptr,
    arg: Ptr,
) -> bool {
    unsafe {
        !(scan::find(
            cursor(first),
            cursor(last),
            crate::view::records::online::ZONES.stride,
            |p| {
                crate::online::match_score::match_score_anonymous_namespace_blades_callback_2(
                    arg, p,
                )
            },
        ) != cursor(last))
    }
}

pub(crate) unsafe extern "C" fn online_campaign_difficulty_std_min_element(
    out: Ptr,
    first: Ptr,
    last: Ptr,
    _arg: Ptr,
) {
    unsafe {
        scan::minimum(out, first, last, 8, |a, b| {
            crate::online::campaign_difficulty::anonymous_namespace_hud_profile_callback(
                crate::NULL,
                cursor(a),
                cursor(b),
            )
        });
    }
}

pub(crate) unsafe extern "C" fn online_match_score_std_min_element(
    out: Ptr,
    first: Ptr,
    last: Ptr,
) {
    unsafe {
        scan::minimum(out, first, last, 4, |a, b| {
            a.cast::<i32>().read() < b.cast::<i32>().read()
        });
    }
}

pub(crate) unsafe extern "C" fn online_edit_sync_std_next(out: Ptr, first: Ptr) {
    unsafe {
        set_pointer(out, cursor(first).add(crate::view::records::FIELD.stride));
    }
}

pub(crate) unsafe extern "C" fn online_edit_sync_std_next_2(out: Ptr, first: Ptr) {
    unsafe {
        set_pointer(out, tree::successor(cursor(first)));
    }
}

pub(crate) unsafe extern "C" fn online_online_std_next(out: Ptr, first: Ptr) {
    unsafe {
        set_pointer(out, tree::successor(cursor(first)));
    }
}

pub(crate) unsafe extern "C" fn online_online_std_next_2(out: Ptr, first: Ptr) {
    unsafe {
        set_pointer(out, tree::successor(cursor(first)));
    }
}

pub(crate) unsafe extern "C" fn graphics_frame_timers_std_nth_element(
    first: Ptr,
    middle: Ptr,
    last: Ptr,
) {
    unsafe {
        crate::view::records::WORD.rank(cursor(first), cursor(middle), cursor(last), |a, b| {
            a.cast::<f32>().read() < b.cast::<f32>().read()
        });
    }
}

pub(crate) unsafe extern "C" fn graphics_graphics_std_nth_element(
    first: Ptr,
    middle: Ptr,
    last: Ptr,
) {
    unsafe {
        crate::view::records::WIDE.rank(cursor(first), cursor(middle), cursor(last), |a, b| {
            a.cast::<f64>().read() < b.cast::<f64>().read()
        });
    }
}
