//! The object type extends the reflection queries on asCTypeInfo. Release
//! the referenced functions and properties before destroying the backing
//! arrays. The base owns its name and user-data collection.
use super::*;
use crate::array::{Array, DataType};
use crate::as_typeinfo::lifetime as base;

const OFFSETS: usize = 216;
unsafe fn fields(this: Ptr) {
    unsafe {
        this.cast::<*const ()>().write(VIRTUALS);
        // The sixteen plain behavior ids precede the two overload lists.
        this.add(AS_C_OBJECT_TYPE_BEH)
            .write_bytes(0, AS_S_TYPE_BEHAVIOUR_FACTORIES);
        for offset in [
            AS_C_OBJECT_TYPE_PROPERTIES,
            AS_C_OBJECT_TYPE_METHODS,
            AS_C_OBJECT_TYPE_INTERFACES,
            OFFSETS,
            AS_C_OBJECT_TYPE_VIRTUAL_FUNCTION_TABLE,
            AS_C_OBJECT_TYPE_CHILD_FUNC_DEFS,
            AS_C_OBJECT_TYPE_BEH + AS_S_TYPE_BEHAVIOUR_FACTORIES,
            AS_C_OBJECT_TYPE_BEH + AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS,
            AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES,
        ] {
            array::init(this.add(offset));
        }
    }
}
crate::class::derived_class!("13asCObjectType","11asCTypeInfo"; @table 45, {
    let mut slots = base::METHODS;
    slots[8]=as_c_object_type_get_base_type as *const ();
    slots[9]=as_c_object_type_derives_from as *const ();
    slots[13]=as_c_object_type_get_sub_type_id as *const ();
    slots[14]=as_c_object_type_get_sub_type as *const ();
    slots[15]=as_c_object_type_get_sub_type_count as *const ();
    slots[16]=as_c_object_type_get_interface_count as *const ();
    slots[17]=as_c_object_type_get_interface as *const ();
    slots[18]=as_c_object_type_implements as *const ();
    slots[19]=as_c_object_type_get_factory_count as *const ();
    slots[20]=as_c_object_type_get_factory_by_index as *const ();
    slots[21]=as_c_object_type_get_factory_by_decl as *const ();
    slots[22]=as_c_object_type_get_method_count as *const ();
    slots[23]=as_c_object_type_get_method_by_index as *const ();
    slots[24]=as_c_object_type_get_method_by_name as *const ();
    slots[25]=as_c_object_type_get_method_by_decl as *const ();
    slots[26]=as_c_object_type_get_property_count as *const ();
    slots[27]=as_c_object_type_get_property as *const ();
    slots[28]=as_c_object_type_get_property_declaration as *const ();
    slots[29]=as_c_object_type_get_behaviour_count as *const ();
    slots[30]=as_c_object_type_get_behaviour_by_index as *const ();
    slots[31]=as_c_object_type_get_child_funcdef_count as *const ();
    slots[32]=as_c_object_type_get_child_funcdef as *const ();
    slots[40]=drop_members as *const ();
    slots[41]=delete as *const ();
    slots[44]=as_c_object_type_destroy_internal as *const ();
    slots
});
#[unsafe(export_name = "_ZN13asCObjectTypeC1Ev")]
pub(crate) unsafe extern "C" fn new(this: Ptr) {
    unsafe {
        base::new(this);
        fields(this);
        initialize_as_c_object_type_as_c_object_type(this);
    }
}
#[unsafe(export_name = "_ZN13asCObjectTypeC2Ev")]
unsafe extern "C" fn new_base(this: Ptr) {
    unsafe { new(this) }
}
#[unsafe(export_name = "_ZN13asCObjectTypeC1EP15asCScriptEngine")]
pub(crate) unsafe extern "C" fn create(this: Ptr, engine: Ptr) {
    unsafe {
        base::create(this, engine);
        fields(this);
        initialize_as_c_object_type_as_c_object_type_2(this, engine);
    }
}
#[unsafe(export_name = "_ZN13asCObjectTypeC2EP15asCScriptEngine")]
unsafe extern "C" fn create_base(this: Ptr, engine: Ptr) {
    unsafe { create(this, engine) }
}
#[unsafe(export_name = "_ZN13asCObjectTypeD1Ev")]
pub(crate) unsafe extern "C" fn drop_members(this: Ptr) {
    unsafe {
        this.cast::<*const ()>().write(VIRTUALS);
        destroy_as_c_object_type_as_c_object_type(this);
        Array::<DataType>::destroy(this.add(AS_C_OBJECT_TYPE_TEMPLATE_SUB_TYPES));
        Array::<i32>::destroy(this.add(AS_C_OBJECT_TYPE_BEH + AS_S_TYPE_BEHAVIOUR_CONSTRUCTORS));
        Array::<i32>::destroy(this.add(AS_C_OBJECT_TYPE_BEH + AS_S_TYPE_BEHAVIOUR_FACTORIES));
        Array::<Ptr>::destroy(this.add(AS_C_OBJECT_TYPE_CHILD_FUNC_DEFS));
        Array::<Ptr>::destroy(this.add(AS_C_OBJECT_TYPE_VIRTUAL_FUNCTION_TABLE));
        Array::<u32>::destroy(this.add(OFFSETS));
        Array::<Ptr>::destroy(this.add(AS_C_OBJECT_TYPE_INTERFACES));
        Array::<i32>::destroy(this.add(AS_C_OBJECT_TYPE_METHODS));
        Array::<Ptr>::destroy(this.add(AS_C_OBJECT_TYPE_PROPERTIES));
        base::drop_members(this);
    }
}
#[unsafe(export_name = "_ZN13asCObjectTypeD2Ev")]
unsafe extern "C" fn drop_base(this: Ptr) {
    unsafe { drop_members(this) }
}
#[unsafe(export_name = "_ZN13asCObjectTypeD0Ev")]
unsafe extern "C" fn delete(this: Ptr) {
    unsafe {
        drop_members(this);
        crate::interfaces::delete(this, 488);
    }
}
