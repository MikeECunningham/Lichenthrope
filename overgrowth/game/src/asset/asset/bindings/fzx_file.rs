// Imports for Asset/Asset/fzx_file. Keep the C ABI signatures in sync with the storage bindings.
use crate::Ptr;

pub(super) use crate::compat::fileio::my_fopen as my_fopen;
pub(super) use crate::memory::allocation::initialize_stack_mem_stack_mem as init_stack_mem;
pub(super) use crate::memory::allocation::stack_mem_ptr as stack_mem_ptr;

pub(super) use crate::text::assign_c as basic_string_assign;
pub(super) use crate::globals::global_alloc;
pub(super) use crate::memory::allocation::destroy_stack_mem_stack_mem as drop_stack_mem;
unsafe extern "C" {
    #[link_name = "fseek"] pub(super) fn fseek(a0: Ptr, a1: i64, a2: i32) -> i32;
    #[link_name = "ftell"] pub(super) fn ftell(a0: Ptr) -> i64;
    #[link_name = "rewind"] pub(super) fn rewind(a0: Ptr);
    #[link_name = "_ZN14StackAllocator5AllocEm"] pub(super) fn stack_allocator_alloc(object: Ptr, a0: u64) -> Ptr;
    #[link_name = "fread"] pub(super) fn fread(a0: Ptr, a1: u64, a2: u64, a3: Ptr) -> u64;
    #[link_name = "fclose"] pub(super) fn fclose(a0: Ptr) -> i32;
}

crate::view::vector::bind!(crate::view::records::geometry::EFFECTS, vector_resize, resize(object: Ptr, a0: u64));
pub(super) use crate::internal::printing::fatal_text as fatal_error;
pub(super) use crate::calls::find_file_path_3 as find_file_path;
pub(super) use crate::math::values::matrix_element as quaternion_at;
