//! Comparison and lifetime policies for shared game arrays.
use super::{cursor, tree::lookup::bytes};
use crate::Ptr;

unsafe fn pixels(r: Ptr) -> i32 {
    unsafe {
        r.cast::<i32>()
            .read()
            .wrapping_mul(r.add(4).cast::<i32>().read())
    }
}

#[repr(C)]
struct Pair<A, B>(A, B);
unsafe fn pair<A: PartialOrd, B: PartialOrd>(a: Ptr, b: Ptr) -> bool {
    unsafe {
        let a = &*a.cast::<Pair<A, B>>();
        let b = &*b.cast::<Pair<A, B>>();
        match a.0.partial_cmp(&b.0) {
            Some(std::cmp::Ordering::Less) => true,
            Some(std::cmp::Ordering::Greater) => false,
            _ => a.1 < b.1,
        }
    }
}
pub(crate) unsafe extern "C" fn gui_dimgui_settings_screen_std_sort(
    first: Ptr,
    last: Ptr,
    _context: Ptr,
) {
    unsafe {
        crate::view::records::live::RESOLUTIONS.order(
            cursor(first),
            cursor(last),
            false,
            |a, b| pixels(a) > pixels(b),
        );
    }
}

pub(crate) unsafe extern "C" fn asset_asset_syncedanimation_std_sort(
    first: Ptr,
    last: Ptr,
    ctx: Ptr,
) {
    unsafe {
        crate::view::records::assets::SAMPLES.order(cursor(first), cursor(last), false, |a, b| {
            crate::asset::asset::syncedanimation::blend_coord_sorter_invoke(ctx, a, b)
        });
    }
}

pub(crate) unsafe extern "C" fn editors_map_editor_std_sort(first: Ptr, last: Ptr, ctx: Ptr) {
    unsafe {
        crate::view::records::geometry::COLLISIONS.order(
            cursor(first),
            cursor(last),
            false,
            |a, b| crate::editors::map_editor::collision_compare_invoke(ctx, a, b),
        );
    }
}

pub(crate) unsafe extern "C" fn editors_map_editor_std_sort_2(first: Ptr, last: Ptr, ctx: Ptr) {
    unsafe {
        let compare: unsafe extern "C" fn(Ptr, Ptr) -> bool = std::mem::transmute(ctx);
        crate::view::records::geometry::COLLISION_SORTABLE.order(
            cursor(first),
            cursor(last),
            false,
            |a, b| compare(a, b),
        );
    }
}

pub(crate) unsafe extern "C" fn editors_map_editor_std_sort_3(first: Ptr, last: Ptr, ctx: Ptr) {
    unsafe {
        let compare: unsafe extern "C" fn(Ptr, Ptr) -> bool = std::mem::transmute(ctx);
        crate::view::records::WIDE.order(cursor(first), cursor(last), false, |a, b| {
            compare(a.cast::<Ptr>().read(), b.cast::<Ptr>().read())
        });
    }
}

pub(crate) unsafe extern "C" fn graphics_animationreader_std_sort(
    first: Ptr,
    last: Ptr,
    _context: Ptr,
) {
    unsafe {
        crate::blend::channels::EVENTS.order(cursor(first), cursor(last), false, |a, b| {
            a.add(40).cast::<f32>().read() < b.add(40).cast::<f32>().read()
        });
    }
}

pub(crate) unsafe extern "C" fn graphics_csg_std_sort(first: Ptr, last: Ptr, ctx: Ptr) {
    unsafe {
        let compare: unsafe extern "C" fn(Ptr, Ptr) -> bool = std::mem::transmute(ctx);
        crate::view::records::geometry::TRIANGLE_EDGE.order(
            cursor(first),
            cursor(last),
            false,
            |a, b| compare(a, b),
        );
    }
}

pub(crate) unsafe extern "C" fn graphics_csg_std_sort_2(first: Ptr, last: Ptr) {
    unsafe {
        crate::view::records::WIDE.order(cursor(first), cursor(last), false, |a, b| {
            pair::<i32, i32>(a, b)
        });
    }
}

pub(crate) unsafe extern "C" fn graphics_csg_std_sort_3(first: Ptr, last: Ptr, ctx: Ptr) {
    unsafe {
        let compare: unsafe extern "C" fn(Ptr, Ptr) -> bool = std::mem::transmute(ctx);
        crate::view::records::geometry::VERT_SORTER.order(
            cursor(first),
            cursor(last),
            false,
            |a, b| compare(a, b),
        );
    }
}

pub(crate) unsafe extern "C" fn graphics_csg_std_sort_4(first: Ptr, last: Ptr, ctx: Ptr) {
    unsafe {
        let compare: unsafe extern "C" fn(Ptr, Ptr) -> bool = std::mem::transmute(ctx);
        crate::view::records::geometry::TRI_INTERSECT_INFO.order(
            cursor(first),
            cursor(last),
            false,
            |a, b| compare(a, b),
        );
    }
}

pub(crate) unsafe extern "C" fn graphics_csg_std_sort_5(first: Ptr, last: Ptr) {
    unsafe {
        crate::view::records::PAIR_WORDS.order(cursor(first), cursor(last), false, |a, b| {
            pair::<f64, i32>(a, b)
        });
    }
}

pub(crate) unsafe extern "C" fn graphics_csg_std_sort_6(first: Ptr, last: Ptr) {
    unsafe {
        crate::view::records::geometry::TRIANGLE_POINT.order(
            cursor(first),
            cursor(last),
            false,
            |a, b| crate::graphics::csg::anonymous_namespace_less(a, b),
        );
    }
}

pub(crate) unsafe extern "C" fn graphics_csg_std_sort_7(first: Ptr, last: Ptr) {
    unsafe {
        crate::view::records::geometry::LABELED_EDGE.order(
            cursor(first),
            cursor(last),
            false,
            |a, b| crate::graphics::csg::anonymous_namespace_less_2(a, b),
        );
    }
}

pub(crate) unsafe extern "C" fn graphics_csg_std_sort_8(first: Ptr, last: Ptr) {
    unsafe {
        crate::view::records::geometry::MERGE_DIST.order(
            cursor(first),
            cursor(last),
            false,
            |a, b| crate::graphics::csg::anonymous_namespace_less_3(a, b),
        );
    }
}

pub(crate) unsafe extern "C" fn graphics_frame_timers_std_sort(
    first: Ptr,
    last: Ptr,
    _context: Ptr,
) {
    unsafe {
        crate::view::records::WORD.order(cursor(first), cursor(last), false, |a, b| {
            crate::graphics::frame_timers::frame_timers_anonymous_namespace_close_window_callback(
                crate::NULL,
                a.cast::<i32>().read(),
                b.cast::<i32>().read(),
            )
        });
    }
}

pub(crate) unsafe extern "C" fn graphics_hudimage_std_sort(first: Ptr, last: Ptr, ctx: Ptr) {
    unsafe {
        crate::view::records::attachments::IMAGES.order(
            cursor(first),
            cursor(last),
            false,
            |a, b| crate::graphics::hudimage::hud_image_z_compare_invoke(ctx, a, b),
        );
    }
}

pub(crate) unsafe extern "C" fn graphics_simplify_std_sort_2(first: Ptr, last: Ptr) {
    unsafe {
        crate::view::records::geometry::VERT_SORT.order(
            cursor(first),
            cursor(last),
            false,
            |a, b| crate::graphics::simplify::anonymous_namespace_less_2(a, b),
        );
    }
}

pub(crate) unsafe extern "C" fn graphics_simplify_std_sort_3(first: Ptr, last: Ptr) {
    unsafe {
        crate::view::records::geometry::TEX_SORT.order(
            cursor(first),
            cursor(last),
            false,
            |a, b| crate::graphics::simplify::anonymous_namespace_less(a, b),
        );
    }
}

pub(crate) unsafe extern "C" fn graphics_simplify_std_sort_4(first: Ptr, last: Ptr, ctx: Ptr) {
    unsafe {
        let compare: unsafe extern "C" fn(Ptr, Ptr) -> bool = std::mem::transmute(ctx);
        crate::view::records::geometry::HALF_EDGE.order(
            cursor(first),
            cursor(last),
            false,
            |a, b| compare(a, b),
        );
    }
}

pub(crate) unsafe extern "C" fn gui_dimgui_dimgui_std_sort(first: Ptr, last: Ptr, ctx: Ptr) {
    unsafe {
        let compare: unsafe extern "C" fn(Ptr, Ptr) -> bool = std::mem::transmute(ctx);
        crate::view::records::geometry::VERT_SORTABLE.order(
            cursor(first),
            cursor(last),
            false,
            |a, b| compare(a, b),
        );
    }
}

pub(crate) unsafe extern "C" fn gui_dimgui_dimgui_std_sort_2(first: Ptr, last: Ptr, ctx: Ptr) {
    unsafe {
        let compare: unsafe extern "C" fn(Ptr, Ptr) -> bool = std::mem::transmute(ctx);
        crate::view::records::geometry::EDGE_SORTABLE.order(
            cursor(first),
            cursor(last),
            false,
            |a, b| compare(a, b),
        );
    }
}

pub(crate) unsafe extern "C" fn gui_imui_imui_std_sort(first: Ptr, last: Ptr, ctx: Ptr) {
    unsafe {
        crate::view::records::WIDE.order(cursor(first), cursor(last), false, |a, b| {
            crate::gui::imui::imui::renderable_z_compare_invoke(
                ctx,
                a.cast::<Ptr>().read(),
                b.cast::<Ptr>().read(),
            )
        });
    }
}

pub(crate) unsafe extern "C" fn gui_progression_ui_std_sort(first: Ptr, last: Ptr) {
    unsafe {
        crate::gui::progression_ui::panel::EDGES.order(
            cursor(first),
            cursor(last),
            false,
            |a, b| pair::<f32, f32>(a, b),
        );
    }
}

pub(crate) unsafe extern "C" fn internal_filesystem_std_sort(first: Ptr, last: Ptr, ctx: Ptr) {
    unsafe {
        let compare: unsafe extern "C" fn(Ptr, Ptr) -> bool = std::mem::transmute(ctx);
        crate::view::records::TEXT.order(cursor(first), cursor(last), false, |a, b| compare(a, b));
    }
}

pub(crate) unsafe extern "C" fn objects_envobject_std_sort(first: Ptr, last: Ptr, ctx: Ptr) {
    unsafe {
        crate::view::records::geometry::DISTANCE_SORTER.order(
            cursor(first),
            cursor(last),
            false,
            |a, b| crate::objects::envobject::distance_sorter_compare_invoke(ctx, a, b),
        );
    }
}

pub(crate) unsafe extern "C" fn objects_riggedobject_std_sort(first: Ptr, last: Ptr, ctx: Ptr) {
    unsafe {
        let compare: unsafe extern "C" fn(Ptr, Ptr) -> bool = std::mem::transmute(ctx);
        crate::view::records::geometry::BONE_INFO.order(
            cursor(first),
            cursor(last),
            false,
            |a, b| compare(a, b),
        );
    }
}

pub(crate) unsafe extern "C" fn online_lobby_std_sort(first: Ptr, last: Ptr, _context: Ptr) {
    unsafe {
        crate::view::records::online::PLAYERS.order(cursor(first), cursor(last), false, |a, b| {
            crate::online::lobby::online_get_local_player_states_callback(crate::NULL, a, b)
        });
    }
}

pub(crate) unsafe extern "C" fn online_lobby_std_sort_2(first: Ptr, last: Ptr, _context: Ptr) {
    unsafe {
        crate::view::records::online::PLAYERS.order(cursor(first), cursor(last), false, |a, b| {
            crate::online::lobby::online_restore_lobby_for_migration_callback(crate::NULL, a, b)
        });
    }
}

pub(crate) unsafe extern "C" fn online_lobby_std_sort_3(first: Ptr, last: Ptr) {
    unsafe {
        crate::view::records::WORD.order(cursor(first), cursor(last), false, |a, b| {
            a.cast::<u32>().read() < b.cast::<u32>().read()
        });
    }
}

pub(crate) unsafe extern "C" fn online_lobby_std_sort_4(first: Ptr, last: Ptr, _context: Ptr) {
    unsafe {
        crate::view::records::online::PLAYERS.order(cursor(first), cursor(last), false, |a, b| {
            crate::online::lobby::online_receive_lobby_control_callback(crate::NULL, a, b)
        });
    }
}

pub(crate) unsafe extern "C" fn online_match_score_std_sort(first: Ptr, last: Ptr, _context: Ptr) {
    unsafe {
        crate::view::records::online::PLAYERS.order(cursor(first), cursor(last), false, |a, b| {
            crate::online::match_score::match_score_anonymous_namespace_set_up_teams_callback(
                crate::NULL,
                a,
                b,
            )
        });
    }
}

pub(crate) unsafe extern "C" fn online_match_score_std_sort_2(first: Ptr, last: Ptr) {
    unsafe {
        crate::view::records::PAIR_WORDS.order(cursor(first), cursor(last), false, |a, b| {
            pair::<f32, u64>(a, b)
        });
    }
}

pub(crate) unsafe extern "C" fn online_match_score_std_sort_3(
    first: Ptr,
    last: Ptr,
    _context: Ptr,
) {
    unsafe {
        crate::view::records::online::PLAYERS.order(cursor(first), cursor(last), false, |a, b| {
            crate::online::match_score::match_score_draw_callback(crate::NULL, a, b)
        });
    }
}

pub(crate) unsafe extern "C" fn online_online_std_sort_5(first: Ptr, last: Ptr) {
    unsafe {
        crate::view::records::WIDE.order(cursor(first), cursor(last), false, |a, b| {
            pair::<f32, i32>(a, b)
        });
    }
}

pub(crate) unsafe extern "C" fn scripting_angelscript_lobby_bindings_std_sort(
    first: Ptr,
    last: Ptr,
    _context: Ptr,
) {
    unsafe {
        crate::view::records::online::PLAYERS.order(cursor(first), cursor(last), false, |a, b| {
            crate::scripting::angelscript::lobby_bindings::anonymous_namespace_players_callback(
                crate::NULL,
                a,
                b,
            )
        });
    }
}

pub(crate) unsafe extern "C" fn sdk_std_sort(first: Ptr, last: Ptr) {
    unsafe {
        crate::view::records::WORD.order(cursor(first), cursor(last), false, |a, b| {
            a.cast::<i32>().read() < b.cast::<i32>().read()
        });
    }
}

pub(crate) unsafe extern "C" fn sdk_std_sort_v2(first: Ptr, last: Ptr) {
    unsafe {
        crate::view::records::TEXT.order(cursor(first), cursor(last), false, |a, b| {
            bytes(a) < bytes(b)
        });
    }
}

pub(crate) unsafe extern "C" fn online_campaign_difficulty_std_stable_sort(
    first: Ptr,
    last: Ptr,
    _context: Ptr,
) {
    unsafe {
        crate::view::records::WIDE.order(cursor(first), cursor(last), true, |a, b| {
            crate::online::campaign_difficulty::online_update_campaign_difficulty_callback_2(
                crate::NULL,
                a.cast::<Ptr>().read(),
                b.cast::<Ptr>().read(),
            )
        });
    }
}

pub(crate) unsafe extern "C" fn online_match_score_std_stable_sort(
    first: Ptr,
    last: Ptr,
    _context: Ptr,
) {
    unsafe {
        crate::view::records::WIDE.order(cursor(first), cursor(last), true, |a, b| {
            crate::online::match_score::match_score_draw_round_scores_callback(crate::NULL, a, b)
        });
    }
}
