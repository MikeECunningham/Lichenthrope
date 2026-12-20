type Ptr = *mut u8;
#[path = "../src/main/scenegraph/membership.rs"]
mod membership;

#[unsafe(no_mangle)]
pub unsafe extern "C" fn detach(object: Ptr, list: Ptr, bounds: Ptr, order: Ptr) -> bool {
    unsafe {
        if bounds.is_null() {
            membership::remove(object, list)
        } else {
            membership::detach(object, list, Some(bounds), (!order.is_null()).then_some(order))
        }
    }
}
