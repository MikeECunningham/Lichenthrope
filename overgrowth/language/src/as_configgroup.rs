//! Altered Rust implementation of AngelScript 2.32 as_configgroup.cpp.
//! Copyright Andreas Jonsson. See ../LICENSE for the original notice.
#![allow(
    unused_mut,
    unused_unsafe,
    unused_labels,
    unused_imports,
    unused_parens,
    unused_variables,
    unused_assignments,
    unused_must_use,
    path_statements
)]
use super::*;
const AS_C_CONFIG_GROUP_REF_COUNT: usize = 24;
const AS_C_CONFIG_GROUP_TYPES: usize = 32;
const AS_C_TYPE_INFO_NAME: usize = 8;
const AS_C_CONFIG_GROUP_REFERENCED_CONFIG_GROUPS: usize = 128;
const AS_C_SCRIPT_FUNCTION_RETURN_TYPE: usize = 96;
const AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES: usize = 120;
const AS_C_TYPE_INFO_FLAGS: usize = 48;
const AS_C_SCRIPT_ENGINE_GENERATED_TEMPLATE_TYPES: usize = 4272;
const AS_C_CONFIG_GROUP_GENERATED_TEMPLATE_INSTANCES: usize = 160;
const AS_C_TYPE_INFO_EXTERNAL_REF_COUNT: usize = 112;
const AS_C_CONFIG_GROUP_GLOBAL_PROPS: usize = 96;
const AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_PROPS: usize = 1208;
const AS_C_CONFIG_GROUP_SCRIPT_FUNCTIONS: usize = 64;
const AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_FUNCS: usize = 1360;
const AS_C_SCRIPT_ENGINE_ALL_REGISTERED_TYPES: usize = 1616;
const AS_C_TYPE_INFO_NAME_SPACE: usize = 32;
const AS_S_MAP_NODE_VALUE: usize = 64;
const AS_C_SCRIPT_ENGINE_DEFAULT_ARRAY_OBJECT_TYPE: usize = 128;
const AS_C_SCRIPT_ENGINE_REGISTERED_TYPE_DEFS: usize = 1144;
const AS_C_SCRIPT_ENGINE_REGISTERED_ENUMS: usize = 1176;
const AS_C_SCRIPT_ENGINE_REGISTERED_TEMPLATE_TYPES: usize = 1544;
const AS_C_SCRIPT_ENGINE_REGISTERED_FUNC_DEFS: usize = 1512;
const AS_C_SCRIPT_ENGINE_REGISTERED_OBJ_TYPES: usize = 1112;
const AS_C_SCRIPT_ENGINE_TEMPLATE_INSTANCE_TYPES: usize = 1736;
const AS_OBJ_TEMPLATE: u32 = 64u32;
const AS_OBJ_TYPEDEF: u32 = 268435456u32;
const AS_OBJ_ENUM: u32 = 67108864u32;
const AS_OBJ_FUNCDEF: u32 = 16777216u32;
mod ffi {
    use super::Ptr;
    unsafe extern "C" {}
}
// asCConfigGroup::asCConfigGroup
unsafe extern "C" fn initialize_as_c_config_group_as_c_config_group(this: Ptr) {
    unsafe {
        *this.add(AS_C_CONFIG_GROUP_REF_COUNT).cast::<i32>() = 0i32;
    }
}

// asCConfigGroup::~asCConfigGroup
unsafe extern "C" fn destroy_as_c_config_group_as_c_config_group(this: Ptr) {
    unsafe {}
}

// asCConfigGroup::AddRef
#[unsafe(export_name = "_ZN14asCConfigGroup6AddRefEv")]
pub(crate) unsafe extern "C" fn as_c_config_group_add_ref(this: Ptr) -> i32 {
    unsafe {
        {
            let place = this.add(AS_C_CONFIG_GROUP_REF_COUNT);
            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
        };
        *this.add(AS_C_CONFIG_GROUP_REF_COUNT).cast::<i32>()
    }
}

// asCConfigGroup::Release
#[unsafe(export_name = "_ZN14asCConfigGroup7ReleaseEv")]
pub(crate) unsafe extern "C" fn as_c_config_group_release(this: Ptr) -> i32 {
    unsafe {
        // Don't delete the object here, the engine will delete the object when ready
        {
            let place = this.add(AS_C_CONFIG_GROUP_REF_COUNT);
            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_sub(1i32);
        };
        *this.add(AS_C_CONFIG_GROUP_REF_COUNT).cast::<i32>()
    }
}

// asCConfigGroup::FindType
#[unsafe(export_name = "_ZN14asCConfigGroup8FindTypeEPKc")]
pub(crate) unsafe extern "C" fn as_c_config_group_find_type(this: Ptr, mut obj: Ptr) -> Ptr {
    unsafe {
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_CONFIG_GROUP_TYPES))) {
                {
                    if (super::as_string::eq_c(
                        (*(array::Array::<Ptr>::at(this.add(AS_C_CONFIG_GROUP_TYPES), n))
                            .cast::<Ptr>())
                        .add(AS_C_TYPE_INFO_NAME),
                        obj,
                    )) {
                        return *(array::Array::<Ptr>::at(this.add(AS_C_CONFIG_GROUP_TYPES), n))
                            .cast::<Ptr>();
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        null_mut::<u8>()
    }
}

// asCConfigGroup::RefConfigGroup
#[unsafe(export_name = "_ZN14asCConfigGroup14RefConfigGroupEPS_")]
pub(crate) unsafe extern "C" fn as_c_config_group_ref_config_group(this: Ptr, mut group: Ptr) {
    unsafe {
        if ((group == this) || group.is_null()) {
            return;
        }
        // Verify if the group is already referenced
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_CONFIG_GROUP_REFERENCED_CONFIG_GROUPS))) {
                {
                    if (*(array::Array::<Ptr>::at(
                        this.add(AS_C_CONFIG_GROUP_REFERENCED_CONFIG_GROUPS),
                        n,
                    ))
                    .cast::<Ptr>()
                        == group)
                    {
                        return;
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        array::Array::<Ptr>::push_last(
            this.add(AS_C_CONFIG_GROUP_REFERENCED_CONFIG_GROUPS),
            (&raw mut group).cast::<u8>(),
        );
        self::as_c_config_group_add_ref(group);
    }
}

// asCConfigGroup::AddReferencesForFunc
#[unsafe(export_name = "_ZN14asCConfigGroup20AddReferencesForFuncEP15asCScriptEngineP17asCScriptFunction")]
pub(crate) unsafe extern "C" fn as_c_config_group_add_references_for_func(
    this: Ptr,
    mut engine: Ptr,
    mut func: Ptr,
) {
    unsafe {
        self::as_c_config_group_add_references_for_type(
            this,
            engine,
            super::as_datatype::info(func.add(AS_C_SCRIPT_FUNCTION_RETURN_TYPE)),
        );
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES))) {
                {
                    self::as_c_config_group_add_references_for_type(
                        this,
                        engine,
                        super::as_datatype::info(array::Array::<array::DataType>::at(
                            func.add(AS_C_SCRIPT_FUNCTION_PARAMETER_TYPES),
                            n,
                        )),
                    );
                }
                n = n.wrapping_add(1u32);
            }
        }
    }
}

// asCConfigGroup::AddReferencesForType
#[unsafe(export_name = "_ZN14asCConfigGroup20AddReferencesForTypeEP15asCScriptEngineP11asCTypeInfo")]
pub(crate) unsafe extern "C" fn as_c_config_group_add_references_for_type(
    this: Ptr,
    mut engine: Ptr,
    mut type_value: Ptr,
) {
    unsafe {
        if type_value.is_null() {
            return;
        }
        // Keep reference to other groups
        self::as_c_config_group_ref_config_group(
            this,
            super::as_scriptengine::as_c_script_engine_find_config_group_for_type_info(
                engine, type_value,
            ),
        );
        // Keep track of which generated template instances the config group uses
        if ({
            let mut tmp = std::pin::pin!(Storage::<8>::new(None));
            let mut tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ((((*type_value.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_TEMPLATE) != 0u32)
                && array::Array::<Ptr>::exists(
                    engine.add(AS_C_SCRIPT_ENGINE_GENERATED_TEMPLATE_TYPES),
                    tmp.put(super::as_typeinfo::cast_to_object_type(type_value)),
                ))
                && !(array::Array::<Ptr>::exists(
                    this.add(AS_C_CONFIG_GROUP_GENERATED_TEMPLATE_INSTANCES),
                    tmp_2.put(super::as_typeinfo::cast_to_object_type(type_value)),
                )))
        }) {
            {
                let mut tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                array::Array::<Ptr>::push_last(
                    this.add(AS_C_CONFIG_GROUP_GENERATED_TEMPLATE_INSTANCES),
                    tmp_3.put(super::as_typeinfo::cast_to_object_type(type_value)),
                );
            }
        }
    }
}

// asCConfigGroup::HasLiveObjects
#[unsafe(export_name = "_ZN14asCConfigGroup14HasLiveObjectsEv")]
pub(crate) unsafe extern "C" fn as_c_config_group_has_live_objects(this: Ptr) -> bool {
    unsafe {
        {
            let mut n: u32 = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_CONFIG_GROUP_TYPES))) {
                {
                    if (super::as_atomic::get(
                        (*(array::Array::<Ptr>::at(this.add(AS_C_CONFIG_GROUP_TYPES), n))
                            .cast::<Ptr>())
                        .add(AS_C_TYPE_INFO_EXTERNAL_REF_COUNT),
                    ) != (0i32 as u32))
                    {
                        return true;
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        false
    }
}

// asCConfigGroup::RemoveConfiguration
#[unsafe(export_name = "_ZN14asCConfigGroup19RemoveConfigurationEP15asCScriptEngineb")]
pub(crate) unsafe extern "C" fn as_c_config_group_remove_configuration(
    this: Ptr,
    mut engine: Ptr,
    mut not_used: bool,
) {
    unsafe {
        let mut n: u32 = 0u32;
        // Remove global variables
        {
            n = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_CONFIG_GROUP_GLOBAL_PROPS))) {
                {
                    let mut index: i32 = super::symbols::index(
                        engine.add(AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_PROPS),
                        *(array::Array::<Ptr>::at(this.add(AS_C_CONFIG_GROUP_GLOBAL_PROPS), n))
                            .cast::<Ptr>(),
                    );
                    if (index >= 0i32) {
                        super::as_globalproperty::as_c_global_property_release(
                            *(array::Array::<Ptr>::at(this.add(AS_C_CONFIG_GROUP_GLOBAL_PROPS), n))
                                .cast::<Ptr>(),
                        );
                        // TODO: global: Should compact the registeredGlobalProps array
                        super::symbols::erase::<56, 0>(
                            engine.add(AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_PROPS),
                            (index as u32),
                        );
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        array::Array::<Ptr>::set_length(this.add(AS_C_CONFIG_GROUP_GLOBAL_PROPS), (0i32 as u32));
        // Remove global functions
        {
            n = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_CONFIG_GROUP_SCRIPT_FUNCTIONS))) {
                {
                    let mut index_2: i32 = super::symbols::index(
                        engine.add(AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_FUNCS),
                        *(array::Array::<Ptr>::at(this.add(AS_C_CONFIG_GROUP_SCRIPT_FUNCTIONS), n))
                            .cast::<Ptr>(),
                    );
                    if (index_2 >= 0i32) {
                        super::symbols::erase::<280, 72>(
                            engine.add(AS_C_SCRIPT_ENGINE_REGISTERED_GLOBAL_FUNCS),
                            (index_2 as u32),
                        );
                    }
                    super::as_scriptfunction::as_c_script_function_release_internal(
                        *(array::Array::<Ptr>::at(this.add(AS_C_CONFIG_GROUP_SCRIPT_FUNCTIONS), n))
                            .cast::<Ptr>(),
                    );
                }
                n = n.wrapping_add(1u32);
            }
        }
        array::Array::<Ptr>::set_length(
            this.add(AS_C_CONFIG_GROUP_SCRIPT_FUNCTIONS),
            (0i32 as u32),
        );
        // Remove behaviours and members of object types
        {
            n = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_CONFIG_GROUP_TYPES))) {
                {
                    let mut obj: Ptr = super::as_typeinfo::cast_to_object_type(
                        *(array::Array::<Ptr>::at(this.add(AS_C_CONFIG_GROUP_TYPES), n))
                            .cast::<Ptr>(),
                    );
                    if (!obj.is_null()) {
                        super::as_objecttype::as_c_object_type_release_all_functions(obj);
                    }
                }
                n = n.wrapping_add(1u32);
            }
        }
        // Remove object types (skip this if it is possible other groups are still using the types)
        if (!not_used) {
            {
                n = array::get_length(this.add(AS_C_CONFIG_GROUP_TYPES));
                while ({
                    let previous = n;
                    n = n.wrapping_sub(1u32);
                    previous
                } > (0i32 as u32))
                {
                    let mut t: Ptr =
                        *(array::Array::<Ptr>::at(this.add(AS_C_CONFIG_GROUP_TYPES), n))
                            .cast::<Ptr>();
                    let mut cursor: Ptr = null_mut::<u8>();
                    if ({
                        let mut tmp = std::pin::pin!(Storage::<32>::new(Some(
                            super::map::Qualified::destroy
                        )));
                        (super::map::Map::<super::map::Qualified, Ptr>::find(
                            engine.add(AS_C_SCRIPT_ENGINE_ALL_REGISTERED_TYPES),
                            (&raw mut cursor).cast::<u8>(),
                            tmp.create(|dst| {
                                super::map::Qualified::init_pair(
                                    dst,
                                    *t.add(AS_C_TYPE_INFO_NAME_SPACE).cast::<Ptr>(),
                                    t.add(AS_C_TYPE_INFO_NAME),
                                );
                            }),
                        ) && (*cursor.add(AS_S_MAP_NODE_VALUE).cast::<Ptr>() == t))
                    }) {
                        super::map::Map::<super::map::Qualified, Ptr>::erase(
                            engine.add(AS_C_SCRIPT_ENGINE_ALL_REGISTERED_TYPES),
                            cursor,
                        );
                        if (*engine
                            .add(AS_C_SCRIPT_ENGINE_DEFAULT_ARRAY_OBJECT_TYPE)
                            .cast::<Ptr>()
                            == t)
                        {
                            *engine
                                .add(AS_C_SCRIPT_ENGINE_DEFAULT_ARRAY_OBJECT_TYPE)
                                .cast::<Ptr>() = null_mut::<u8>();
                        }
                        if ((*t.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_TYPEDEF) != 0u32) {
                            {
                                let mut tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                                array::Array::<Ptr>::remove_value(
                                    engine.add(AS_C_SCRIPT_ENGINE_REGISTERED_TYPE_DEFS),
                                    tmp_2.put(super::as_typeinfo::cast_to_typedef_type(t)),
                                );
                            }
                        } else {
                            if ((*t.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_ENUM) != 0u32)
                            {
                                {
                                    let mut tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                                    array::Array::<Ptr>::remove_value(
                                        engine.add(AS_C_SCRIPT_ENGINE_REGISTERED_ENUMS),
                                        tmp_3.put(super::as_typeinfo::cast_to_enum_type(t)),
                                    );
                                }
                            } else {
                                if ((*t.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>() & AS_OBJ_TEMPLATE)
                                    != 0u32)
                                {
                                    {
                                        let mut tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                                        array::Array::<Ptr>::remove_value(
                                            engine
                                                .add(AS_C_SCRIPT_ENGINE_REGISTERED_TEMPLATE_TYPES),
                                            tmp_4.put(super::as_typeinfo::cast_to_object_type(t)),
                                        );
                                    }
                                } else {
                                    if ((*t.add(AS_C_TYPE_INFO_FLAGS).cast::<u32>()
                                        & AS_OBJ_FUNCDEF)
                                        != 0u32)
                                    {
                                        {
                                            let mut tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                                            array::Array::<Ptr>::remove_value(
                                                engine.add(AS_C_SCRIPT_ENGINE_REGISTERED_FUNC_DEFS),
                                                tmp_5.put(
                                                    super::as_typeinfo::cast_to_funcdef_type(t),
                                                ),
                                            );
                                        }
                                        super::as_scriptengine::as_c_script_engine_remove_funcdef(
                                            engine,
                                            super::as_typeinfo::cast_to_funcdef_type(t),
                                        );
                                    } else {
                                        {
                                            let mut tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                                            array::Array::<Ptr>::remove_value(
                                                engine.add(AS_C_SCRIPT_ENGINE_REGISTERED_OBJ_TYPES),
                                                tmp_6.put(super::as_typeinfo::cast_to_object_type(
                                                    t,
                                                )),
                                            );
                                        }
                                    }
                                }
                            }
                        }
                        super::dispatch::c_type_info_destroy_internal(t);
                        super::dispatch::c_type_info_release_internal(t);
                    } else {
                        let mut idx: i32 = {
                            let mut tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                            array::Array::<Ptr>::index_of(
                                engine.add(AS_C_SCRIPT_ENGINE_TEMPLATE_INSTANCE_TYPES),
                                tmp_7.put(super::as_typeinfo::cast_to_object_type(t)),
                            )
                        };
                        if (idx >= 0i32) {
                            array::Array::<Ptr>::remove_index_unordered(
                                engine.add(AS_C_SCRIPT_ENGINE_TEMPLATE_INSTANCE_TYPES),
                                (idx as u32),
                            );
                            let mut ot: Ptr = super::as_typeinfo::cast_to_object_type(t);
                            super::dispatch::c_object_type_destroy_internal(ot);
                            super::dispatch::c_type_info_release_internal(ot);
                        }
                    }
                }
            }
            array::Array::<Ptr>::set_length(this.add(AS_C_CONFIG_GROUP_TYPES), (0i32 as u32));
        }
        // Release other config groups
        {
            n = (0i32 as u32);
            while (n < array::get_length(this.add(AS_C_CONFIG_GROUP_REFERENCED_CONFIG_GROUPS))) {
                {
                    {
                        let place = (*(array::Array::<Ptr>::at(
                            this.add(AS_C_CONFIG_GROUP_REFERENCED_CONFIG_GROUPS),
                            n,
                        ))
                        .cast::<Ptr>())
                        .add(AS_C_CONFIG_GROUP_REF_COUNT);
                        *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_sub(1i32);
                    };
                }
                n = n.wrapping_add(1u32);
            }
        }
        array::Array::<Ptr>::set_length(
            this.add(AS_C_CONFIG_GROUP_REFERENCED_CONFIG_GROUPS),
            (0i32 as u32),
        );
    }
}

// asCConfigGroup member lifetime follows declaration order, reversed on destruction.
#[unsafe(export_name = "_ZN14asCConfigGroupC1Ev")]
pub(super) unsafe extern "C" fn construct_as_c_config_group(this: Ptr) {
    unsafe {
        super::as_string::init(this);
        super::array::init(this.add(32));
        super::array::init(this.add(64));
        super::array::init(this.add(96));
        super::array::init(this.add(128));
        super::array::init(this.add(160));
        initialize_as_c_config_group_as_c_config_group(this);
    }
}
#[unsafe(export_name = "_ZN14asCConfigGroupC2Ev")]
unsafe extern "C" fn base_construct_as_c_config_group(this: Ptr) {
    unsafe { construct_as_c_config_group(this) }
}

// asCConfigGroup member lifetime follows declaration order, reversed on destruction.
#[unsafe(export_name = "_ZN14asCConfigGroupD1Ev")]
pub(super) unsafe extern "C" fn dispose_as_c_config_group(this: Ptr) {
    unsafe {
        destroy_as_c_config_group_as_c_config_group(this);
        super::array::Array::<Ptr>::destroy(this.add(160));
        super::array::Array::<Ptr>::destroy(this.add(128));
        super::array::Array::<Ptr>::destroy(this.add(96));
        super::array::Array::<Ptr>::destroy(this.add(64));
        super::array::Array::<Ptr>::destroy(this.add(32));
        super::as_string::destroy(this);
    }
}
#[unsafe(export_name = "_ZN14asCConfigGroupD2Ev")]
unsafe extern "C" fn base_dispose_as_c_config_group(this: Ptr) {
    unsafe { dispose_as_c_config_group(this) }
}
