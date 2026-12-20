//
// Copyright (c) 2009-2010 Mikko Mononen memon@inside.org
//
// This software is provided 'as-is', without any express or implied
// warranty.  In no event will the authors be held liable for any damages
// arising from the use of this software.
// Permission is granted to anyone to use this software for any purpose,
// including commercial applications, and to alter it and redistribute it
// freely, subject to the following restrictions:
// 1. The origin of this software must not be misrepresented; you must not
//    claim that you wrote the original software. If you use this software
//    in a product, an acknowledgment in the product documentation would be
//    appreciated but is not required.
// 2. Altered source versions must be plainly marked as such, and must not be
//    misrepresented as being the original software.
// 3. This notice may not be removed or altered from any source distribution.
//
//! ABI for editor surface bounds and import / timing diagnostics.
//! The Rust bake itself uses owned buffers and explicit grid dimensions.
// Altered Rust translation of the Recast bounds, allocation and log APIs.
use crate::Ptr;

pub(super) unsafe fn bounds(points: Ptr, count: i32, low: Ptr, high: Ptr) {
    let (mut a, mut b) = ([0.; 3], [0.; 3]);
    if !points.is_null() && count > 0 {
        let verts =
            unsafe { std::slice::from_raw_parts(points.cast::<[f32; 3]>(), count as usize) };
        a = verts[0];
        b = verts[0];
        for v in &verts[1..] {
            for i in 0..3 {
                a[i] = a[i].min(v[i]);
                b[i] = b[i].max(v[i]);
            }
        }
    }
    unsafe {
        low.cast::<[f32; 3]>().write_unaligned(a);
        high.cast::<[f32; 3]>().write_unaligned(b);
    }
}
pub(super) unsafe fn grid_size(low: Ptr, high: Ptr, size: f32, width: Ptr, depth: Ptr) {
    unsafe {
        let a = low.cast::<[f32; 3]>().read_unaligned();
        let b = high.cast::<[f32; 3]>().read_unaligned();
        width
            .cast::<i32>()
            .write(((b[0] - a[0]) / size + 0.5) as i32);
        depth
            .cast::<i32>()
            .write(((b[2] - a[2]) / size + 0.5) as i32);
    }
}

const LOG_ENABLED: usize = 8;
macro_rules! logger {
    ($name:ident $(, $arg:ident : $ty:ty)*) => {
        pub(super) unsafe fn $name(ctx: Ptr, kind: u32, format: Ptr, $($arg: $ty),*) {
            unsafe {
                if ctx.is_null() || !ctx.add(LOG_ENABLED).cast::<bool>().read() {
                    return;
                }
                let mut buffer = [0u8;512];
                let len = libc::snprintf(buffer.as_mut_ptr().cast(), buffer.len(), format.cast(), $($arg),*);
                if len >= 0 {
                    crate::dispatch::tools::rc_log(ctx, kind, buffer.as_mut_ptr(), len.min(511));
                }
            }
        }
    }
}
logger!(message);
logger!(message_path,path:Ptr);
logger!(message_time,t:f64);
logger!(message_stage,name:Ptr,t:f64,pct:f64);
