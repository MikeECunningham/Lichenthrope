// Copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
//! Sampler objects belong to the active rendering context. The texture
//! record keeps just its regular and scene-adjusted names.
#![forbid(unsafe_code)]

use crate::graphics::{drivers::api as gl, resources};
use std::cell::RefCell;

// The engine still stores this record inline. IEEE equality matters:
// signed zero shares a sampler and NaN must never hit the cache.
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
#[repr(C)]
pub(super) struct State {
    min: i32,
    mag: i32,
    wrap: [i32; 3],
    compare_mode: i32,
    compare_func: i32,
    bias: f32,
    anisotropy: f32,
}
const _: () = assert!(size_of::<State>() == 36);

thread_local! {
    static CACHE: RefCell<Vec<(State,u32)>> = const { RefCell::new(Vec::new()) };
}

pub(super) fn clear() {
    for (_, id) in CACHE.take() {
        resources::delete_sampler(id);
    }
}

impl State {
    pub(super) fn with_bias(mut self, bias: f32) -> Self {
        self.bias += bias;
        self
    }

    pub(super) fn sampler(self, debug: i32) -> u32 {
        if let Some(id) = CACHE.with_borrow(|entries| {
            entries
                .iter()
                .find(|(state, _)| self == *state)
                .map(|&(_, id)| id)
        }) {
            return id;
        }
        let id = resources::create_sampler();
        if id == 0 {
            return 0;
        }

        let compare = match debug {
            1 => gl::ALWAYS as i32,
            2 => gl::NEVER as i32,
            _ => self.compare_func,
        };
        for (param, value) in [
            (gl::TEXTURE_MIN_FILTER, self.min),
            (gl::TEXTURE_MAG_FILTER, self.mag),
            (gl::TEXTURE_WRAP_S, self.wrap[0]),
            (gl::TEXTURE_WRAP_T, self.wrap[1]),
            (gl::TEXTURE_WRAP_R, self.wrap[2]),
            (gl::TEXTURE_COMPARE_MODE, self.compare_mode),
            (gl::TEXTURE_COMPARE_FUNC, compare),
        ] {
            resources::sampler_parameteri(id, param, value);
        }
        resources::sampler_parameterf(id, gl::TEXTURE_LOD_BIAS, self.bias);
        resources::sampler_parameterf(id, 0x84fe, self.anisotropy); // GL_TEXTURE_MAX_ANISOTROPY_EXT
        CACHE.with_borrow_mut(|entries| entries.push((self, id)));
        id
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_sampler_field_participates_in_the_cache_key() {
        let a: State = bytemuck::cast([0u32; 9]);
        for index in 0..9 {
            let mut b = [0u32; 9];
            b[index] = 1f32.to_bits();
            assert_ne!(a, bytemuck::cast(b));
        }
        assert_eq!(a, State { bias: -0.0, ..a });
        let nan = State {
            anisotropy: f32::NAN,
            ..a
        };
        assert_ne!(nan, nan);
        let adjusted = a.with_bias(-1.0);
        assert_eq!(adjusted.bias, -1.0);
        assert_eq!(a.bias, 0.0);
    }
}
