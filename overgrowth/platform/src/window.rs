// SPDX-License-Identifier: Apache-2.0
//! One window on the Bevy main thread. The main loop owns pumping,
//! including when an interactive script debugger is open. Background
//! producers only ever append complete records to the injection queue.
use crate::{
    context::{self, Gl},
    event::{self, Event, Record},
    keys, pads,
    pointer::Pointer,
    ticks,
};
use std::{
    cell::RefCell,
    collections::VecDeque,
    ffi::{CStr, CString, c_void},
    sync::Mutex,
    time::Duration,
};
use winit::{
    application::ApplicationHandler,
    dpi::{PhysicalPosition, PhysicalSize},
    event::{DeviceEvent, DeviceId, Ime, WindowEvent},
    event_loop::{ActiveEventLoop, EventLoop},
    keyboard::{ModifiersState, PhysicalKey},
    monitor::{MonitorHandle, VideoModeHandle},
    platform::pump_events::EventLoopExtPumpEvents,
    window::{Fullscreen, Window, WindowId},
};

type Size = [i32; 2];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Mode {
    pub size: Size,
    pub hz: i32,
}
impl Mode {
    fn new(size: PhysicalSize<u32>, hz: u32) -> Self {
        Self {
            size: [size.width as i32, size.height as i32],
            hz: hz.div_ceil(1000) as i32,
        }
    }
    fn rank(self, other: Mode) -> (u32, u32, u32) {
        let dx = self.size[0].abs_diff(other.size[0]);
        let dy = self.size[1].abs_diff(other.size[1]);
        (
            dx.max(dy),
            dx.saturating_add(dy),
            if other.hz > 0 {
                self.hz.abs_diff(other.hz)
            } else {
                u32::MAX - self.hz as u32
            },
        )
    }
}
impl From<&VideoModeHandle> for Mode {
    fn from(mode: &VideoModeHandle) -> Self {
        Self::new(mode.size(), mode.refresh_rate_millihertz())
    }
}
// Some virtual displays (including Wine with no physical refresh clock)
// advertise modes without a frequency. Winit 0.30 asserts on any such
// record. Keep borderless and windowed play available on those displays.
fn video_modes(monitor: &MonitorHandle) -> impl Iterator<Item = VideoModeHandle> {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Graphics::Gdi::*;
        const REQUIRED: u32 = DM_BITSPERPEL | DM_PELSWIDTH | DM_PELSHEIGHT | DM_DISPLAYFREQUENCY;
        let supported = monitor.name().is_some_and(|name| {
            let device: Vec<_> = name.encode_utf16().chain([0]).collect();
            for index in 0.. {
                let mut mode = DEVMODEW {
                    dmSize: size_of::<DEVMODEW>() as u16,
                    ..Default::default()
                };
                // SAFETY: device is terminated, and mode advertises its actual size.
                if unsafe { EnumDisplaySettingsExW(device.as_ptr(), index, &mut mode, 0) } == 0 {
                    break;
                }
                if mode.dmFields & REQUIRED != REQUIRED {
                    return false;
                }
            }
            true
        });
        supported
            .then(|| monitor.video_modes())
            .into_iter()
            .flatten()
    }
    #[cfg(not(windows))]
    monitor.video_modes()
}
fn physical([w, h]: Size) -> PhysicalSize<u32> {
    PhysicalSize::new(w.max(1) as u32, h.max(1) as u32)
}
fn center(m: &MonitorHandle, size: Size) -> PhysicalPosition<i32> {
    let p = m.position();
    let s = m.size();
    PhysicalPosition::new(
        p.x + (s.width as i32 - size[0]) / 2,
        p.y + (s.height as i32 - size[1]) / 2,
    )
}
fn modifier(scan: u32) -> u16 {
    match scan {
        224 => 64,
        228 => 128,
        225 => 1,
        229 => 2,
        226 => 256,
        230 => 512,
        227 => 1024,
        231 => 2048,
        _ => 0,
    }
}
/// Winit can report that a shortcut ended without sending the matching
/// physical release (e.g. a desktop shortcut or input method consumed it).
/// Use its current logical state for shortcuts. Physical keys disambiguate
/// left and right for game bindings and right Alt for composed text.
#[derive(Default)]
struct ModifierKeys {
    sides: u16,
    reported: ModifiersState,
}

impl ModifierKeys {
    fn key(&mut self, scan: u32, down: bool) {
        let bit = modifier(scan);
        if down {
            self.sides |= bit;
        } else {
            self.sides &= !bit;
        }
    }

    fn changed(&mut self, state: ModifiersState) {
        self.reported = state;
        self.sides &= self.bits();
    }

    fn bits(&self) -> u16 {
        let pair = |held: bool, left: u16| {
            let known = self.sides & (left | (left << 1));
            if !held {
                0
            } else if known == 0 {
                left
            } else {
                known
            }
        };
        pair(self.reported.shift_key(), 1)
            | pair(self.reported.control_key(), 64)
            | pair(self.reported.alt_key(), 256)
            | pair(self.reported.super_key(), 1024)
    }
}

fn hidden() -> bool {
    std::env::var("LICH_TEST_HIDE_WINDOW").as_deref() == Ok("1")
}
fn include_text(text: &str, modifiers: u16) -> bool {
    !text.is_empty()
        && !text.chars().any(char::is_control)
        && (modifiers & (64 | 128 | 1024 | 2048) == 0 || modifiers & 512 != 0)
}
struct Request {
    title: String,
    target: usize,
    size: Size,
    flags: u32,
}
pub struct Desktop {
    gl: Option<Gl>,
    window: Option<Window>,
    monitors: Vec<MonitorHandle>,
    driver: &'static CStr,
    hidden: bool,
    fullscreen: Mode,
    size: Size,
    flags: u32,
    attrs: [i32; 32],
    queue: VecDeque<Record>,
    requested: Option<Request>,
    error: CString,
    focused: bool,
    text: bool,
    modifiers: ModifierKeys,
    mouse: Pointer,
    clipboard: Option<arboard::Clipboard>,
}
impl Default for Desktop {
    fn default() -> Self {
        Self {
            gl: None,
            window: None,
            monitors: vec![],
            driver: c"headless",
            hidden: hidden(),
            fullscreen: Mode::default(),
            size: [1280, 720],
            flags: 0,
            attrs: [0; 32],
            queue: VecDeque::new(),
            requested: None,
            error: CString::default(),
            focused: false,
            text: true,
            modifiers: ModifierKeys::default(),
            mouse: Pointer::default(),
            clipboard: None,
        }
    }
}
impl Desktop {
    fn failure(&mut self, e: impl std::fmt::Display) {
        self.error = CString::new(e.to_string()).unwrap_or_default();
        eprintln!("Desktop: {e}");
    }
    pub fn error(&self) -> &CStr {
        &self.error
    }
    pub fn driver(&self) -> &'static CStr {
        self.driver
    }
    pub fn monitor_count(&self) -> i32 {
        self.monitors.len().max(1) as i32
    }
    pub fn monitor(&self) -> i32 {
        self.window
            .as_ref()
            .and_then(Window::current_monitor)
            .and_then(|current| self.monitors.iter().position(|m| m == &current))
            .unwrap_or(0) as i32
    }
    pub fn desktop(&self, index: i32) -> Mode {
        self.monitors.get(index as usize).map_or(
            Mode {
                size: self.size,
                hz: 60,
            },
            |m| {
                Mode::new(
                    m.size(),
                    m.refresh_rate_millihertz()
                        .filter(|hz| *hz > 1000)
                        .unwrap_or(60000),
                )
            },
        )
    }
    pub fn modes(&self, index: i32) -> Vec<Mode> {
        let mut modes: Vec<_> = self
            .monitors
            .get(index as usize)
            .into_iter()
            .flat_map(video_modes)
            .map(|m| Mode::from(&m))
            .collect();
        modes.push(self.desktop(index));
        modes.sort_unstable_by_key(|m| std::cmp::Reverse((m.size, m.hz)));
        modes.dedup();
        modes
    }
    pub fn closest(&self, index: i32, mode: Mode) -> Mode {
        self.modes(index)
            .into_iter()
            .min_by_key(|m| m.rank(mode))
            .unwrap_or(mode)
    }
    fn fullscreen_on(&self, index: usize, exclusive: bool) -> Fullscreen {
        let monitor = self.monitors.get(index);
        if exclusive {
            if let Some(mode) = monitor
                .and_then(|m| video_modes(m).min_by_key(|m| Mode::from(m).rank(self.fullscreen)))
            {
                return Fullscreen::Exclusive(mode);
            }
        }
        Fullscreen::Borderless(monitor.cloned())
    }
    fn open(
        &mut self,
        el: &ActiveEventLoop,
        request: Request,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let Request {
            title,
            target,
            size,
            flags,
        } = request;
        self.fullscreen = Mode { size, hz: 0 };
        let mut attrs = Window::default_attributes()
            .with_title(title)
            .with_transparent(false)
            .with_visible(!self.hidden)
            .with_inner_size(physical(size))
            .with_resizable(flags & 32 != 0)
            .with_decorations(flags & 16 == 0);
        #[cfg(windows)]
        {
            // We don't consume file drops. Avoid taking over the thread's COM
            // apartment and requiring an OLE drop target on every GL window.
            use winit::platform::windows::WindowAttributesExtWindows;
            attrs = attrs.with_drag_and_drop(false);
        }
        if !self.hidden {
            if flags & 1 != 0 {
                attrs = attrs.with_fullscreen(Some(self.fullscreen_on(target, true)));
            } else if let Some(m) = self.monitors.get(target) {
                attrs = attrs.with_position(center(m, size));
            }
        }
        let (window, gl) = if flags & 2 != 0 {
            let (window, gl) = Gl::new(el, attrs, self.attrs[20] & 1 != 0)?;
            (window, Some(gl))
        } else {
            (el.create_window(attrs)?, None)
        };
        self.size = Mode::new(window.inner_size(), 0).size;
        self.flags = flags;
        self.focused = self.hidden || window.has_focus();
        if !self.hidden {
            window.set_ime_allowed(self.text);
        }
        self.gl = gl;
        self.window = Some(window);
        Ok(())
    }
    pub fn close(&mut self) {
        self.gl = None;
        self.window = None;
        self.mouse = Pointer::default();
        self.flags = 0;
        self.modifiers = ModifierKeys::default();
        self.focused = false;
        self.queue.clear();
    }
    pub fn attr(&self, key: u32) -> Option<i32> {
        self.attrs.get(key as usize).copied()
    }
    pub fn set_attr(&mut self, key: u32, v: i32) -> bool {
        if let Some(a) = self.attrs.get_mut(key as usize) {
            *a = v;
            true
        } else {
            false
        }
    }
    pub fn has_gl(&self) -> bool {
        self.gl.is_some()
    }
    pub fn drop_gl(&mut self) {
        self.gl = None;
    }
    pub fn proc(&self, name: &CStr) -> *const c_void {
        self.gl
            .as_ref()
            .map_or(std::ptr::null(), |g| g.address(name))
    }
    pub fn swap(&self) -> Result<(), String> {
        self.gl
            .as_ref()
            .ok_or_else(|| "OpenGL context unavailable".to_owned())?
            .swap()
            .map_err(|e| e.to_string())
    }
    pub fn vsync(&self, v: i32) -> bool {
        self.gl.as_ref().is_some_and(|gl| gl.interval(v))
    }
    pub fn extensions(&self) -> Option<&'static [*const std::ffi::c_char]> {
        context::extensions(self.window.as_ref()?)
    }
    /// # Safety
    /// The caller owns the Vulkan instance and must release the returned
    /// surface before destroying either the instance or this window.
    pub unsafe fn surface(
        &mut self,
        entry: &ash::Entry,
        instance: &ash::Instance,
    ) -> Option<ash::vk::SurfaceKHR> {
        match unsafe { context::surface(self.window.as_ref()?, entry, instance) } {
            Ok(s) => Some(s),
            Err(e) => {
                self.failure(e);
                None
            }
        }
    }
    pub fn set_fullscreen(&mut self, flags: u32) {
        self.flags = (self.flags & !0x1001) | (flags & 0x1001);
        if self.hidden {
            return;
        }
        if let Some(w) = &self.window {
            w.set_fullscreen(
                (flags & 1 != 0)
                    .then(|| self.fullscreen_on(self.monitor() as usize, flags & 0x1000 == 0)),
            );
        }
    }
    pub fn set_mode(&mut self, m: Mode) {
        if self.fullscreen == m {
            return;
        }
        self.fullscreen = m;
        if self.flags & 1 != 0 {
            self.set_fullscreen(self.flags)
        }
    }
    pub fn set_border(&mut self, on: bool) {
        if on {
            self.flags &= !16
        } else {
            self.flags |= 16
        }
        if let Some(w) = &self.window {
            w.set_decorations(on);
            w.set_resizable(on);
        }
    }
    pub fn set_position(&self, pos: Size) {
        if self.hidden {
            return;
        }
        if let Some(w) = &self.window {
            let p = match self.monitors.get((pos[0] & 0xffff) as usize) {
                Some(m) if matches!(pos[0] >> 16, 0x1fff | 0x2fff) => center(m, self.size),
                _ => PhysicalPosition::new(pos[0], pos[1]),
            };
            w.set_outer_position(p);
        }
    }
    pub fn position(&self) -> Size {
        self.window
            .as_ref()
            .and_then(|w| w.inner_position().ok())
            .map_or([0, 0], |p| [p.x, p.y])
    }
    #[cfg(windows)]
    pub fn hwnd(&self) -> Option<*mut c_void> {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        match self.window.as_ref()?.window_handle().ok()?.as_raw() {
            RawWindowHandle::Win32(raw) => Some(raw.hwnd.get() as *mut c_void),
            _ => None,
        }
    }
    pub fn size(&self) -> Size {
        self.size
    }
    fn resize(&mut self, size: PhysicalSize<u32>) {
        let mode = Mode::new(size, 0);
        if size.width > 0 && size.height > 0 && self.size != mode.size {
            self.size = mode.size;
            if let Some(g) = &self.gl {
                g.resize(self.size);
            }
            self.push(Event::Resize(self.size));
        }
    }
    pub fn set_size(&mut self, size: Size) {
        if let Some(w) = &self.window {
            if let Some(applied) = w.request_inner_size(physical(size)) {
                self.resize(applied)
            }
        }
    }
    pub fn set_min_size(&self, size: Size) {
        if let Some(w) = &self.window {
            w.set_min_inner_size(Some(physical(size)))
        }
    }
    pub fn flags(&self) -> u32 {
        self.flags
            | if self.focused { 512 } else { 0 }
            | if self.inside() { 1024 } else { 0 }
            | if self.mouse.buttons != 0 && self.focused {
                0x4000
            } else {
                0
            }
    }
    pub fn focused(&self) -> bool {
        self.focused
    }
    pub fn inside(&self) -> bool {
        self.mouse.inside || self.hidden && self.window.is_some()
    }
    pub fn mouse(&self) -> (Size, u32) {
        (self.mouse.pos, self.mouse.buttons)
    }
    pub fn cursor(&mut self, show: i32) -> i32 {
        let prev = self.mouse.visible;
        if show >= 0 && prev != (show != 0) {
            self.mouse.visible = show != 0;
            if let Some(w) = &self.window {
                w.set_cursor_visible(!self.focused || (!self.mouse.relative && self.mouse.visible));
            }
        }
        prev as i32
    }
    fn capture(&mut self) {
        self.mouse.clear_delta();
        if self.hidden {
            return;
        }
        if let Some(w) = &self.window {
            self.mouse.update_capture(w, self.focused)
        }
    }
    pub fn relative(&mut self, on: bool) {
        if self.mouse.relative != on {
            self.mouse.relative = on;
            self.capture()
        }
    }
    pub fn grab(&mut self, on: bool) {
        if self.mouse.confine != on {
            self.mouse.confine = on;
            self.capture()
        }
    }
    pub fn warp(&mut self, pos: Size) {
        if self.hidden || !self.focused || self.mouse.relative {
            return;
        }
        if let Some(w) = &self.window {
            self.mouse.clear_delta();
            let _ = w.set_cursor_position(PhysicalPosition::new(pos[0], pos[1]));
        }
    }
    pub fn modifiers(&self) -> u32 {
        self.modifiers.bits().into()
    }
    pub fn set_text(&mut self, on: bool) {
        if self.text == on {
            return;
        }
        self.text = on;
        if let Some(w) = &self.window {
            w.set_ime_allowed(on && !self.hidden)
        }
    }
    pub fn clipboard(&mut self) -> Option<&mut arboard::Clipboard> {
        if self.clipboard.is_none() {
            self.clipboard = arboard::Clipboard::new().ok();
        }
        self.clipboard.as_mut()
    }
    fn push(&mut self, e: Event) {
        self.queue.push_back(e.encode());
    }
    fn characters(&mut self, s: &str) {
        if self.text && include_text(s, self.modifiers.bits()) {
            event::text(s, |record| self.queue.push_back(record))
        }
    }
}
impl ApplicationHandler for Desktop {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        self.monitors = el.available_monitors().collect();
        if let Some(first) = el.primary_monitor() {
            self.monitors.sort_by_key(|m| *m != first);
        }
    }
    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        if let Some(req) = self.requested.take() {
            if let Err(e) = self.open(el, req) {
                self.failure(e);
            }
        }
    }
    fn device_event(&mut self, _: &ActiveEventLoop, _: DeviceId, event: DeviceEvent) {
        if self.focused && !self.hidden {
            if let DeviceEvent::MouseMotion { delta: (x, y) } = event {
                if let Some(e) = self.mouse.raw([x, y]) {
                    self.push(e)
                }
            }
        }
    }
    fn window_event(&mut self, _: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        if self.window.as_ref().is_none_or(|w| w.id() != id) {
            return;
        }
        match event {
            WindowEvent::Resized(size) => self.resize(size),
            WindowEvent::CloseRequested => self.push(Event::Close),
            _ if self.hidden => {}
            WindowEvent::Focused(on) => {
                if !on {
                    self.modifiers = ModifierKeys::default();
                    self.mouse.reset();
                }
                self.focused = on;
                self.capture();
                self.push(Event::Focus(on));
            }
            WindowEvent::CursorEntered { .. } => {
                self.mouse.inside = true;
                self.mouse.clear_delta()
            }
            WindowEvent::CursorLeft { .. } => self.mouse.inside = false,
            WindowEvent::CursorMoved { position, .. } => {
                if let Some(m) = self
                    .mouse
                    .motion([position.x.round() as i32, position.y.round() as i32])
                {
                    self.push(m)
                }
            }
            WindowEvent::MouseInput { button, state, .. } => {
                if let Some(e) = self.mouse.button(button, state.is_pressed(), ticks()) {
                    self.push(e)
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                if let Some(e) = self.mouse.scroll(delta) {
                    self.push(e)
                }
            }
            WindowEvent::ModifiersChanged(modifiers) => self.modifiers.changed(modifiers.state()),
            WindowEvent::Ime(Ime::Commit(text)) => self.characters(&text),
            WindowEvent::KeyboardInput {
                event,
                is_synthetic,
                ..
            } => {
                let down = event.state.is_pressed();
                if let PhysicalKey::Code(code) = event.physical_key {
                    let scan = keys::scan(code);
                    self.modifiers.key(scan, down);
                    if scan != 0 && !(is_synthetic && down) {
                        self.push(Event::Key {
                            scan,
                            symbol: keys::symbol(scan),
                            modifiers: self.modifiers.bits(),
                            down,
                            repeat: event.repeat,
                        });
                    }
                }
                if down && !is_synthetic {
                    if let Some(text) = event.text {
                        self.characters(&text)
                    }
                }
            }
            _ => {}
        }
    }
}

#[derive(Default)]
struct Host {
    desktop: Desktop,
    events: Option<EventLoop<()>>,
    drained: bool,
}
impl Host {
    fn init(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if self.events.is_some() {
            return Ok(());
        }
        let mut builder = EventLoop::builder();
        #[cfg(target_os = "linux")]
        {
            use winit::platform::{
                wayland::EventLoopBuilderExtWayland, x11::EventLoopBuilderExtX11,
            };
            let backend = std::env::var("LICH_WINDOW_BACKEND").unwrap_or_default();
            if backend == "wayland" {
                builder.with_wayland();
            } else if backend == "x11" || std::env::var_os("DISPLAY").is_some() {
                builder.with_x11();
            }
        }
        let mut events = builder.build()?;
        #[cfg(target_os = "linux")]
        {
            use winit::platform::wayland::EventLoopExtWayland;
            self.desktop.driver = if events.is_wayland() {
                c"wayland"
            } else {
                c"x11"
            };
        }
        #[cfg(target_os = "windows")]
        {
            self.desktop.driver = c"windows";
        }
        #[cfg(target_os = "macos")]
        {
            self.desktop.driver = c"cocoa";
        }
        events.pump_app_events(Some(Duration::ZERO), &mut self.desktop);
        self.events = Some(events);
        Ok(())
    }
    fn start(&mut self) -> bool {
        match self.init() {
            Ok(()) => true,
            Err(e) => {
                self.desktop.failure(e);
                false
            }
        }
    }
    fn pump(&mut self) {
        if let Some(el) = &mut self.events {
            el.pump_app_events(Some(Duration::ZERO), &mut self.desktop);
        }
    }
    fn poll(&mut self) -> Option<Record> {
        // Drain each batch once, even if the OS is delivering messages
        // faster than the game can process them.
        if !self.drained {
            self.pump();
            pads::pump(&mut self.desktop.queue);
            self.desktop
                .queue
                .append(&mut INJECTED.lock().unwrap_or_else(|e| e.into_inner()));
            self.drained = true;
        }
        let next = self.desktop.queue.pop_front();
        if next.is_none() {
            self.drained = false
        }
        next
    }
}
thread_local! {static HOST:RefCell<Host>=RefCell::default();}
static INJECTED: Mutex<VecDeque<Record>> = Mutex::new(VecDeque::new());
pub fn inject(data: Record) {
    INJECTED
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .push_back(data);
}
pub fn poll() -> Option<Record> {
    HOST.with_borrow_mut(Host::poll)
}
/// Service the native window during driver startup and long graphics jobs.
/// Leave the buffered events for the game's regular input pass.
#[cfg(windows)]
pub fn pump_pending() {
    HOST.with_borrow_mut(Host::pump);
}
pub fn with<R>(f: impl FnOnce(&mut Desktop) -> R) -> R {
    HOST.with_borrow_mut(|host| f(&mut host.desktop))
}
pub fn initialize() -> bool {
    HOST.with_borrow_mut(Host::start)
}
pub fn create(title: &str, target: usize, size: Size, flags: u32) -> bool {
    HOST.with_borrow_mut(|host| {
        if !host.start() {
            return false;
        }
        host.desktop.close();
        host.desktop.requested = Some(Request {
            title: title.into(),
            target,
            size,
            flags,
        });
        host.pump();
        host.desktop.window.is_some()
    })
}
pub fn shutdown() {
    with(|d| {
        d.close();
        d.clipboard = None;
    });
    pads::shutdown();
    INJECTED.lock().unwrap_or_else(|e| e.into_inner()).clear();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lost_shortcut_releases_do_not_swallow_text() {
        let mut keys = ModifierKeys::default();
        for (scan, state) in [(224, ModifiersState::CONTROL), (231, ModifiersState::SUPER)] {
            keys.key(scan, true);
            keys.changed(state);
            assert_eq!(keys.bits(), modifier(scan));
            assert!(!include_text("v", keys.bits()));
            // No key-up. Only the compositor saw the release.
            keys.changed(ModifiersState::SHIFT);
            assert_eq!(keys.bits(), 1);
            assert!(include_text("V", keys.bits()));
            keys.changed(ModifiersState::empty());
            // A replayed physical down alone must not latch shortcuts.
            keys.key(scan, true);
            assert!(include_text("v", keys.bits()));
        }
        keys.key(230, true);
        keys.changed(ModifiersState::CONTROL | ModifiersState::ALT);
        assert_eq!(keys.bits(), 64 | 512);
        assert!(include_text("€", keys.bits()));
    }

    #[test]
    fn independent_modifiers_and_composed_input() {
        assert_eq!(modifier(225) | modifier(228), 129);
        assert!(include_text("ñ", 1));
        assert!(include_text("€", 64 | 512));
        assert!(!include_text("c", 64));
        assert!(!include_text("\n", 0));
    }
    #[test]
    fn closest_mode_prioritizes_resolution() {
        let mut m = Mode {
            size: [1280, 720],
            hz: 60,
        };
        let same = Mode { hz: 120, ..m };
        let other = Mode {
            size: [1280, 768],
            ..m
        };
        assert!(same.rank(m) < other.rank(m));
        m.hz = 0;
        assert!(same.rank(m) < other.rank(m));
    }
}
