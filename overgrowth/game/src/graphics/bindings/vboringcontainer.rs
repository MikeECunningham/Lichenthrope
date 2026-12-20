pub(super) use crate::utility::desktop::report_assertion as sdl_report_assertion;
pub(super) use crate::graphics::vboringcontainer::anonymous_namespace_create_ring as anonymous_namespace_create_ring;
pub(super) use crate::graphics::vboringcontainer::anonymous_namespace_release_oldest as anonymous_namespace_release_oldest;
pub(super) use crate::graphics::vboringcontainer::anonymous_namespace_split_frame as anonymous_namespace_split_frame;
pub(super) use crate::diagnostics::debug_trap as builtin_debugtrap;
// Imports for Graphics/vboringcontainer. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::graphics::vboringcontainer::vbo_ring_container_set_hint as vbo_ring_container_set_hint;
pub(super) use crate::graphics::vboringcontainer::frame_ring_frame as frame_ring_frame;
pub(super) use crate::graphics::graphics::graphics_bind_vbo as graphics_bind_vbo;
pub(super) use crate::graphics::vulkan::vk_gl::vkgl_named_buffer_data as vkgl_named_buffer_data;
pub(super) use crate::graphics::vulkan::vk_gl::vkgl_map_named_buffer_range as vkgl_map_named_buffer_range;
pub(super) use crate::graphics::vulkan::vk_gl::vkgl_unmap_named_buffer as vkgl_unmap_named_buffer;
pub(super) use crate::graphics::vulkan::vk_gl::vkgl_named_buffer_sub_data as vkgl_named_buffer_sub_data;
pub(super) use crate::graphics::vboringcontainer::vbo_ring_container_valid as vbo_ring_container_valid;
pub(super) use crate::graphics::graphics::graphics_unbind_vbo as graphics_unbind_vbo;
pub(super) use crate::graphics::vboringcontainer::vbo_ring_container_dispose as vbo_ring_container_dispose;

pub(super) use crate::runtime::copy as memcpy;
pub(super) use crate::sdk::vector_push_back_v5 as vector_push_back;
pub(super) use crate::graphics::vboringcontainer::frame_ring_allocate as frame_ring_allocate;
pub(super) use crate::services::graphics_instance;
pub(super) use crate::view::iter::different as std_different;
pub(super) use crate::view::owners::clear as vector_clear;
pub(super) use crate::view::deque::begin_iter as deque_begin;
pub(super) use crate::view::deque::end_iter as deque_end;
pub(super) use crate::view::deque_ops::graphics_vboringcontainer_deque_iterator_next as deque_iterator_next;
pub(super) use crate::view::deque::iter_get as deque_iterator_star;
pub(super) use crate::view::deque_ops::graphics_vboringcontainer_deque_clear as deque_clear;
pub(super) use crate::view::deque::empty as deque_empty;
pub(super) use crate::view::deque::front as deque_front;
pub(super) use crate::view::deque_ops::graphics_vboringcontainer_deque_pop_front as deque_pop_front;
pub(super) use crate::view::deque_ops::graphics_vboringcontainer_deque_push_back as deque_push_back;
pub(super) use crate::internal::printing::fatal_text as fatal_error;
pub(super) use crate::globals::use_vulkan as use_vulkan;

crate::globals::local!(global_buffer_size_multipler_offset, i32, 0);
crate::globals::local!(global_ring_buffer, u32, 0);
crate::globals::local!(global_ring_ptr, Ptr, core::ptr::null_mut());
crate::globals::local!(global_ring_size, usize, 0);
crate::globals::local!(global_ring_frame_start, usize, 0);
crate::globals::local!(global_ring_frame, u64, 0);
crate::globals::local!(global_max_ubo_size, i32, -1);
crate::globals::local!(global_ubo_alignment, i32, -1);
pub(super) use crate::view::globals::ring_retired as global_ring_retired;
pub(super) use crate::view::globals::ring_head as global_ring_head;
pub(super) use crate::view::globals::frame_marks as global_ring_marks;
