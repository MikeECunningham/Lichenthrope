// SPDX-License-Identifier: Apache-2.0
//! Static billboards, ribbons and instanced sprites use the same triangle
//! order. Only GPU fields need repetitions. The first six indices serve
//! every other draw, irrespective of the vertex stride.
use super::*;

const FIELD_SIZE: usize = 1000;
const QUAD: [[f32; 5]; 4] = [
    [1., 1., 1., 1., 0.],
    [0., 1., -1., 1., 0.],
    [0., 0., -1., -1., 0.],
    [1., 0., 1., -1., 0.],
];
const TRIANGLES: [u32; 6] = [0, 1, 2, 0, 3, 2];

fn indices(n: usize) -> Vec<[u32; 6]> {
    (0..n as u32)
        .map(|i| TRIANGLES.map(|j| 4 * i + j))
        .collect()
}

unsafe fn static_buffer<T: bytemuck::NoUninit>(
    slot: &'static OnceValue<20>,
    ty: u32,
    values: impl FnOnce() -> Vec<T>,
) -> Ptr {
    // SAFETY: only the context owner initializes or fills these slots. Fill
    // copies into driver memory synchronously, including on Vulkan staging.
    unsafe {
        let vbo = slot.get(|dst| {
            ffi::init_vbo_container(dst);
        });
        if !ffi::vbo_container_valid(vbo) {
            let mut data = values();
            ffi::vbo_container_fill(
                vbo,
                (K_VBO_STATIC | ty) as i8,
                size_of_val(&*data).try_into().unwrap(),
                data.as_mut_ptr().cast(),
            );
        }
        vbo
    }
}

unsafe fn index_buffer() -> u32 {
    static INDEX: OnceValue<20> = OnceValue::new(Some(ffi::drop_vbo_container));
    unsafe { ffi::vbo_container_id(static_buffer(&INDEX, K_VBO_ELEMENT, || indices(FIELD_SIZE))) }
}

pub(super) unsafe fn billboard(graphics: Ptr, shader: i32, field: bool, instances: u32) {
    static FIELD: OnceValue<20> = OnceValue::new(Some(ffi::drop_vbo_container));
    static SINGLE: OnceValue<20> = OnceValue::new(Some(ffi::drop_vbo_container));
    let count = if field { FIELD_SIZE } else { 1 };
    unsafe {
        let vertices = static_buffer(if field { &FIELD } else { &SINGLE }, K_VBO_FLOAT, || {
            vec![QUAD; count]
        });
        vertex_layout::begin(
            graphics,
            quad_layout(),
            shader,
            &[VertexSource::model(vertices).interleaved(20)],
            index_buffer(),
        );
        {
            let _zone = crate::graphics::frame_timers::zone(c"glDrawElementsInstanced");
            ffi::graphics_draw_elements_instanced(
                graphics,
                4,
                (count * 6) as u32,
                5125,
                NULL,
                instances,
            );
        }
        ffi::graphics_end_vertex_layout(graphics);
    }
}

pub(super) unsafe fn dynamic(graphics: Ptr, shader: i32, vertices: &[f32; 44]) {
    // All four interleaved vertices fit in one current-frame reservation.
    unsafe {
        let block = crate::graphics::vboringcontainer::upload(vertices, 16);
        let source = VertexSource::packed(block.buffer, block.offset.into(), 0).interleaved(44);
        vertex_layout::begin(
            graphics,
            particle_layout(),
            shader,
            &[source],
            index_buffer(),
        );
        ffi::graphics_draw_elements(graphics, 4, 6, 5125, NULL);
        ffi::graphics_end_vertex_layout(graphics);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn complete_field_has_independent_four_vertex_quads() {
        let all = indices(FIELD_SIZE);
        assert_eq!(all[0], TRIANGLES);
        assert_eq!(all.len(), 1000);
        for (i, indices) in all.iter().enumerate() {
            assert!(indices.iter().all(|&v| (v / 4) as usize == i));
        }
        assert_eq!(size_of_val(&QUAD), 80);
    }
}
