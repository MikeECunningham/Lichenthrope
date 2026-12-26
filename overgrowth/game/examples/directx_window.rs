// SPDX-License-Identifier: Apache-2.0
//! Exercise the client's real window on the main thread without Steam data.
//! Cover first launch, resizing and reopening after a renderer change.

#[cfg(windows)]
fn main() {
    use lichenthrope_platform::window;
    use overdone_direct3d::driver::api as dx;

    const TEXTURE_2D: u32 = 0x0de1;
    const RGBA8: u32 = 0x8058;
    for version in [12, 11, 12] {
        assert!(window::create(
            "Lichenthrope display test",
            0,
            [320, 240],
            32
        ));
        let hwnd = window::with(|w| w.hwnd()).expect("Windows window handle");
        // SAFETY: the window belongs to this thread until after dx_shutdown.
        let started = unsafe { dx::start(version, hwnd, true, None, None, window::pump_pending) };
        assert!(started, "cannot start DirectX {version}");
        assert_eq!(dx::dx_frames(), 0);
        let mut target = dx::Target {
            count: 1,
            ..Default::default()
        };
        target.colors[0].texture = 1;
        for (pass, [width, height]) in [[320, 240], [640, 360]].into_iter().enumerate() {
            window::with(|w| w.set_size([width, height]));
            dx::dx_vsync(u32::from(pass == 0));
            dx::dx_texture(1, TEXTURE_2D);
            dx::dx_storage(1, 1, RGBA8, width as u32, height as u32, 1, 1, false);
            for frame in 0..8 {
                window::pump_pending();
                let color = [0.05, (frame + 1) as f32 / 10., 0.4, 1.];
                dx::dx_clear(&target, 1, 0, &color, 0, &[0; 4]);
                assert_eq!(dx::dx_present(1, 0), dx::PresentResult::Presented);
            }
            dx::dx_wait();
            dx::dx_texture_delete(1);
        }
        assert_eq!(dx::dx_frames(), 16);
        assert_eq!(dx::dx_errors(), 0);
        println!(
            "DirectX {version} on {} presented both sizes",
            dx::device_name()
        );
        dx::dx_shutdown();
        window::with(|w| w.close());
    }
    window::shutdown();
}

#[cfg(not(windows))]
fn main() {
    eprintln!("The DirectX display test requires Windows.");
}
