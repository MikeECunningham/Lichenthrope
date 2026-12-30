//! Asset/Asset/skeletonasset from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: skeletonasset.cpp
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
#[path = "bindings/skeletonasset.rs"]
mod ffi;
#[path = "skeletonasset/decoder.rs"]
mod decoder;
use crate::movement::Vec3;
use crate::{NULL, Ptr, Storage, c_text, view};
use decoder::{Error, Rig};

const SKELETON_FILE_DATA_RIGGING_STAGE: usize = 332;
pub(super) const SKELETON_FILE_DATA_POINTS: usize = 0;
pub(super) const SKELETON_FILE_DATA_BONE_ENDS: usize = 24;
pub(super) const SKELETON_FILE_DATA_HIER_PARENTS: usize = 48;
const SKELETON_FILE_DATA_POINT_PARENTS: usize = 72;
pub(super) const SKELETON_FILE_DATA_BONE_PARENTS: usize = 96;
const SKELETON_FILE_DATA_BONE_MASS: usize = 120;
const SKELETON_FILE_DATA_BONE_COM: usize = 144;
pub(super) const SKELETON_FILE_DATA_BONE_MATS: usize = 168;
const SKELETON_FILE_DATA_JOINTS: usize = 192;
pub(super) const SKELETON_FILE_DATA_SIMPLE_IK_BONES: usize = 216;
const SIMPLE_IK_BONE_BONE_ID: usize = 0;
const SIMPLE_IK_BONE_CHAIN_LENGTH: usize = 4;
const SKELETON_FILE_DATA_MODEL_BONE_WEIGHTS: usize = 248;
const SKELETON_FILE_DATA_MODEL_BONE_IDS: usize = 272;
pub(super) const SKELETON_FILE_DATA_SYMMETRY: usize = 296;
const MODEL_VERTICES: usize = 8;
const MODEL_PRECOLLAPSE_VERT_REORDER: usize = 592;
const MODEL_OPTIMIZE_VERT_REORDER: usize = 568;
const MODEL_PRECOLLAPSE_NUM_VERTICES: usize = 616;
pub(super) const SKELETON_FILE_DATA_OLD_MODEL_CENTER: usize = 320;
const MODEL_OLD_CENTER: usize = 624;
const SKELETON_ASSET_SUB_ERROR: usize = 432;
const SKELETON_ASSET_ERROR_STRING: usize = 400;
const SKELETON_ASSET_CHECKSUM: usize = 392;
const SKELETON_ASSET_DATA: usize = 56;
const CONTROL_JOINTS: i32 = 1i32;
const K_DATA_PATHS: u32 = 1u32;
const K_MOD_PATHS: u32 = 4u32;
const MDL_CENTER: u32 = 1u32;

/// Commit only a fully validated, symmetric rig. The input is now entirely
/// independent of the old asset, including optional mass overlays. All twelve
/// vectors own ordinary arrays and the names live in their own flat table.
unsafe fn commit(data: Ptr, rig: &Rig<'_>, old_center: Vec3) {
    unsafe {
        macro_rules! install {
            ($width:literal, $member:ident, $values:expr) => {{
                let dst = data.add($member);
                view::owners::free(dst);
                view::vector::collect_copy::<$width, _>(dst, $values);
            }};
        }
        install!(12, SKELETON_FILE_DATA_POINTS, &rig.points);
        install!(4, SKELETON_FILE_DATA_BONE_ENDS, &rig.ends);
        install!(4, SKELETON_FILE_DATA_HIER_PARENTS, &rig.hierarchy);
        install!(4, SKELETON_FILE_DATA_POINT_PARENTS, &rig.point_parents);
        install!(4, SKELETON_FILE_DATA_BONE_PARENTS, &rig.bone_parents);
        install!(4, SKELETON_FILE_DATA_BONE_MASS, &rig.mass);
        install!(12, SKELETON_FILE_DATA_BONE_COM, &rig.centers);
        install!(64, SKELETON_FILE_DATA_BONE_MATS, &rig.matrices);
        install!(48, SKELETON_FILE_DATA_JOINTS, &rig.joints);
        let chains = data.add(SKELETON_FILE_DATA_SIMPLE_IK_BONES);
        view::flat::mutation::reset_bones(chains);
        for &(name, id, length) in &rig.chains {
            let storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let label = storage
                .create(|p| ffi::init_basic_string(p, name.as_ptr().cast_mut(), name.len() as u64));
            let dst = ffi::flat_hash_map_at(chains, label);
            *dst.add(SIMPLE_IK_BONE_BONE_ID).cast::<i32>() = id;
            *dst.add(SIMPLE_IK_BONE_CHAIN_LENGTH).cast::<i32>() = length;
        }
        install!(16, SKELETON_FILE_DATA_MODEL_BONE_WEIGHTS, &rig.weights);
        install!(16, SKELETON_FILE_DATA_MODEL_BONE_IDS, &rig.ids);
        install!(4, SKELETON_FILE_DATA_SYMMETRY, &rig.symmetry);
        *data.add(SKELETON_FILE_DATA_RIGGING_STAGE).cast::<i32>() = rig.stage;
        *data.add(SKELETON_FILE_DATA_OLD_MODEL_CENTER).cast::<Vec3>() =
            if rig.stage == CONTROL_JOINTS {
                old_center
            } else {
                Vec3::ZERO
            };
    }
}

unsafe fn explain_asymmetry(error: Ptr, rig: &Rig<'_>) {
    unsafe {
        let storage = std::pin::pin!(Storage::<392>::new(Some(ffi::drop_basic_stringstream)));
        let message = storage.create(|p| ffi::init_basic_stringstream(p));
        let stream = message.add(16);
        ffi::std_append(stream, c_text(c" Asymmetrical bones: "));
        let mut separator = false;
        for (index, (&opposite, ends)) in rig
            .symmetry
            .iter()
            .zip(rig.ends.as_chunks::<2>().0)
            .enumerate()
        {
            if opposite != -1 {
                continue;
            }
            if separator {
                ffi::std_append(stream, c_text(c", "));
            }
            separator = true;
            ffi::std_append(stream, c_text(c"bone "));
            ffi::basic_ostream_append(stream, index as u64);
            ffi::std_append(stream, c_text(c" at "));
            let point = |id: i32| {
                std::ptr::from_ref(&rig.points[id as usize])
                    .cast_mut()
                    .cast::<u8>()
            };
            ffi::append(stream, point(ends[0]));
            ffi::std_append(stream, c_text(c", "));
            ffi::append(stream, point(ends[1]));
        }
        let result = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        ffi::basic_string_assign(
            error,
            result.create(|dst| ffi::basic_stringstream_str(dst, message)),
        );
    }
}

// Close the file before decoding, including all short reads and invalid sizes.
unsafe fn read_bytes(file: Ptr) -> Option<Vec<u8>> {
    unsafe {
        let read = || {
            if ffi::fseek(file, 0, 2) != 0 {
                return None;
            }
            let count = ffi::ftell(file);
            if count <= 0 || ffi::fseek(file, 0, 0) != 0 {
                return None;
            }
            let mut bytes = Vec::new();
            bytes.try_reserve_exact(count as usize).ok()?;
            if ffi::fread(bytes.as_mut_ptr(), 1, count as u64, file) != count as u64 {
                return None;
            }
            // The preceding read initialized all bytes.
            bytes.set_len(count as usize);
            Some(bytes)
        };
        let bytes = read();
        ffi::fclose(file);
        bytes
    }
}

unsafe fn read_rig(file: Ptr, model: Ptr, mass: Ptr, data: Ptr, error: Ptr) -> i32 {
    unsafe {
        let Some(bytes) = read_bytes(file) else {
            return Error::Corrupt as i32;
        };
        let source = decoder::Binding {
            original: *model.add(MODEL_PRECOLLAPSE_NUM_VERTICES).cast::<i32>(),
            vertices: view::elements::<12>(model.add(MODEL_VERTICES)).read_slice(),
            collapse: view::elements::<4>(model.add(MODEL_PRECOLLAPSE_VERT_REORDER)).read_slice(),
            optimize: view::elements::<4>(model.add(MODEL_OPTIMIZE_VERT_REORDER)).read_slice(),
            mass: if mass.is_null() {
                &[]
            } else {
                view::elements::<4>(mass).read_slice()
            },
        };
        let rig = match decoder::decode(&bytes, &source) {
            Ok(rig) => rig,
            Err(e) => return e as i32,
        };
        if rig.symmetry.contains(&-1) {
            explain_asymmetry(error, &rig);
            return Error::Asymmetric as i32;
        }
        commit(data, &rig, *model.add(MODEL_OLD_CENTER).cast::<Vec3>());
        0
    }
}

// SkeletonAsset::Load
pub(crate) unsafe extern "C" fn skeleton_asset_load(
    this: Ptr,
    rel_path: Ptr,
    _load_flags: u32,
) -> i32 {
    unsafe {
        let abs_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let abs_path = abs_path_storage.zeroed();
        *this.add(SKELETON_ASSET_SUB_ERROR).cast::<i32>() = 0i32;
        ffi::basic_string_clear(this.add(SKELETON_ASSET_ERROR_STRING));
        if ffi::find_file_path(
            view::characters(rel_path).first,
            abs_path,
            2048i32,
            (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
        ) == 1i32.wrapping_neg()
        {
            return 2i32;
        }
        let doc_storage = std::pin::pin!(Storage::<160>::new(Some(ffi::drop_ti_xml_document)));
        let doc = doc_storage.create(|dst| {
            ffi::init_ti_xml_document(dst, abs_path);
        });
        ffi::ti_xml_document_load_file(doc);
        if ffi::ti_xml_document_error(doc) {
            return 6i32;
        }
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *this.add(SKELETON_ASSET_CHECKSUM).cast::<u16>() = ffi::checksum(tmp.create(|dst| {
                ffi::init_basic_string_2(dst, abs_path);
            }));
        }
        let h_doc_storage = std::pin::pin!(Storage::<8>::new(None));
        let h_doc = h_doc_storage.create(|dst| {
            ffi::init_ti_xml_handle(dst, doc);
        });
        let rig: Ptr = {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::ti_xml_handle_to_element(tmp_2.create(|dst| {
                ffi::ti_xml_handle_first_child_element(dst, h_doc);
            }))
        };
        if (!rig.is_null() && !(ffi::ti_xml_element_attribute(rig, c_text(c"bone_path"))).is_null())
            && !(ffi::ti_xml_element_attribute(rig, c_text(c"model_path"))).is_null()
        {
            let bone_path_storage =
                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let bone_path = bone_path_storage.create(|dst| {
                ffi::init_basic_string_2(
                    dst,
                    ffi::ti_xml_element_attribute(rig, c_text(c"bone_path")),
                );
            });
            ffi::find_file_path(
                view::characters(bone_path).first,
                abs_path,
                2048i32,
                (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
            );
            {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                {
                    let place = this.add(SKELETON_ASSET_CHECKSUM);
                    *place.cast::<u16>() = (*place.cast::<u16>() as i32).wrapping_add(
                        ffi::checksum(tmp_3.create(|dst| {
                            ffi::init_basic_string_2(dst, abs_path);
                        })) as i32,
                    ) as u16;
                };
            }
            let model_path_storage =
                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let model_path = model_path_storage.create(|dst| {
                ffi::init_basic_string_2(
                    dst,
                    ffi::ti_xml_element_attribute(rig, c_text(c"model_path")),
                );
            });
            ffi::find_file_path(
                view::characters(model_path).first,
                abs_path,
                2048i32,
                (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
            );
            {
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                {
                    let place = this.add(SKELETON_ASSET_CHECKSUM);
                    *place.cast::<u16>() = (*place.cast::<u16>() as i32).wrapping_add(
                        ffi::checksum(tmp_4.create(|dst| {
                            ffi::init_basic_string_2(dst, abs_path);
                        })) as i32,
                    ) as u16;
                };
            }
            let mass_path_cstr: Ptr = ffi::ti_xml_element_attribute(rig, c_text(c"mass_path"));
            let mass_path_ref_storage =
                std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
            let mass_path_ref = mass_path_ref_storage.create(|dst| {
                ffi::init_asset_ref(dst);
            });
            if !mass_path_cstr.is_null() {
                {
                    let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_6 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                    ffi::asset_ref_assign(
                        mass_path_ref,
                        tmp_6.create(|dst| {
                            ffi::asset_manager_load_sync(
                                dst,
                                ffi::engine_get_asset_manager(ffi::engine_instance()),
                                tmp_5.create(|dst| {
                                    ffi::init_basic_string_2(dst, mass_path_cstr);
                                }),
                            );
                        }),
                    );
                }
                if !ffi::asset_ref_valid(mass_path_ref) {
                    *this.add(SKELETON_ASSET_SUB_ERROR).cast::<i32>() = 6i32;
                    return 10i32;
                }
                {
                    let place = this.add(SKELETON_ASSET_CHECKSUM);
                    *place.cast::<u16>() = (*place.cast::<u16>() as i32).wrapping_add(
                        ffi::skeleton_asset_checksum(ffi::asset_ref_get(mass_path_ref)) as i32,
                    ) as u16;
                };
            }
            let model_id: i32 =
                ffi::models_load_model(ffi::models_instance(), model_path, MDL_CENTER as i8);
            let model: Ptr = ffi::models_get_model(ffi::models_instance(), model_id);
            ffi::find_file_path(
                view::characters(bone_path).first,
                abs_path,
                2048i32,
                (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
            );
            let file: Ptr = ffi::my_fopen(abs_path, c_text(c"rb"));
            if file.is_null() {
                *this.add(SKELETON_ASSET_SUB_ERROR).cast::<i32>() = 1i32;
                return 10i32;
            }
            let masses: Ptr = if ffi::asset_ref_valid(mass_path_ref) {
                (ffi::skeleton_asset_get_data(ffi::asset_ref_get(mass_path_ref)))
                    .add(SKELETON_FILE_DATA_BONE_MASS)
            } else {
                NULL
            };
            *this.add(SKELETON_ASSET_SUB_ERROR).cast::<i32>() = read_rig(
                file,
                model,
                masses,
                this.add(SKELETON_ASSET_DATA),
                this.add(SKELETON_ASSET_ERROR_STRING),
            );
            if *this.add(SKELETON_ASSET_SUB_ERROR).cast::<i32>() != 0i32 {
                return 5i32;
            }
        } else {
            *this.add(SKELETON_ASSET_SUB_ERROR).cast::<i32>() = 2i32;
            return 8i32;
        }
        0i32
    }
}

// SkeletonAsset::GetLoadErrorString
pub(crate) unsafe extern "C" fn skeleton_asset_get_load_error_string(this: Ptr) -> Ptr {
    unsafe {
        {
            match *this.add(SKELETON_ASSET_SUB_ERROR).cast::<i32>() {
                0i32 => c_text(c""),
                1i32 => c_text(c"Could not find bone_path file from attribute."),
                2i32 => c_text(c"Missing rig node, bone_path or model_path."),
                3i32 => c_text(c"PHXBN skeleton is not symmetrical."),
                4i32 => c_text(c"Skeleton file and model file have different vertex counts."),
                5i32 => c_text(c"Truncated or invalid PHXBN skeleton."),
                6i32 => c_text(c"Missing skeleton mass reference."),
                _ => c_text(c"Undefined error."),
            }
        }
    }
}

// SkeletonAsset::GetLoadErrorStringExtended
pub(crate) unsafe extern "C" fn skeleton_asset_get_load_error_string_extended(this: Ptr) -> Ptr {
    unsafe { view::characters(this.add(SKELETON_ASSET_ERROR_STRING)).first }
}

// SkeletonAsset::Unload
pub(crate) unsafe extern "C" fn skeleton_asset_unload(_this: Ptr) {
    {}
}

// SkeletonAsset::ReportLoad
pub(crate) unsafe extern "C" fn skeleton_asset_report_load(_this: Ptr) {
    {}
}

// SkeletonAsset::SkeletonAsset
pub(crate) unsafe extern "C" fn initialize_skeleton_asset_skeleton_asset(
    this: Ptr,
    _owner: Ptr,
    _asset_id: u32,
) {
    unsafe {
        *this.add(SKELETON_ASSET_SUB_ERROR).cast::<i32>() = 0i32;
    }
}

// SkeletonAsset::GetData
pub(crate) unsafe extern "C" fn skeleton_asset_get_data(this: Ptr) -> Ptr {
    unsafe { this.add(SKELETON_ASSET_DATA) }
}

// SkeletonAsset::NewLoader
pub(crate) unsafe extern "C" fn skeleton_asset_new_loader(_this: Ptr) -> Ptr {
    unsafe { crate::asset::assetloaderbase::skeletonasset() }
}

crate::view::nodes::record!(SkeletonData,336,{
    points:crate::view::nodes::Array<12>,
    ends:crate::view::nodes::Array<4>, hierarchy:crate::view::nodes::Array<4>,
    point_parents:crate::view::nodes::Array<4>, parents:crate::view::nodes::Array<4>,
    mass:crate::view::nodes::Array<4>, centers:crate::view::nodes::Array<12>,
    matrices:crate::view::nodes::Array<64>, joints:crate::view::nodes::Array<48>,
    chains:crate::view::nodes::Chains,
    weights:crate::view::nodes::Array<16>, ids:crate::view::nodes::Array<16>,
    symmetry:crate::view::nodes::Array<4>, center:crate::view::nodes::Point,
    stage:crate::view::nodes::Int,
});
crate::asset::lifetime::asset!(
    "13SkeletonAsset", crate::asset::assetbase::INFO, 440;
    super::skeleton_asset_report_load, super::skeleton_asset_new_loader;
    members {
        56 => super::SkeletonData,
        400 => crate::view::nodes::Text,
    }
    initialize super::initialize_skeleton_asset_skeleton_asset;

);
