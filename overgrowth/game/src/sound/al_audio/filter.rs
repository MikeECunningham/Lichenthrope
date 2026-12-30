//! The FIR filter owns one vector of scalar coefficients.
use super::{simple_fir_filter_apply, simple_fir_filter_load};
use crate::{
    Ptr,
    view::{allocations, owners},
};
mod interface {
    use super::*;
    crate::class::root_class!("11AudioFilter";lichenthrope_storage::abstract_method,lichenthrope_storage::abstract_method,complete,delete);
    pub(super) unsafe extern "C" fn complete(p: Ptr) {
        unsafe { p.cast::<*const ()>().write(VIRTUALS) }
    }
    unsafe extern "C" fn delete(p: Ptr) {
        unsafe {
            complete(p);
            allocations::delete_scalar::<8>(p)
        }
    }
}
crate::class::derived_class!("15SimpleFIRFilter", crate::sound::al_audio::filter::interface::INFO;
    simple_fir_filter_load,simple_fir_filter_apply,complete,delete);
pub(crate) unsafe fn create(p: Ptr) {
    unsafe {
        p.cast::<*const ()>().write(VIRTUALS);
        owners::vector(p.add(8));
    }
}
pub(crate) unsafe extern "C" fn complete(p: Ptr) {
    unsafe {
        owners::free(p.add(8));
        interface::complete(p);
    }
}
unsafe extern "C" fn delete(p: Ptr) {
    unsafe {
        complete(p);
        allocations::delete_scalar::<32>(p)
    }
}
