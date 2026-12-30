// Altered port of Bullet 2.89 btTriangleInfoMap.h.
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
use super::{Array, Map, Pointers, Raw, null_mut};
use crate::physics::{bullet_abi as bt_abi, game::ordinary};
use std::ffi::{CStr, c_char};

mod base {
    use super::*;
    bt_meta!("9btHashMapI9btHashInt14btTriangleInfoE");
}

bt_class!("17btTriangleInfoMap", base::INFO;4,[];
    0=>destroy,1=>dispose,2=>buffer_size,3=>serialize);

/// # Safety
/// Pass a live triangle mesh shape and its exclusive, empty information map.
pub unsafe fn generate_edge_info(shape: *mut u8, map: *mut u8) {
    unsafe { super::from_mesh(shape.cast(), map.cast()) }
}

pub fn new_info_map() -> *mut u8 {
    let p = ordinary::<Map>();
    unsafe {
        p.write(Map {
            table: VIRTUALS,
            heads: Array::default(),
            next: Array::default(),
            values: Array::default(),
            keys: Array::default(),
            convex: 0.,
            planar: 0.0001,
            equal: 0.0001 * 0.0001,
            distance: 0.1,
            max_angle: std::f32::consts::TAU,
            area: 0.0001 * 0.0001,
        });
    }
    p.cast()
}
unsafe extern "C" fn destroy(m: &mut Map) {
    unsafe {
        m.keys.clear();
        m.values.clear();
        m.next.clear();
        m.heads.clear();
    }
}
unsafe extern "C" fn dispose(m: *mut Map) {
    unsafe {
        destroy(&mut *m);
        bt_abi::delete(m.cast(), size_of::<Map>())
    }
}

// Bullet's interchange layout deliberately omits the maximum edge angle.
// The pointer tokens and the four payloads must be visited in SDK order.
#[repr(C)]
struct Record {
    heads: Raw,
    next: Raw,
    values: Raw,
    keys: Raw,
    limits: [f32; 5],
    counts: [i32; 4],
    padding: [u8; 4],
}
const _: () = assert!(size_of::<Record>() == 72);
extern "C" fn buffer_size(_: *const Map) -> i32 {
    size_of::<Record>() as i32
}
unsafe fn store<T>(stream: Raw, list: &Array<T>, tag: &CStr) -> Raw {
    if list.len == 0 {
        return null_mut();
    }
    unsafe {
        let data = list.data.cast();
        let id = bt_abi::unique(stream, data);
        if !id.is_null() {
            let (chunk, dest) = bt_abi::allocate(stream, size_of::<T>(), list.len);
            std::ptr::copy_nonoverlapping(list.data, dest.cast(), list.len as usize);
            bt_abi::finish(stream, chunk, tag.as_ptr(), b"ARAY", data);
        }
        id
    }
}
unsafe extern "C" fn serialize(m: &Map, output: *mut Record, stream: Raw) -> *const c_char {
    unsafe {
        output.write(Record {
            heads: store(stream, &m.heads, c"int"),
            next: store(stream, &m.next, c"int"),
            values: store(stream, &m.values, c"btTriangleInfoData"),
            keys: store(stream, &m.keys, c"int"),
            limits: [m.convex, m.planar, m.equal, m.distance, m.area],
            counts: [m.next.len, m.heads.len, m.values.len, m.keys.len],
            padding: [0; 4],
        });
    }
    c"btTriangleInfoMapData".as_ptr()
}
