//! The allocator and cursor operations shared by the translated modules.
//! Calls only borrow their arguments until the returned operation finishes.
use crate::Ptr;
pub(crate) use crate::dispatch::xml::{
    init_ti_xml_handle, ti_xml_attribute_name, ti_xml_attribute_value, ti_xml_base_row,
    ti_xml_document_error, ti_xml_document_error_desc, ti_xml_document_error_row,
    ti_xml_document_load_file, ti_xml_document_load_file_v2, ti_xml_document_parse,
    ti_xml_element_first_attribute, ti_xml_element_query_float_attribute,
    ti_xml_element_query_string_attribute, ti_xml_handle_element, ti_xml_handle_first_child,
    ti_xml_handle_first_child_element, ti_xml_handle_first_child_element_v2,
    ti_xml_handle_first_child_v2, ti_xml_handle_to_element, ti_xml_handle_to_node,
    ti_xml_node_to_element, ti_xml_node_value,
};
pub(crate) mod streams;
pub(crate) use crate::view::release::virtual_first as drop_ti_xml_document;
pub(crate) use streams::*;

pub(crate) unsafe fn text_scalars(output: Ptr, text: Ptr, count: u64) {
    unsafe {
        let last = text.wrapping_add(4 * count as usize);
        crate::view::records::WORD.assign_range(output, text, last);
    }
}

pub(crate) use crate::view::vector::bits::get as bit_reference_as_bool;
pub(crate) use crate::view::vector::bits::set as bit_reference_assign;
crate::view::vector::bind!(crate::view::records::TEXT, drop_vector, free(object: Ptr));
pub(crate) use crate::view::vector::bits::free as drop_vector_v10;
crate::view::vector::bind!(crate::sdk::KEYED, drop_vector_v11, free(object: Ptr));
crate::view::vector::bind!(crate::sdk::STRINGS, drop_vector_v12, free(object: Ptr));
crate::view::vector::bind!(
    crate::view::records::WORD,
    init_vector_v10,
    init_copy(object: Ptr, a0: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::BYTE,
    init_vector_v11,
    init_n(object: Ptr, a0: u64)
);
crate::view::vector::bind!(
    crate::view::records::WORD,
    init_vector_v12,
    init_repeat(object: Ptr, a0: u64, a1: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::WORD,
    init_vector_v13,
    init_n(object: Ptr, a0: u64)
);
crate::view::vector::bind!(
    crate::view::records::WORD,
    init_vector_v14,
    init_copy(object: Ptr, a0: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::TEXT,
    init_vector_v16,
    init_copy(object: Ptr, a0: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::BYTE,
    init_vector_v17,
    init_repeat(object: Ptr, a0: u64, a1: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::WORD,
    init_vector_v19,
    init_copy(object: Ptr, a0: Ptr)
);
pub(crate) use crate::view::vector::bits::init as init_vector_v21;
crate::view::vector::bind!(
    crate::view::records::WORD,
    init_vector_v23,
    init_repeat(object: Ptr, a0: u64, a1: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::BYTE,
    init_vector_v24,
    init_copy(object: Ptr, a0: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::TEXT,
    init_vector_v26,
    init_list(object: Ptr, a0: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::BYTE,
    init_vector_v27,
    init_copy(object: Ptr, a0: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::WORD,
    init_vector_v6,
    init_n(object: Ptr, a0: u64)
);
crate::view::vector::bind!(
    crate::view::records::BYTE,
    init_vector_v9,
    init_n(object: Ptr, a0: u64)
);
crate::view::vector::bind!(
    crate::view::records::WORD,
    vector_assign,
    assign(object: Ptr, a0: Ptr) -> Ptr
);
crate::view::vector::bind!(
    crate::view::records::BYTE,
    vector_assign_v10,
    assign_range(object: Ptr, a0: Ptr, a1: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::BYTE,
    vector_assign_v11,
    assign_range(object: Ptr, a0: Ptr, a1: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::WORD,
    vector_assign_v2,
    assign(object: Ptr, a0: Ptr) -> Ptr
);
crate::view::vector::bind!(
    crate::view::records::TEXT,
    vector_assign_v3,
    assign(object: Ptr, a0: Ptr) -> Ptr
);
crate::view::vector::bind!(
    crate::view::records::BYTE,
    vector_assign_v4,
    assign_repeat(object: Ptr, a0: u64, a1: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::BYTE,
    vector_assign_v5,
    assign(object: Ptr, a0: Ptr) -> Ptr
);
crate::view::vector::bind!(
    crate::view::records::TEXT,
    vector_assign_v6,
    assign_move(object: Ptr, a0: Ptr) -> Ptr
);
crate::view::vector::bind!(
    crate::view::records::WORD,
    vector_assign_v7,
    assign(object: Ptr, a0: Ptr) -> Ptr
);
crate::view::vector::bind!(
    crate::view::records::WORD,
    vector_assign_v8,
    assign_repeat(object: Ptr, a0: u64, a1: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::BYTE,
    vector_assign_v9,
    assign(object: Ptr, a0: Ptr) -> Ptr
);
pub(crate) use crate::view::vector::bits::at as vector_at;
crate::view::vector::bind!(
    crate::view::records::WORD,
    vector_at_v2,
    at(object: Ptr, a0: u64) -> Ptr
);
crate::view::vector::bind!(
    crate::view::records::BYTE,
    vector_at_v3,
    at(object: Ptr, a0: u64) -> Ptr
);
crate::view::vector::bind!(
    crate::view::records::TEXT,
    vector_clear_v4,
    clear(object: Ptr)
);
crate::view::vector::bind!(crate::sdk::NAMED, vector_clear_v8, clear(object: Ptr));
crate::view::vector::construct!(
    crate::view::records::TEXT,
    vector_emplace_back(object: Ptr, a0: Ptr),
    |dst| {
        crate::text::from_c(dst, a0.cast::<Ptr>().read());
    }
);
crate::view::vector::construct!(
    crate::view::records::TEXT,
    vector_emplace_back_v2(object: Ptr, a0: Ptr, a1: Ptr),
    |dst| {
        crate::text::from_bytes(dst, a0.cast::<Ptr>().read(), a1.cast::<u64>().read());
    }
);
crate::view::vector::bind!(
    crate::view::records::WORD,
    vector_erase,
    erase(dst: Ptr, object: Ptr, a0: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::WORD,
    vector_erase_v2,
    erase_range(dst: Ptr, object: Ptr, a0: Ptr, a1: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::BYTE,
    vector_insert,
    insert_range(dst: Ptr, object: Ptr, a0: Ptr, a1: Ptr, a2: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::BYTE,
    vector_insert_v2,
    insert_range(dst: Ptr, object: Ptr, a0: Ptr, a1: Ptr, a2: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::WORD,
    vector_push_back,
    push(object: Ptr, a0: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::WIDE,
    vector_push_back_v10,
    push_move(object: Ptr, a0: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::WIDE,
    vector_push_back_v11,
    push(object: Ptr, a0: Ptr)
);
crate::view::vector::bind!(
    crate::sdk::KEYED,
    vector_push_back_v12,
    push_move(object: Ptr, a0: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::SHORT,
    vector_push_back_v13,
    push_move(object: Ptr, a0: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::WIDE,
    vector_push_back_v14,
    push(object: Ptr, a0: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::BYTE,
    vector_push_back_v15,
    push(object: Ptr, a0: Ptr)
);
crate::view::vector::bind!(
    crate::sdk::NAMED,
    vector_push_back_v16,
    push_move(object: Ptr, a0: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::TEXT,
    vector_push_back_v2,
    push_move(object: Ptr, a0: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::WORD,
    vector_push_back_v3,
    push_move(object: Ptr, a0: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::TEXT,
    vector_push_back_v4,
    push(object: Ptr, a0: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::WORD,
    vector_push_back_v5,
    push(object: Ptr, a0: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::WORD,
    vector_push_back_v6,
    push(object: Ptr, a0: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::WORD,
    vector_push_back_v7,
    push_move(object: Ptr, a0: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::WORD,
    vector_push_back_v8,
    push_move(object: Ptr, a0: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::WIDE,
    vector_push_back_v9,
    push_move(object: Ptr, a0: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::WORD,
    vector_reserve,
    reserve(object: Ptr, a0: u64)
);
crate::view::vector::bind!(
    crate::view::records::WORD,
    vector_reserve_v2,
    reserve(object: Ptr, a0: u64)
);
crate::view::vector::bind!(
    crate::view::records::WIDE,
    vector_reserve_v3,
    reserve(object: Ptr, a0: u64)
);
crate::view::vector::bind!(
    crate::view::records::WORD,
    vector_resize,
    resize(object: Ptr, a0: u64)
);
crate::view::vector::bind!(
    crate::view::records::WORD,
    vector_resize_v2,
    resize(object: Ptr, a0: u64)
);
crate::view::vector::bind!(
    crate::view::records::WORD,
    vector_resize_v3,
    resize(object: Ptr, a0: u64)
);
crate::view::vector::bind!(
    crate::view::records::WORD,
    vector_resize_v4,
    resize_repeat(object: Ptr, a0: u64, a1: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::BYTE,
    vector_resize_v5,
    resize(object: Ptr, a0: u64)
);
crate::view::vector::bind!(
    crate::view::records::BYTE,
    vector_resize_v6,
    resize(object: Ptr, a0: u64)
);
crate::view::vector::bind!(
    crate::view::records::WORD,
    vector_resize_v7,
    resize_repeat(object: Ptr, a0: u64, a1: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::WORD,
    vector_resize_v8,
    resize_repeat(object: Ptr, a0: u64, a1: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::BYTE,
    vector_resize_v9,
    resize_repeat(object: Ptr, a0: u64, a1: Ptr)
);
pub(crate) use crate::view::vector::bits::size as vector_size;

// External callbacks handed to the engine and the script VM by address.

pub(crate) unsafe fn reader_parse(data: Ptr, root: Ptr) -> bool {
    unsafe { parse_document(data, root, true) }
}
pub(crate) use crate::json::jsoncpp::api::advance as value_const_iterator_next;
pub(crate) use crate::json::jsoncpp::api::advance as value_iterator_next;
pub(crate) use crate::json::jsoncpp::api::begin as value_begin;
pub(crate) use crate::json::jsoncpp::api::begin as value_begin_v2;
pub(crate) use crate::json::jsoncpp::api::different as value_iterator_base_different;
pub(crate) use crate::json::jsoncpp::api::end as value_end;
pub(crate) use crate::json::jsoncpp::api::end as value_end_v2;
pub(crate) use crate::json::jsoncpp::api::get_c as value_get;
pub(crate) use crate::json::jsoncpp::api::get_text as value_get_v2;
pub(crate) use crate::json::jsoncpp::api::initialize as init_value;
pub(crate) use crate::json::jsoncpp::api::names as value_get_member_names;
pub(crate) use crate::json::jsoncpp::api::remove_c as value_remove_member;
pub(crate) use crate::json::jsoncpp::reader::parse_document;
pub(crate) use crate::json::jsoncpp::writer::fast as fast_writer_write;
pub(crate) use crate::text::edit::append as std_add_v5;
pub(crate) use crate::text::edit::append_literal as std_add;
pub(crate) use crate::text::edit::combine as std_add_v6;
pub(crate) use crate::text::edit::copy_pair as std_add_v7;
pub(crate) use crate::text::edit::copy_prefix as std_add_v2;
pub(crate) use crate::text::edit::copy_suffix as std_add_v3;
pub(crate) use crate::text::edit::decimal as std_to_string;
pub(crate) use crate::text::edit::decimal as std_to_string_v2;
pub(crate) use crate::text::edit::decimal as std_to_string_v3;
pub(crate) use crate::text::edit::decimal_float as std_to_string_v4;
pub(crate) use crate::text::edit::equal_left_c as std_equal_v3;
pub(crate) use crate::text::edit::insert as basic_string_insert_v2;
pub(crate) use crate::text::edit::insert_c as basic_string_insert;
pub(crate) use crate::text::edit::less as std_less;
pub(crate) use crate::text::edit::pop as basic_string_pop_back;
pub(crate) use crate::text::edit::prepend as std_add_v8;
pub(crate) use crate::text::edit::prepend_literal as std_add_v4;
pub(crate) use crate::text::edit::push as basic_string_push_back;
pub(crate) use crate::text::edit::replace_c as basic_string_replace;
pub(crate) use crate::text::edit::replace_char as std_replace;
pub(crate) use crate::text::edit::resize as basic_string_resize;
pub(crate) use crate::view::sync::atomic_as_bool;
pub(crate) use crate::view::sync::atomic_assign;
pub(crate) use crate::view::sync::atomic_base_as_int as atomic_base_load_v2;
pub(crate) use crate::view::sync::atomic_base_assign;
pub(crate) use crate::view::sync::atomic_base_load;
pub(crate) use crate::view::sync::atomic_base_next;
pub(crate) use crate::view::sync::atomic_exchange;
pub(crate) use crate::view::sync::atomic_load;
pub(crate) use crate::view::sync::drop_lock_guard;
pub(crate) use crate::view::sync::init_lock_guard;
pub(crate) use crate::view::sync::init_mutex;
pub(crate) use crate::view::sync::mutex_lock;
pub(crate) use crate::view::sync::mutex_unlock;
pub(crate) use crate::view::unique::custom as init_unique_ptr;
pub(crate) use crate::view::unique::drop_file as drop_unique_ptr;

pub(crate) const INPUT: i32 = 8;
pub(crate) const BINARY: i32 = 4;

// Value operations shared by the translated script adapters.
pub(crate) unsafe extern "C" fn std_swap(a: Ptr, b: Ptr) {
    unsafe { std::ptr::swap(a.cast::<Ptr>(), b.cast::<Ptr>()) }
}

pub(crate) unsafe fn swap_word(a: Ptr, b: Ptr) {
    // A plain int, unsigned int or float, with no conversion of NaN bits.
    unsafe { std::ptr::swap(a.cast::<u32>(), b.cast::<u32>()) }
}
pub(crate) use swap_word as std_swap_v2;
pub(crate) use swap_word as std_swap_v3;
pub(crate) use swap_word as std_swap_v4;

pub(crate) unsafe fn pair_assign(dst: Ptr, src: Ptr) -> Ptr {
    unsafe {
        std::ptr::copy(src, dst, 8);
    }
    dst
}

pub(crate) unsafe fn std_setprecision(dst: Ptr, value: i32) {
    unsafe { dst.cast::<i32>().write(value) }
}

// fpos<mbstate_t> carries the decoder state, even though tellg/tellp
// offsets and differences only need its first machine word.

use crate::view::nodes::{self as values, Int as IntValue, Pair as ValuePair, Text as TextValue};
pub(crate) const NAMED: crate::view::element::Ops =
    values::elements::<ValuePair<IntValue, TextValue>>();
const KEYED: crate::view::element::Ops = values::elements::<ValuePair<TextValue, IntValue>>();
const STRINGS: crate::view::element::Ops = values::elements::<ValuePair<TextValue, TextValue>>();

pub(crate) use crate::gui::controls::ui_set_item_default_focus as default_focus;
