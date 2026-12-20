#[path = "../../game/src/ai/voxel_preview.rs"]
mod preview;

#[unsafe(no_mangle)]
unsafe extern "C" fn compare_mesh(
    vertices: *const f32,
    n_vertices: usize,
    faces: *const u32,
    n_faces: usize,
    expected_coordinates: *const u32,
    n_coordinates: usize,
    expected_indices: *const u32,
    n_indices: usize,
) {
    // Nonempty inputs. The C++ output is allowed to be empty.
    let vertices = unsafe { std::slice::from_raw_parts(vertices, n_vertices) };
    let faces = unsafe { std::slice::from_raw_parts(faces, n_faces) };
    let result = preview::draw(faces, vertices).unwrap();
    assert_eq!(result.coordinates.len(), n_coordinates);
    assert_eq!(result.indices.len(), n_indices);
    for (i, value) in result.coordinates.into_iter().enumerate() {
        assert_eq!(
            value.to_bits(),
            unsafe { *expected_coordinates.add(i) },
            "coord {i}"
        );
    }
    for (i, value) in result.indices.into_iter().enumerate() {
        assert_eq!(value, unsafe { *expected_indices.add(i) }, "index {i}");
    }
}
