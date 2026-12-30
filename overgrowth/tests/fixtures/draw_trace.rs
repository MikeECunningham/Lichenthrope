//! Run the script-facing drawing commands on the Rust UI and inspect the
//! meshes passed to the renderer. No window or video driver is involved.
use crate::{
    NULL, Ptr,
    gui::{controls, imgui::draw},
};
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_commands(
    texture: Ptr,
    text: Ptr,
    points: Ptr,
    count: i32,
    size: Ptr,
    sample: extern "C" fn(f32, f32, f32, f32, u32),
) {
    let list = std::ptr::without_provenance_mut(lichenthrope_interface::FRONT as usize);
    controls::with(|u| {
        u.state.io.display_size = [1240., 720.];
        u.new_frame(String::new);
    });
    let font = unsafe { draw::default_font(NULL) };
    let p = |n: i32| points.wrapping_add(n as usize * 8);
    unsafe {
        draw::measure(size, font, 16., 320., 57., text);
        draw::clip(list, p(0), p(2), true);
        draw::fill(list, p(0), p(2), 0xff336699);
        draw::rounded(list, p(1), p(3), 0xffac5500, 2.25);
        draw::label(list, p(0), u32::MAX, text);
        draw::wrapped(list, font, 16., p(2), u32::MAX, text, NULL, 57.);
        draw::text(list, font, 12., p(3), 0xff11ee22, text);
        draw::line(list, p(2), p(0), u32::MAX);
        draw::image(list, texture, p(0), p(2), p(4), p(6));
        draw::quad(
            list,
            texture,
            p(0),
            p(1),
            p(2),
            p(3),
            p(4),
            p(5),
            p(6),
            p(7),
        );
        // Script path commands share the canvas backing the draw list.
        // The probe has no current script window, so select its layer here.
        controls::with(|u| {
            use lichenthrope_interface::{FRONT, Pos2};
            let point = |i| Pos2::from(p(i).cast::<[f32; 2]>().read_unaligned());
            u.canvas.path(FRONT).push(point(0));
            u.canvas.path(FRONT).clear();
            u.canvas.path(FRONT).extend((0..4).map(point));
            u.canvas.path_fill(FRONT, 0xff113355);
            for i in 4..count {
                u.canvas.path_merge(FRONT, point(i));
                u.canvas.path_merge(FRONT, point(i));
            }
            u.canvas.path_stroke(FRONT, 0xffbbccdd, true, 1.5);
        });
    }
    controls::ui_pop_clip_rect(list);
    controls::with(|u| {
        assert!(u.canvas.path(lichenthrope_interface::FRONT).is_empty());
        u.end_frame();
        let mut textured = 0;
        let mut other = 0;
        for batch in &u.canvas.frame.batches {
            for cmd in &batch.commands {
                let clip = cmd.clip;
                assert_eq!(cmd.count % 3, 0);
                for &index in &batch.indices[cmd.first..cmd.first + cmd.count] {
                    let v = &batch.vertices[index as usize];
                    assert!(v.position.iter().chain(&v.uv).all(|x| x.is_finite()));
                    if cmd.texture == Some(texture.addr() as u64) {
                        assert_eq!(
                            [clip.min.x, clip.min.y, clip.max.x, clip.max.y],
                            [5., 5., 241., 176.]
                        );
                        sample(
                            v.position[0],
                            v.position[1],
                            v.uv[0],
                            v.uv[1],
                            u32::from_le_bytes(v.color),
                        );
                        textured += 1;
                    } else {
                        other += 1;
                    }
                }
            }
        }
        assert_eq!(textured, 12);
        assert!(
            other > count as usize,
            "missing untextured geometry for {count} points"
        );
    })
}
