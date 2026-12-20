//! Initializer-list patterns form linked lists. Duplicate copies one node
//! with no successor. The caller is responsible for copying or joining links.
use super::*;

#[unsafe(export_name = "_ZN18asSListPatternNode9DuplicateEv")]
unsafe extern "C" fn duplicate(this: Ptr) -> Ptr {
    unsafe {
        let out = as_memory::allocate(24);
        if !out.is_null() {
            new(
                out,
                this.add(AS_S_LIST_PATTERN_NODE_TYPE).cast::<u32>().read(),
            );
        }
        out
    }
}
crate::class::root_class!("18asSListPatternNode";
    drop_members,
    delete,
    duplicate);
#[unsafe(export_name = "_ZN18asSListPatternNodeC1E22asEListPatternNodeType")]
pub(crate) unsafe extern "C" fn new(this: Ptr, kind: u32) {
    unsafe {
        this.cast::<*const ()>().write(VIRTUALS);
        this.add(AS_S_LIST_PATTERN_NODE_TYPE)
            .cast::<u32>()
            .write(kind);
        this.add(AS_S_LIST_PATTERN_NODE_NEXT)
            .cast::<Ptr>()
            .write(NULL);
    }
}
#[unsafe(export_name = "_ZN18asSListPatternNodeC2E22asEListPatternNodeType")]
unsafe extern "C" fn new_base(this: Ptr, kind: u32) {
    unsafe { new(this, kind) }
}
#[unsafe(export_name = "_ZN18asSListPatternNodeD1Ev")]
pub(crate) unsafe extern "C" fn drop_members(this: Ptr) {
    unsafe {
        this.cast::<*const ()>().write(VIRTUALS);
    }
}
#[unsafe(export_name = "_ZN18asSListPatternNodeD2Ev")]
unsafe extern "C" fn drop_base(this: Ptr) {
    unsafe { drop_members(this) }
}
#[unsafe(export_name = "_ZN18asSListPatternNodeD0Ev")]
unsafe extern "C" fn delete(this: Ptr) {
    unsafe {
        drop_members(this);
        crate::interfaces::delete(this, 24);
    }
}
pub(crate) mod typed {
    use super::*;
    #[unsafe(export_name = "_ZN26asSListPatternDataTypeNode9DuplicateEv")]
    unsafe extern "C" fn duplicate(this: Ptr) -> Ptr {
        unsafe {
            let out = as_memory::allocate(48);
            if !out.is_null() {
                new(out, this.add(AS_S_LIST_PATTERN_DATA_TYPE_NODE_DATA_TYPE));
            }
            out
        }
    }
    pub(crate) const METHODS: [*const (); 3] = [
        drop_members as *const (),
        delete as *const (),
        duplicate as *const (),
    ];
    crate::class::derived_class!("26asSListPatternDataTypeNode","18asSListPatternNode"; @table 3, METHODS);
    #[unsafe(export_name = "_ZN26asSListPatternDataTypeNodeC1ERK11asCDataType")]
    pub(crate) unsafe extern "C" fn new(this: Ptr, data_type: Ptr) {
        unsafe {
            super::new(this, AS_LPT_TYPE);
            this.cast::<*const ()>().write(VIRTUALS);
            as_datatype::init_from(
                this.add(AS_S_LIST_PATTERN_DATA_TYPE_NODE_DATA_TYPE),
                data_type,
            );
        }
    }
    #[unsafe(export_name = "_ZN26asSListPatternDataTypeNodeC2ERK11asCDataType")]
    unsafe extern "C" fn new_base(this: Ptr, data_type: Ptr) {
        unsafe { new(this, data_type) }
    }
    #[unsafe(export_name = "_ZN26asSListPatternDataTypeNodeD1Ev")]
    pub(crate) unsafe extern "C" fn drop_members(this: Ptr) {
        unsafe {
            this.cast::<*const ()>().write(VIRTUALS);
            as_datatype::destroy(this.add(AS_S_LIST_PATTERN_DATA_TYPE_NODE_DATA_TYPE));
            super::drop_members(this);
        }
    }
    #[unsafe(export_name = "_ZN26asSListPatternDataTypeNodeD2Ev")]
    unsafe extern "C" fn drop_base(this: Ptr) {
        unsafe { drop_members(this) }
    }
    #[unsafe(export_name = "_ZN26asSListPatternDataTypeNodeD0Ev")]
    unsafe extern "C" fn delete(this: Ptr) {
        unsafe {
            drop_members(this);
            crate::interfaces::delete(this, 48);
        }
    }
}
