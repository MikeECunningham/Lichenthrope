//! AI/navmeshparameters from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: navmeshparameters.cpp
//      Developer: Wolfire Games LLC
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
//
//
//   Copyright 2022 Wolfire Games LLC
//
//   Licensed under the Apache License, Version 2.0 (the "License");
//   you may not use this file except in compliance with the License.
//   You may obtain a copy of the License at
//
//       http://www.apache.org/licenses/LICENSE-2.0
//
//   Unless required by applicable law or agreed to in writing, software
//   distributed under the License is distributed on an "AS IS" BASIS,
//   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//   See the License for the specific language governing permissions and
//   limitations under the License.
//
//-----------------------------------------------------------------------------

#[rustfmt::skip]
#[path = "bindings/navmeshparameters.rs"]
mod ffi;
use crate::{Ptr, Storage, c_text};

const NAV_MESH_PARAMETERS_GENERATE: usize = 0;
const NAV_MESH_PARAMETERS_M_CELL_SIZE: usize = 4;
const NAV_MESH_PARAMETERS_M_CELL_HEIGHT: usize = 8;
const NAV_MESH_PARAMETERS_M_AGENT_HEIGHT: usize = 12;
const NAV_MESH_PARAMETERS_M_AGENT_RADIUS: usize = 16;
const NAV_MESH_PARAMETERS_M_AGENT_MAX_CLIMB: usize = 20;
const NAV_MESH_PARAMETERS_M_AGENT_MAX_SLOPE: usize = 24;
const FATAL: u32 = 32u32;

// NavMeshParameters::NavMeshParameters
pub(crate) unsafe extern "C" fn initialize_nav_mesh_parameters_nav_mesh_parameters(this: Ptr) {
    unsafe {
        *this.add(NAV_MESH_PARAMETERS_GENERATE).cast::<bool>() = true;
        *this.add(NAV_MESH_PARAMETERS_M_CELL_SIZE).cast::<f32>() = 0.3_f32;
        *this.add(NAV_MESH_PARAMETERS_M_CELL_HEIGHT).cast::<f32>() = 0.2_f32;
        *this.add(NAV_MESH_PARAMETERS_M_AGENT_HEIGHT).cast::<f32>() = 1.7_f32;
        *this.add(NAV_MESH_PARAMETERS_M_AGENT_RADIUS).cast::<f32>() = 0.4_f32;
        *this
            .add(NAV_MESH_PARAMETERS_M_AGENT_MAX_CLIMB)
            .cast::<f32>() = 1.5f32;
        *this
            .add(NAV_MESH_PARAMETERS_M_AGENT_MAX_SLOPE)
            .cast::<f32>() = 60.0f32;
    }
}

// WriteNavMeshParametersToXML
pub(crate) unsafe extern "C" fn write_nav_mesh_parameters_to_xml(nmp: Ptr, elem: Ptr) {
    unsafe {
        if elem.is_null() {
            {
                crate::logging::Line::new(FATAL, b"__", b"navmeshparameters.cpp", 44)
                    .bytes(b"Failed assert \x22elem\x22")
                    .newline();
            }
        }
        if !(4u64.wrapping_mul(7i32 as u64) == 28u64) {
            {
                crate::logging::Line::new(FATAL, b"__", b"navmeshparameters.cpp", 47)
                    .bytes(b"Failed assert \x22sizeof(float) * 7 == sizeof(NavMeshParameters)\x22")
                    .newline();
            }
        }
        ffi::ti_xml_element_set_attribute(
            elem,
            c_text(c"generate"),
            if *nmp.add(NAV_MESH_PARAMETERS_GENERATE).cast::<bool>() {
                c_text(c"true")
            } else {
                c_text(c"false")
            },
        );
        ffi::ti_xml_element_set_double_attribute(
            elem,
            c_text(c"cell_size"),
            *nmp.add(NAV_MESH_PARAMETERS_M_CELL_SIZE).cast::<f32>() as f64,
        );
        ffi::ti_xml_element_set_double_attribute(
            elem,
            c_text(c"cell_height"),
            *nmp.add(NAV_MESH_PARAMETERS_M_CELL_HEIGHT).cast::<f32>() as f64,
        );
        ffi::ti_xml_element_set_double_attribute(
            elem,
            c_text(c"agent_height"),
            *nmp.add(NAV_MESH_PARAMETERS_M_AGENT_HEIGHT).cast::<f32>() as f64,
        );
        ffi::ti_xml_element_set_double_attribute(
            elem,
            c_text(c"agent_radius"),
            *nmp.add(NAV_MESH_PARAMETERS_M_AGENT_RADIUS).cast::<f32>() as f64,
        );
        ffi::ti_xml_element_set_double_attribute(
            elem,
            c_text(c"agent_max_climb"),
            *nmp.add(NAV_MESH_PARAMETERS_M_AGENT_MAX_CLIMB).cast::<f32>() as f64,
        );
        ffi::ti_xml_element_set_double_attribute(
            elem,
            c_text(c"agent_max_slope"),
            *nmp.add(NAV_MESH_PARAMETERS_M_AGENT_MAX_SLOPE).cast::<f32>() as f64,
        );
    }
}

// ReadNavMeshParametersFromXML
pub(crate) unsafe extern "C" fn read_nav_mesh_parameters_from_xml(nmp: Ptr, elem: Ptr) {
    unsafe {
        if elem.is_null() {
            {
                crate::logging::Line::new(FATAL, b"__", b"navmeshparameters.cpp", 59)
                    .bytes(b"Failed assert \x22elem\x22")
                    .newline();
            }
        }
        if !(4u64.wrapping_mul(7i32 as u64) == 28u64) {
            {
                crate::logging::Line::new(FATAL, b"__", b"navmeshparameters.cpp", 62)
                    .bytes(b"Failed assert \x22sizeof(float) * 7 == sizeof(NavMeshParameters)\x22")
                    .newline();
            }
        }
        let generate_value_storage =
            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let generate_value = generate_value_storage.create(|dst| {
            ffi::init_basic_string(dst);
        });
        ffi::ti_xml_element_query_string_attribute(elem, c_text(c"generate"), generate_value);
        if ffi::std_equal(generate_value, c_text(c"false")) {
            *nmp.add(NAV_MESH_PARAMETERS_GENERATE).cast::<bool>() = false;
        } else {
            *nmp.add(NAV_MESH_PARAMETERS_GENERATE).cast::<bool>() = true;
        }
        ffi::ti_xml_element_query_float_attribute(
            elem,
            c_text(c"cell_size"),
            nmp.add(NAV_MESH_PARAMETERS_M_CELL_SIZE),
        );
        ffi::ti_xml_element_query_float_attribute(
            elem,
            c_text(c"cell_height"),
            nmp.add(NAV_MESH_PARAMETERS_M_CELL_HEIGHT),
        );
        ffi::ti_xml_element_query_float_attribute(
            elem,
            c_text(c"agent_height"),
            nmp.add(NAV_MESH_PARAMETERS_M_AGENT_HEIGHT),
        );
        ffi::ti_xml_element_query_float_attribute(
            elem,
            c_text(c"agent_radius"),
            nmp.add(NAV_MESH_PARAMETERS_M_AGENT_RADIUS),
        );
        ffi::ti_xml_element_query_float_attribute(
            elem,
            c_text(c"agent_max_climb"),
            nmp.add(NAV_MESH_PARAMETERS_M_AGENT_MAX_CLIMB),
        );
        ffi::ti_xml_element_query_float_attribute(
            elem,
            c_text(c"agent_max_slope"),
            nmp.add(NAV_MESH_PARAMETERS_M_AGENT_MAX_SLOPE),
        );
    }
}

// HashNavMeshParameters

// adler32 hash
pub(crate) unsafe extern "C" fn hash_nav_mesh_parameters(nmp: Ptr) -> u32 {
    unsafe {
        if !(4u64 == 1u64.wrapping_mul(4i32 as u64)) {
            {
                crate::logging::Line::new(FATAL, b"__", b"navmeshparameters.cpp", 81)
                    .bytes(b"Failed assert \x22sizeof(float) == sizeof(uint8_t) * 4\x22")
                    .newline();
            }
        }
        if !(4u64.wrapping_mul(7i32 as u64) == 28u64) {
            {
                crate::logging::Line::new(FATAL, b"__", b"navmeshparameters.cpp", 83)
                    .bytes(b"Failed assert \x22sizeof(float) * 7 == sizeof(NavMeshParameters)\x22")
                    .newline();
            }
        }
        let mut s1: u32 = 1i32 as u32;
        let mut s2: u32 = 0i32 as u32;
        s1 = (s1.wrapping_add(*nmp.add(NAV_MESH_PARAMETERS_M_CELL_SIZE).cast::<u8>() as u32))
            .wrapping_rem(65521i32 as u32);
        s2 = s2.wrapping_add(s1).wrapping_rem(65521i32 as u32);
        s1 = (s1.wrapping_add(
            *nmp.add(NAV_MESH_PARAMETERS_M_CELL_SIZE)
                .wrapping_add(1)
                .cast::<u8>() as u32,
        ))
        .wrapping_rem(65521i32 as u32);
        s2 = s2.wrapping_add(s1).wrapping_rem(65521i32 as u32);
        s1 = (s1.wrapping_add(
            *nmp.add(NAV_MESH_PARAMETERS_M_CELL_SIZE)
                .wrapping_add(2)
                .cast::<u8>() as u32,
        ))
        .wrapping_rem(65521i32 as u32);
        s2 = s2.wrapping_add(s1).wrapping_rem(65521i32 as u32);
        s1 = (s1.wrapping_add(
            *nmp.add(NAV_MESH_PARAMETERS_M_CELL_SIZE)
                .wrapping_add(3)
                .cast::<u8>() as u32,
        ))
        .wrapping_rem(65521i32 as u32);
        s2 = s2.wrapping_add(s1).wrapping_rem(65521i32 as u32);
        s1 = (s1.wrapping_add(*nmp.add(NAV_MESH_PARAMETERS_M_CELL_HEIGHT).cast::<u8>() as u32))
            .wrapping_rem(65521i32 as u32);
        s2 = s2.wrapping_add(s1).wrapping_rem(65521i32 as u32);
        s1 = (s1.wrapping_add(
            *nmp.add(NAV_MESH_PARAMETERS_M_CELL_HEIGHT)
                .wrapping_add(1)
                .cast::<u8>() as u32,
        ))
        .wrapping_rem(65521i32 as u32);
        s2 = s2.wrapping_add(s1).wrapping_rem(65521i32 as u32);
        s1 = (s1.wrapping_add(
            *nmp.add(NAV_MESH_PARAMETERS_M_CELL_HEIGHT)
                .wrapping_add(2)
                .cast::<u8>() as u32,
        ))
        .wrapping_rem(65521i32 as u32);
        s2 = s2.wrapping_add(s1).wrapping_rem(65521i32 as u32);
        s1 = (s1.wrapping_add(
            *nmp.add(NAV_MESH_PARAMETERS_M_CELL_HEIGHT)
                .wrapping_add(3)
                .cast::<u8>() as u32,
        ))
        .wrapping_rem(65521i32 as u32);
        s2 = s2.wrapping_add(s1).wrapping_rem(65521i32 as u32);
        s1 = (s1.wrapping_add(*nmp.add(NAV_MESH_PARAMETERS_M_AGENT_HEIGHT).cast::<u8>() as u32))
            .wrapping_rem(65521i32 as u32);
        s2 = s2.wrapping_add(s1).wrapping_rem(65521i32 as u32);
        s1 = (s1.wrapping_add(
            *nmp.add(NAV_MESH_PARAMETERS_M_AGENT_HEIGHT)
                .wrapping_add(1)
                .cast::<u8>() as u32,
        ))
        .wrapping_rem(65521i32 as u32);
        s2 = s2.wrapping_add(s1).wrapping_rem(65521i32 as u32);
        s1 = (s1.wrapping_add(
            *nmp.add(NAV_MESH_PARAMETERS_M_AGENT_HEIGHT)
                .wrapping_add(2)
                .cast::<u8>() as u32,
        ))
        .wrapping_rem(65521i32 as u32);
        s2 = s2.wrapping_add(s1).wrapping_rem(65521i32 as u32);
        s1 = (s1.wrapping_add(
            *nmp.add(NAV_MESH_PARAMETERS_M_AGENT_HEIGHT)
                .wrapping_add(3)
                .cast::<u8>() as u32,
        ))
        .wrapping_rem(65521i32 as u32);
        s2 = s2.wrapping_add(s1).wrapping_rem(65521i32 as u32);
        s1 = (s1.wrapping_add(*nmp.add(NAV_MESH_PARAMETERS_M_AGENT_RADIUS).cast::<u8>() as u32))
            .wrapping_rem(65521i32 as u32);
        s2 = s2.wrapping_add(s1).wrapping_rem(65521i32 as u32);
        s1 = (s1.wrapping_add(
            *nmp.add(NAV_MESH_PARAMETERS_M_AGENT_RADIUS)
                .wrapping_add(1)
                .cast::<u8>() as u32,
        ))
        .wrapping_rem(65521i32 as u32);
        s2 = s2.wrapping_add(s1).wrapping_rem(65521i32 as u32);
        s1 = (s1.wrapping_add(
            *nmp.add(NAV_MESH_PARAMETERS_M_AGENT_RADIUS)
                .wrapping_add(2)
                .cast::<u8>() as u32,
        ))
        .wrapping_rem(65521i32 as u32);
        s2 = s2.wrapping_add(s1).wrapping_rem(65521i32 as u32);
        s1 = (s1.wrapping_add(
            *nmp.add(NAV_MESH_PARAMETERS_M_AGENT_RADIUS)
                .wrapping_add(3)
                .cast::<u8>() as u32,
        ))
        .wrapping_rem(65521i32 as u32);
        s2 = s2.wrapping_add(s1).wrapping_rem(65521i32 as u32);
        s1 = (s1.wrapping_add(*nmp.add(NAV_MESH_PARAMETERS_M_AGENT_MAX_CLIMB).cast::<u8>() as u32))
            .wrapping_rem(65521i32 as u32);
        s2 = s2.wrapping_add(s1).wrapping_rem(65521i32 as u32);
        s1 = (s1.wrapping_add(
            *nmp.add(NAV_MESH_PARAMETERS_M_AGENT_MAX_CLIMB)
                .wrapping_add(1)
                .cast::<u8>() as u32,
        ))
        .wrapping_rem(65521i32 as u32);
        s2 = s2.wrapping_add(s1).wrapping_rem(65521i32 as u32);
        s1 = (s1.wrapping_add(
            *nmp.add(NAV_MESH_PARAMETERS_M_AGENT_MAX_CLIMB)
                .wrapping_add(2)
                .cast::<u8>() as u32,
        ))
        .wrapping_rem(65521i32 as u32);
        s2 = s2.wrapping_add(s1).wrapping_rem(65521i32 as u32);
        s1 = (s1.wrapping_add(
            *nmp.add(NAV_MESH_PARAMETERS_M_AGENT_MAX_CLIMB)
                .wrapping_add(3)
                .cast::<u8>() as u32,
        ))
        .wrapping_rem(65521i32 as u32);
        s2 = s2.wrapping_add(s1).wrapping_rem(65521i32 as u32);
        s1 = (s1.wrapping_add(*nmp.add(NAV_MESH_PARAMETERS_M_AGENT_MAX_SLOPE).cast::<u8>() as u32))
            .wrapping_rem(65521i32 as u32);
        s2 = s2.wrapping_add(s1).wrapping_rem(65521i32 as u32);
        s1 = (s1.wrapping_add(
            *nmp.add(NAV_MESH_PARAMETERS_M_AGENT_MAX_SLOPE)
                .wrapping_add(1)
                .cast::<u8>() as u32,
        ))
        .wrapping_rem(65521i32 as u32);
        s2 = s2.wrapping_add(s1).wrapping_rem(65521i32 as u32);
        s1 = (s1.wrapping_add(
            *nmp.add(NAV_MESH_PARAMETERS_M_AGENT_MAX_SLOPE)
                .wrapping_add(2)
                .cast::<u8>() as u32,
        ))
        .wrapping_rem(65521i32 as u32);
        s2 = s2.wrapping_add(s1).wrapping_rem(65521i32 as u32);
        s1 = (s1.wrapping_add(
            *nmp.add(NAV_MESH_PARAMETERS_M_AGENT_MAX_SLOPE)
                .wrapping_add(3)
                .cast::<u8>() as u32,
        ))
        .wrapping_rem(65521i32 as u32);
        s2 = s2.wrapping_add(s1).wrapping_rem(65521i32 as u32);
        s2.wrapping_shl(16i32 as u32) | s1
    }
}
