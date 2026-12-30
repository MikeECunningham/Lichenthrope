//! Split view geometry shared by projection, picking, HUD and menu layout.
//! Coordinates are fractions of the OpenGL drawable, measured from the bottom.
//! Derived from Overdone's Graphics/local_viewport.h (Apache 2.0).
use crate::Ptr;

#[derive(Copy, Clone, Default, Debug, PartialEq)]
#[repr(C)]
struct Rect {
    left: f32,
    bottom: f32,
    right: f32,
    top: f32,
}

fn grid(count: i32) -> (u32, u32) {
    let n = count.max(1) as u32;
    if n == 2 {
        return (1, 2);
    }
    // Smallest enclosing square, then drop any empty bottom row. An
    // integer square root is exact even for counts above 2^24.
    let columns = (n - 1).isqrt() + 1;
    (columns, n.div_ceil(columns))
}

fn cell(index: i32, count: i32) -> Rect {
    if !(0..count).contains(&index) {
        return Rect::default();
    }
    let (columns, rows) = grid(count);
    let col = index as u32 % columns;
    let top = rows - index as u32 / columns;
    // Divide each edge independently. Adjacent views must share the very
    // same rounded coordinate even at thirds, fifths, etc.
    Rect {
        left: col as f32 / columns as f32,
        bottom: (top - 1) as f32 / rows as f32,
        right: (col + 1) as f32 / columns as f32,
        top: top as f32 / rows as f32,
    }
}

/// Center a landscape 16:9 preview in one rendered viewport. Round the
/// shared edges before cropping, just as the viewport setup does.
pub(crate) fn preview(index: i32, count: i32, w: i32, h: i32) -> Option<[i32; 4]> {
    if w <= 0 || h <= 0 {
        return None;
    }
    let r = cell(index, count);
    let x = (r.left * w as f32) as i32;
    let y = (r.bottom * h as f32) as i32;
    let width = (r.right * w as f32) as i32 - x;
    let height = (r.top * h as f32) as i32 - y;
    let cw = i64::from(width).min(i64::from(height) * 16 / 9) as i32;
    let ch = i64::from(height).min(i64::from(width) * 9 / 16) as i32;
    (cw > 0 && ch > 0).then_some([x + (width - cw) / 2, y + (height - ch) / 2, cw, ch])
}

pub(crate) unsafe fn for_player(output: Ptr, index: i32, count: i32) {
    unsafe { output.cast::<Rect>().write(cell(index, count)) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_split_is_stacked_then_fill_rows_from_top_left() {
        assert_eq!(grid(1), (1, 1));
        assert_eq!(grid(2), (1, 2));
        assert_eq!(cell(0, 2).bottom, 0.5);
        assert_eq!(cell(1, 2).top, 0.5);
        assert_eq!(cell(1, 2).right, 1.);
        assert_eq!(grid(5), (3, 2));
        assert_eq!(cell(3, 5).left, 0.);
        assert_eq!(cell(3, 5).top, 0.5);
        assert_eq!(grid(i32::MAX), (46341, 46341));
        for (i, n) in [(0, 0), (1, 1), (-1, 3), (i32::MIN, -2)] {
            assert_eq!(cell(i, n), Rect::default());
        }
    }

    #[test]
    fn save_previews_stay_inside_the_rendered_view() {
        assert_eq!(preview(0, 1, 1920, 1080), Some([0, 0, 1920, 1080]));
        assert_eq!(preview(0, 2, 1920, 1080), Some([480, 540, 960, 540]));
        assert_eq!(preview(1, 2, 1920, 1080), Some([480, 0, 960, 540]));
        assert_eq!(preview(0, 1, 1440, 1080), Some([0, 135, 1440, 810]));
        assert_eq!(preview(1, 1, 1920, 1080), None);
        assert_eq!(preview(0, 1, 0, 1080), None);
        assert_eq!(preview(0, 2, 1, 1), None);
        for n in 1..=16 {
            for i in 0..n {
                let [x, y, w, h] = preview(i, n, 1919, 1001).unwrap();
                let r = cell(i, n);
                assert!(x >= (r.left * 1919.) as i32 && y >= (r.bottom * 1001.) as i32);
                assert!(x + w <= (r.right * 1919.) as i32 && y + h <= (r.top * 1001.) as i32);
                assert!((9 * w - 16 * h).abs() < 16);
            }
        }
    }

    #[test]
    fn no_cracks_between_neighboring_cameras() {
        for n in 1..=64 {
            let cols = grid(n).0 as i32;
            for i in 0..n {
                let rect = cell(i, n);
                assert!(rect.bottom < rect.top && rect.left < rect.right);
                if i % cols > 0 {
                    assert_eq!(rect.left, cell(i - 1, n).right);
                }
                if i >= cols {
                    assert_eq!(rect.top, cell(i - cols, n).bottom);
                }
            }
        }
    }
}
