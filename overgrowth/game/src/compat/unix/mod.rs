#[cfg(unix)]
mod case_index;
#[cfg(unix)]
pub(crate) mod unix_compat;
#[cfg(windows)]
pub(crate) use crate::compat::windows as unix_compat;
pub(crate) mod unix_filepath;
