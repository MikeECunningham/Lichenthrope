#[path = "../src/version/semantic.rs"]
mod semantic;

#[unsafe(no_mangle)]
pub unsafe extern "C" fn compare(a: *const u8, n: usize, b: *const u8, m: usize) -> i32 {
    unsafe {
        semantic::compare(
            std::slice::from_raw_parts(a, n),
            std::slice::from_raw_parts(b, m),
        ) as i32
    }
}
