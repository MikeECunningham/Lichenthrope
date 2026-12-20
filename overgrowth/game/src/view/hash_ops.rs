//! Per-type hash value construction and destruction. The declarations
//! contain no table lookup, growth, iteration or mutation behavior.
use super::hash::Key;
use super::nodes::{self, Byte, Int, Point, Text, Word};
use crate::Ptr;
macro_rules! bind {
    ($name:ident, $layout:path, ($($p:ident),*) $(-> $ret:ty)? , $op:ident($($arg:expr),*)) => {
        pub(crate) unsafe extern "C" fn $name($($p:Ptr),*) $(-> $ret)? {
            unsafe { ($layout).$op($($arg),*) }
        }
    };
}
bind!(graphics_frame_timers_unordered_map_at_2, nodes::Pair::<Word, Int>::HASH_ACCESS, (table, key) -> Ptr, access(Key::Word, table, key));
bind!(objects_object_unordered_map_at, nodes::Pair::<Int, Word>::HASH_ACCESS, (table, key) -> Ptr, access(Key::Signed, table, key));
bind!(online_edit_sync_unordered_map_at, nodes::Pair::<Int, Text>::HASH_ACCESS, (table, key) -> Ptr, access(Key::Signed, table, key));
bind!(online_edit_sync_unordered_map_at_2, nodes::Pair::<Int, Text>::HASH_ACCESS, (table, key) -> Ptr, access(Key::Signed, table, key));
bind!(online_lobby_unordered_map_at_2, nodes::Pair::<Int, crate::view::records::online::Player>::HASH_ACCESS, (table, key) -> Ptr, access(Key::Unsigned, table, key));
bind!(online_lobby_unordered_map_at_4, nodes::Pair::<Int, Int>::HASH_ACCESS, (table, key) -> Ptr, access(Key::Signed, table, key));
bind!(online_message_player_input_message_unordered_map_at, nodes::Pair::<Int,crate::online::message::ownership::Pending>::HASH_ACCESS, (table, key) -> Ptr, access(Key::Unsigned, table, key));
bind!(online_online_unordered_map_at, nodes::Pair::<Int, Int>::HASH_ACCESS, (table, key) -> Ptr, access(Key::Signed, table, key));
bind!(online_online_unordered_map_at_10, nodes::Pair::<Int, Word>::HASH_ACCESS, (table, key) -> Ptr, access(Key::Signed, table, key));
bind!(online_online_unordered_map_at_11, nodes::Pair::<Int, Point>::HASH_ACCESS, (table, key) -> Ptr, access(Key::Signed, table, key));
bind!(online_online_unordered_map_at_3, nodes::Pair::<Int, crate::view::records::online::Update>::HASH_ACCESS, (table, key) -> Ptr, access(Key::Signed, table, key));
bind!(online_online_unordered_map_at_4, nodes::Pair::<Text, Int>::HASH_ACCESS, (table, key) -> Ptr, access(Key::Text, table, key));
bind!(online_online_unordered_map_at_5, crate::online::stream_values::HISTORY, (table, key) -> Ptr, access(Key::Signed, table, key));
bind!(online_online_unordered_map_at_6, crate::online::stream_values::ENCODED, (table, key) -> Ptr, access(Key::Signed, table, key));
bind!(online_online_unordered_map_at_9, nodes::Pair::<Int, crate::view::records::online::Override>::HASH_ACCESS, (table, key) -> Ptr, access(Key::Signed, table, key));
bind!(scripting_angelscript_ascontext_unordered_map_at_2, nodes::Pair::<Int, Int>::HASH_ACCESS, (table, key) -> Ptr, access(Key::Unsigned, table, key));
bind!(sdk_unordered_map_at, nodes::Pair::<Text, Int>::HASH_ACCESS, (table, key) -> Ptr, access(Key::Text, table, key));
bind!(testing_test_bridge_unordered_map_at_2, nodes::Pair::<Int, crate::view::records::online::Samples>::HASH_ACCESS, (table, key) -> Ptr, access(Key::Signed, table, key));
bind!(
    main_scenegraph_unordered_set_insert,
    nodes::Pair::<Int>::HASH_COPY,
    (dst, table, key),
    add(Key::Signed, dst, table, key)
);
bind!(
    online_online_unordered_set_insert,
    nodes::Pair::<Byte>::HASH_COPY,
    (dst, table, key),
    add(Key::Byte, dst, table, key)
);
bind!(online_lobby_unordered_map_at, nodes::Pair::<Int, crate::view::records::online::Player>::HASH_COPY, (table, key) -> Ptr, checked(Key::Unsigned, table, key));
bind!(online_online_unordered_map_at_7, crate::online::stream_values::ENCODED, (table, key) -> Ptr, checked(Key::Signed, table, key));
bind!(
    online_lobby_unordered_map_clear_4,
    nodes::Pair::<Int, crate::view::records::online::Override>::HASH_COPY,
    (table),
    clear(table)
);
bind!(
    online_edit_sync_unordered_map_clear,
    nodes::Pair::<Int, Text>::HASH_COPY,
    (table),
    clear(table)
);
bind!(
    online_lobby_unordered_map_clear_8,
    nodes::Pair::<Int, Point>::HASH_COPY,
    (table),
    clear(table)
);
bind!(
    online_lobby_unordered_map_clear_9,
    nodes::Pair::<Int, crate::view::records::online::Update>::HASH_COPY,
    (table),
    clear(table)
);
bind!(
    online_lobby_unordered_map_clear_2,
    nodes::Pair::<Int, crate::view::records::online::Player>::HASH_COPY,
    (table),
    clear(table)
);
bind!(
    online_lobby_unordered_map_clear_3,
    nodes::Pair::<Int, crate::online::message::ownership::Pending>::HASH_COPY,
    (table),
    clear(table)
);
bind!(
    sdk_unordered_map_clear,
    nodes::Pair::<Int, Int>::HASH_COPY,
    (table),
    clear(table)
);
bind!(
    online_lobby_unordered_map_clear_6,
    crate::online::stream_values::ENCODED,
    (table),
    clear(table)
);
bind!(
    online_lobby_unordered_map_clear_7,
    crate::online::stream_values::HISTORY,
    (table),
    clear(table)
);
bind!(
    online_online_unordered_set_clear,
    nodes::Pair::<Byte>::HASH_COPY,
    (table),
    clear(table)
);
bind!(
    sdk_unordered_map_clear_v2,
    nodes::Pair::<Int, Word>::HASH_COPY,
    (table),
    clear(table)
);
bind!(
    testing_test_bridge_unordered_map_clear,
    nodes::Pair::<Int, crate::view::records::online::Samples>::HASH_COPY,
    (table),
    clear(table)
);
bind!(online_campaign_difficulty_unordered_map_erase, nodes::Pair::<Int, crate::view::records::online::Override>::HASH_COPY, (table, key) -> u64, erase(Key::Signed, table, key));
bind!(online_edit_sync_unordered_map_erase_2, nodes::Pair::<Int, Text>::HASH_COPY, (table, key) -> u64, erase(Key::Signed, table, key));
bind!(online_lobby_unordered_map_erase, nodes::Pair::<Int, crate::view::records::online::Player>::HASH_COPY, (table, key) -> u64, erase(Key::Unsigned, table, key));
bind!(online_lobby_unordered_map_erase_2, nodes::Pair::<Int,crate::online::message::ownership::Pending>::HASH_COPY, (table, key) -> u64, erase(Key::Unsigned, table, key));
bind!(sdk_unordered_map_erase, nodes::Pair::<Int, Int>::HASH_COPY, (table, key) -> u64, erase(Key::Signed, table, key));
bind!(online_online_unordered_map_erase_3, crate::online::stream_values::ENCODED, (table, key) -> u64, erase(Key::Signed, table, key));
bind!(online_online_unordered_map_erase_4, crate::online::stream_values::HISTORY, (table, key) -> u64, erase(Key::Signed, table, key));
bind!(scripting_angelscript_ascontext_unordered_map_erase, nodes::Pair::<Text, Int>::HASH_COPY, (table, key) -> u64, erase(Key::Text, table, key));
bind!(
    online_online_unordered_map_erase_5,
    nodes::Pair::<Int, crate::view::records::online::Override>::HASH_COPY,
    (dst, table, key),
    erase_at(Key::Signed, dst, table, key)
);
bind!(
    online_edit_sync_unordered_map_erase,
    nodes::Pair::<Int, Text>::HASH_COPY,
    (dst, table, key),
    erase_at(Key::Signed, dst, table, key)
);
bind!(
    online_lobby_unordered_map_erase_4,
    nodes::Pair::<Int, crate::view::records::online::Player>::HASH_COPY,
    (dst, table, key),
    erase_at(Key::Unsigned, dst, table, key)
);
bind!(
    online_online_unordered_map_erase_2,
    nodes::Pair::<Int, Int>::HASH_COPY,
    (dst, table, key),
    erase_at(Key::Signed, dst, table, key)
);
bind!(
    online_edit_sync_drop_unordered_map,
    nodes::Pair::<Int, Text>::HASH_COPY,
    (table),
    release(table)
);
bind!(
    online_lobby_drop_unordered_map,
    nodes::Pair::<Int, Int>::HASH_COPY,
    (table),
    release(table)
);
bind!(online_edit_sync_unordered_map_assign, nodes::Pair::<Int, Text>::HASH_COPY, (table, source) -> Ptr, assign(Key::Signed,table, source));
bind!(
    online_lobby_unordered_map_insert,
    nodes::Pair::<Int, crate::view::records::online::Player>::HASH_COPY,
    (table, start, end),
    range(table, start, end)
);
