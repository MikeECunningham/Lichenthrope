// SPDX-License-Identifier: Apache-2.0
//! Hash just the static vertex layout. Buffer names, byte offsets, strides
//! and the element buffer can all change without invalidating a pipeline.
use super::pipeline::{self, Attribute, BINDINGS};
use smallvec::SmallVec;
use std::cell::RefCell;

#[derive(Default, Clone, Copy)]
pub(super) struct Source {
    pub buffer: u32,
    pub offset: u64,
    pub stride: u64,
}
#[derive(Default)]
pub(crate) struct VertexInput {
    pub(super) attributes: SmallVec<[Attribute; 8]>,
    pub(super) sources: [Source; BINDINGS],
    pub(super) divisors: [u32; BINDINGS],
    pub(super) element: u32,
    pub(super) hash: u64,
}
impl VertexInput {
    // GL's last enabled attribute on a binding sets its dynamic source.
    pub(crate) fn push(&mut self, attribute: Attribute, buffer: u32, offset: u64, stride: u64) {
        if let Some(source) = self.sources.get_mut(attribute.binding as usize) {
            *source = Source {
                buffer,
                offset,
                stride,
            };
        }
        self.attributes.push(attribute);
    }
    pub(crate) fn bind(&mut self, element: u32, divisors: impl Iterator<Item = u32>) {
        self.element = element;
        self.divisors.fill(0);
        for (slot, d) in self.divisors.iter_mut().zip(divisors) {
            *slot = d;
        }
        self.hash = pipeline::vertex_hash(self.attributes.iter().copied(), &self.divisors);
    }
}
thread_local! {pub(super) static INPUT:RefCell<Option<VertexInput>>=const{RefCell::new(None)};}
pub(crate) fn vk_draw_set_vertex_input(input: VertexInput) {
    #[cfg(windows)]
    if crate::globals::direct3d() {
        return super::direct::input(input);
    }
    INPUT.set(Some(input));
}
pub(crate) fn vk_draw_clear_vertex_input() {
    #[cfg(windows)]
    if crate::globals::direct3d() {
        return super::direct::input(VertexInput::default());
    }
    INPUT.set(None);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn varying_dynamic_buffers_reuses_the_pipeline() {
        let layout = |base, divisor| {
            let mut v = VertexInput::default();
            for i in 0..2 {
                v.push(
                    Attribute {
                        location: i,
                        binding: 0,
                        size: 3,
                        kind: 0x1406,
                        normalized: false,
                        offset: 12 * i,
                    },
                    base + i,
                    24 * base as u64,
                    24,
                );
            }
            v.bind(base + 3, std::iter::once(divisor));
            v
        };
        let a = layout(2, 0);
        assert_eq!(a.sources[0].buffer, 3);
        assert_eq!(a.hash, layout(5, 0).hash);
        assert_ne!(a.hash, layout(5, 1).hash);
    }
}
