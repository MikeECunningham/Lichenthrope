//! Allow custom debuggers to intercept commands, reports and formatting.
use crate::Ptr;
dispatch! {
    "debug";
    output[4](message: Ptr);
    commands[3](ctx: Ptr);
    interpret[16](line: Ptr, ctx: Ptr) -> bool;
    location[7](file: Ptr, line: i32);
    function[8](name: Ptr);
    check[17](ctx: Ptr) -> bool;
    points[9]();
    locals[10](ctx: Ptr);
    globals[11](ctx: Ptr);
    members[12](ctx: Ptr);
    stats[13](ctx: Ptr);
    stack[14](ctx: Ptr);
    help[6]();
    print[15](expression: Ptr, ctx: Ptr);
}

// Non-trivial result. Construct at its final address in the caller, since
// a short std::string points into its own inline storage.
pub(crate) unsafe fn format(out: Ptr, obj: Ptr, value: Ptr, ty: u32, depth: i32, engine: Ptr) {
    unsafe {
        let (this, entry) = member!("debug", format, 18).target(obj);
        let call: unsafe extern "C" fn(Ptr, Ptr, Ptr, u32, i32, Ptr) -> Ptr =
            std::mem::transmute(entry);
        call(out, this, value, ty, depth, engine);
    }
}
