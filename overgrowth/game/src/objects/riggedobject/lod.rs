// SPDX-License-Identifier: Apache-2.0
//! Reduce bind-pose geometry while the game thread loads the rest of a cold
//! character. Workers see no model IDs, scene, animation state or renderer.
use super::*;
use std::{
    pin::Pin,
    sync::Arc,
    thread::{Builder, JoinHandle},
};

const LEVELS: usize = 4;
type Models = Storage<{ LEVELS * 192 }>;
type Parents = Storage<{ LEVELS * 24 }>;

pub(super) struct Reduced {
    pub models: Pin<Box<Models>>,
    pub vertices: Pin<Box<Parents>>,
    pub uvs: Pin<Box<Parents>>,
}

unsafe extern "C" fn drop_models(base: Ptr) {
    for i in (0..LEVELS).rev() {
        unsafe { ffi::drop_morph_model(base.add(i * 192)) }
    }
}

unsafe extern "C" fn drop_parents(base: Ptr) {
    for i in (0..LEVELS).rev() {
        unsafe { ffi::drop_vector_6(base.add(i * 24)) }
    }
}

struct Input {
    vertices: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    faces: Vec<u32>,
}

impl Input {
    unsafe fn from_model(model: Ptr) -> Option<Self> {
        // SAFETY: the model is borrowed only during extraction. A later
        // allocation in the model registry may move its entries.
        unsafe {
            let faces = view::elements::<4>(model.add(MODEL_FACES)).read_slice::<u32>();
            if faces.is_empty() {
                return None;
            }
            let (v, _) = view::elements::<4>(model.add(MODEL_VERTICES))
                .read_slice::<f32>()
                .as_chunks::<3>();
            let (uv, _) = view::elements::<4>(model.add(MODEL_TEX_COORDS))
                .read_slice::<f32>()
                .as_chunks::<2>();
            let mut vertices = Vec::with_capacity(faces.len());
            let mut uvs = Vec::with_capacity(faces.len());
            for &index in faces {
                vertices.push(*v.get(index as usize)?);
                uvs.push(*uv.get(index as usize)?);
            }
            Some(Self {
                vertices,
                uvs,
                faces: faces.to_vec(),
            })
        }
    }

    // A graphics ID can be recycled. Check the exact data we'll simplify,
    // including the sign of zero, before transferring a job to a new rig.
    fn same(&self, other: &Self) -> bool {
        fn bits(a: &[f32], b: &[f32]) -> bool {
            a.iter()
                .map(|v| v.to_bits())
                .eq(b.iter().map(|v| v.to_bits()))
        }
        self.faces == other.faces
            && bits(self.vertices.as_flattened(), other.vertices.as_flattened())
            && bits(self.uvs.as_flattened(), other.uvs.as_flattened())
    }

    fn reduce(&self) -> Option<Reduced> {
        fn header<T>(values: &[T]) -> [*const u8; 3] {
            let range = values.as_ptr_range();
            [range.start.cast(), range.end.cast(), range.end.cast()]
        }
        let mut input = [
            header(&self.vertices),
            header(&self.uvs),
            header(&self.faces),
            header(&self.faces),
        ];
        let mut out = Reduced {
            models: Box::pin(Models::new(Some(drop_models))),
            vertices: Box::pin(Parents::new(Some(drop_parents))),
            uvs: Box::pin(Parents::new(Some(drop_parents))),
        };
        // SAFETY: the simplifier only reads the four input vector headers
        // during this call. Each result starts as eight empty vectors per
        // model and one empty list-vector per parent channel and level.
        let ok = unsafe {
            ffi::wolfire_simplify_simplify_morph_lod(
                input.as_mut_ptr().cast(),
                out.models.as_mut().zeroed(),
                out.vertices.as_mut().zeroed(),
                out.uvs.as_mut().zeroed(),
                LEVELS as i32,
            )
        };
        ok.then_some(out)
    }
}

pub(super) struct Request {
    path: Option<std::ffi::CString>,
    worker: Option<JoinHandle<Option<Reduced>>>,
}

pub(super) struct Pending {
    input: Arc<Input>,
    request: Request,
}

impl Pending {
    pub(super) unsafe fn prepare(jobs: &mut Vec<Self>, model: Ptr, path: &[u8]) {
        // Do not tie up cores with speculative jobs, including for mods that
        // define dozens of large characters. Ordinary creation is unrestricted.
        if jobs.len() >= 6
            || jobs
                .iter()
                .filter(|j| j.request.worker.as_ref().is_some_and(|w| !w.is_finished()))
                .count()
                >= 2
            || unsafe { view::elements::<4>(model.add(MODEL_FACES)).len() } > 100_000
            || Request::disk_cache(path).is_some()
        {
            return;
        }
        if let Some(input) = unsafe { Input::from_model(model) }
            && !jobs.iter().any(|j| j.input.same(&input))
        {
            let input = Arc::new(input);
            if let Some(worker) = Request::launch(input.clone()) {
                jobs.push(Self {
                    input,
                    request: Request {
                        worker: Some(worker),
                        path: None,
                    },
                });
            }
        }
    }
}

impl Request {
    fn launch(input: Arc<Input>) -> Option<JoinHandle<Option<Reduced>>> {
        Builder::new()
            .name("Character mesh".into())
            .spawn(move || input.reduce())
            .ok()
    }

    fn disk_cache(path: &[u8]) -> Option<std::ffi::CString> {
        let mut name = path.to_vec();
        name.extend_from_slice(b".lod_cache");
        let name = std::ffi::CString::new(name).ok();
        let mut buf = [0u8; 2048];
        if let Some(name) = name
            && unsafe {
                ffi::find_file_path_3(
                    name.as_ptr().cast_mut().cast(),
                    buf.as_mut_ptr(),
                    2048,
                    K_ANY_PATH as i32,
                    false,
                )
            } == 0
        {
            return std::ffi::CStr::from_bytes_until_nul(&buf)
                .ok()
                .map(ToOwned::to_owned);
        }
        None
    }

    pub(super) unsafe fn start(model: Ptr, character_path: Ptr, jobs: &mut Vec<Pending>) -> Self {
        if let Some(path) = Self::disk_cache(unsafe { crate::text::bytes(character_path) }) {
            return Self {
                path: Some(path),
                worker: None,
            };
        }
        let input = unsafe { Input::from_model(model) };
        if let Some(ref input) = input
            && let Some(index) = jobs.iter().position(|j| j.input.same(input))
        {
            if std::env::var_os("LICH_TRACE_SPAWN").is_some() {
                eprintln!("Spawn mesh using advance reduction");
            }
            return jobs.swap_remove(index).request;
        }
        let worker = input.and_then(|input| Self::launch(Arc::new(input)));
        Self { path: None, worker }
    }

    pub(super) unsafe fn cached(&self, binding: detail::Binding, checksum: u16) -> bool {
        self.path.as_ref().is_some_and(|path| unsafe {
            detail::read(binding, path.as_ptr().cast_mut().cast(), checksum)
        })
    }

    pub(super) unsafe fn finish(mut self, model: Ptr) -> Option<Reduced> {
        if let Some(job) = self.worker.take()
            && let Ok(result) = job.join()
        {
            return result;
        }
        // Stale cache checksum, or no worker available.
        unsafe { Input::from_model(model) }?.reduce()
    }
}

impl Drop for Request {
    fn drop(&mut self) {
        if let Some(job) = self.worker.take() {
            let _ = job.join();
        }
    }
}

// All expressions follow the same edge collapse, seam merge and final vertex
// order. Compose those three maps once for this LOD. Keep the summation order
// of each parent list, including nonpositive weights for UVs only.
struct Sample {
    index: usize,
    weight: f32,
}
struct Gather {
    weights: Vec<Sample>,
    outputs: Vec<std::ops::Range<usize>>,
}

impl Gather {
    unsafe fn build(parents: Ptr, original: Ptr, indices: Ptr, order: &[usize], uv: bool) -> Self {
        unsafe {
            let originals = view::elements::<4>(original).read_slice::<u32>();
            let indices = view::elements::<4>(indices).read_slice::<u32>();
            let mut weights = Vec::with_capacity(originals.len());
            let mut groups = vec![0..0; originals.len()];
            for list in view::elements::<24>(parents).iter() {
                let start = weights.len();
                view::list::visit(list, |item| {
                    let id = item.add(PARENT_RECORD_ID).cast::<u32>().read() as usize;
                    let weight = item.add(PARENT_RECORD_WEIGHT).cast::<f32>().read();
                    if uv || weight > 0. {
                        weights.push(Sample {
                            index: originals[id] as usize,
                            weight,
                        });
                    }
                });
                view::list::visit(list, |item| {
                    let id = item.add(PARENT_RECORD_ID).cast::<u32>().read() as usize;
                    groups[id] = start..weights.len();
                });
            }
            let outputs = order
                .iter()
                .map(|&i| groups[indices[i] as usize].clone())
                .collect();
            Self { weights, outputs }
        }
    }

    fn apply<const N: usize>(&self, source: &[[f32; N]], output: &mut [[f32; N]]) {
        debug_assert_eq!(self.outputs.len(), output.len());
        for (indices, dst) in self.outputs.iter().zip(output) {
            let mut sum = [0.; N];
            for sample in &self.weights[indices.clone()] {
                let v = source[sample.index];
                for c in 0..N {
                    sum[c] += v[c] * sample.weight;
                }
            }
            *dst = sum;
        }
    }
}

pub(super) struct Expressions {
    vertices: Gather,
    uvs: Gather,
}
impl Expressions {
    pub(super) unsafe fn build(body: Ptr, sm: Ptr, vertices: Ptr, uvs: Ptr) -> Self {
        unsafe {
            let order = crate::graphics::model::collapsed_corners(body);
            let vertices = Gather::build(
                vertices,
                sm.add(SIMPLIFY_MODEL_OLD_VERT_ID),
                sm.add(SIMPLIFY_MODEL_VERT_INDICES),
                &order,
                false,
            );
            let uvs = Gather::build(
                uvs,
                sm.add(SIMPLIFY_MODEL_OLD_TEX_ID),
                sm.add(SIMPLIFY_MODEL_TEX_INDICES),
                &order,
                true,
            );
            Self { vertices, uvs }
        }
    }

    /// The output is a fresh, unshared model. Inputs are immutable base
    /// expressions. Sharing starts only once this write is complete.
    pub(super) unsafe fn apply(&self, source: Ptr, output: Ptr) {
        unsafe {
            crate::graphics::model::resize_expression(output, self.vertices.outputs.len());
            self.vertices.apply::<3>(
                view::elements::<4>(source.add(MODEL_VERTICES))
                    .read_slice::<f32>()
                    .as_chunks()
                    .0,
                view::elements::<4>(output.add(MODEL_VERTICES))
                    .write_slice::<f32>()
                    .as_chunks_mut()
                    .0,
            );
            self.uvs.apply::<2>(
                view::elements::<4>(source.add(MODEL_TEX_COORDS))
                    .read_slice::<f32>()
                    .as_chunks()
                    .0,
                view::elements::<4>(output.add(MODEL_TEX_COORDS))
                    .write_slice::<f32>()
                    .as_chunks_mut()
                    .0,
            );
        }
    }
}
