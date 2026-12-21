// Copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
//! Transfers always leave the render pass before recording a barrier.
//! The region's third coordinate addresses volume depth or array layers.
use super::*;
use images::{Storage, Texture, with_image};
use vk::{ImageLayout as Layout, ImageSubresourceLayers as Layers, Offset3D as Point};
const SRC: Layout = Layout::TRANSFER_SRC_OPTIMAL;
const DST: Layout = Layout::TRANSFER_DST_OPTIMAL;

enum Data {
    Pixels(u32, u32),
    Blocks(i32),
}

/// The source covers every GL row, but the alignment gaps need not
/// contain initialized bytes. The destination is the checked mapped range.
unsafe fn upload_pixels(
    info: formats::Format,
    extent: [u32; 3],
    format: u32,
    ty: u32,
    src: Ptr,
    dest: Ptr,
    bytes: usize,
) -> Option<()> {
    let transfer = info.transfer(format, ty, extent)?;
    if bytes != transfer.gpu_row * transfer.rows {
        return None;
    }
    let output =
        unsafe { std::slice::from_raw_parts_mut(dest.cast::<std::mem::MaybeUninit<u8>>(), bytes) };
    if transfer.pitch == transfer.row {
        transfer.upload(
            unsafe { std::slice::from_raw_parts(src, transfer.bytes) },
            output,
        );
    } else {
        for (row, dest) in output.chunks_exact_mut(transfer.gpu_row).enumerate() {
            let client =
                unsafe { std::slice::from_raw_parts(src.add(row * transfer.pitch), transfer.row) };
            transfer.upload(client, dest);
        }
    }
    Some(())
}

#[cfg(windows)]
fn direct_region(
    id: u32,
    level: i32,
    region: Option<([i32; 3], [i32; 3])>,
) -> Option<(formats::Format, [u32; 3], [u32; 3])> {
    let field = |key| dx::dx_level(id, level as u32, key);
    let full = [gl::TEXTURE_WIDTH, gl::TEXTURE_HEIGHT, gl::TEXTURE_DEPTH].map(field);
    let (at, extent) = region.map_or(([0; 3], full), |(at, size)| {
        (at.map(|v| v as u32), size.map(|v| v as u32))
    });
    if !(0..3).all(|i| extent[i] > 0 && at[i].saturating_add(extent[i]) <= full[i]) {
        return None;
    }
    Some((
        formats::Format::new(field(gl::TEXTURE_INTERNAL_FORMAT)),
        at,
        extent,
    ))
}

unsafe fn upload(id: u32, level: i32, offset: [i32; 3], size: [i32; 3], data: Data, src: Ptr) {
    #[cfg(windows)]
    if crate::globals::direct3d() {
        let Some((fmt, at, extent)) = direct_region(id, level, Some((offset, size))) else {
            return;
        };
        let bytes = fmt.size(extent) as usize;
        if fmt.compressed() != matches!(data, Data::Blocks(_))
            || matches!(data,Data::Blocks(n) if n<0 || (n as usize)<bytes)
        {
            return;
        }
        if !src.is_null() && fmt.compressed() {
            dx::upload(id, level as u32, at, extent, unsafe {
                std::slice::from_raw_parts(src, bytes)
            });
        } else {
            let mut gpu = vec![0; bytes];
            if !src.is_null()
                && let Data::Pixels(format, ty) = data
                && unsafe { upload_pixels(fmt, extent, format, ty, src, gpu.as_mut_ptr(), bytes) }
                    .is_none()
            {
                return;
            }
            dx::upload(id, level as u32, at, extent, &gpu);
        }
        return;
    }
    with_image(id, |t, s| {
        let Some(mut region) = readback::region(t, s, level, offset, size) else {
            warn("upload outside a single-sampled texture");
            return None;
        };
        let [w, h, d] = size.map(|v| v as u32);
        let bytes = s.format.size([w, h, d]);
        if s.format.compressed() != matches!(data, Data::Blocks(_))
            || matches!(data,Data::Blocks(n) if n<0 || (n as u64)<bytes)
        {
            warn("compressed data incompatible with the texture");
            return None;
        }
        let stage = staging::stage(bytes)?;
        unsafe {
            if src.is_null() {
                stage.address().write_bytes(0, bytes as usize);
            } else if let Data::Pixels(format, ty) = data {
                upload_pixels(
                    s.format,
                    [w, h, d],
                    format,
                    ty,
                    src,
                    stage.address(),
                    bytes as usize,
                )?;
            } else {
                std::ptr::copy_nonoverlapping(src, stage.address(), bytes as usize);
            }
        }
        region.buffer_offset = stage.offset;
        let sub = region.image_subresource;
        let range = s.range(sub.mip_level, 1, sub.base_array_layer, sub.layer_count);
        vk_draw::end_pass();
        s.transition(range, DST);
        let buffer = stage.buffer();
        backend::record_draw(|dev, _, cmd, _| unsafe {
            dev.cmd_copy_buffer_to_image(cmd, buffer, s.image, DST, &[region]);
        });
        s.transition(range, s.rest);
        uploaded(bytes);
        Some(())
    });
}

pub(crate) unsafe fn vkgl_texture_sub_image2_d(
    id: u32,
    level: i32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    format: u32,
    ty: u32,
    data: Ptr,
) {
    unsafe {
        upload(
            id,
            level,
            [x, y, 0],
            [w, h, 1],
            Data::Pixels(format, ty),
            data,
        )
    }
}
pub(crate) unsafe fn vkgl_texture_sub_image3_d(
    id: u32,
    level: i32,
    x: i32,
    y: i32,
    z: i32,
    w: i32,
    h: i32,
    d: i32,
    format: u32,
    ty: u32,
    data: Ptr,
) {
    unsafe {
        upload(
            id,
            level,
            [x, y, z],
            [w, h, d],
            Data::Pixels(format, ty),
            data,
        )
    }
}
pub(crate) unsafe fn vkgl_compressed_texture_sub_image2_d(
    id: u32,
    level: i32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    _: u32,
    length: i32,
    data: Ptr,
) {
    unsafe { upload(id, level, [x, y, 0], [w, h, 1], Data::Blocks(length), data) }
}
pub(crate) unsafe fn vkgl_compressed_texture_sub_image3_d(
    id: u32,
    level: i32,
    x: i32,
    y: i32,
    z: i32,
    w: i32,
    h: i32,
    d: i32,
    _: u32,
    length: i32,
    data: Ptr,
) {
    unsafe { upload(id, level, [x, y, z], [w, h, d], Data::Blocks(length), data) }
}

unsafe fn download(
    id: u32,
    level: i32,
    region: Option<([i32; 3], [i32; 3])>,
    layout: Option<(u32, u32)>,
    cap: i32,
    dst: Ptr,
) {
    if dst.is_null() || cap <= 0 {
        return;
    }
    let capacity = cap as usize;
    #[cfg(windows)]
    if crate::globals::direct3d() {
        unsafe { dst.write_bytes(0, capacity) };
        let Some((fmt, at, extent)) = direct_region(id, level, region) else {
            return;
        };
        if fmt.compressed() != layout.is_none() {
            return;
        }
        let mut gpu = vec![0; fmt.size(extent) as usize];
        if dx::read(id, level as u32, at, extent, &mut gpu) {
            let out = unsafe { std::slice::from_raw_parts_mut(dst, capacity) };
            if let Some((format, ty)) = layout {
                if let Some(transfer) = fmt.transfer(format, ty, extent) {
                    transfer.readback(&gpu, out);
                }
            } else {
                let n = capacity.min(gpu.len());
                out[..n].copy_from_slice(&gpu[..n]);
            }
        }
        return;
    }
    let ok = with_image(id, |t, s| {
        if s.format.compressed() != layout.is_none() {
            return None;
        }
        let (mip, _) = t.subresource(level, 0)?;
        let (offset, extent) = region.unwrap_or_else(|| {
            let mut size = s.dimensions_at(mip);
            if !s.volume {
                size[2] = t.layers;
            }
            ([0; 3], size.map(|n| n as i32))
        });
        let mut valid = None;
        readback::copy(t, s, level, offset, extent, |src, bytes| unsafe {
            if let Some((format, ty)) = layout {
                // A GL readback zeroes row gaps and any unused capacity.
                dst.write_bytes(0, capacity);
                if let Some(transfer) = s.format.transfer(format, ty, extent.map(|n| n as u32)) {
                    transfer.readback(
                        std::slice::from_raw_parts(src, bytes as usize),
                        std::slice::from_raw_parts_mut(dst, capacity),
                    );
                }
            } else {
                let n = (bytes as usize).min(capacity);
                std::ptr::copy_nonoverlapping(src, dst, n);
                dst.add(n).write_bytes(0, capacity - n);
            }
            valid = Some(());
        });
        valid
    });
    if ok.is_none() {
        unsafe { dst.write_bytes(0, capacity) };
    }
}
pub(crate) unsafe fn vkgl_get_texture_sub_image(
    id: u32,
    level: i32,
    x: i32,
    y: i32,
    z: i32,
    w: i32,
    h: i32,
    d: i32,
    format: u32,
    ty: u32,
    capacity: i32,
    dst: Ptr,
) {
    unsafe {
        download(
            id,
            level,
            Some(([x, y, z], [w, h, d])),
            Some((format, ty)),
            capacity,
            dst,
        )
    }
}
pub(crate) unsafe fn vkgl_get_texture_image(
    id: u32,
    level: i32,
    format: u32,
    ty: u32,
    capacity: i32,
    dst: Ptr,
) {
    unsafe { download(id, level, None, Some((format, ty)), capacity, dst) }
}
pub(crate) unsafe fn vkgl_get_compressed_texture_image(
    id: u32,
    level: i32,
    capacity: i32,
    dst: Ptr,
) {
    unsafe { download(id, level, None, None, capacity, dst) }
}

fn subresource(s: &Storage, level: u32, layer: u32, count: u32) -> Layers {
    Layers {
        aspect_mask: s.aspect,
        mip_level: level,
        base_array_layer: layer,
        layer_count: count,
    }
}
fn corners([x, y, x1, y1]: [i32; 4]) -> [Point; 2] {
    [Point { x, y, z: 0 }, Point { x: x1, y: y1, z: 1 }]
}
fn blit(src: vk::Image, dst: vk::Image, region: vk::ImageBlit, linear: bool) {
    let filter = if linear {
        vk::Filter::LINEAR
    } else {
        vk::Filter::NEAREST
    };
    backend::record_draw(|dev, _, cmd, _| unsafe {
        dev.cmd_blit_image(cmd, src, SRC, dst, DST, &[region], filter)
    });
}
pub(crate) fn vkgl_generate_texture_mipmap(id: u32) {
    #[cfg(windows)]
    if crate::globals::direct3d() {
        return dx::dx_mips(id);
    }
    with_image(id, |t, s| {
        if t.levels < 2 {
            return None;
        }
        if s.format.compressed() || s.samples > 1 {
            warn("mipmaps on a compressed or multisampled texture");
            return None;
        }
        let linear = s.format.color()
            && backend::format_features(s.format.raw)
                .contains(vk::FormatFeatureFlags::SAMPLED_IMAGE_FILTER_LINEAR);
        let range = |mip| s.range(mip, 1, t.layer, t.layers);
        let sub = |mip| subresource(s, mip, t.layer, t.layers);
        let offsets = |mip| {
            let [x, y, z] = s.dimensions_at(mip).map(|v| v as i32);
            [Point::default(), Point { x, y, z }]
        };
        vk_draw::end_pass();
        for dst in t.level + 1..t.level + t.levels {
            let src = dst - 1;
            s.transition(range(src), SRC);
            s.transition(range(dst), DST);
            let region = vk::ImageBlit::default()
                .src_subresource(sub(src))
                .src_offsets(offsets(src))
                .dst_subresource(sub(dst))
                .dst_offsets(offsets(dst));
            blit(s.image, s.image, region, linear);
            s.transition(range(src), s.rest);
        }
        s.transition(range(t.level + t.levels - 1), s.rest);
        Some(())
    });
}

struct Region<'a> {
    t: &'a Texture,
    s: &'a Storage,
    level: u32,
    layer: u32,
    rect: [i32; 4],
}
impl<'a> Region<'a> {
    fn get(t: &'a Texture, s: &'a Storage, level: i32, layer: i32, rect: [i32; 4]) -> Option<Self> {
        let (level, layer) = t.subresource(level, layer)?;
        let [w, h, _] = s.dimensions_at(level);
        let [x, y, x1, y1] = rect;
        if x == x1
            || y == y1
            || x < 0
            || y < 0
            || x1 < 0
            || y1 < 0
            || x.max(x1) > w as i32
            || y.max(y1) > h as i32
        {
            return None;
        }
        Some(Self {
            t,
            s,
            level,
            layer,
            rect,
        })
    }
    fn sub(&self) -> Layers {
        subresource(self.s, self.level, self.layer, 1)
    }
    fn transition(&self, layout: Layout) {
        self.s
            .transition(self.s.range(self.level, 1, self.layer, 1), layout);
    }
    fn size(&self) -> [i32; 2] {
        let [x, y, x1, y1] = self.rect;
        [x1 - x, y1 - y]
    }
    fn origin(&self) -> Point {
        Point {
            x: self.rect[0],
            y: self.rect[1],
            z: 0,
        }
    }
    fn view(&self) -> Option<vk::ImageView> {
        self.t.level_view(self.s, self.level, self.layer)
    }
}

fn copy(src: Region<'_>, dst: Region<'_>, depth: bool, linear: bool) -> Option<()> {
    if std::ptr::eq(src.s, dst.s) && src.level == dst.level && src.layer == dst.layer {
        return None;
    }
    if depth != src.s.format.depth() || depth != dst.s.format.depth() || dst.s.samples != 1 {
        return None;
    }
    let [w, h] = src.size();
    if src.s.samples > 1 && (dst.size() != [w, h] || w <= 0 || h <= 0) {
        return None;
    }
    if src.s.samples > 1 && depth {
        if src.rect != dst.rect {
            return None;
        }
        let (sv, dv) = (src.view()?, dst.view()?);
        let resolve = if backend::vk_backend_depth_resolve_modes()
            & vk::ResolveModeFlags::MAX.as_raw()
            != 0
        {
            vk::ResolveModeFlags::MAX
        } else {
            vk::ResolveModeFlags::SAMPLE_ZERO
        };
        let layout = Layout::DEPTH_STENCIL_ATTACHMENT_OPTIMAL;
        src.transition(layout);
        dst.transition(layout);
        let a = vk::RenderingAttachmentInfo::default()
            .image_view(sv)
            .image_layout(layout)
            .resolve_mode(resolve)
            .resolve_image_view(dv)
            .resolve_image_layout(layout)
            .load_op(vk::AttachmentLoadOp::LOAD)
            .store_op(vk::AttachmentStoreOp::STORE);
        let rect = vk::Rect2D {
            offset: vk::Offset2D {
                x: src.rect[0],
                y: src.rect[1],
            },
            extent: vk::Extent2D {
                width: w as u32,
                height: h as u32,
            },
        };
        let info = vk::RenderingInfo::default()
            .layer_count(1)
            .render_area(rect)
            .depth_attachment(&a);
        backend::record_draw(|dev, _, cmd, _| unsafe {
            dev.cmd_begin_rendering(cmd, &info);
            dev.cmd_end_rendering(cmd)
        });
    } else {
        src.transition(SRC);
        dst.transition(DST);
        if src.s.samples > 1 {
            let region = vk::ImageResolve::default()
                .src_subresource(src.sub())
                .src_offset(src.origin())
                .dst_subresource(dst.sub())
                .dst_offset(dst.origin())
                .extent(vk::Extent3D {
                    width: w as u32,
                    height: h as u32,
                    depth: 1,
                });
            backend::record_draw(|dev, _, cmd, _| unsafe {
                dev.cmd_resolve_image(cmd, src.s.image, SRC, dst.s.image, DST, &[region])
            });
        } else {
            let region = vk::ImageBlit::default()
                .src_subresource(src.sub())
                .src_offsets(corners(src.rect))
                .dst_subresource(dst.sub())
                .dst_offsets(corners(dst.rect));
            blit(src.s.image, dst.s.image, region, linear && !depth);
        }
    }
    src.transition(src.s.rest);
    dst.transition(dst.s.rest);
    Some(())
}
pub(crate) fn vkgl_blit(
    src: u32,
    sl: i32,
    sa: i32,
    sr: [i32; 4],
    dst: u32,
    dl: i32,
    da: i32,
    dr: [i32; 4],
    depth: bool,
    linear: bool,
) {
    #[cfg(windows)]
    if crate::globals::direct3d() {
        return dx::dx_blit(
            &dx::Attachment {
                texture: src,
                mip: sl,
                layer: sa,
            },
            &sr,
            &dx::Attachment {
                texture: dst,
                mip: dl,
                layer: da,
            },
            &dr,
            depth.into(),
            linear.into(),
        );
    }
    vk_draw::end_pass();
    let valid = with_image(src, |t, s| {
        let a = Region::get(t, s, sl, sa, sr)?;
        with_image(dst, |t, s| {
            copy(a, Region::get(t, s, dl, da, dr)?, depth, linear)
        })
    });
    if valid.is_none() {
        warn("unsupported blit or rectangle outside image");
    }
}
pub(crate) fn vkgl_blit_to_swapchain(src: u32, dst: vk::Image, width: u32, height: u32) {
    with_image(src, |t, s| {
        let range = s.range(t.level, 1, t.layer, 1);
        let [w, h, _] = s.dimensions_at(t.level);
        let region = vk::ImageBlit::default()
            .src_subresource(subresource(s, t.level, t.layer, 1))
            .src_offsets(corners([0, 0, w as i32, h as i32]))
            .dst_subresource(subresource(s, 0, 0, 1))
            .dst_offsets(corners([0, height as i32, width as i32, 0]));
        s.transition(range, SRC);
        blit(s.image, dst, region, w != width || h != height);
        s.transition(range, s.rest);
        Some(())
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    // The same upload function used for mapped GPU staging. Initialize the
    // whole destination with canaries to catch partial writes and overruns.
    fn convert(internal: u32, format: u32, ty: u32, size: [u32; 3], src: &[u8]) -> Vec<u8> {
        let f = formats::Format::new(internal);
        let n = f.size(size) as usize;
        assert_eq!(f.transfer(format, ty, size).unwrap().bytes, src.len());
        let mut out = vec![0x69; n + 16];
        unsafe {
            upload_pixels(
                f,
                size,
                format,
                ty,
                src.as_ptr().cast_mut(),
                out.as_mut_ptr(),
                n,
            )
        }
        .unwrap();
        assert_eq!(&out[n..], &[0x69; 16]);
        out.truncate(n);
        out
    }
    #[test]
    fn upload_rgb_skips_row_padding_and_fills_missing_alpha() {
        let bytes = convert(
            gl::RGB8,
            gl::BGR,
            gl::UNSIGNED_BYTE,
            [1, 2, 1],
            &[3, 2, 1, 0xa5, 6, 5, 4],
        );
        assert_eq!(bytes, [1, 2, 3, 255, 4, 5, 6, 255]);
        let bytes = convert(
            gl::RGBA8,
            gl::BGRA,
            gl::UNSIGNED_INT_8_8_8_8,
            [1, 1, 1],
            &[4, 1, 2, 3],
        );
        assert_eq!(bytes, [1, 2, 3, 4]);
    }

    #[test]
    fn reference_pixel_transfers() {
        // Optional vectors emitted directly by the source engine's codec.
        let Some(path) = std::env::var_os("LICH_PIXEL_REFERENCE") else {
            return;
        };
        let data = std::fs::read(path).unwrap();
        let mut input = &data[..];
        let mut cases = 0;
        while !input.is_empty() {
            let head: [u32; 9] = std::array::from_fn(|_| {
                u32::from_le_bytes(input.split_off(..4).unwrap().try_into().unwrap())
            });
            let [internal, client, ty, w, h, d, n, bytes, capacity] = head;
            let src = input.split_off(..n as usize).unwrap();
            let expected = input.split_off(..bytes as usize).unwrap();
            let back = input.split_off(..capacity as usize).unwrap();
            let got = convert(internal, client, ty, [w, h, d], src);
            assert_eq!(got, expected, "upload case {cases}, {head:?}");
            let mut result = vec![0; capacity as usize];
            let format = formats::Format::new(internal);
            let layout = format.transfer(client, ty, [w, h, d]).unwrap();
            assert!(layout.readback(&got, &mut result));
            assert_eq!(result, back, "readback case {cases}, {head:?}");
            cases += 1;
        }
        assert!(cases > 1000);
        println!(
            "{cases} source pixel uploads and readbacks matched, {} bytes",
            data.len()
        );
    }
}
