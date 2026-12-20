// Altered port of Bullet 2.89 btMiniSDF.cpp and btSdfCollisionShape.cpp.
// See ../BULLET-LICENSE.txt. The interpolation basis derives from DiscreGrid.
//
// The MIT License (MIT)
// Copyright (c) 2017 Dan Koschier
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in
// all copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
// THE SOFTWARE.

//! Cubic signed-distance fields. The file stores doubles, while Bullet rounds
//! the grid geometry, polynomial terms and each gradient accumulation to f32.

use super::shapes::{Bounds, Vector, add, vector};
use crate::collision::sub;
use std::{array::from_fn, ffi::c_void, ptr, slice};

type V = [f32; 3];
type Index = [u32; 3];
type Cell = [u32; 32];

#[repr(C)]
struct Grid {
    bounds: Bounds,
    resolution: Index,
    cell: Vector,
    inverse: Vector,
    cells: u64,
    fields: u64,
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, bytes: usize) -> Option<&'a [u8]> {
        let (head, tail) = self.0.split_at_checked(bytes)?;
        self.0 = tail;
        Some(head)
    }

    fn u64(&mut self) -> Option<u64> {
        Some(u64::from_le_bytes(self.take(8)?.try_into().ok()?))
    }

    fn index(&mut self) -> Option<Index> {
        let mut values = [0; 3];
        for v in &mut values {
            *v = u32::from_le_bytes(self.take(4)?.try_into().ok()?);
        }
        Some(values)
    }

    fn vector(&mut self) -> Option<Vector> {
        let mut values = [0.; 3];
        for v in &mut values {
            *v = f64::from_bits(self.u64()?) as f32;
        }
        Some(vector(values))
    }

    fn count(&mut self) -> Option<i32> {
        i32::try_from(self.u64()?).ok()
    }
}

// The three nested arrays contain coefficient doubles, 32-index cells and
// sparse cell mappings. A row of -1 sizes the outer aligned array.
fn parse(data: &[u8], mut write: impl FnMut(i32, i32, i32, &[u8])) -> Option<Grid> {
    let mut r = Reader(data);
    let grid = Grid {
        bounds: [r.vector()?, r.vector()?],
        resolution: r.index()?,
        cell: r.vector()?,
        inverse: r.vector()?,
        cells: r.u64()?,
        fields: r.u64()?,
    };
    for (kind, stride) in [(0, 8), (1, size_of::<Cell>()), (2, 4)] {
        let rows = r.count()?;
        if rows as usize > r.0.len() / 8 {
            return None;
        }
        write(kind, -1, rows, &[]);
        for row in 0..rows {
            let size = r.count()?;
            let bytes = r.take((size as usize).checked_mul(stride)?)?;
            write(kind, row, size, bytes);
        }
    }
    r.0.is_empty().then_some(grid)
}

type Reserve = unsafe extern "C" fn(*mut c_void, i32, i32, i32) -> *mut u8;

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_sdf_load(
    data: *const u8,
    size: i32,
    owner: *mut c_void,
    resize: Reserve,
    header: *mut Grid,
) -> bool {
    if data.is_null() || size <= 0 {
        return false;
    }
    let bytes = unsafe { slice::from_raw_parts(data, size as usize) };
    // Check every length and the final offset before allocating or changing
    // any native array. The first pass skips each row in constant time.
    let Some(grid) = parse(bytes, |_, _, _, _| {}) else {
        return false;
    };
    parse(bytes, |kind, row, count, values| unsafe {
        let out = resize(owner, kind, row, count);
        if !values.is_empty() {
            ptr::copy_nonoverlapping(values.as_ptr(), out, values.len());
        }
    });
    unsafe { header.write(grid) };
    true
}

#[unsafe(no_mangle)]
extern "C" fn lich_sdf_flat(res: &Index, ijk: &Index) -> u32 {
    ijk[2]
        .wrapping_mul(res[1])
        .wrapping_add(ijk[1])
        .wrapping_mul(res[0])
        .wrapping_add(ijk[0])
}

fn unflatten(res: Index, n: u32) -> Option<Index> {
    let plane = res[0].checked_mul(res[1])?;
    let k = n.checked_div(plane)?;
    let rem = n % plane;
    Some([rem % res[0], rem / res[0], k])
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_sdf_index(res: &Index, n: u32, out: *mut Index) {
    unsafe { out.write(unflatten(*res, n).unwrap_or_default()) };
}

fn subdomain(low: V, step: V, ijk: Index) -> Bounds {
    let offset = from_fn(|i| (f64::from(step[i]) * f64::from(ijk[i])) as f32);
    let origin = add(low, offset);
    [vector(origin), vector(add(origin, step))]
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_sdf_subdomain(
    low: &Vector,
    step: &Vector,
    ijk: &Index,
    out: *mut Bounds,
) {
    unsafe { out.write(subdomain(low.0, step.0, *ijk)) };
}

fn signed(x: f32, sign: usize) -> f32 {
    if sign == 0 { -x } else { x }
}

fn basis(x: V, mut gradient: Option<&mut [Vector; 32]>) -> [f64; 32] {
    let square = x.map(|v| v * v);
    let one = x.map(|v| [1. - v, 1. + v]);
    let three = x.map(|v| {
        [
            (1. - 3. * f64::from(v)) as f32,
            (1. + 3. * f64::from(v)) as f32,
        ]
    });
    let [xx, yy, zz] = square.map(f64::from);
    let factor = ((9. * f64::from(square[0] + square[1] + square[2]) - 19.) / 64.) as f32;
    // Preserve the reference's float addition before promotion on the Z row.
    let corner = [
        3. * xx + yy + zz,
        xx + 3. * yy + zz,
        f64::from(square[0] + square[1]) + 3. * zz,
    ]
    .map(|v| (9. * v - 19.) as f32);
    let mut weights = [0.; 32];
    for (i, weight) in weights[..8].iter_mut().enumerate() {
        let sign = [i & 1, (i >> 1) & 1, i >> 2];
        let [a, b, c] = from_fn(|j| one[j][sign[j]]);
        *weight = f64::from(factor * (a * b) * c);
        if let Some(rows) = &mut gradient {
            let product = [b * c, a * c, a * b];
            rows[i] = vector(from_fn(|j| {
                let delta = 18. * x[j] + signed(corner[j], sign[j]);
                (delta * product[j]) * (1. / 64.)
            }));
        }
    }

    // Each group has eight edge nodes. The low bit selects the position on
    // that edge, followed by signs for the two other axes in cyclic order.
    for axis in 0..3 {
        let b = (axis + 1) % 3;
        let c = (axis + 2) % 3;
        let quadratic = 1. - square[axis];
        let slope = (3. - 9. * f64::from(square[axis])) as f32;
        let factor = (9. / 64.) * quadratic;
        for i in 0..8 {
            let index = 8 + 8 * axis + i;
            let (s, t, u) = (i & 1, i >> 2, (i >> 1) & 1);
            let cross = one[b][t] * one[c][u];
            weights[index] = f64::from(factor * three[axis][s] * cross);
            if let Some(rows) = &mut gradient {
                let edge = quadratic * three[axis][s];
                let mut row = [0.; 3];
                row[axis] = (signed(slope, s) - 2. * x[axis]) * cross;
                row[b] = signed(edge, t) * one[c][u];
                row[c] = signed(edge, u) * one[b][t];
                rows[index] = vector(row.map(|d| d * (9. / 64.)));
            }
        }
    }
    weights
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_sdf_basis(
    x: &Vector,
    weights: *mut [f64; 32],
    gradients: *mut [Vector; 32],
) {
    let mut rows = [vector([0.; 3]); 32];
    let result = basis(x.0, (!gradients.is_null()).then_some(&mut rows));
    unsafe {
        weights.write(result);
        if !gradients.is_null() {
            gradients.write(rows);
        }
    }
}

#[repr(C)]
struct Field {
    nodes: *const f64,
    cells: *const Cell,
    map: *const u32,
    node_count: i32,
    cell_count: i32,
    map_count: i32,
}

impl Grid {
    fn locate(&self, x: V) -> Option<(usize, V, V)> {
        let [low, high] = self.bounds.map(|v| v.0);
        if self.resolution.contains(&0) || (0..3).any(|i| low[i] > x[i] || high[i] < x[i]) {
            return None;
        }
        let ijk = from_fn(|i| {
            let coordinate = (x[i] - low[i]) * self.inverse.0[i];
            (coordinate as u32).min(self.resolution[i] - 1)
        });
        let n = lich_sdf_flat(&self.resolution, &ijk);
        let index = unflatten(self.resolution, n)?;
        let [a, b] = subdomain(low, self.cell.0, index).map(|v| v.0);
        let denom = sub(b, a);
        let c0 = denom.map(|v| 2. / v);
        let xi = from_fn(|i| c0[i] * x[i] - (b[i] + a[i]) / denom[i]);
        Some((n as usize, xi, c0))
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_sdf_interpolate(
    grid: &Grid,
    field: &Field,
    x: &Vector,
    distance: *mut f64,
    gradient: *mut Vector,
) -> bool {
    let Some((index, xi, scale)) = grid.locate(x.0) else {
        return false;
    };
    if index >= field.map_count as usize {
        return false;
    }
    let cell_id = unsafe { *field.map.add(index) };
    if cell_id == u32::MAX || cell_id as usize >= field.cell_count as usize {
        return false;
    }
    let cell = unsafe { &*field.cells.add(cell_id as usize) };
    let mut rows = [vector([0.; 3]); 32];
    let weights = basis(xi, (!gradient.is_null()).then_some(&mut rows));
    let mut value = 0.;
    let mut grad = [0_f32; 3];
    for (i, &node) in cell.iter().enumerate() {
        if node as usize >= field.node_count as usize {
            return false;
        }
        let coefficient = unsafe { *field.nodes.add(node as usize) };
        if coefficient == f64::MAX {
            if !gradient.is_null() {
                unsafe { gradient.write(vector([0.; 3])) };
            }
            return false;
        }
        value += coefficient * weights[i];
        if !gradient.is_null() {
            grad = from_fn(|j| (f64::from(grad[j]) + coefficient * f64::from(rows[i].0[j])) as f32);
        }
    }
    unsafe {
        if !gradient.is_null() {
            gradient.write(vector(from_fn(|j| grad[j] * scale[j])));
        }
        distance.write(value);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> Vec<u8> {
        let mut bytes = Vec::new();
        for v in [0_f64, 0., 0., 1., 2., 4.] {
            bytes.extend(v.to_le_bytes());
        }
        for _ in 0..3 {
            bytes.extend(1_u32.to_le_bytes());
        }
        for v in [1_f64, 2., 4., 1., 0.5, 0.25] {
            bytes.extend(v.to_le_bytes());
        }
        for v in [1_u64, 1, 1, 32] {
            bytes.extend(v.to_le_bytes());
        }
        for _ in 0..32 {
            bytes.extend(2_f64.to_le_bytes());
        }
        for _ in 0..2 {
            bytes.extend(1_u64.to_le_bytes());
        }
        for i in 0..32_u32 {
            bytes.extend(i.to_le_bytes());
        }
        for _ in 0..2 {
            bytes.extend(1_u64.to_le_bytes());
        }
        bytes.extend(0_u32.to_le_bytes());
        bytes
    }

    #[test]
    fn complete_file_required_before_native_allocation() {
        let bytes = example();
        let mut rows = Vec::new();
        let result = parse(&bytes, |kind, row, count, data| {
            if row >= 0 {
                rows.push((kind, row, count, data.len()));
            }
        })
        .unwrap();
        assert_eq!(result.inverse.0, [1., 0.5, 0.25]);
        assert_eq!(rows, [(0, 0, 32, 256), (1, 0, 1, 128), (2, 0, 1, 4)]);
        for i in 0..bytes.len() {
            assert!(parse(&bytes[..i], |_, _, _, _| {}).is_none());
        }
        let mut invalid = bytes.clone();
        invalid.push(0);
        assert!(parse(&invalid, |_, _, _, _| {}).is_none());
        let mut invalid = bytes;
        invalid[132..140].copy_from_slice(&u64::MAX.to_le_bytes());
        assert!(parse(&invalid, |_, _, _, _| {}).is_none());
    }

    #[test]
    fn upper_corner_uses_last_cell_and_outside_is_rejected() {
        let grid = parse(&example(), |_, _, _, _| {}).unwrap();
        assert_eq!(grid.locate([1., 2., 4.]), Some((0, [1.; 3], [2., 1., 0.5])));
        assert!(grid.locate([1. + f32::EPSILON, 2., 4.]).is_none());
        for i in 0..60 {
            let res = [3, 4, 5];
            let ijk = unflatten(res, i).unwrap();
            assert_eq!(lich_sdf_flat(&res, &ijk), i);
        }
    }

    #[test]
    fn cubic_basis_selects_corners_and_preserves_constant_fields() {
        for i in 0..8 {
            let x = from_fn(|j| signed(1., (i >> j) & 1));
            let weights = basis(x, None);
            assert_eq!(weights[i], 1.);
            assert_eq!(weights.iter().sum::<f64>(), 1.);
        }
        let mut derivatives = [vector([0.; 3]); 32];
        let weights = basis([0.375, -0.5, 0.75], Some(&mut derivatives));
        assert_eq!(weights.iter().sum::<f64>(), 1.);
        for j in 0..3 {
            assert_eq!(derivatives.iter().map(|v| v.0[j]).sum::<f32>(), 0.);
        }
    }

    #[test]
    fn sparse_cells_and_missing_coefficients_have_distinct_gradient_semantics() {
        let grid = parse(&example(), |_, _, _, _| {}).unwrap();
        let sample = |mapping: u32, value: f64| {
            let nodes = [value; 32];
            let cell: Cell = from_fn(|i| i as u32);
            let field = Field {
                nodes: nodes.as_ptr(),
                cells: &cell,
                map: &mapping,
                node_count: 32,
                cell_count: 1,
                map_count: 1,
            };
            let mut distance = -4.;
            let mut gradient = vector([9.; 3]);
            let ok = unsafe {
                lich_sdf_interpolate(
                    &grid,
                    &field,
                    &vector([0.5, 1., 2.]),
                    &mut distance,
                    &mut gradient,
                )
            };
            (ok, distance, gradient.0)
        };
        assert_eq!(sample(0, 2.), (true, 2., [0.; 3]));
        assert_eq!(sample(u32::MAX, 2.), (false, -4., [9.; 3]));
        assert_eq!(sample(0, f64::MAX), (false, -4., [0.; 3]));
        assert_eq!(sample(2, 2.), (false, -4., [9.; 3]));
    }
}

pub(super) mod abi {
    use super::super::bullet_array::Array;
    use super::*;
    use std::mem::MaybeUninit;

    #[repr(C)]
    struct Sdf {
        grid: MaybeUninit<Grid>,
        valid: bool,
        nodes: Array<Array<f64>>,
        cells: Array<Array<Cell>>,
        map: Array<Array<u32>>,
    }
    const _: () = {
        assert!(size_of::<Grid>() == 96);
        assert!(std::mem::offset_of!(Sdf, nodes) == 104 && size_of::<Sdf>() == 200);
    };
    unsafe fn resize<T>(group: &mut Array<Array<T>>, row: i32, n: i32) -> *mut u8 {
        unsafe {
            if row >= 0 {
                return (*group.data.add(row as usize)).resize_raw(n).cast();
            }
            // Each inner array owns a separate aligned block. Moving an outer
            // row does not invalidate any active sample's node addresses.
            let old = group.len;
            for i in n..old {
                (*group.data.add(i as usize)).clear()
            }
            group.resize_raw(n);
            for i in old..n {
                group.data.add(i as usize).write(Array::default())
            }
            ptr::null_mut()
        }
    }
    unsafe extern "C" fn allocate(out: *mut c_void, kind: i32, row: i32, n: i32) -> *mut u8 {
        let grid = out.cast::<Sdf>();
        unsafe {
            match kind {
                0 => resize(&mut (*grid).nodes, row, n),
                1 => resize(&mut (*grid).cells, row, n),
                _ => resize(&mut (*grid).map, row, n),
            }
        }
    }
    #[unsafe(export_name = "_ZN9btMiniSDF4loadEPKci")]
    unsafe extern "C" fn load(s: *mut Sdf, data: *const u8, size: i32) -> bool {
        unsafe {
            (*s).valid = lich_sdf_load(data, size, s.cast(), allocate, (*s).grid.as_mut_ptr());
            (*s).valid
        }
    }
    #[unsafe(export_name = "_ZNK9btMiniSDF11interpolateEjRdRK9btVector3PS1_")]
    unsafe extern "C" fn interpolate(
        s: &Sdf,
        index: u32,
        distance: *mut f64,
        x: &Vector,
        gradient: *mut Vector,
    ) -> bool {
        if !s.valid {
            return false;
        }
        let i = index as usize;
        unsafe {
            let (Some(nodes), Some(cells), Some(map)) =
                (s.nodes.get(i), s.cells.get(i), s.map.get(i))
            else {
                return false;
            };
            let field = Field {
                nodes: nodes.data,
                cells: cells.data,
                map: map.data,
                node_count: nodes.len,
                cell_count: cells.len,
                map_count: map.len,
            };
            lich_sdf_interpolate(s.grid.assume_init_ref(), &field, x, distance, gradient)
        }
    }
    #[unsafe(export_name = "_ZNK9btMiniSDF15shape_function_ERK9btVector3P16btShapeGradients")]
    unsafe extern "C" fn basis(
        out: *mut [f64; 32],
        _s: *const Sdf,
        x: &Vector,
        gradient: *mut [Vector; 32],
    ) -> *mut [f64; 32] {
        unsafe { lich_sdf_basis(x, out, gradient) }
        out
    }
    #[unsafe(export_name = "_ZNK9btMiniSDF18multiToSingleIndexERK12btMultiIndex")]
    unsafe extern "C" fn flatten(s: &Sdf, xyz: &Index) -> u32 {
        unsafe { lich_sdf_flat(&s.grid.assume_init_ref().resolution, xyz) }
    }
    #[repr(C)]
    struct Multi(Index);
    #[unsafe(export_name = "_ZNK9btMiniSDF18singleToMultiIndexEj")]
    unsafe extern "C" fn index(s: &Sdf, n: u32) -> Multi {
        Multi(unflatten(unsafe { s.grid.assume_init_ref() }.resolution, n).unwrap_or_default())
    }
    #[unsafe(export_name = "_ZNK9btMiniSDF9subdomainERK12btMultiIndex")]
    unsafe extern "C" fn domain(out: *mut Bounds, s: &Sdf, xyz: &Index) -> *mut Bounds {
        unsafe {
            let g = s.grid.assume_init_ref();
            lich_sdf_subdomain(&g.bounds[0], &g.cell, xyz, out);
        }
        out
    }
    #[unsafe(export_name = "_ZNK9btMiniSDF9subdomainEj")]
    unsafe extern "C" fn domain_single(out: *mut Bounds, s: &Sdf, n: u32) -> *mut Bounds {
        unsafe { domain(out, s, &index(s, n).0) }
    }

    use super::super::{
        bullet_abi::{self as bt_abi, Object, Pointers, Raw, read, store},
        bullet_memory::release,
        shapes::{
            Transform,
            api::{CONCAVE, init_concave},
            lich_shape_cached_bounds,
        },
    };
    // The public object is a concave shape with one private allocation.
    // The domain is sampled without padding it by margin or scaling it.
    #[repr(C)]
    struct Data {
        scale: Vector,
        margin: f32,
        sdf: Sdf,
    }
    bt_class!("19btSdfCollisionShape","14btConcaveShape";17,CONCAVE;
        0=>destroy,1=>dispose,2=>bounds,6=>set_scale,7=>scale,8=>inertia,
        9=>name,11=>set_margin,12=>margin,16=>triangles);
    unsafe fn data(p: Object) -> *mut Data {
        unsafe { read(p, 32) }
    }
    #[unsafe(export_name = "_ZN19btSdfCollisionShape10queryPointERK9btVector3RfRS0_")]
    pub(in super::super) unsafe extern "C" fn query(
        p: Raw,
        x: &Vector,
        out: *mut f32,
        normal: *mut Vector,
    ) -> bool {
        let mut v = 0.;
        let mut grad = vector([0.; 3]);
        unsafe {
            if !interpolate(&(*data(p)).sdf, 0, &mut v, x, &mut grad) {
                return false;
            }
            normal.write(grad);
            out.write(v as f32);
            true
        }
    }
    #[unsafe(export_name = "_ZN19btSdfCollisionShape13initializeSDFEPKci")]
    unsafe extern "C" fn initialize(p: Raw, bytes: *const u8, len: i32) -> bool {
        unsafe { load(&raw mut (*data(p)).sdf, bytes, len) }
    }
    #[unsafe(export_name = "_ZN19btSdfCollisionShape15setLocalScalingERK9btVector3")]
    unsafe extern "C" fn set_scale(p: Raw, s: &Vector) {
        unsafe { (*data(p)).scale = *s }
    }
    #[unsafe(export_name = "_ZN19btSdfCollisionShape9setMarginEf")]
    unsafe extern "C" fn set_margin(p: Raw, m: f32) {
        unsafe { (*data(p)).margin = m }
    }
    #[unsafe(export_name = "_ZN19btSdfCollisionShapeC1Ev")]
    unsafe extern "C" fn init(p: Raw) {
        let d = Box::new(Data {
            scale: vector([1.; 3]),
            margin: 0.,
            sdf: Sdf {
                grid: MaybeUninit::uninit(),
                valid: false,
                nodes: Array::default(),
                cells: Array::default(),
                map: Array::default(),
            },
        });
        unsafe {
            init_concave(p, VIRTUALS, 29);
            store(p, 32, Box::into_raw(d))
        }
    }
    #[unsafe(export_name = "_ZN19btSdfCollisionShapeC2Ev")]
    unsafe extern "C" fn init_base(p: Raw) {
        unsafe { init(p) }
    }
    #[unsafe(export_name = "_ZN19btSdfCollisionShapeD0Ev")]
    unsafe extern "C" fn dispose(p: Raw) {
        unsafe {
            destroy(p);
            release(p.cast())
        }
    }
    #[unsafe(export_name = "_ZN19btSdfCollisionShapeD1Ev")]
    unsafe extern "C" fn destroy(p: Raw) {
        unsafe fn free<T>(a: &mut Array<Array<T>>) {
            unsafe {
                resize(a, -1, 0);
                a.clear()
            }
        }
        unsafe {
            let mut d = Box::from_raw(data(p));
            free(&mut d.sdf.nodes);
            free(&mut d.sdf.cells);
            free(&mut d.sdf.map)
        }
    }
    #[unsafe(export_name = "_ZN19btSdfCollisionShapeD2Ev")]
    unsafe extern "C" fn drop_base(p: Raw) {
        unsafe { destroy(p) }
    }
    #[unsafe(export_name = "_ZNK19btSdfCollisionShape15getLocalScalingEv")]
    unsafe extern "C" fn scale(p: Object) -> *const Vector {
        unsafe { &raw const (*data(p)).scale }
    }
    #[unsafe(export_name = "_ZNK19btSdfCollisionShape19processAllTrianglesEP18btTriangleCallbackRK9btVector3S4_")]
    extern "C" fn triangles(_p: Object, _cb: Raw, _lo: &Vector, _hi: &Vector) {}
    #[unsafe(export_name = "_ZNK19btSdfCollisionShape21calculateLocalInertiaEfR9btVector3")]
    unsafe extern "C" fn inertia(_p: Object, _mass: f32, out: *mut Vector) {
        unsafe { out.write(vector([0.; 3])) }
    }
    #[unsafe(export_name = "_ZNK19btSdfCollisionShape7getAabbERK11btTransformR9btVector3S4_")]
    unsafe extern "C" fn bounds(p: Object, t: &Transform, a: *mut Vector, b: *mut Vector) {
        let mut pair = [vector([0.; 3]); 2];
        unsafe {
            let sdf = &(*data(p)).sdf;
            if sdf.valid {
                lich_shape_cached_bounds(&sdf.grid.assume_init_ref().bounds, 0., t, &mut pair)
            }
            a.write(pair[0]);
            b.write(pair[1])
        }
    }
    #[unsafe(export_name = "_ZNK19btSdfCollisionShape7getNameEv")]
    extern "C" fn name(_p: Object) -> *const std::ffi::c_char {
        c"btSdfCollisionShape".as_ptr()
    }
    #[unsafe(export_name = "_ZNK19btSdfCollisionShape9getMarginEv")]
    unsafe extern "C" fn margin(p: Object) -> f32 {
        unsafe { (*data(p)).margin }
    }
}
