//! Element policies and predicates for game searches and stable compaction.
use super::{cursor, element::Ops, scan};
use crate::Ptr;
pub(crate) unsafe extern "C" fn xml_parsers_musicxmlparser_std_find(
    out: Ptr,
    first: Ptr,
    last: Ptr,
    arg: Ptr,
) {
    unsafe {
        crate::xml::parsers::musicxmlparser::library::SEGMENTS.find_name(out, first, last, arg);
    }
}

pub(crate) unsafe extern "C" fn xml_parsers_musicxmlparser_std_find_2(
    out: Ptr,
    first: Ptr,
    last: Ptr,
    arg: Ptr,
) {
    unsafe {
        crate::xml::parsers::musicxmlparser::library::SONGS.find_name(out, first, last, arg);
    }
}

pub(crate) unsafe extern "C" fn scripting_angelscript_ascontext_std_remove(
    out: Ptr,
    first: Ptr,
    last: Ptr,
    arg: Ptr,
) {
    unsafe {
        crate::view::records::WIDE.filter(out, first, last, |p| cursor(p) == cursor(arg));
    }
}

pub(crate) unsafe extern "C" fn sdk_std_remove(out: Ptr, first: Ptr, last: Ptr, arg: Ptr) {
    unsafe {
        Ops::plain(4).filter(out, first, last, |p| {
            p.cast::<u32>().read() == arg.cast::<u32>().read()
        });
    }
}

pub(crate) unsafe extern "C" fn editors_map_editor_std_remove_if(
    out: Ptr,
    first: Ptr,
    last: Ptr,
    _arg: Ptr,
) {
    unsafe {
        crate::view::records::FIELD.filter(out, first, last, |p| {
            crate::editors::map_editor::map_editor_create_object_from_host_callback_2(
                crate::NULL,
                p,
            )
        });
    }
}

pub(crate) unsafe extern "C" fn online_campaign_difficulty_std_remove_if(
    out: Ptr,
    first: Ptr,
    last: Ptr,
    _arg: Ptr,
) {
    unsafe {
        crate::view::records::FIELD.filter(out, first, last, |p| {
            crate::online::campaign_difficulty::anonymous_namespace_spawn_callback(crate::NULL, p)
        });
    }
}

pub(crate) unsafe extern "C" fn online_campaign_difficulty_std_remove_if_2(
    out: Ptr,
    first: Ptr,
    last: Ptr,
    _arg: Ptr,
) {
    unsafe {
        crate::view::records::FIELD.filter(out, first, last, |p| {
            crate::online::campaign_difficulty::anonymous_namespace_add_armor_piece_callback(
                crate::NULL,
                p,
            )
        });
    }
}

pub(crate) unsafe extern "C" fn online_campaign_difficulty_std_remove_if_3(
    out: Ptr,
    first: Ptr,
    last: Ptr,
    arg: Ptr,
) {
    unsafe {
        crate::online::campaign_difficulty::equipment::EXTRAS.filter(out, first, last, |p| {
            crate::online::campaign_difficulty::online_update_campaign_difficulty_callback(arg, p)
        });
    }
}

pub(crate) unsafe extern "C" fn online_friendly_progression_std_remove_if(
    out: Ptr,
    first: Ptr,
    last: Ptr,
    _arg: Ptr,
) {
    unsafe {
        crate::online::friendly_progression::state::OFFERS.filter(out,first,last,|p| crate::online::friendly_progression::friendly_progression_anonymous_namespace_catalog_callback(crate::NULL,p));
    }
}

pub(crate) unsafe extern "C" fn online_lobby_std_remove_if(
    out: Ptr,
    first: Ptr,
    last: Ptr,
    arg: Ptr,
) {
    unsafe {
        crate::online::message::ownership::ENVELOPES.filter(out, first, last, |p| {
            crate::online::lobby::online_prepare_return_to_lobby_callback(arg, p)
        });
    }
}

pub(crate) unsafe extern "C" fn online_lobby_std_remove_if_2(
    out: Ptr,
    first: Ptr,
    last: Ptr,
    _arg: Ptr,
) {
    unsafe {
        crate::online::message::ownership::REFS.filter(out, first, last, |p| {
            crate::online::lobby::online_prepare_return_to_lobby_is_level(crate::NULL, p)
        });
    }
}

pub(crate) unsafe extern "C" fn online_online_std_remove_if(
    out: Ptr,
    first: Ptr,
    last: Ptr,
    _arg: Ptr,
) {
    unsafe {
        crate::view::records::FIELD.filter(out, first, last, |p| {
            crate::online::online::online_create_lobby_bot_callback(crate::NULL, p)
        });
    }
}

pub(crate) unsafe extern "C" fn online_online_std_remove_if_2(
    out: Ptr,
    first: Ptr,
    last: Ptr,
    arg: Ptr,
) {
    unsafe {
        crate::online::message::ownership::CHAT.filter(out, first, last, |p| {
            crate::online::online::online_remove_old_chat_messages_callback(arg, p)
        });
    }
}

pub(crate) unsafe extern "C" fn online_online_std_remove_if_3(
    out: Ptr,
    first: Ptr,
    last: Ptr,
    arg: Ptr,
) {
    unsafe {
        Ops::plain(4).filter(out, first, last, |p| {
            crate::online::online::online_coop_checkpoint_callback(arg, p.cast::<i32>().read())
        });
    }
}

pub(crate) unsafe extern "C" fn online_online_std_remove_if_4(
    out: Ptr,
    first: Ptr,
    last: Ptr,
    arg: Ptr,
) {
    unsafe {
        crate::view::records::online::REVIVES.filter(out, first, last, |p| {
            crate::online::online::online_coop_cutscene_update_callback(arg, p)
        });
    }
}

pub(crate) unsafe extern "C" fn xml_lobby_layouts_std_remove_if(
    out: Ptr,
    first: Ptr,
    last: Ptr,
    arg: Ptr,
) {
    unsafe {
        crate::view::records::ENTITY.filter(out, first, last, |p| {
            crate::xml::lobby_layouts::lobby_layouts_anonymous_namespace_filter_callback(arg, p)
        });
    }
}

pub(crate) unsafe extern "C" fn xml_lobby_layouts_std_remove_if_2(
    out: Ptr,
    first: Ptr,
    last: Ptr,
    arg: Ptr,
) {
    unsafe {
        Ops::plain(4).filter(out, first, last, |p| {
            crate::xml::lobby_layouts::lobby_layouts_anonymous_namespace_disconnect_callback(
                arg,
                p.cast::<i32>().read(),
            ) != 0
        });
    }
}

pub(crate) unsafe extern "C" fn xml_lobby_layouts_std_remove_if_3(
    out: Ptr,
    first: Ptr,
    last: Ptr,
    arg: Ptr,
) {
    unsafe {
        crate::view::records::connections::DATA.filter(out, first, last, |p| {
            crate::xml::lobby_layouts::lobby_layouts_anonymous_namespace_disconnect_callback_2(
                arg, p,
            ) != 0
        });
    }
}

pub(crate) unsafe extern "C" fn xml_lobby_layouts_std_remove_if_4(
    out: Ptr,
    first: Ptr,
    last: Ptr,
    _arg: Ptr,
) {
    unsafe {
        crate::view::records::ENTITY.filter(out, first, last, |p| {
            crate::xml::lobby_layouts::lobby_layouts_bare_callback(crate::NULL, p)
        });
    }
}

pub(crate) unsafe extern "C" fn online_campaign_difficulty_std_transform(
    out: Ptr,
    first: Ptr,
    last: Ptr,
    arg: Ptr,
    _closure: Ptr,
) {
    unsafe {
        scan::chars(out, first, last, arg, |b| {
            crate::online::campaign_difficulty::anonymous_namespace_authored_piece_regions_callback(
                crate::NULL,
                b,
            ) as u8
        });
    }
}

pub(crate) unsafe extern "C" fn online_campaign_difficulty_std_transform_2(
    out: Ptr,
    first: Ptr,
    last: Ptr,
    arg: Ptr,
    _closure: Ptr,
) {
    unsafe {
        scan::chars(out, first, last, arg, |b| {
            crate::online::campaign_difficulty::anonymous_namespace_authored_piece_regions_callback_2(crate::NULL,b) as u8
        });
    }
}

pub(crate) unsafe extern "C" fn online_lobby_std_transform(
    out: Ptr,
    first: Ptr,
    last: Ptr,
    arg: Ptr,
    _closure: Ptr,
) {
    unsafe {
        scan::chars(out, first, last, arg, |b| {
            crate::online::lobby::invoke_callback(crate::NULL, b) as u8
        });
    }
}

pub(crate) unsafe extern "C" fn online_message_attach_to_message_std_copy(
    first: Ptr,
    last: Ptr,
    target: Ptr,
) -> Ptr {
    unsafe { Ops::plain(72).copy_to(first, last, target) }
}

pub(crate) unsafe extern "C" fn online_message_attach_to_message_std_copy_2(
    first: Ptr,
    last: Ptr,
    target: Ptr,
) -> Ptr {
    unsafe { Ops::plain(72).copy_to(first, last, target) }
}

pub(crate) unsafe extern "C" fn sound_al_audio_source_std_copy(
    out: Ptr,
    first: Ptr,
    last: Ptr,
    arg: Ptr,
) {
    unsafe {
        crate::view::handles::BUFFERS.back_insert(out, first, last, arg);
    }
}

pub(crate) unsafe extern "C" fn online_lobby_std_count_if(
    first: Ptr,
    last: Ptr,
    _closure: Ptr,
) -> i64 {
    unsafe {
        let mut it = cursor(first);
        let end = cursor(last);
        let mut count = 0;
        while it != end {
            count += i64::from(
                crate::online::lobby::online_allows_solo_cinematics_callback(
                    crate::NULL,
                    it.add(8),
                ),
            );
            it = cursor(it);
        }
        count
    }
}
