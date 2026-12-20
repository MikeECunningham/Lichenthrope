//! Screen-sized textures are owned by the render thread. Only depth and
//! sky are borrowed. Texture manager references must be released before
//! shutdown, when switching to split screen, or when changing resolution.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
use super::{LightingPass, ffi, vk_nrd};
use crate::graphics::drivers::api as gl;

use crate::graphics::attachment::Texture;

type Size = [i32; 2];
fn scaled(size: Size, percent: i32) -> Size {
    size.map(|x| ((i64::from(x) * i64::from(percent) + 50) / 100).max(1) as i32)
}

#[derive(Default)]
pub(super) struct Targets {
    pub size: Size,
    pub ready: bool,
    pub gi_ready: bool,
    pub generation: u64,
    auto: Option<(Size, bool, Size)>,
    current: usize,
    raw: [Texture; 2],
    history: [Texture; 2],
    mask: Texture,
    extra: Texture,
    gi_raw: Texture,
    gi_dir: Texture,
    sh0: [Texture; 2],
    sh1: [Texture; 2],
}

impl Targets {
    fn choose(&mut self, full: Size, gi: bool, nrd: bool, previous_nrd: bool, fixed: i32) -> Size {
        if !nrd || fixed > 0 {
            self.auto = None;
            return if nrd {
                scaled(full, fixed.clamp(25, 100))
            } else {
                full
            };
        }
        if let Some((size, used_gi, answer)) = self.auto {
            if size == full && used_gi == gi && self.mask.valid() {
                return answer;
            }
        }
        let mut choice = full;
        if let Some(free) = ffi::vk_backend_device_local_memory_available() {
            for percent in [100, 75, 50, 33, 25] {
                choice = scaled(full, percent);
                let [w, h] = choice.map(|n| n as u32);
                let area = u64::from(w) * u64::from(h);
                let images = vk_nrd::vk_nrd_estimated_image_bytes(w, h);
                let needed = area * (if gi { 100 } else { 68 }) + images;
                let mut budget = free;
                if self.size == choice && self.mask.valid() {
                    budget += area * 68;
                    if gi
                        && self.gi_raw.valid()
                        && self.gi_dir.valid()
                        && self.sh0[0].valid()
                        && self.sh1[0].valid()
                    {
                        budget += area * 32
                    }
                    if previous_nrd {
                        budget += images
                    }
                }
                if needed <= budget - budget / 4 {
                    break;
                }
            }
        }
        self.auto = Some((full, gi, choice));
        choice
    }
    pub unsafe fn release(&mut self) {
        vk_nrd::vk_nrd_release_images();
        self.ready = false;
        self.gi_ready = false;
        if self.size == [0; 2] {
            return;
        }
        self.generation = self.generation.wrapping_add(1);
        self.size = [0; 2];
        unsafe {
            for pair in [
                &mut self.raw,
                &mut self.history,
                &mut self.sh0,
                &mut self.sh1,
            ] {
                for t in pair {
                    t.clear()
                }
            }
            for t in [
                &mut self.mask,
                &mut self.extra,
                &mut self.gi_raw,
                &mut self.gi_dir,
            ] {
                t.clear()
            }
            ffi::textures_delete_unused_textures(ffi::textures_instance());
        }
    }
    pub unsafe fn prepare(
        &mut self,
        pass: &mut LightingPass<'_>,
        full: Size,
        gi: bool,
        prev_nrd: bool,
        fixed: i32,
    ) {
        self.ready = false;
        self.gi_ready = false;
        if !pass.nrd {
            vk_nrd::vk_nrd_release_images()
        }
        let size = self.choose(full, gi, pass.nrd && !pass.gi_rr, prev_nrd, fixed);
        let [w, h] = size;
        unsafe {
            if !self.mask.valid() || self.size != size {
                self.release();
                self.size = size;
                report!("Ray-traced lighting resolution: {w}x{h}");
                for i in 0..2 {
                    self.raw[i].make(size, gl::RGBA32F, c"RT::Raw");
                    self.history[i].make(size, gl::RGBA16F, c"RT::History");
                }
                self.mask.make(size, gl::RGBA32F, c"RT::Lighting");
                self.extra.make(size, gl::RG16F, c"RT::Penumbra");
            }
            self.current ^= 1;
            let i = self.current;
            pass.width = w as u32;
            pass.height = h as u32;
            pass.raw = self.raw[i].id();
            pass.raw_prev = self.raw[i ^ 1].id();
            pass.history = self.history[i].id();
            pass.history_prev = self.history[i ^ 1].id();
            pass.mask = self.mask.id();
            pass.extra = self.extra.id();
        }
    }
    pub unsafe fn indirect(&mut self, p: &mut LightingPass<'_>, builtin: bool) {
        unsafe {
            self.gi_raw.make(self.size, gl::RGBA16F, c"RT::GiRaw");
            self.gi_dir.make(self.size, gl::RGBA16F, c"RT::GiDirection");
            for i in 0..if builtin { 2 } else { 1 } {
                self.sh0[i].make(self.size, gl::RGBA16F, c"RT::GiSh0");
                self.sh1[i].make(self.size, gl::RGBA16F, c"RT::GiSh1");
            }
            let i = if builtin { self.current } else { 0 };
            p.gi = true;
            p.gi_raw = self.gi_raw.id();
            p.gi_dir = self.gi_dir.id();
            p.gi_sh0 = self.sh0[i].id();
            p.gi_sh1 = self.sh1[i].id();
            if builtin {
                p.gi_sh0_prev = self.sh0[i ^ 1].id();
                p.gi_sh1_prev = self.sh1[i ^ 1].id();
            }
        }
    }
    pub unsafe fn publish(&mut self, p: &LightingPass<'_>, builtin: bool) {
        self.ready = true;
        self.gi_ready = p.gi && ffi::vk_rt_gi_traced();
        unsafe {
            self.mask.bind(21);
            if self.gi_ready {
                if p.gi_rr {
                    self.gi_raw.bind(22);
                    self.gi_dir.bind(23)
                } else {
                    let i = if builtin { self.current } else { 0 };
                    self.sh0[i].bind(22);
                    self.sh1[i].bind(23);
                }
            }
        }
    }
    pub unsafe fn unpin(&mut self) {
        unsafe {
            if self.ready {
                ffi::textures_pin_unit(ffi::textures_instance(), 21, false)
            }
            if self.gi_ready {
                for unit in [22, 23] {
                    ffi::textures_pin_unit(ffi::textures_instance(), unit, false)
                }
            }
        }
        self.ready = false;
        self.gi_ready = false;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fixed_percentage_does_not_persist_across_resolve_modes() {
        let mut t = Targets::default();
        for (fixed, want) in [(1, [201, 121]), (75, [604, 362]), (125, [805, 483])] {
            assert_eq!(t.choose([805, 483], true, true, true, fixed), want);
            assert_eq!(t.choose([805, 483], true, false, true, fixed), [805, 483]);
        }
        assert_eq!(scaled([1, 1], 25), [1, 1]);
    }
}
