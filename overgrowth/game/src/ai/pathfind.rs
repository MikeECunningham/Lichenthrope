//! AI/pathfind from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: pathfind.cpp
//      Developer: Wolfire Games LLC
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
//
//
//   Copyright 2022 Wolfire Games LLC
//
//   Licensed under the Apache License, Version 2.0 (the "License");
//   you may not use this file except in compliance with the License.
//   You may obtain a copy of the License at
//
//       http://www.apache.org/licenses/LICENSE-2.0
//
//   Unless required by applicable law or agreed to in writing, software
//   distributed under the License is distributed on an "AS IS" BASIS,
//   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//   See the License for the specific language governing permissions and
//   limitations under the License.
//
//-----------------------------------------------------------------------------

use crate::{Ptr, view};

const NAV_PATH_WAYPOINTS: usize = 0;
const NAV_PATH_FLAGS: usize = 24;
// NavPath::NumPoints
pub(crate) unsafe extern "C" fn nav_path_num_points(this: Ptr) -> u64 {
    unsafe { view::elements::<12>(this.add(NAV_PATH_WAYPOINTS)).len() }
}

pub(crate) unsafe extern "C" fn point_count(this: Ptr) -> i32 {
    i32::try_from(unsafe { nav_path_num_points(this) }).unwrap_or(i32::MAX)
}
pub(crate) unsafe extern "C" fn point(this: Ptr, index: i32) -> view::Components<3> {
    unsafe { nav_path_get_point(this, index as u64) }
}
pub(crate) unsafe extern "C" fn flag(this: Ptr, index: i32) -> u8 {
    unsafe { nav_path_get_flag(this, index as u64) }
}

// NavPath::GetPoint
pub(crate) unsafe extern "C" fn nav_path_get_point(this: Ptr, which: u64) -> view::Components<3> {
    unsafe {
        let points = view::elements::<12>(this.add(NAV_PATH_WAYPOINTS));
        if which >= points.len() {
            return view::Components([0.; 3]);
        }
        view::Components::load(points.get(which))
    }
}

// NavPath::GetFlag
pub(crate) unsafe extern "C" fn nav_path_get_flag(this: Ptr, which: u64) -> u8 {
    unsafe {
        let flags = view::elements::<1>(this.add(NAV_PATH_FLAGS));
        if which >= flags.len() {
            return 0;
        }
        *flags.get(which)
    }
}

// The flag vector is not always the same length as the waypoint vector.
// Move both owners independently and leave the source destructible.
const SUCCESS: usize = 48;
const WAYPOINTS: view::vector::Ops = view::vector::Ops::plain(12);
const FLAGS: view::vector::Ops = view::vector::Ops::plain(1);
pub(crate) unsafe fn take_path(dst: Ptr, src: Ptr) {
    unsafe {
        for at in [NAV_PATH_WAYPOINTS, NAV_PATH_FLAGS] {
            view::owners::take(dst.add(at), src.add(at));
        }
        *dst.add(SUCCESS) = *src.add(SUCCESS);
    }
}
pub(crate) unsafe fn copy_path(dst: Ptr, src: Ptr) {
    unsafe {
        WAYPOINTS.init_copy(dst.add(NAV_PATH_WAYPOINTS), src.add(NAV_PATH_WAYPOINTS));
        FLAGS.init_copy(dst.add(NAV_PATH_FLAGS), src.add(NAV_PATH_FLAGS));
        *dst.add(SUCCESS) = *src.add(SUCCESS);
    }
}
pub(crate) unsafe fn assign_path(dst: Ptr, src: Ptr) -> Ptr {
    unsafe {
        if dst != src {
            WAYPOINTS.assign(dst.add(NAV_PATH_WAYPOINTS), src.add(NAV_PATH_WAYPOINTS));
            FLAGS.assign(dst.add(NAV_PATH_FLAGS), src.add(NAV_PATH_FLAGS));
            *dst.add(SUCCESS) = *src.add(SUCCESS);
        }
    }
    dst
}
