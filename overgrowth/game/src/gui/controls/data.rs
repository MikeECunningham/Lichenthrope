// SPDX-License-Identifier: Apache-2.0
//! Read and update only the scalar width requested by the script. Edits
//! are staged in owned storage so cancelling keeps the caller's bytes intact.
use super::*;
unsafe fn read<T: Copy>(p: Ptr) -> T {
    unsafe { p.cast::<T>().read_unaligned() }
}
unsafe fn write<T>(p: Ptr, value: T) {
    if !p.is_null() {
        unsafe { p.cast::<T>().write_unaligned(value) }
    }
}
pub(super) unsafe fn convert(a: f32, b: f32, c: f32, x: Ptr, y: Ptr, z: Ptr, hsv: bool) {
    let [r, g, b] = if hsv {
        let (h, s, v) = ecolor::hsv_from_rgb([a, b, c]);
        [h, s, v]
    } else {
        ecolor::rgb_from_hsv((a, b, c))
    };
    unsafe {
        write(x, r);
        write(y, g);
        write(z, b);
    }
}
pub(super) unsafe fn color_edit(name: Ptr, dst: Ptr, alpha: bool, picker: bool) -> bool {
    let mut v = [1.; 4];
    let n = if alpha { 4 } else { 3 };
    unsafe { std::ptr::copy_nonoverlapping(dst, v.as_mut_ptr().cast(), n * 4) }
    let changed = with(|u| u.color_edit(&unsafe { text(name) }, &mut v, alpha, picker));
    if changed {
        unsafe { std::ptr::copy_nonoverlapping(v.as_ptr().cast(), dst, n * 4) }
    }
    changed
}
pub(super) unsafe fn choose_box(
    name: Ptr,
    dst: Ptr,
    strings: Ptr,
    n: i32,
    limit: i32,
    list: bool,
) -> bool {
    if strings.is_null() || dst.is_null() {
        return false;
    }
    let mut items = vec![];
    if n < 0 {
        let mut p = strings;
        while unsafe { p.read() } != 0 {
            let s = unsafe { CStr::from_ptr(p.cast()) };
            items.push(s.to_string_lossy().into_owned());
            p = unsafe { p.add(s.to_bytes_with_nul().len()) };
        }
    } else {
        for i in 0..n as usize {
            let p = unsafe { strings.cast::<Ptr>().add(i).read_unaligned() };
            items.push(unsafe { text(p) }.into_owned());
        }
    }
    let mut current = unsafe { read::<i32>(dst) };
    let changed = with(|u| u.pick(&unsafe { text(name) }, &mut current, &items, limit, list));
    if changed {
        unsafe { write(dst, current) }
    }
    changed
}
pub(super) unsafe fn edit_text(
    name: Ptr,
    dst: Ptr,
    capacity: u64,
    size: Option<Vec2>,
    flags: i32,
    callback: Ptr,
    data: Ptr,
) -> bool {
    if capacity == 0 || dst.is_null() {
        return false;
    }
    let name = unsafe { text(name) };
    // The script strings are NUL-terminated, with spare capacity that may
    // not have been initialized yet. Never scan that spare storage.
    let mut value = unsafe { text(dst) }.into_owned();
    // Lossy UTF-8 can be wider than the source bytes. A clipped widget
    // can return without editing, so enforce the byte capacity here too.
    value.truncate(value.floor_char_boundary(capacity as usize - 1));
    let (changed, selection) = with(|u| {
        let changed = u.edit(&name, &mut value, capacity as usize - 1, size, flags);
        (changed, u.selection(&value))
    });
    unsafe {
        std::ptr::copy_nonoverlapping(value.as_ptr(), dst, value.len());
        dst.add(value.len()).write(0)
    }
    if let Some((_, a, b)) = selection
        && !data.is_null()
        && callback == crate::gui::dimgui::dimgui::log_window_callback as *const () as Ptr
    {
        unsafe {
            write(data, [a, b]);
        }
    }
    changed
}
pub(super) unsafe fn scalar(key: i32, p: Ptr) -> f64 {
    if p.is_null() {
        return 0.;
    }
    unsafe {
        match key {
            0 => read::<i8>(p) as f64,
            1 => read::<u8>(p) as f64,
            2 => read::<i16>(p) as f64,
            3 => read::<u16>(p) as f64,
            4 => read::<i32>(p) as f64,
            5 => read::<u32>(p) as f64,
            6 => read::<i64>(p) as f64,
            7 => read::<u64>(p) as f64,
            8 => read::<f32>(p) as f64,
            9 => read::<f64>(p),
            _ => 0.,
        }
    }
}
pub(super) unsafe fn numeric(
    name: Ptr,
    key: i32,
    dst: Ptr,
    n: i32,
    action: Numeric,
    spec: Ptr,
) -> bool {
    let widths = [1, 1, 2, 2, 4, 4, 8, 8, 4, 8];
    let Some(&width) = widths.get(key as usize) else {
        return false;
    };
    if dst.is_null() || n <= 0 {
        return false;
    }
    let spec = unsafe { optional(spec) };
    let spec = spec
        .as_deref()
        .unwrap_or(if key < 8 { "%d" } else { "%.3f" });
    let mut values: Vec<_> = (0..n as usize)
        .map(|i| unsafe { scalar(key, dst.add(i * width)) })
        .collect();
    if !with(|u| u.number(&unsafe { text(name) }, &mut values, action, spec, key < 8)) {
        return false;
    }
    for (i, v) in values.into_iter().enumerate() {
        unsafe {
            let p = dst.add(i * width);
            match key {
                0 => write(p, v as i8),
                1 => write(p, v as u8),
                2 => write(p, v as i16),
                3 => write(p, v as u16),
                4 => write(p, v as i32),
                5 => write(p, v as u32),
                6 => write(p, v as i64),
                7 => write(p, v as u64),
                8 => write(p, v as f32),
                9 => write(p, v),
                _ => {}
            }
        }
    }
    true
}
pub(super) unsafe fn angle_slider(name: Ptr, dst: Ptr, lo: f32, hi: f32, spec: Ptr) -> bool {
    let mut degrees = unsafe { read::<f32>(dst) }.to_degrees();
    let edited = unsafe {
        numeric(
            name,
            8,
            (&raw mut degrees).cast(),
            1,
            Numeric::Slider {
                min: lo.into(),
                max: hi.into(),
            },
            spec,
        )
    };
    if edited {
        unsafe {
            write(dst, degrees.to_radians());
        }
    }
    edited
}
pub(super) unsafe fn plots(
    name: Ptr,
    callback: Ptr,
    buf: Ptr,
    n: i32,
    start: i32,
    overlay: Ptr,
    min: f32,
    max: f32,
    size: Pair,
    stride: i32,
    bars: bool,
) {
    if n <= 0 || stride < 0 {
        return;
    }
    let getter = (!callback.is_null()).then(|| unsafe {
        std::mem::transmute::<Ptr, unsafe extern "C" fn(Ptr, i32) -> f32>(callback)
    });
    let points: Vec<_> = (0..n)
        .map(|i| {
            let ix = (i.wrapping_add(start)).rem_euclid(n);
            unsafe {
                if let Some(f) = getter {
                    f(buf, ix)
                } else {
                    read::<f32>(buf.add(ix as usize * stride as usize))
                }
            }
        })
        .collect();
    with(|u| {
        u.plot(
            &unsafe { text(name) },
            &points,
            &unsafe { text(overlay) },
            min,
            max,
            size.vec(),
            bars,
        )
    })
}
