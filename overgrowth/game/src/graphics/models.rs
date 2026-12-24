//! Graphics/models from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: models.cpp
//      Developer: Wolfire Games LLC
//         Author: David Rosen
//    Description: The models class keeps track of all loaded models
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
#[path = "bindings/models.rs"]
mod ffi;
use crate::{Ptr, Storage, c_text, view};

const MODEL_VERTICES: usize = 8;
const MODEL_FACES: usize = 200;
const MODELS_NAME_MAP: usize = 32;
const PAIR_SECOND: usize = 32;
const MODEL_DATA_MODEL: usize = 0;
const MODEL_DATA_NAME: usize = 704;
const PAIR_FIRST: usize = 0;
const PAIR_SECOND_2: usize = 32;
const MODELS_MORPH_MAP: usize = 128;
const PAIR_SECOND_3: usize = 40;
const MODELS_MODELS: usize = 8;
const MODELS_ID_MAP: usize = 80;
const PAIR_SECOND_4: usize = 8;
const MODELS_NEXT_ID: usize = 0;
const INFO: u32 = 4u32;
const WARNING: u32 = 8u32;
const MDL_FLIP_FACES: u32 = 4u32;

mod simplify;

// The SDK model owns two packed arrays. Borrow them for this call only,
// with no engine callbacks or model reallocations until the result is owned.
unsafe fn terrain_mesh(model: Ptr, target: i32) -> Result<simplify::Mesh, &'static str> {
    unsafe fn triples<'a, T: Copy>(source: Ptr) -> Result<&'a [[T; 3]], &'static str> {
        const {
            assert!(size_of::<T>() == 4);
        }
        let elements = unsafe { view::elements::<4>(source) };
        if elements.is_empty() {
            return Ok(&[]);
        }
        if !elements.len().is_multiple_of(3) {
            return Err("incomplete terrain triple");
        }
        Ok(unsafe {
            std::slice::from_raw_parts(elements.first.cast(), elements.len() as usize / 3)
        })
    }
    unsafe {
        simplify::simplify(
            triples(model.add(MODEL_VERTICES))?,
            triples(model.add(MODEL_FACES))?,
            target,
        )
    }
}

// SimplifyModel
pub(crate) unsafe extern "C" fn simplify_model(name: Ptr, model: Ptr, edge_target: i32) {
    unsafe {
        {
            crate::logging::Line::new(INFO, b"__", b"models.cpp", 55)
                .bytes(b"Simplification - starting...")
                .newline();
        }
        let path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let path = path_storage.zeroed();
        {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::format_string(
                path,
                2048i32,
                c_text(c"%s%slow.obj"),
                view::characters(tmp_2.create(|dst| {
                    ffi::get_write_path(dst, ffi::global_core_game_mod_id());
                }))
                .first,
                view::characters(name).first,
            );
        }
        ffi::create_parent_dirs(path);
        let output_filename_storage =
            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let output_filename = output_filename_storage.create(|dst| {
            ffi::init_basic_string(dst, path);
        });
        {
            crate::logging::Line::new(WARNING, b"__", b"models.cpp", 93)
                .bytes(b"Simplifying terrain mesh, face count in: ")
                .number((view::elements::<4>(model.add(MODEL_FACES)).len()) as u64)
                .newline();
        }
        let mesh = match terrain_mesh(model, edge_target) {
            Ok(mesh) => mesh,
            Err(message) => {
                eprintln!("Cannot simplify terrain: {message}");
                return;
            }
        };
        {
            crate::logging::Line::new(WARNING, b"__", b"models.cpp", 95)
                .bytes(b"Simplified terrain mesh, face count out: ")
                .number((mesh.faces.len() as i32) as i32)
                .newline();
        }
        use lichenthrope_storage::OsStrExt;
        let destination = std::ffi::OsStr::from_bytes(crate::text::bytes(output_filename));
        if let Err(error) = std::fs::File::create(destination)
            .and_then(|file| mesh.write_obj(&mut std::io::BufWriter::new(file)))
        {
            eprintln!("Cannot write simplified terrain {destination:?}: {error}");
            return;
        }
        {
            crate::logging::Line::new(WARNING, b"__", b"models.cpp", 99)
                .bytes(b"Saving simplified terrain mesh to \x22")
                .text(output_filename)
                .bytes(b"\x22")
                .newline();
        }
    }
}

// Models::CopyModel
pub(crate) unsafe extern "C" fn models_copy_model(this: Ptr, model_id: i32) -> i32 {
    unsafe {
        let id: i32 = ffi::models_add_model(this);
        ffi::model_assign(
            ffi::models_get_model(this, id),
            ffi::models_get_model(this, model_id),
        );
        id
    }
}

// Models::loadModel

// Load a model and return its ID
pub(crate) unsafe extern "C" fn models_load_model(
    this: Ptr,
    rel_path: Ptr,
    flags: i8,
    store_name: Ptr,
) -> i32 {
    unsafe {
        let mut which_model: i32 = 1i32.wrapping_neg();
        let check_name: Ptr = if view::characters(store_name).is_empty() {
            rel_path
        } else {
            store_name
        };
        // Check if the model is already loaded
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::map_find(dst, this.add(MODELS_NAME_MAP), check_name);
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different(
                iter,
                tmp.create(|dst| {
                    ffi::map_end(dst, this.add(MODELS_NAME_MAP));
                }),
            )
        } {
            which_model = *ffi::rb_tree_iterator_get(iter)
                .add(PAIR_SECOND)
                .cast::<i32>();
        }
        // If model is not loaded; load it
        let mut i: u32 = 0i32 as u32;
        if which_model == 1i32.wrapping_neg() {
            which_model = ffi::models_add_model(this);
            let md: Ptr = ffi::models_get_model_data(this, which_model);
            // Check extension
            while ((i as u64) < view::characters(rel_path).len())
                && ((*(view::characters(rel_path).get(i as u64)).cast::<i8>() as i32)
                    != (46i8 as i32))
            {
                i = i.wrapping_add(1u32);
            }
            if (*(view::characters(rel_path).get(i.wrapping_add(1i32 as u32) as u64)).cast::<i8>()
                as i32)
                == (111i8 as i32)
            {
                ffi::model_load_obj(md.add(MODEL_DATA_MODEL), rel_path, flags, check_name);
            }
            ffi::basic_string_assign(md.add(MODEL_DATA_NAME), rel_path);
            *(ffi::map_at(this.add(MODELS_NAME_MAP), check_name)).cast::<i32>() = which_model;
        }
        which_model
    }
}

// Models::Radius

// Return the radius of a model

// Models::LoadModelAsMorph
pub(crate) unsafe fn models_load_model_as_morph(
    this: Ptr,
    rel_path: Ptr,
    base_model_id: i32,
    base_model_name: Ptr,
    base: &mut super::model::MorphBase,
) -> (i32, Option<u16>) {
    unsafe {
        let index_storage = std::pin::pin!(Storage::<40>::new(Some(ffi::drop_pair)));
        let index = index_storage.create(|dst| {
            ffi::init_pair(dst);
        });
        ffi::basic_string_assign(index.add(PAIR_FIRST), rel_path);
        *index.add(PAIR_SECOND_2).cast::<i32>() = base_model_id;
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::map_find_2(dst, this.add(MODELS_MORPH_MAP), index);
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_2(
                iter,
                tmp.create(|dst| {
                    ffi::map_end_2(dst, this.add(MODELS_MORPH_MAP));
                }),
            )
        } {
            let id = *ffi::rb_tree_iterator_get_2(iter)
                .add(PAIR_SECOND_3)
                .cast::<i32>();
            return (id, None);
        }
        let morph_model_id: i32 = ffi::models_add_model(this);
        let morph_model: Ptr = ffi::models_get_model(this, morph_model_id);
        let source = ffi::models_get_model(this, base_model_id);
        let checksum =
            ffi::model_load_obj_morph(morph_model, source, rel_path, base_model_name, base);
        crate::objects::riggedobject::expressions::remember(morph_model_id, morph_model);
        {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_assign_2(
                ffi::models_get_model_data(this, morph_model_id).add(MODEL_DATA_NAME),
                tmp_2.create(|dst| {
                    ffi::init_basic_string_2(dst, rel_path);
                }),
            );
        }
        *(ffi::map_at_2(this.add(MODELS_MORPH_MAP), index)).cast::<i32>() = morph_model_id;
        (morph_model_id, Some(checksum))
    }
}

// Models::Dispose
pub(crate) unsafe extern "C" fn models_dispose(this: Ptr) {
    unsafe {
        crate::objects::riggedobject::preload::clear(std::ptr::null_mut());
        crate::objects::riggedobject::expressions::clear();
        crate::objects::riggedobject::skin::clear();
        crate::view::tree_ops::clear_morphs(this.add(MODELS_MORPH_MAP));
        ffi::list_clear(this.add(MODELS_MODELS));
        ffi::map_clear(this.add(MODELS_NAME_MAP));
        ffi::map_clear_2(this.add(MODELS_ID_MAP));
    }
}

// ID entries point at the live payload in the model list. Inserts never
// move them. Removing a character with dozens of facial expressions should
// take time proportional to its own geometry, not the size of the map.
pub(crate) unsafe extern "C" fn models_delete_model(this: Ptr, mut id: i32) {
    unsafe {
        let ids = this.add(MODELS_ID_MAP);
        let names = this.add(MODELS_NAME_MAP);
        let mut item = std::ptr::null_mut::<u8>();
        let mut next = std::ptr::null_mut::<u8>();
        let it = (&raw mut item).cast();
        let out = (&raw mut next).cast();
        ffi::map_find_3(it, ids, (&raw mut id).cast());
        ffi::map_end_3(out, ids);
        if item == next {
            return;
        }
        let data = ffi::rb_tree_iterator_get_3(it)
            .add(PAIR_SECOND_4)
            .cast::<Ptr>()
            .read();
        ffi::map_erase(out, ids, it);
        ffi::map_find(it, names, data.add(MODEL_DATA_NAME));
        ffi::map_end(out, names);
        // A private copy (including one with an empty name) doesn't own
        // the source's path entry.
        if item != next
            && ffi::rb_tree_iterator_get(it)
                .add(PAIR_SECOND)
                .cast::<i32>()
                .read()
                == id
        {
            ffi::map_erase_2(out, names, it);
        }
        super::model::life::DATA.list_erase_member(this.add(MODELS_MODELS), data);
    }
}

pub(crate) unsafe extern "C" fn models_add_model(this: Ptr) -> i32 {
    unsafe {
        let list = this.add(MODELS_MODELS);
        super::model::life::DATA.list_emplace(list, |p| super::model::life::init_model_data(p));
        let data = view::list::back(list);
        let next = this.add(MODELS_NEXT_ID).cast::<i32>();
        let mut id = next.read();
        next.write(id.wrapping_add(1));
        ffi::map_at_3(this.add(MODELS_ID_MAP), (&raw mut id).cast())
            .cast::<Ptr>()
            .write(data);
        id
    }
}

pub(crate) unsafe extern "C" fn models_get_model(this: Ptr, id: i32) -> Ptr {
    unsafe { models_get_model_data(this, id).add(MODEL_DATA_MODEL) }
}

// Read-only lookup. Multiple readers may run while the registry is stable.
pub(crate) unsafe extern "C" fn models_get_model_data(this: Ptr, mut id: i32) -> Ptr {
    unsafe {
        let row = view::tree::lookup::Key::Signed
            .pair(this.add(MODELS_ID_MAP), (&raw mut id).cast())
            .expect("model must be live");
        row.add(PAIR_SECOND_4).cast::<Ptr>().read()
    }
}

/// A prop and a detail layer can use the same file with different origins.
/// Keep the generated layout independent of which model was cached first.
/// The baked trees and water already have private names.
pub(crate) unsafe fn load_scenery(name: Ptr, mut flags: i8, flipped: bool, generated: bool) -> i32 {
    unsafe {
        let path = crate::text::bytes(name);
        let separate = generated && !path.starts_with(b"Data/Models/_gen/");
        if flipped {
            flags |= MDL_FLIP_FACES as i8;
        }
        if !separate && !flipped {
            return models_load_model(instance(), name, flags, name);
        }
        let mut key = path.to_vec();
        if separate {
            key.extend_from_slice(b"_centred");
        }
        if flipped {
            key.extend_from_slice(b"_flipped");
        }
        crate::calls::with_text(&key, |cache| {
            models_load_model(instance(), name, flags, cache)
        })
    }
}

pub(crate) unsafe extern "C" fn instance() -> Ptr {
    unsafe extern "C" fn release(p: Ptr) {
        unsafe {
            // Morph indices outlive ordinary level disposal.
            crate::view::tree_ops::clear_morphs(p.add(MODELS_MORPH_MAP));
            ffi::map_clear_2(p.add(MODELS_ID_MAP));
            ffi::map_clear(p.add(MODELS_NAME_MAP));
            ffi::list_clear(p.add(MODELS_MODELS));
        }
    }
    static OWNER: crate::OnceValue<176> = crate::OnceValue::new(Some(release));
    unsafe {
        OWNER.get(|p| {
            crate::view::owners::list(p.add(MODELS_MODELS));
            for offset in [MODELS_NAME_MAP, MODELS_ID_MAP, MODELS_MORPH_MAP] {
                crate::view::owners::tree(p.add(offset));
            }
        })
    }
}
