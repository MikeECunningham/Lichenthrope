// SPDX-License-Identifier: Apache-2.0
//! Adapted from Wolfire Games' RiggedObject (2022). Both level warmup and a
//! live rig use the same mesh reduction, blend ordering and cache format.
//! No entity, physics world or script context is required for this step.
use super::*;

/// Borrowed level IDs and morph vector, valid for a synchronous build only.
#[derive(Clone, Copy)]
pub(super) struct Binding {
    pub ids: Ptr,
    pub targets: Ptr,
}

pub(super) unsafe fn prepare(
    binding: Binding,
    character: Ptr,
    object: Ptr,
    the_model_id: i32,
    rig_checksum: u16,
    reduction: lod::Request,
) {
    unsafe {
        let mut base = crate::graphics::model::MorphBase::default();
        let morphs: Ptr = ffi::character_get_morphs(character);
        {
            let range1_3: Ptr = morphs;
            let begin1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_3 = begin1_3_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<40>(range1_3).first);
            });
            let end1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_3 = end1_3_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<40>(range1_3).last);
            });
            while view::cursor(begin1_3) != view::cursor(end1_3) {
                {
                    let morph: Ptr = view::cursor(begin1_3);
                    {
                        let mt_storage =
                            std::pin::pin!(Storage::<496>::new(Some(ffi::drop_morph_target)));
                        let mt = mt_storage.create(|dst| {
                            ffi::init_morph_target(dst);
                        });
                        morph_target_load(
                            mt,
                            object.add(OBJECT_FILE_MODEL_NAME),
                            the_model_id,
                            morph.add(MORPH_INFO_LABEL),
                            *morph.add(MORPH_INFO_NUM_STEPS).cast::<i32>(),
                            false,
                            &mut base,
                        );
                        ffi::vector_push_back_7(binding.targets, mt);
                    }
                }
                view::advance_cursor(begin1_3, 40);
            }
        }
        let morph_path: Ptr = ffi::character_get_permanent_morph_path(character);
        if !view::characters(morph_path).is_empty()
            && ffi::file_exists(
                view::characters(morph_path).first,
                (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
            )
        {
            let mt_2_storage = std::pin::pin!(Storage::<496>::new(Some(ffi::drop_morph_target)));
            let mt_2 = mt_2_storage.create(|dst| {
                ffi::init_morph_target(dst);
            });
            morph_target_load(
                mt_2,
                object.add(OBJECT_FILE_MODEL_NAME),
                the_model_id,
                morph_path,
                1i32,
                true,
                &mut base,
            );
            ffi::basic_string_assign_2(mt_2.add(MORPH_TARGET_NAME), c_text(c"permanent"));
            *mt_2.add(MORPH_TARGET_SCRIPT_WEIGHT_WEIGHT).cast::<f32>() = 1.0f32;
            *mt_2.add(MORPH_TARGET_SCRIPT_WEIGHT).cast::<f32>() = 1.0f32;
            ffi::vector_push_back_7(binding.targets, mt_2);
        }
        drop(base);
        if !reduction.cached(binding, rig_checksum) {
            let base_model =
                ffi::models_get_model(ffi::models_instance(), *binding.ids.cast::<i32>());
            if let Some(reduced) = reduction.finish(base_model) {
                let lod = reduced.models.address();
                let bone_info_accumulate_storage =
                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_7)));
                let bone_info_accumulate = bone_info_accumulate_storage.create(|dst| {
                    ffi::init_vector_6(dst);
                });
                let bone_id_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_8)));
                let bone_id = bone_id_storage.create(|dst| {
                    ffi::init_vector_7(dst);
                });
                let bone_weight_storage =
                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_8)));
                let bone_weight = bone_weight_storage.create(|dst| {
                    ffi::init_vector_7(dst);
                });
                {
                    let mut lod_index: i32 = 1i32;
                    while lod_index < 4i32 {
                        {
                            *(array_element::<4>(binding.ids, lod_index as isize)).cast::<i32>() =
                                ffi::models_add_model(ffi::models_instance());
                            let model_2: Ptr = ffi::models_get_model(
                                ffi::models_instance(),
                                *(array_element::<4>(binding.ids, lod_index as isize))
                                    .cast::<i32>(),
                            );
                            let sm_storage =
                                std::pin::pin!(Storage::<144>::new(Some(ffi::drop_simplify_model)));
                            let sm = sm_storage.create(|dst| {
                                ffi::init_simplify_model(
                                    dst,
                                    (array_element::<192>(lod, lod_index as isize))
                                        .add(MORPH_MODEL_MODEL),
                                );
                            });
                            let parent_index = (lod_index - 1) as usize * 24;
                            let vert_parent = reduced.vertices.address().add(parent_index);
                            let tex_parent = reduced.uvs.address().add(parent_index);
                            ffi::vector_clear_2(bone_id);
                            ffi::vector_clear_2(bone_weight);
                            {
                                let tmp_25 = std::pin::pin!(Storage::<16>::new(None));
                                ffi::vector_resize_10(
                                    bone_id,
                                    (view::elements::<4>(sm.add(SIMPLIFY_MODEL_VERTICES)).len())
                                        .wrapping_div(3i32 as u64),
                                    tmp_25.create(|dst| {
                                        (view::Components::<4>::splat(0.0f32)).store(dst);
                                    }),
                                );
                            }
                            {
                                let tmp_26 = std::pin::pin!(Storage::<16>::new(None));
                                ffi::vector_resize_10(
                                    bone_weight,
                                    (view::elements::<4>(sm.add(SIMPLIFY_MODEL_VERTICES)).len())
                                        .wrapping_div(3i32 as u64),
                                    tmp_26.create(|dst| {
                                        (view::Components::<4>::splat(0.0f32)).store(dst);
                                    }),
                                );
                            }
                            {
                                let range4: Ptr = vert_parent;
                                let begin4_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin4 = begin4_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<24>(range4).first);
                                });
                                let end4_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end4 = end4_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<24>(range4).last);
                                });
                                while view::cursor(begin4) != view::cursor(end4) {
                                    {
                                        let parents_2_storage = std::pin::pin!(Storage::<24>::new(
                                            Some(ffi::drop_list)
                                        ));
                                        let parents_2 = parents_2_storage.create(|dst| {
                                            ffi::init_list(dst, view::cursor(begin4));
                                        });
                                        {
                                            let total_storage =
                                                std::pin::pin!(Storage::<12>::new(None));
                                            let total = total_storage.zeroed();
                                            ffi::vector_clear_3(bone_info_accumulate);
                                            {
                                                let range5: Ptr = total;
                                                let mut begin5: Ptr = range5;
                                                let end5: Ptr =
                                                    range5.wrapping_offset((3i64 as isize) * 4);
                                                while begin5 != end5 {
                                                    {
                                                        let j_3: Ptr = begin5;
                                                        {
                                                            *j_3.cast::<f32>() = 0.0f32;
                                                        }
                                                    }
                                                    begin5 =
                                                        begin5.wrapping_offset((1i32 as isize) * 4);
                                                }
                                            }
                                            {
                                                let range5_2: Ptr = parents_2;
                                                let begin5_2_storage =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let begin5_2 = begin5_2_storage.create(|dst| {
                                                    ffi::list_begin_2(dst, range5_2);
                                                });
                                                let end5_2_storage =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let end5_2 = end5_2_storage.create(|dst| {
                                                    ffi::list_end_2(dst, range5_2);
                                                });
                                                while ffi::std_different_4(begin5_2, end5_2) {
                                                    {
                                                        let parent: Ptr =
                                                            ffi::list_iterator_star_2(begin5_2);
                                                        {
                                                            let pr_storage = std::pin::pin!(
                                                                Storage::<8>::new(None)
                                                            );
                                                            let pr = pr_storage.create(|dst| {
                                                                copy_bytes(parent, dst, 8);
                                                            });
                                                            if *pr
                                                                .add(PARENT_RECORD_WEIGHT)
                                                                .cast::<f32>()
                                                                > 0.0f32
                                                            {
                                                                let parent_vert: i32 =
                                                                    *(view::elements::<4>(sm.add(
                                                                        SIMPLIFY_MODEL_OLD_VERT_ID,
                                                                    ))
                                                                    .get(
                                                                        *pr.add(PARENT_RECORD_ID)
                                                                            .cast::<i32>()
                                                                            as u64,
                                                                    ))
                                                                    .cast::<i32>();
                                                                let parent_vert_index: i32 =
                                                                    parent_vert.wrapping_mul(3i32);
                                                                {
                                                                    let mut j_4: i32 = 0i32;
                                                                    while j_4 < 3i32 {
                                                                        {
                                                                            {
                                                                                let place=array_element::<4>(total, j_4 as isize);
                                                                                *place.cast::<f32>() = *place.cast::<f32>() + (*(view::elements::<4>(base_model.add(MODEL_VERTICES)).get(parent_vert_index.wrapping_add(j_4) as u64)).cast::<f32>() * *pr.add(PARENT_RECORD_WEIGHT).cast::<f32>());
                                                                            };
                                                                        }
                                                                        j_4 =
                                                                            j_4.wrapping_add(1i32);
                                                                    }
                                                                }
                                                                {
                                                                    let mut j_5: i32 = 0i32;
                                                                    while j_5 < 4i32 {
                                                                        {
                                                                            let bi_storage = std::pin::pin!(
                                                                                Storage::<8>::new(
                                                                                    None,
                                                                                )
                                                                            );
                                                                            let bi = bi_storage
                                                                                .create(|dst| {
                                                                                    zero_bytes(
                                                                                        dst, 8,
                                                                                    );
                                                                                });
                                                                            *bi.add(BONE_INFO_ID).cast::<i32>() = *((view::elements::<16>(base_model.add(MODEL_BONE_IDS)).get(parent_vert as u64)).wrapping_offset((j_5 as isize).wrapping_mul(4))).cast::<f32>() as i32;
                                                                            *bi.add(BONE_INFO_WEIGHT).cast::<f32>() = *((view::elements::<16>(base_model.add(MODEL_BONE_WEIGHTS)).get(parent_vert as u64)).wrapping_offset((j_5 as isize).wrapping_mul(4))).cast::<f32>() * *pr.add(PARENT_RECORD_WEIGHT).cast::<f32>();
                                                                            if *bi.add(BONE_INFO_WEIGHT).cast::<f32>() > 0.0f32 {ffi::vector_push_back_9(bone_info_accumulate, bi);}
                                                                        }
                                                                        j_5 =
                                                                            j_5.wrapping_add(1i32);
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                    ffi::list_iterator_next_2(begin5_2);
                                                }
                                            }
                                            // Merge duplicates
                                            {
                                                let tmp_27 =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let tmp_28 =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                ffi::std_sort(
                                                    tmp_27.create(|dst|{
                                                        view::set_pointer(dst,view::elements::<8>(bone_info_accumulate).first);
                                                    }),
                                                     tmp_28.create(|dst|{
                                                        view::set_pointer(dst,view::elements::<8>(bone_info_accumulate).last);
                                                    }),
                                                     crate::objects::riggedobject::anonymous_namespace_bone_info_id_sort as *const () as Ptr
                                                );
                                            }
                                            if !(view::elements::<8>(bone_info_accumulate)
                                                .is_empty())
                                            {
                                                let mut last_unique: i32 = 0i32;
                                                {
                                                    let mut i_4: i32 = 1i32;
                                                    let len_2: i32 =
                                                        view::elements::<8>(bone_info_accumulate)
                                                            .len()
                                                            as i32;
                                                    while i_4 < len_2 {
                                                        {
                                                            let bi_2: Ptr = view::elements::<8>(
                                                                bone_info_accumulate,
                                                            )
                                                            .get(i_4 as u64);
                                                            let unique_bi: Ptr =
                                                                view::elements::<8>(
                                                                    bone_info_accumulate,
                                                                )
                                                                .get(last_unique as u64);
                                                            if *bi_2.add(BONE_INFO_ID).cast::<i32>()
                                                                == *unique_bi
                                                                    .add(BONE_INFO_ID)
                                                                    .cast::<i32>()
                                                            {
                                                                {
                                                                    let place = unique_bi
                                                                        .add(BONE_INFO_WEIGHT);
                                                                    *place.cast::<f32>() = *place
                                                                        .cast::<f32>(
                                                                    )
                                                                        + *bi_2
                                                                            .add(BONE_INFO_WEIGHT)
                                                                            .cast::<f32>();
                                                                };
                                                            } else {
                                                                last_unique =
                                                                    last_unique.wrapping_add(1i32);
                                                                ffi::bone_info_assign(
                                                                    view::elements::<8>(
                                                                        bone_info_accumulate,
                                                                    )
                                                                    .get(last_unique as u64),
                                                                    bi_2,
                                                                );
                                                            }
                                                        }
                                                        i_4 = i_4.wrapping_add(1i32);
                                                    }
                                                }
                                                ffi::vector_resize_11(
                                                    bone_info_accumulate,
                                                    last_unique.wrapping_add(1i32) as u64,
                                                );
                                            }
                                            // Only use most-weighted 4 bones
                                            {
                                                let tmp_29 =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let tmp_30 =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                ffi::std_sort(
                                                    tmp_29.create(|dst|{
                                                        view::set_pointer(dst,view::elements::<8>(bone_info_accumulate).first);
                                                    }),
                                                     tmp_30.create(|dst|{
                                                        view::set_pointer(dst,view::elements::<8>(bone_info_accumulate).last);
                                                    }),
                                                     crate::objects::riggedobject::anonymous_namespace_bone_info_weight_sort as *const () as Ptr
                                                );
                                            }
                                            if view::elements::<8>(bone_info_accumulate).len()
                                                > (4i32 as u64)
                                            {
                                                ffi::vector_resize_11(
                                                    bone_info_accumulate,
                                                    4i32 as u64,
                                                );
                                            }
                                            // Normalize weights to add up to 1.0
                                            let mut total_weight: f32 = 0.0f32;
                                            {
                                                let range5_3: Ptr = bone_info_accumulate;
                                                let begin5_3_storage =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let begin5_3 = begin5_3_storage.create(|dst| {
                                                    view::set_pointer(
                                                        dst,
                                                        view::elements::<8>(range5_3).first,
                                                    );
                                                });
                                                let end5_3_storage =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let end5_3 = end5_3_storage.create(|dst| {
                                                    view::set_pointer(
                                                        dst,
                                                        view::elements::<8>(range5_3).last,
                                                    );
                                                });
                                                while view::cursor(begin5_3) != view::cursor(end5_3)
                                                {
                                                    {
                                                        let bi_3: Ptr = view::cursor(begin5_3);
                                                        {
                                                            total_weight = total_weight
                                                                + *bi_3
                                                                    .add(BONE_INFO_WEIGHT)
                                                                    .cast::<f32>();
                                                        }
                                                    }
                                                    view::advance_cursor(begin5_3, 8);
                                                }
                                            }
                                            if total_weight != 0.0f32 {
                                                {
                                                    let range6: Ptr = bone_info_accumulate;
                                                    let begin6_storage =
                                                        std::pin::pin!(Storage::<8>::new(None));
                                                    let begin6 = begin6_storage.create(|dst| {
                                                        view::set_pointer(
                                                            dst,
                                                            view::elements::<8>(range6).first,
                                                        );
                                                    });
                                                    let end6_storage =
                                                        std::pin::pin!(Storage::<8>::new(None));
                                                    let end6 = end6_storage.create(|dst| {
                                                        view::set_pointer(
                                                            dst,
                                                            view::elements::<8>(range6).last,
                                                        );
                                                    });
                                                    while view::cursor(begin6) != view::cursor(end6)
                                                    {
                                                        {
                                                            let bi_4: Ptr = view::cursor(begin6);
                                                            {
                                                                {
                                                                    let place =
                                                                        bi_4.add(BONE_INFO_WEIGHT);
                                                                    *place.cast::<f32>() =
                                                                        *place.cast::<f32>()
                                                                            / total_weight;
                                                                };
                                                            }
                                                        }
                                                        view::advance_cursor(begin6, 8);
                                                    }
                                                }
                                            }
                                            {
                                                let range5_4: Ptr = parents_2;
                                                let begin5_4_storage =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let begin5_4 = begin5_4_storage.create(|dst| {
                                                    ffi::list_begin_2(dst, range5_4);
                                                });
                                                let end5_4_storage =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let end5_4 = end5_4_storage.create(|dst| {
                                                    ffi::list_end_2(dst, range5_4);
                                                });
                                                while ffi::std_different_4(begin5_4, end5_4) {
                                                    {
                                                        let parent_2: Ptr =
                                                            ffi::list_iterator_star_2(begin5_4);
                                                        {
                                                            let pr_2_storage = std::pin::pin!(
                                                                Storage::<8>::new(None)
                                                            );
                                                            let pr_2 = pr_2_storage.create(|dst| {
                                                                copy_bytes(parent_2, dst, 8);
                                                            });
                                                            let parent_vert_index_2: i32 = (*pr_2
                                                                .add(PARENT_RECORD_ID)
                                                                .cast::<i32>())
                                                            .wrapping_mul(3i32);
                                                            {
                                                                let mut j_6: i32 = 0i32;
                                                                while j_6 < 3i32 {
                                                                    {
                                                                        *(view::elements::<4>(sm.add(SIMPLIFY_MODEL_VERTICES)).get(parent_vert_index_2.wrapping_add(j_6) as u64)).cast::<f32>() = *(array_element::<4>(total, j_6 as isize)).cast::<f32>();
                                                                    }
                                                                    j_6 = j_6.wrapping_add(1i32);
                                                                }
                                                            }
                                                            {
                                                                let mut j_7: i32 = 0i32;
                                                                let len_3: i32 =
                                                                    view::elements::<8>(
                                                                        bone_info_accumulate,
                                                                    )
                                                                    .len()
                                                                        as i32;
                                                                while j_7 < len_3 {
                                                                    {
                                                                        *((view::elements::<16>(bone_id).get(*pr_2.add(PARENT_RECORD_ID).cast::<i32>() as u64)).wrapping_offset((j_7 as isize).wrapping_mul(4))).cast::<f32>() = *((view::elements::<8>(bone_info_accumulate).get(j_7 as u64)).add(BONE_INFO_ID)).cast::<i32>() as f32;
                                                                        *((view::elements::<16>(bone_weight).get(*pr_2.add(PARENT_RECORD_ID).cast::<i32>() as u64)).wrapping_offset((j_7 as isize).wrapping_mul(4))).cast::<f32>() = *((view::elements::<8>(bone_info_accumulate).get(j_7 as u64)).add(BONE_INFO_WEIGHT)).cast::<f32>();
                                                                    }
                                                                    j_7 = j_7.wrapping_add(1i32);
                                                                }
                                                            }
                                                        }
                                                    }
                                                    ffi::list_iterator_next_2(begin5_4);
                                                }
                                            }
                                        }
                                    }
                                    view::advance_cursor(begin4, 24);
                                }
                            }
                            {
                                let range4_2: Ptr = tex_parent;
                                let begin4_2_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin4_2 = begin4_2_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<24>(range4_2).first);
                                });
                                let end4_2_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end4_2 = end4_2_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<24>(range4_2).last);
                                });
                                while view::cursor(begin4_2) != view::cursor(end4_2) {
                                    {
                                        let parents_3_storage = std::pin::pin!(Storage::<24>::new(
                                            Some(ffi::drop_list)
                                        ));
                                        let parents_3 = parents_3_storage.create(|dst| {
                                            ffi::init_list(dst, view::cursor(begin4_2));
                                        });
                                        {
                                            let total_2_storage =
                                                std::pin::pin!(Storage::<8>::new(None));
                                            let total_2 = total_2_storage.zeroed();
                                            {
                                                let range5_5: Ptr = total_2;
                                                let mut begin5_5: Ptr = range5_5;
                                                let end5_5: Ptr =
                                                    range5_5.wrapping_offset((2i64 as isize) * 4);
                                                while begin5_5 != end5_5 {
                                                    {
                                                        let j_8: Ptr = begin5_5;
                                                        {
                                                            *j_8.cast::<f32>() = 0.0f32;
                                                        }
                                                    }
                                                    begin5_5 = begin5_5
                                                        .wrapping_offset((1i32 as isize) * 4);
                                                }
                                            }
                                            {
                                                let range5_6: Ptr = parents_3;
                                                let begin5_6_storage =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let begin5_6 = begin5_6_storage.create(|dst| {
                                                    ffi::list_begin_2(dst, range5_6);
                                                });
                                                let end5_6_storage =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let end5_6 = end5_6_storage.create(|dst| {
                                                    ffi::list_end_2(dst, range5_6);
                                                });
                                                while ffi::std_different_4(begin5_6, end5_6) {
                                                    {
                                                        let parent_3: Ptr =
                                                            ffi::list_iterator_star_2(begin5_6);
                                                        {
                                                            let pr_3_storage = std::pin::pin!(
                                                                Storage::<8>::new(None)
                                                            );
                                                            let pr_3 = pr_3_storage.create(|dst| {
                                                                copy_bytes(parent_3, dst, 8);
                                                            });
                                                            let parent_tex_index: i32 =
                                                                (*(view::elements::<4>(sm.add(
                                                                    SIMPLIFY_MODEL_OLD_TEX_ID,
                                                                ))
                                                                .get(
                                                                    *pr_3
                                                                        .add(PARENT_RECORD_ID)
                                                                        .cast::<i32>()
                                                                        as u64,
                                                                ))
                                                                .cast::<i32>())
                                                                .wrapping_mul(2i32);
                                                            {
                                                                let mut j_9: i32 = 0i32;
                                                                while j_9 < 2i32 {
                                                                    {
                                                                        {
                                                                            let place =
                                                                                array_element::<4>(
                                                                                    total_2,
                                                                                    j_9 as isize,
                                                                                );
                                                                            *place.cast::<f32>() = *place.cast::<f32>() + (*(view::elements::<4>(base_model.add(MODEL_TEX_COORDS)).get(parent_tex_index.wrapping_add(j_9) as u64)).cast::<f32>() * *pr_3.add(PARENT_RECORD_WEIGHT).cast::<f32>());
                                                                        };
                                                                    }
                                                                    j_9 = j_9.wrapping_add(1i32);
                                                                }
                                                            }
                                                        }
                                                    }
                                                    ffi::list_iterator_next_2(begin5_6);
                                                }
                                            }
                                            {
                                                let range5_7: Ptr = parents_3;
                                                let begin5_7_storage =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let begin5_7 = begin5_7_storage.create(|dst| {
                                                    ffi::list_begin_2(dst, range5_7);
                                                });
                                                let end5_7_storage =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                let end5_7 = end5_7_storage.create(|dst| {
                                                    ffi::list_end_2(dst, range5_7);
                                                });
                                                while ffi::std_different_4(begin5_7, end5_7) {
                                                    {
                                                        let parent_4: Ptr =
                                                            ffi::list_iterator_star_2(begin5_7);
                                                        {
                                                            let pr_4_storage = std::pin::pin!(
                                                                Storage::<8>::new(None)
                                                            );
                                                            let pr_4 = pr_4_storage.create(|dst| {
                                                                copy_bytes(parent_4, dst, 8);
                                                            });
                                                            let parent_tex_index_2: i32 = (*pr_4
                                                                .add(PARENT_RECORD_ID)
                                                                .cast::<i32>())
                                                            .wrapping_mul(2i32);
                                                            {
                                                                let mut j_10: i32 = 0i32;
                                                                while j_10 < 2i32 {
                                                                    {
                                                                        *(view::elements::<4>(sm.add(SIMPLIFY_MODEL_TEX_COORDS)).get(parent_tex_index_2.wrapping_add(j_10) as u64)).cast::<f32>() = *(array_element::<4>(total_2, j_10 as isize)).cast::<f32>();
                                                                    }
                                                                    j_10 = j_10.wrapping_add(1i32);
                                                                }
                                                            }
                                                        }
                                                    }
                                                    ffi::list_iterator_next_2(begin5_7);
                                                }
                                            }
                                        }
                                    }
                                    view::advance_cursor(begin4_2, 24);
                                }
                            }
                            let num_indices: i32 =
                                view::elements::<4>(sm.add(SIMPLIFY_MODEL_VERT_INDICES)).len()
                                    as i32;
                            {
                                let mut i_5: i32 = 0i32;
                                while i_5 < num_indices {
                                    {
                                        let vert_index_2: i32 = (*(view::elements::<4>(
                                            sm.add(SIMPLIFY_MODEL_VERT_INDICES),
                                        )
                                        .get(i_5 as u64))
                                        .cast::<i32>())
                                        .wrapping_mul(3i32);
                                        {
                                            let mut j_11: i32 = 0i32;
                                            while j_11 < 3i32 {
                                                {
                                                    ffi::vector_push_back_5(
                                                        model_2.add(MODEL_VERTICES),
                                                        view::elements::<4>(
                                                            sm.add(SIMPLIFY_MODEL_VERTICES),
                                                        )
                                                        .get(
                                                            vert_index_2.wrapping_add(j_11)
                                                                as u64,
                                                        ),
                                                    );
                                                }
                                                j_11 = j_11.wrapping_add(1i32);
                                            }
                                        }
                                        ffi::vector_push_back_10(
                                            model_2.add(MODEL_BONE_IDS),
                                            view::elements::<16>(bone_id).get(
                                                *(view::elements::<4>(
                                                    sm.add(SIMPLIFY_MODEL_VERT_INDICES),
                                                )
                                                .get(i_5 as u64))
                                                .cast::<i32>()
                                                    as u64,
                                            ),
                                        );
                                        ffi::vector_push_back_10(
                                            model_2.add(MODEL_BONE_WEIGHTS),
                                            view::elements::<16>(bone_weight).get(
                                                *(view::elements::<4>(
                                                    sm.add(SIMPLIFY_MODEL_VERT_INDICES),
                                                )
                                                .get(i_5 as u64))
                                                .cast::<i32>()
                                                    as u64,
                                            ),
                                        );
                                        let tex_index_2: i32 = (*(view::elements::<4>(
                                            sm.add(SIMPLIFY_MODEL_TEX_INDICES),
                                        )
                                        .get(i_5 as u64))
                                        .cast::<i32>())
                                        .wrapping_mul(2i32);
                                        {
                                            let mut j_12: i32 = 0i32;
                                            while j_12 < 2i32 {
                                                {
                                                    ffi::vector_push_back_5(
                                                        model_2.add(MODEL_TEX_COORDS),
                                                        view::elements::<4>(
                                                            sm.add(SIMPLIFY_MODEL_TEX_COORDS),
                                                        )
                                                        .get(tex_index_2.wrapping_add(j_12) as u64),
                                                    );
                                                }
                                                j_12 = j_12.wrapping_add(1i32);
                                            }
                                        }
                                        {
                                            let tmp_31 = std::pin::pin!(Storage::<4>::new(None));
                                            ffi::vector_push_back_11(
                                                model_2.add(MODEL_FACES),
                                                tmp_31.put(i_5 as u32),
                                            );
                                        }
                                    }
                                    i_5 = i_5.wrapping_add(1i32);
                                }
                            }
                            ffi::model_remove_duplicated_verts(model_2);
                            ffi::model_remove_degenerate_triangles(model_2);
                            ffi::model_optimize_triangle_order(model_2);
                            ffi::model_optimize_vertex_order(model_2);
                            let expressions =
                                lod::Expressions::build(model_2, sm, vert_parent, tex_parent);
                            let queue_storage =
                                std::pin::pin!(Storage::<80>::new(Some(ffi::drop_queue)));
                            let queue = queue_storage.create(|dst| {
                                ffi::init_queue(dst);
                            });
                            {
                                let range4_3: Ptr = binding.targets;
                                let begin4_3_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin4_3 = begin4_3_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<496>(range4_3).first);
                                });
                                let end4_3_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end4_3 = end4_3_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<496>(range4_3).last);
                                });
                                while view::cursor(begin4_3) != view::cursor(end4_3) {
                                    {
                                        let morph_target: Ptr = view::cursor(begin4_3);
                                        {
                                            {
                                                let tmp_32 =
                                                    std::pin::pin!(Storage::<8>::new(None));
                                                ffi::queue_push(queue, tmp_32.put(morph_target));
                                            }
                                        }
                                    }
                                    view::advance_cursor(begin4_3, 496);
                                }
                            }
                            while !ffi::queue_empty(queue) {
                                let morph_2: Ptr = *ffi::queue_front(queue).cast::<Ptr>();
                                ffi::queue_pop(queue);
                                {
                                    let range5_8: Ptr = morph_2.add(MORPH_TARGET_MORPH_TARGETS);
                                    let begin5_8_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let begin5_8 = begin5_8_storage.create(|dst| {
                                        view::set_pointer(
                                            dst,
                                            view::elements::<496>(range5_8).first,
                                        );
                                    });
                                    let end5_8_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let end5_8 = end5_8_storage.create(|dst| {
                                        view::set_pointer(
                                            dst,
                                            view::elements::<496>(range5_8).last,
                                        );
                                    });
                                    while view::cursor(begin5_8) != view::cursor(end5_8) {
                                        {
                                            let morph_target_2: Ptr = view::cursor(begin5_8);
                                            {
                                                {
                                                    let tmp_33 =
                                                        std::pin::pin!(Storage::<8>::new(None));
                                                    ffi::queue_push(
                                                        queue,
                                                        tmp_33.put(morph_target_2),
                                                    );
                                                }
                                            }
                                        }
                                        view::advance_cursor(begin5_8, 496);
                                    }
                                }
                                if *morph_2.add(MORPH_TARGET_MODEL_ID).cast::<i32>()
                                    != 1i32.wrapping_neg()
                                {
                                    *(array_element::<4>(
                                        morph_2.add(MORPH_TARGET_MODEL_ID),
                                        lod_index as isize,
                                    ))
                                    .cast::<i32>() = ffi::models_add_model(ffi::models_instance());
                                    *(array_element::<1>(
                                        morph_2.add(MORPH_TARGET_MODEL_COPY),
                                        lod_index as isize,
                                    ))
                                    .cast::<bool>() = true;
                                    let morph_model: Ptr = ffi::models_get_model(
                                        ffi::models_instance(),
                                        *(array_element::<4>(
                                            morph_2.add(MORPH_TARGET_MODEL_ID),
                                            lod_index as isize,
                                        ))
                                        .cast::<i32>(),
                                    );
                                    let base_morph_model: Ptr = ffi::models_get_model(
                                        ffi::models_instance(),
                                        *morph_2.add(MORPH_TARGET_MODEL_ID).cast::<i32>(),
                                    );
                                    expressions.apply(base_morph_model, morph_model);
                                }
                            }
                            {
                                let range4_4: Ptr = binding.targets;
                                let begin4_4_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin4_4 = begin4_4_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<496>(range4_4).first);
                                });
                                let end4_4_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end4_4 = end4_4_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<496>(range4_4).last);
                                });
                                while view::cursor(begin4_4) != view::cursor(end4_4) {
                                    {
                                        let morph_target_3: Ptr = view::cursor(begin4_4);
                                        {
                                            ffi::morph_target_calc_verts_modified(
                                                morph_target_3,
                                                *(array_element::<4>(
                                                    binding.ids,
                                                    lod_index as isize,
                                                ))
                                                .cast::<i32>(),
                                                lod_index,
                                            );
                                        }
                                    }
                                    view::advance_cursor(begin4_4, 496);
                                }
                            }
                        }
                        lod_index = lod_index.wrapping_add(1i32);
                    }
                }
                save(binding, character.add(ASSET_PATH), rig_checksum);
            } else {
                {
                    crate::logging::Line::new(INFO, b"__", b"ragdoll.cpp", 2078)
                        .bytes(b"Simplification failed!")
                        .newline();
                }
            }
        }
    }
}

mod cache;

// Target records are fixed throughout a synchronous build. Model addresses
// are not. Resolve the latter afresh after each registry insertion.
struct Layout {
    checksum: u16,
    indices: usize,
    roots: usize,
    targets: Vec<Ptr>,
}
impl Layout {
    unsafe fn collect(binding: Binding, rig_checksum: u16) -> Self {
        unsafe {
            let model =
                ffi::models_get_model(ffi::models_instance(), binding.ids.cast::<i32>().read());
            let indices = view::elements::<4>(model.add(MODEL_FACES)).len() as usize;
            let mut checksum =
                rig_checksum.wrapping_add(model.add(MODEL_CHECKSUM).cast::<u16>().read());
            let mut targets = Vec::new();
            for root in view::elements::<496>(binding.targets).iter() {
                targets.push(root);
                checksum =
                    checksum.wrapping_add(root.add(MORPH_TARGET_CHECKSUM).cast::<u16>().read());
            }
            let roots = targets.len();
            let mut i = 0;
            while i < targets.len() {
                let children = view::elements::<496>(targets[i].add(MORPH_TARGET_MORPH_TARGETS));
                targets.extend(children.iter());
                i += 1;
            }
            Self {
                checksum,
                indices,
                roots,
                targets,
            }
        }
    }
}

pub(super) unsafe fn read(binding: Binding, lod_cache_path: Ptr, rig_checksum: u16) -> bool {
    use view::vector::assign_copy;
    let layout = unsafe { Layout::collect(binding, rig_checksum) };
    let path = unsafe { crate::images::raster::filename(lod_cache_path) };
    let Some(bytes) = cache::load(path, layout.indices, layout.targets.len()) else {
        return false;
    };
    let Some(parsed) = cache::parse(
        &bytes,
        layout.checksum,
        layout.indices,
        layout.roots,
        layout.targets.len(),
    ) else {
        return false;
    };
    // SAFETY: validated unaligned bytes are copied into properly aligned
    // SDK vectors of plain values. No part of the file is a typed pointer.
    unsafe {
        let models = ffi::models_instance();
        for (k, body) in parsed.bodies.iter().enumerate() {
            let id = ffi::models_add_model(models);
            binding.ids.cast::<i32>().add(k + 1).write(id);
            let model = ffi::models_get_model(models, id);
            assign_copy::<4, _>(model.add(MODEL_VERTICES), body.positions);
            assign_copy::<16, _>(model.add(MODEL_BONE_WEIGHTS), body.weights);
            assign_copy::<16, _>(model.add(MODEL_BONE_IDS), body.bones);
            assign_copy::<4, _>(model.add(MODEL_TEX_COORDS), body.uvs);
            assign_copy::<4, _>(model.add(MODEL_FACES), body.faces);
        }
        for (k, part) in parsed.shapes.iter().enumerate() {
            let morph = layout.targets[k / 3];
            let level = 1 + k % 3;
            let id = ffi::models_add_model(models);
            morph
                .add(MORPH_TARGET_MODEL_ID)
                .cast::<i32>()
                .add(level)
                .write(id);
            morph
                .add(MORPH_TARGET_MODEL_COPY + level)
                .cast::<bool>()
                .write(true);
            let model = ffi::models_get_model(models, id);
            assign_copy::<4, _>(model.add(MODEL_VERTICES), part.positions);
            assign_copy::<4, _>(model.add(MODEL_TEX_COORDS), part.uvs);
            // Children are sampled through the parent's union of changes.
            if k / 3 < layout.roots {
                assign_copy::<4, _>(
                    morph.add(MORPH_TARGET_MODIFIED_VERTS + 24 * level),
                    part.moved,
                );
                assign_copy::<4, _>(
                    morph.add(MORPH_TARGET_MODIFIED_TC + 24 * level),
                    part.shifted,
                );
            }
        }
    }
    true
}

unsafe fn save(binding: Binding, path: Ptr, rig_checksum: u16) {
    use crate::internal::{atomic_file::publish, filesystem::locate};
    use lichenthrope_storage::OsStrExt;
    use std::{
        ffi::{CString, OsStr},
        io::Write,
        path::{Component, Path},
    };
    let Ok(name) = CString::new(unsafe { crate::text::bytes(path) }) else {
        return;
    };
    let asset = locate(&name, K_ANY_PATH as i32, false);
    let relative = Path::new(OsStr::from_bytes(name.to_bytes()));
    if !asset.valid()
        || !relative
            .components()
            .all(|c| matches!(c, Component::Normal(_)))
    {
        return;
    }
    let Some(mut dest) = asset.write_directory() else {
        return;
    };
    dest.push(relative);
    dest.as_mut_os_string().push(".lod_cache");
    let layout = unsafe { Layout::collect(binding, rig_checksum) };
    // SAFETY: serialization is synchronous. No model insertion, scene work or
    // script callbacks occur while borrowing these live vectors.
    let saved = publish(&dest, |out| unsafe {
        let words = |v| view::elements::<4>(v).read_slice::<[u8; 4]>();
        let model = |ids: Ptr, level| {
            ffi::models_get_model(ffi::models_instance(), ids.cast::<i32>().add(level).read())
        };
        out.write_all(&cache::VERSION.to_ne_bytes())?;
        out.write_all(&layout.checksum.to_ne_bytes())?;
        for level in 1..4 {
            let mesh = model(binding.ids, level);
            let positions = words(mesh.add(MODEL_VERTICES));
            let faces = words(mesh.add(MODEL_FACES));
            out.write_all(&((positions.len() / 3) as i32).to_ne_bytes())?;
            out.write_all(positions.as_flattened())?;
            for offset in [MODEL_BONE_WEIGHTS, MODEL_BONE_IDS] {
                out.write_all(
                    view::elements::<16>(mesh.add(offset))
                        .read_slice::<[u8; 16]>()
                        .as_flattened(),
                )?;
            }
            out.write_all(words(mesh.add(MODEL_TEX_COORDS)).as_flattened())?;
            out.write_all(&((faces.len() / 3) as i32).to_ne_bytes())?;
            out.write_all(faces.as_flattened())?;
        }
        out.write_all(&(layout.roots as i32).to_ne_bytes())?;
        for target in layout.targets {
            for level in 1..4 {
                let mesh = model(target.add(MORPH_TARGET_MODEL_ID), level);
                out.write_all(words(mesh.add(MODEL_VERTICES)).as_flattened())?;
                out.write_all(words(mesh.add(MODEL_TEX_COORDS)).as_flattened())?;
                for (flags, ids) in [
                    (MORPH_TARGET_VERTS_MODIFIED, MORPH_TARGET_MODIFIED_VERTS),
                    (MORPH_TARGET_TC_MODIFIED, MORPH_TARGET_MODIFIED_TC),
                ] {
                    out.write_all(
                        view::elements::<1>(target.add(flags + level * 24)).read_slice::<u8>(),
                    )?;
                    let indices = words(target.add(ids + level * 24));
                    out.write_all(&(indices.len() as i32).to_ne_bytes())?;
                    out.write_all(indices.as_flattened())?;
                }
            }
        }
        Ok(())
    });
    if let Err(e) = saved {
        eprintln!("Could not cache character mesh at {} ({e})", dest.display());
    }
}
