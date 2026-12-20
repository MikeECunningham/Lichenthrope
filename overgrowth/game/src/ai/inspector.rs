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
//! Altered Rust translation of the filter and vector operations used by
//! Overgrowth's mesh inspector. Keep the inline filter's saved layout.
use crate::Ptr;
type V = [f32; 3];

#[repr(C)]
struct Filter {
    costs: [f32; 64],
    include: u16,
    exclude: u16,
}

pub(crate) unsafe fn dt_query_filter_set_area_cost(p: Ptr, i: i32, value: f32) {
    if (0..64).contains(&i) {
        unsafe { (*p.cast::<Filter>()).costs[i as usize] = value }
    }
}
pub(crate) unsafe fn dt_query_filter_get_include_flags(p: Ptr) -> u16 {
    unsafe { (*p.cast::<Filter>()).include }
}
pub(crate) unsafe fn dt_query_filter_get_exclude_flags(p: Ptr) -> u16 {
    unsafe { (*p.cast::<Filter>()).exclude }
}
pub(crate) unsafe fn dt_vcopy(to: Ptr, from: Ptr) {
    unsafe { to.cast::<V>().write(from.cast::<V>().read()) }
}
pub(crate) unsafe fn dt_vsub(to: Ptr, l: Ptr, r: Ptr) {
    unsafe {
        let a = l.cast::<V>().read();
        let b = r.cast::<V>().read();
        to.cast::<V>().write(std::array::from_fn(|i| a[i] - b[i]))
    }
}
pub(crate) unsafe fn dt_vdot(l: Ptr, r: Ptr) -> f32 {
    unsafe {
        let a = l.cast::<V>().read();
        let b = r.cast::<V>().read();
        a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
    }
}
pub(crate) unsafe fn dt_vmad(to: Ptr, l: Ptr, r: Ptr, t: f32) {
    unsafe {
        let a = l.cast::<V>().read();
        let b = r.cast::<V>().read();
        to.cast::<V>()
            .write(std::array::from_fn(|i| a[i] + b[i] * t))
    }
}
