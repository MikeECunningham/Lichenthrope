//! Production loader with a probe asset implemented by the C++ oracle.
#![allow(dead_code, unused_imports)]
type Ptr = *mut u8;
const NULL: Ptr = std::ptr::null_mut();
fn c_text(text: &'static std::ffi::CStr) -> Ptr {
    text.as_ptr().cast_mut().cast()
}
#[path = "../src/class.rs"]
mod class;
mod view {
    pub(crate) mod allocations {
        use crate::Ptr;
        unsafe extern "C" {
            #[link_name = "_Znwm"]
            fn allocate(size: usize) -> Ptr;
            #[link_name = "_ZdlPvm"]
            fn release(p: Ptr, size: usize);
        }
        pub(crate) unsafe fn new_scalar<const N: usize>() -> Ptr {
            unsafe {
                let p = allocate(N);
                p.write_bytes(0, N);
                p
            }
        }
        pub(crate) unsafe fn delete_scalar<const N: usize>(p: Ptr) {
            unsafe {
                release(p, N);
            }
        }
    }
}
mod sdk {
    use crate::Ptr;
    unsafe extern "C" {
        pub(crate) fn basic_ostream_append_v3(dst: Ptr, n: f32) -> Ptr;
        pub(crate) fn std_append(dst: Ptr, literal: Ptr) -> Ptr;
    }
}
#[path = "../src/asset/assetloaderbase/step.rs"]
mod step;
#[path = "../src/text.rs"]
mod text;

unsafe extern "C" {
    fn probe_load(asset: Ptr, path: Ptr, flags: u32) -> i32;
    fn probe_unload(asset: Ptr);
    fn probe_detail(asset: Ptr) -> Ptr;
    fn probe_error(asset: Ptr) -> Ptr;
    fn probe_report(asset: Ptr);
}
unsafe fn report(asset: Ptr) {
    unsafe { probe_report(asset) }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn test_loader() -> Ptr {
    static KIND: step::Kind = step::Kind {
        name: c"Probe",
        load: probe_load,
        unload: probe_unload,
        error: probe_error,
        detail: probe_detail,
        report,
    };
    unsafe { step::create(&KIND) }
}
