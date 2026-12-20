//! Original Overgrowth OBJ export. Keep the six significant digits and
//! exponent thresholds of a default ostream without consulting the process
//! locale. Rounding comes before choosing fixed or scientific notation.
use std::io::{self, Write};

fn coordinate(w: &mut impl Write, value: f32) -> io::Result<()> {
    if value.is_sign_negative() {
        w.write_all(b"-")?;
    }
    if value.is_nan() {
        return w.write_all(b"nan");
    }
    if value.is_infinite() {
        return w.write_all(b"inf");
    }
    let mut scratch = [0; 24];
    let capacity = scratch.len();
    let mut dst = &mut scratch[..];
    write!(&mut dst, "{:.5e}", value.abs())?;
    let used = capacity - dst.len();
    // Rust emits d.dddddeN, including zeroes requested by the precision.
    let exponent = std::str::from_utf8(&scratch[8..used])
        .unwrap()
        .parse::<i32>()
        .unwrap();
    let mantissa = &scratch[..7];
    let count = mantissa
        .iter()
        .rposition(|b| b.is_ascii_digit() && *b != b'0')
        .unwrap_or(0)
        + 1;
    if !(-4..6).contains(&exponent) {
        w.write_all(&mantissa[..count])?;
        return write!(w, "e{exponent:+03}");
    }
    let [leading, _, a, b, c, d, e] = *mantissa.first_chunk::<7>().unwrap();
    let digits = [leading, a, b, c, d, e];
    let significant = count.saturating_sub(1).max(1);
    if exponent < 0 {
        w.write_all(b"0.")?;
        w.write_all(&b"000"[..(-exponent - 1) as usize])?;
        return w.write_all(&digits[..significant]);
    }
    let whole = exponent as usize + 1;
    w.write_all(&digits[..whole])?;
    if significant > whole {
        w.write_all(b".")?;
        w.write_all(&digits[whole..significant])?;
    }
    Ok(())
}

pub(super) fn write_mesh(
    mut output: impl Write,
    vertices: &[f32],
    faces: &[u32],
) -> io::Result<()> {
    for point in vertices.as_chunks::<3>().0 {
        output.write_all(b"v")?;
        for &x in point {
            output.write_all(b" ")?;
            coordinate(&mut output, x)?;
        }
        output.write_all(b"\n")?;
    }
    for face in faces.as_chunks::<3>().0 {
        writeln!(
            output,
            "f {} {} {}",
            face[0].wrapping_add(1),
            face[1].wrapping_add(1),
            face[2].wrapping_add(1)
        )?;
    }
    output.flush()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn general_notation_and_one_based_indices() {
        let mut file = vec![];
        write_mesh(
            &mut file,
            &[
                0.0, -0.0, 0.00001, 0.0001, 0.9999999, 999999.9, -3.25, 123456., 9.1e20,
            ],
            &[2, 1, 0],
        )
        .unwrap();
        assert_eq!(
            file,
            b"v 0 -0 1e-05\nv 0.0001 1 1e+06\nv -3.25 123456 9.1e+20\nf 3 2 1\n"
        );
    }
    #[test]
    fn malformed_trailing_data_never_reads_past_a_vector() {
        let mut file = vec![];
        write_mesh(&mut file, &[1., 2.], &[0, 1, 2, 3]).unwrap();
        assert_eq!(file, b"f 1 2 3\n");
    }
}
