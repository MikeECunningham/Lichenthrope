use super::*;

#[test]
fn odd_row_pitch_excludes_last_alignment_gap() {
    let t = Format::new(gl::RGBA8)
        .transfer(gl::RGB, gl::UNSIGNED_BYTE, [3, 2, 2])
        .unwrap();
    assert_eq!(
        (t.row, t.pitch, t.rows, t.bytes, t.gpu_row),
        (9, 12, 4, 45, 12)
    );
    let mut bytes = [0u8; 45];
    assert!(t.readback(&[42; 48], &mut bytes));
    assert_eq!(&bytes[..12], &[42, 42, 42, 42, 42, 42, 42, 42, 42, 0, 0, 0]);
    assert_eq!(&bytes[36..], &[42; 9]);
    let mut short = [0u8; 44];
    assert!(!t.readback(&[42; 48], &mut short));
    assert_eq!(short, [0; 44]);
}

#[test]
fn block_compression_rounds_up_each_mip_and_each_layer() {
    for (gl, bytes) in [
        (gl::COMPRESSED_RGB_S3TC_DXT1_EXT, 8),
        (gl::COMPRESSED_SRGB_ALPHA_S3TC_DXT5_EXT, 16),
    ] {
        let f = Format::new(gl);
        assert_eq!(f.size([3, 3, 1]), bytes);
        assert_eq!(f.size([9, 5, 3]), bytes * 18);
    }
}
#[test]
fn integer_and_float_transfers_are_distinct_and_bounded() {
    let u = Format::new(gl::RG32UI);
    let t = u
        .transfer(gl::RG_INTEGER, gl::UNSIGNED_INT, [1, 1, 2])
        .unwrap();
    let mut data = [0u8; 16];
    assert!(t.readback(&[42; 16], &mut data));
    assert_eq!(data, [42; 16]);
    assert!(
        u.transfer(gl::RG_INTEGER, gl::UNSIGNED_INT, [u32::MAX; 3])
            .is_none()
    );
    assert!(
        u.transfer(gl::RG_INTEGER, gl::UNSIGNED_INT, [1, 1, 0])
            .is_none()
    );
}
