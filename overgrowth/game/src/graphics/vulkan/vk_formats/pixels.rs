// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
use super::{Encoding, Format, gl, report};
use half::f16;
use std::mem::MaybeUninit;

#[derive(Copy, Clone)]
struct Client {
    component: u32,
    width: usize,
    // Map each stored component to a canonical RGBA index, including
    // packed 8:8:8:8 byte order, once per transfer.
    order: [usize; 4],
    channels: usize,
    integer: bool,
}
impl Client {
    fn new(format: u32, component: u32) -> Option<Self> {
        let channels = match format {
            gl::RED | gl::RED_INTEGER | gl::DEPTH_COMPONENT => 1,
            gl::RG | gl::RG_INTEGER => 2,
            gl::RGB | gl::BGR => 3,
            gl::RGBA | gl::BGRA | gl::RGBA_INTEGER => 4,
            _ => return None,
        };
        let integer = matches!(format, gl::RED_INTEGER | gl::RG_INTEGER | gl::RGBA_INTEGER);
        let width = match component {
            gl::UNSIGNED_BYTE
            | gl::BYTE
            | gl::UNSIGNED_INT_8_8_8_8
            | gl::UNSIGNED_INT_8_8_8_8_REV => 1,
            gl::UNSIGNED_SHORT | gl::SHORT | gl::HALF_FLOAT => 2,
            gl::UNSIGNED_INT | gl::INT | gl::FLOAT => 4,
            _ => return None,
        };
        let mut order = if matches!(format, gl::BGRA | gl::BGR) {
            [2, 1, 0, 3]
        } else {
            [0, 1, 2, 3]
        };
        if component == gl::UNSIGNED_INT_8_8_8_8 {
            order[..channels].reverse()
        }
        Some(Self {
            component,
            width,
            order,
            channels,
            integer,
        })
    }
    fn bytes(self) -> usize {
        self.channels * self.width
    }
    fn unorm8(self) -> bool {
        matches!(
            self.component,
            gl::UNSIGNED_BYTE | gl::UNSIGNED_INT_8_8_8_8 | gl::UNSIGNED_INT_8_8_8_8_REV
        )
    }
    fn copy(self, dst: Format) -> bool {
        if self.order != [0, 1, 2, 3] || self.channels != dst.channels as usize {
            return false;
        }
        match dst.encoding {
            Encoding::Unorm8 => self.unorm8(),
            Encoding::Uint => matches!(self.component, gl::UNSIGNED_INT | gl::INT),
            Encoding::Float => self.component == gl::FLOAT,
            Encoding::Unorm16 => self.component == gl::UNSIGNED_SHORT,
            _ => false,
        }
    }
}

fn short(p: &[u8]) -> u16 {
    u16::from_le_bytes([p[0], p[1]])
}
fn word(p: &[u8]) -> u32 {
    u32::from_le_bytes([p[0], p[1], p[2], p[3]])
}
fn half_value(p: &[u8]) -> f32 {
    let h = short(p);
    // Preserve the payload bit pattern of a signalling NaN on widening.
    if h & 0x7fff > 0x7c00 {
        f32::from_bits((u32::from(h & 0x8000) << 16) | 0x7f800000 | (u32::from(h & 0x3ff) << 13))
    } else {
        f16::from_bits(h).to_f32()
    }
}
fn half_bits(v: f32) -> u16 {
    if v.is_nan() {
        ((v.to_bits() >> 16) as u16 & 0x8000) | 0x7e00
    } else {
        f16::from_f32(v).to_bits()
    }
}
fn unorm(value: f32, max: f32) -> u32 {
    (value.clamp(0., 1.) * max + 0.5) as u32
}

fn float_in(ty: u32, src: &[u8]) -> f32 {
    match ty {
        gl::UNSIGNED_BYTE | gl::UNSIGNED_INT_8_8_8_8 | gl::UNSIGNED_INT_8_8_8_8_REV => {
            f32::from(src[0]) / 255.
        }
        gl::BYTE => (f32::from(src[0] as i8) / 127.).max(-1.),
        gl::UNSIGNED_SHORT => f32::from(short(src)) / 65535.,
        gl::HALF_FLOAT => half_value(src),
        gl::FLOAT => f32::from_bits(word(src)),
        _ => 0.,
    }
}
fn integer_in(ty: u32, src: &[u8]) -> u32 {
    match ty {
        gl::UNSIGNED_BYTE => u32::from(src[0]),
        gl::UNSIGNED_SHORT => u32::from(short(src)),
        gl::UNSIGNED_INT | gl::INT => word(src),
        _ => 0,
    }
}
fn float_out(ty: u32, value: f32) -> u32 {
    match ty {
        gl::UNSIGNED_BYTE | gl::UNSIGNED_INT_8_8_8_8 | gl::UNSIGNED_INT_8_8_8_8_REV => {
            unorm(value, 255.)
        }
        gl::UNSIGNED_SHORT => unorm(value, 65535.),
        gl::HALF_FLOAT => u32::from(half_bits(value)),
        gl::FLOAT => value.to_bits(),
        _ => 0,
    }
}

pub(in crate::graphics::vulkan) struct Transfer {
    format: Format,
    client: Client,
    pub rows: usize,
    pub pitch: usize,
    pub bytes: usize,
    pub row: usize,
    pub gpu_row: usize,
    copy: bool,
}
impl Format {
    pub fn transfer(self, format: u32, ty: u32, [w, h, d]: [u32; 3]) -> Option<Transfer> {
        let Some(client) = Client::new(format, ty).filter(|c| {
            !self.compressed() && self.stride != 0 && c.integer == (self.encoding == Encoding::Uint)
        }) else {
            report(
                "pixel format/type not converted",
                [self.raw.as_raw() as u32, format, ty],
            );
            return None;
        };
        if w == 0 || h == 0 || d == 0 {
            return None;
        }
        let rows = (h as usize).checked_mul(d as usize)?;
        let row = (w as usize).checked_mul(client.bytes())?;
        let pitch = row.checked_next_multiple_of(4)?;
        let bytes = pitch.checked_mul(rows - 1)?.checked_add(row)?;
        let gpu_row = (w as usize).checked_mul(self.stride as usize)?;
        if bytes > isize::MAX as usize || gpu_row.checked_mul(rows)? > isize::MAX as usize {
            return None;
        }
        Some(Transfer {
            format: self,
            client,
            rows,
            row,
            pitch,
            bytes,
            gpu_row,
            copy: client.copy(self),
        })
    }
}
impl Transfer {
    /// The last GL row need not have padding. Uploads never read alignment
    /// gaps, which may be uninitialized. The staging slice is write-only.
    pub fn upload(&self, src: &[u8], dst: &mut [MaybeUninit<u8>]) {
        let client = self.client;
        let gpu = self.format;
        if self.copy {
            dst.write_copy_of_slice(src);
            return;
        }
        if client.unorm8()
            && gpu.encoding == Encoding::Unorm8
            && gpu.channels == 4
            && client.channels >= 3
        {
            let [r, g, b, a] = client.order;
            // For packed formats order can be a nontrivial permutation. The
            // reverse map gives source indices for canonical output channels.
            let mut inverse = [0; 4];
            for (i, ch) in [r, g, b, a].into_iter().enumerate() {
                inverse[ch] = i
            }
            let [r, g, b, a] = inverse;
            for (s, d) in src
                .chunks_exact(client.channels)
                .zip(dst.chunks_exact_mut(4))
            {
                d.write_copy_of_slice(&[
                    s[r],
                    s[g],
                    s[b],
                    if client.channels == 3 { 255 } else { s[a] },
                ]);
            }
            return;
        }
        for (s, d) in src
            .chunks_exact(client.bytes())
            .zip(dst.chunks_exact_mut(gpu.stride as usize))
        {
            if client.integer {
                let mut values = [0, 0, 0, 1u32];
                for (&idx, channel) in client.order.iter().zip(s.chunks_exact(client.width)) {
                    values[idx] = integer_in(client.component, channel);
                }
                for (v, out) in values.iter().zip(d.chunks_exact_mut(4)) {
                    out.write_copy_of_slice(&v.to_le_bytes());
                }
            } else {
                let mut values = [0., 0., 0., 1.];
                for (&idx, channel) in client.order.iter().zip(s.chunks_exact(client.width)) {
                    values[idx] = float_in(client.component, channel);
                }
                let size = (gpu.stride / gpu.channels) as usize;
                for (v, out) in values.into_iter().zip(d.chunks_exact_mut(size)) {
                    let bits = match gpu.encoding {
                        Encoding::Unorm8 => unorm(v, 255.),
                        Encoding::Unorm16 => unorm(v, 65535.),
                        Encoding::Float => v.to_bits(),
                        Encoding::Half => u32::from(half_bits(v)),
                        Encoding::Depth24 => unorm(v, 16777215.),
                        _ => unreachable!(),
                    };
                    out.write_copy_of_slice(&bits.to_le_bytes()[..size]);
                }
            }
        }
    }

    /// Callers preinitialize the entire requested capacity to zero,
    /// including row gaps and any suffix beyond the requested image.
    pub fn readback(&self, src: &[u8], dst: &mut [u8]) -> bool {
        if self.bytes > dst.len() || self.rows * self.gpu_row > src.len() {
            report(
                "readback buffer too small",
                [self.format.raw.as_raw() as u32, self.client.component, 0],
            );
            return false;
        }
        if self.copy && self.pitch == self.row {
            dst[..self.bytes].copy_from_slice(&src[..self.bytes]);
            return true;
        }
        let client = self.client;
        let gpu = self.format;
        let size = (gpu.stride / gpu.channels) as usize;
        for (src, dst) in src
            .chunks_exact(self.gpu_row)
            .take(self.rows)
            .zip(dst.chunks_mut(self.pitch))
        {
            if self.copy {
                dst[..self.row].copy_from_slice(src);
                continue;
            }
            for (s, d) in src
                .chunks_exact(gpu.stride as usize)
                .zip(dst[..self.row].chunks_exact_mut(client.bytes()))
            {
                let mut values = [
                    0,
                    0,
                    0,
                    if client.integer {
                        1
                    } else {
                        float_out(client.component, 1.)
                    },
                ];
                for (out, channel) in values.iter_mut().zip(s.chunks_exact(size)) {
                    if client.integer {
                        *out = word(channel);
                        continue;
                    }
                    let f = match gpu.encoding {
                        Encoding::Unorm8 => f32::from(channel[0]) / 255.,
                        Encoding::Unorm16 => f32::from(short(channel)) / 65535.,
                        Encoding::Half => half_value(channel),
                        Encoding::Depth24 => (word(channel) & 0xffffff) as f32 / 16777215.,
                        Encoding::Float => f32::from_bits(word(channel)),
                        _ => unreachable!(),
                    };
                    *out = float_out(client.component, f);
                }
                for (&index, channel) in client.order.iter().zip(d.chunks_exact_mut(client.width)) {
                    channel.copy_from_slice(&values[index].to_le_bytes()[..client.width]);
                }
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn half_precision_round_trip_and_nan_policy() {
        for h in 0..=u16::MAX {
            let value = super::half_value(&h.to_le_bytes());
            let expected = if h & 0x7fff > 0x7c00 {
                h & 0x8000 | 0x7e00
            } else {
                h
            };
            assert_eq!(super::half_bits(value), expected);
        }
    }
}
