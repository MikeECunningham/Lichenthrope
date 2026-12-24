// SPDX-License-Identifier: Apache-2.0
//! Vertex declarations and the location cache contain no driver pointers.
//! Attributes are per input. Several inputs can share one buffer binding.
#![forbid(unsafe_code)]
use super::gl;
use bevy_platform::collections::HashMap;
use std::{
    cell::RefCell,
    ffi::{CStr, CString},
    marker::PhantomData,
    rc::Rc,
};

/// One binding can supply many attributes. Missing optional streams are
/// zero handles, and the slice may omit any trailing unused bindings.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Source {
    pub(super) buffer: u32,
    pub(super) offset: u64,
    pub(super) stride: u32,
}
impl Source {
    pub(crate) fn packed(buffer: u32, offset: u64, stride: u32) -> Self {
        Self {
            buffer,
            offset,
            stride,
        }
    }
    pub(crate) fn interleaved(self, stride: u32) -> Self {
        Self { stride, ..self }
    }
    pub(crate) fn at(self, offset: u64) -> Self {
        Self { offset, ..self }
    }
}

impl Field {
    pub(super) fn source(&self, inputs: &[Source]) -> Option<Source> {
        let mut src = *inputs.get(self.binding as usize)?;
        if src.buffer == 0 || src.offset > isize::MAX as u64 || src.stride > i32::MAX as u32 {
            return None;
        }
        if src.stride == 0 {
            // Non-interleaved model streams store one packed f32 vector per vertex.
            src.stride = self.size as u32 * size_of::<f32>() as u32;
        }
        Some(src)
    }
}

pub(super) struct Field {
    pub name: CString,
    pub binding: u32,
    pub size: i32,
    pub kind: u32,
    pub normalized: bool,
    pub offset: u32,
}
#[derive(Default)]
pub(crate) struct Format {
    pub(super) fields: Vec<Field>,
    pub(super) divisors: Vec<u32>,
}
impl Format {
    pub(crate) fn float(&mut self, name: &CStr, binding: u32, size: i32) {
        self.float_at(name, binding, size, 0)
    }
    pub(crate) fn float_at(&mut self, name: &CStr, binding: u32, size: i32, offset: u32) {
        self.add(name, binding, size, gl::FLOAT, false, offset)
    }
    pub(crate) fn add(
        &mut self,
        name: &CStr,
        binding: u32,
        size: i32,
        kind: u32,
        normalized: bool,
        offset: u32,
    ) {
        assert!(self.fields.len() < 32 && binding < 32 && (1..=4).contains(&size));
        if binding as usize >= self.divisors.len() {
            self.divisors.resize(binding as usize + 1, 0);
        }
        self.fields.push(Field {
            name: name.to_owned(),
            binding,
            size,
            kind,
            normalized,
            offset,
        });
    }
    pub(crate) fn divisor(&mut self, binding: usize, value: u32) {
        self.divisors[binding] = value;
    }
}

pub(super) struct Array {
    pub name: u32,
    pub locations: Vec<i32>,
    pub enabled: u32,
    // The format, attribute locations and divisors are fixed per array.
    // Optional inputs can still disappear when their stream is absent.
    pub vertex_hash: Option<(u32, u64)>,
    pub elements: Elements,
}
#[derive(Default)]
pub(super) struct Elements(bool);
impl Elements {
    /// GL retains this binding on the VAO. A recycled nonzero name can
    /// refer to a different allocation, so only skip empty-to-empty binds.
    pub(super) fn bind(&mut self, buffer: u32, bind: impl FnOnce(u32)) {
        if buffer != 0 || self.0 {
            bind(buffer);
            self.0 = buffer != 0;
        }
    }
}
pub(super) struct Cache {
    pub format: Format,
    pub arrays: Vec<Array>,
    programs: Vec<(i32, usize)>,
}
impl Cache {
    fn new(format: Format) -> Self {
        Self {
            format,
            arrays: Vec::new(),
            programs: Vec::new(),
        }
    }
    pub fn resolve(
        &mut self,
        program: i32,
        mut location: impl FnMut(&CStr) -> i32,
        create: impl FnOnce(&Format, &[i32]) -> u32,
    ) -> (&Format, &mut Array) {
        let index = if let Some(&(_, id)) = self.programs.iter().find(|(id, _)| *id == program) {
            id
        } else {
            let locations: Vec<_> = self
                .format
                .fields
                .iter()
                .map(|f| location(&f.name))
                .collect();
            let index = self
                .arrays
                .iter()
                .position(|vao| vao.locations == locations)
                .unwrap_or_else(|| {
                    let name = create(&self.format, &locations);
                    self.arrays.push(Array {
                        name,
                        locations,
                        enabled: 0,
                        vertex_hash: None,
                        elements: Elements::default(),
                    });
                    self.arrays.len() - 1
                });
            self.programs.push((program, index));
            index
        };
        (&self.format, &mut self.arrays[index])
    }
}

#[derive(Default)]
struct Registry {
    layouts: Vec<Cache>,
    positions: HashMap<CString, Layout>,
    current: Option<Layout>,
}
thread_local! { static REGISTRY:RefCell<Registry> = RefCell::default(); }

/// An index into this rendering thread's declarations, valid across shader
/// reloads. Driver state is dropped separately on context replacement.
#[derive(Clone, Copy)]
pub(crate) struct Layout(usize, PhantomData<Rc<()>>);
impl Layout {
    pub(crate) fn new(build: impl FnOnce(&mut Format)) -> Self {
        let mut format = Format::default();
        build(&mut format);
        REGISTRY.with_borrow_mut(|r| {
            let id = Self(r.layouts.len(), PhantomData);
            r.layouts.push(Cache::new(format));
            id
        })
    }

    pub(super) fn with<R>(self, draw: impl FnOnce(&mut Cache) -> R) -> R {
        REGISTRY.with_borrow_mut(|r| {
            r.current = Some(self);
            draw(&mut r.layouts[self.0])
        })
    }
}
pub(crate) fn positions(name: &CStr) -> Layout {
    if let Some(id) = REGISTRY.with_borrow(|r| r.positions.get(name).copied()) {
        return id;
    }
    let id = Layout::new(|f| f.float(name, 0, 3));
    REGISTRY.with_borrow_mut(|r| r.positions.insert(name.to_owned(), id));
    id
}
pub(crate) fn last_label() -> CString {
    REGISTRY.with_borrow(|r| {
        r.current
            .and_then(|i| r.layouts[i.0].format.fields.last())
            .map(|f| f.name.clone())
            .unwrap_or_default()
    })
}

pub(crate) fn relink() {
    REGISTRY.with_borrow_mut(|r| {
        for layout in &mut r.layouts {
            layout.programs.clear();
        }
    })
}
pub(super) fn clear(mut release: impl FnMut(u32)) {
    REGISTRY.with_borrow_mut(|r| {
        r.current = None;
        for layout in &mut r.layouts {
            layout.programs.clear();
            for a in layout.arrays.drain(..) {
                release(a.name)
            }
        }
    })
}

#[test]
fn attribute_streams_follow_bindings_and_skip_missing_data() {
    let mut layout = Format::default();
    layout.float_at(c"position", 0, 3, 8);
    layout.float(c"texcoord", 0, 2);
    layout.float(c"axis", 2, 3);
    let packed = Source::packed(33, 512, 20);
    let mut streams = [packed, Source::default(), Source::default()];
    assert_eq!(layout.fields[0].source(&streams), Some(packed));
    assert_eq!(layout.fields[1].source(&streams), Some(packed));
    assert_eq!(layout.fields[2].source(&streams[..1]), None);
    assert_eq!(layout.fields[2].source(&streams), None);
    streams[2] = Source::packed(28, 0, 0);
    assert_eq!(
        layout.fields[2].source(&streams),
        Some(Source::packed(28, 0, 12))
    );
    streams[2] = packed.at(u64::MAX);
    assert!(layout.fields[2].source(&streams).is_none());
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn array_draws_only_detach_elements_when_switching_from_indexed_draws() {
        let mut layout = Cache::new(Format::default());
        let (_, vao) = layout.resolve(78, |_| 0, |_, _| 22);
        let mut bound = Vec::new();
        for buffer in [0, 0, 4, 4, 6, 0, 0, 4] {
            vao.elements.bind(buffer, |name| bound.push(name));
        }
        assert_eq!(bound, [4, 4, 6, 0, 4]);
    }
    #[test]
    fn a_relink_resolves_new_locations_and_can_reuse_an_interface() {
        let id = Layout::new(|f| {
            f.float(c"position", 0, 3);
            f.float_at(c"tex", 0, 2, 12);
            f.float(c"instance", 1, 4);
            f.divisor(1, 1);
        });
        id.with(|cache| {
            let (format, first) =
                cache.resolve(14, |name| if name == c"tex" { -1 } else { 2 }, |_, _| 48);
            assert_eq!(format.divisors, [0, 1]);
            assert_eq!(first.locations, [2, -1, 2]);
            assert_eq!(cache.resolve(14, |_| panic!(), |_, _| panic!()).1.name, 48);
            assert_eq!(cache.resolve(15, |_| 1, |_, _| 52).1.name, 52);
        });
        relink();
        id.with(|c| assert_eq!(c.resolve(14, |_| 1, |_, _| panic!()).1.name, 52));
        let mut deleted = Vec::new();
        clear(|n| deleted.push(n));
        assert_eq!(deleted, [48, 52]);
        assert_eq!(id.with(|c| c.resolve(14, |_| 0, |_, _| 101).1.name), 101);
    }
}

/// A declaration is evaluated once on each rendering thread. Calls never
/// borrow the registry while the fields or offsets are being computed.
macro_rules! cached {
    ($builder:ident, $body:block) => {{
        thread_local! {
            static SLOT:std::cell::OnceCell<$crate::graphics::vertex_layout::Layout> =
                const {std::cell::OnceCell::new()};
        }
        SLOT.with(|slot| {
            *slot.get_or_init(|| $crate::graphics::vertex_layout::Layout::new(|$builder| $body))
        })
    }};
}
pub(crate) use cached;
