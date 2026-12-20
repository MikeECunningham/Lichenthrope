//! Bind the generated SDL event stream to the same Rust transitions used
//! by the game. These C entry points exist only in the reference driver.
#![allow(unused_imports, dead_code)]
type Ptr = *mut u8;
#[path = "../../game/src/user_input/devices.rs"]
mod devices;
#[path = "../../game/src/diagnostics.rs"]
mod diagnostics;
use devices::*;

macro_rules! adapter {
    ($($entry:ident => $call:ident ($($arg:ident:$ty:ty),*) $(-> $ret:ty)?;)*) => {$(
        #[unsafe(no_mangle)]
        extern "C" fn $entry($($arg:$ty),*) $(-> $ret)? {
            $call($($arg),*)
        }
    )*};
}
adapter! {
    lich_key_event => key_event(s:&mut Status,down:bool,menu:bool,delay:&mut f32);
    lich_key_text => key_text(q:&mut [u8;256],n:&mut i32,key:i32,name:u8,shift:bool);
    lich_key_repeat => key_repeat(held:bool,delay:&mut f32,step:f32)->u32;
    lich_pad_depth => pad_depth(v:f32,d:f32)->f32;
    lich_pad_change => pad_change(axis:i32,v:f32,d:f32,held:&mut bool,serial:&mut u64,last:&mut u64,depth:&mut f32)->bool;
    lich_mouse_change => mouse_change(press:bool,now:u32,double:&mut bool,down:&mut i32,time:&mut i32,clicks:&mut i32);
    lich_mouse_frame => mouse_frame(double:&mut [bool;11],down:&mut [i32;11],delta:&mut [i32;2],x:&mut i32,y:&mut i32);
}
#[unsafe(no_mangle)]
unsafe extern "C" fn lich_key_query(
    ctx: Ptr,
    get: unsafe extern "C" fn(Ptr, i32) -> *const Status,
    scan: extern "C" fn(i32) -> i32,
    mode: u32,
    request: u32,
    key: i32,
    combo: i32,
    raw: bool,
    edge: bool,
) -> bool {
    key_query(
        Query {
            mode,
            request,
            key,
            combo,
            raw,
            edge,
        },
        |i| unsafe { get(ctx, i).as_ref().copied() },
        |c| scan(c),
    )
}
#[unsafe(no_mangle)]
unsafe extern "C" fn lich_pad_record(out: *mut PadPress, n: &mut usize, i: u32, a: i32, v: f32) {
    unsafe { pad_record(out, n, i, a, v) }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn lich_key_record(
    out: *mut KeyPress,
    n: &mut usize,
    i: &mut u16,
    key: u32,
    scan: u32,
    m: u16,
) {
    unsafe { key_record(out, n, i, key, scan, m) }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn lich_mouse_record(out: *mut Button, n: &mut usize, i: &mut u16, b: i32) {
    unsafe { mouse_record(out, n, i, b) }
}
