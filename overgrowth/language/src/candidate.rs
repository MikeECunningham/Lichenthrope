//! Function traits and overload ranking records for the AngelScript compiler.
use super::Ptr;

#[repr(C)]
#[derive(Clone, Copy)]
struct Candidate {
    function: i32,
    cost: u32,
}

pub(super) unsafe extern "C" fn init(this: Ptr, function: i32, cost: u32) {
    unsafe { this.cast::<Candidate>().write(Candidate { function, cost }) }
}

pub(super) unsafe fn assign(this: Ptr, source: Ptr) -> Ptr {
    unsafe {
        this.cast::<Candidate>()
            .write(source.cast::<Candidate>().read())
    }
    this
}
pub(super) unsafe extern "C" fn init_traits(this: Ptr) {
    unsafe { this.cast::<u32>().write(0) }
}
pub(super) unsafe fn copy_traits(this: Ptr, source: Ptr) -> Ptr {
    unsafe { this.cast::<u32>().write(source.cast::<u32>().read()) }
    this
}
pub(super) unsafe fn test(this: Ptr, flag: u32) -> bool {
    unsafe { this.cast::<u32>().read() & flag != 0 }
}
pub(super) unsafe fn set(this: Ptr, flag: u32, enabled: bool) {
    unsafe {
        let word = this.cast::<u32>();
        let old = word.read();
        word.write(if enabled { old | flag } else { old & !flag });
    }
}
