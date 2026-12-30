//! Generic callbacks borrow the VM argument area and return through
//! either a register or an object pointer. The callback owns neither.
use super::*;

unsafe extern "C-unwind" fn owner(frame: Ptr) -> Ptr {
    unsafe { field(frame, GENERIC_ENGINE) }
}

pub(crate) const METHODS: [*const (); 28] = [
    owner as *const (),
    function as *const (),
    auxiliary as *const (),
    object as *const (),
    receiver_id as *const (),
    count as *const (),
    arg_type as *const (),
    byte as *const (),
    word as *const (),
    dword as *const (),
    qword as *const (),
    single as *const (),
    double as *const (),
    arg_address as *const (),
    arg_object as *const (),
    slot as *const (),
    result_type as *const (),
    ret_byte as *const (),
    ret_word as *const (),
    ret_dword as *const (),
    ret_qword as *const (),
    ret_single as *const (),
    ret_double as *const (),
    return_address as *const (),
    return_object as *const (),
    return_location as *const (),
    drop_members as *const (),
    delete as *const (),
];
crate::class::derived_class!("10asCGeneric", crate::interfaces::generic::INFO; @table 28, METHODS);
pub(crate) unsafe extern "C" fn new(
    this: Ptr,
    engine: Ptr,
    function: Ptr,
    receiver: Ptr,
    stack: Word,
) {
    unsafe {
        this.cast::<*const ()>().write(VIRTUALS);
        this.add(GENERIC_ENGINE).cast::<Ptr>().write(engine);
        this.add(GENERIC_FUNCTION).cast::<Ptr>().write(function);
        this.add(GENERIC_RECEIVER).cast::<Ptr>().write(receiver);
        this.add(GENERIC_STACK).cast::<Word>().write(stack);
        this.add(GENERIC_OBJECT).cast::<Ptr>().write(NULL);
        this.add(GENERIC_VALUE).cast::<u64>().write(0);
    }
}
pub(crate) unsafe extern "C" fn drop_members(this: Ptr) {
    unsafe {
        this.cast::<*const ()>().write(VIRTUALS);
    }
}
unsafe extern "C" fn delete(this: Ptr) {
    unsafe {
        drop_members(this);
        crate::script_vm::lifetime::sdk_delete(this, 56);
    }
}
