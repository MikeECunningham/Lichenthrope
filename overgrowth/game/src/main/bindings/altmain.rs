pub(super) use crate::internal::printing::stdout_line as printf;
pub(super) use crate::internal::printing::stdout_text as printf_2;
// Imports for Main/altmain. Keep the C ABI signatures in sync with the storage bindings.

pub(super) use crate::compat::platformsetup::set_up_environment as set_up_environment;
pub(super) use crate::compat::platformsetup::dispose_environment as dispose_environment;

pub(super) use crate::text::from_c as init_basic_string;
pub(super) use crate::text::destroy as drop_basic_string;
pub(super) use crate::sdk::std_add_v3 as std_add_2;
pub(super) use crate::text::copy as init_basic_string_3;
unsafe extern "C" {
    #[link_name = "getchar"] pub(super) fn getchar() -> i32;
}
pub(super) use crate::calls::owned::get_temp_dds_path as get_temp_dds_path;
pub(super) use crate::calls::owned::convert_image as convert_image;
