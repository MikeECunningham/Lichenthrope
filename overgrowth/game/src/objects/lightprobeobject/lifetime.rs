// SPDX-License-Identifier: Apache-2.0
//! LightProbeObject construction and virtual overrides. See objects/prototype.rs.
use crate::Ptr;

crate::objects::prototype::default_object!("16LightProbeObject", 664, 36;
    27=>super::light_probe_object_initialize,
    36=>super::light_probe_object_dispose,
    38=>super::light_probe_object_get_desc,
    44=>super::light_probe_object_set_script_params,
    49=>super::light_probe_object_set_from_desc,
    68=>super::light_probe_object_moved,
);

unsafe fn setup(this: Ptr) {
    unsafe {
        this.add(656).cast::<Ptr>().write(crate::NULL);
        super::initialize_light_probe_object_light_probe_object(this);
    }
}
unsafe fn cleanup(this: Ptr) {
    unsafe {
        super::destroy_light_probe_object_light_probe_object(this);
    }
}
