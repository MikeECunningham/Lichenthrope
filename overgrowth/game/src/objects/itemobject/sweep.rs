// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
//! Each callback can alter the world, so the body, velocity and asset
//! line count are sampled afresh at every step along the trajectory.
use super::*;

struct Item(Ptr);

impl motion::Sweep for Item {
    fn cooldown(&mut self, dt: f32, active: bool) -> f32 {
        unsafe {
            let delay = self.0.add(ITEM_OBJECT_CHAR_IMPACT_DELAY).cast::<f32>();
            let next = motion::cooldown(delay.read(), dt, active);
            delay.write(next);
            next
        }
    }

    fn inspect(&self) -> (usize, Vec3) {
        unsafe {
            let body = self.0.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>().read();
            if body.is_null()
                || self
                    .0
                    .add(ITEM_OBJECT_CHAR_IMPACT_DELAY)
                    .cast::<f32>()
                    .read()
                    != 0.
            {
                return (0, Vec3::ZERO);
            }
            let mut velocity = Vec3::ZERO;
            ffi::bullet_object_get_linear_velocity(body).store((&raw mut velocity).cast());
            let item = ffi::asset_ref_get(self.0.add(ITEM_OBJECT_ITEM_REF));
            (ffi::item_get_num_lines(item) as usize, velocity)
        }
    }

    fn contact(&mut self, line: i32, mut current: Matrix, mut sample: Matrix) {
        unsafe {
            item_object_check_thrown_collision_line(
                self.0,
                line,
                (&raw mut current).cast(),
                (&raw mut sample).cast(),
            );
        }
    }
}

pub(super) unsafe fn sample(item: Ptr, dt: f32, current: Matrix) {
    unsafe {
        let body = item.add(ITEM_OBJECT_BULLET_OBJECT).cast::<Ptr>().read();
        let active = !body.is_null() && ffi::bullet_object_is_active(body);
        let old = item.add(ITEM_OBJECT_OLD_TRANSFORM).cast::<Matrix>().read();
        motion::sweep(&mut Item(item), dt, active, old, current);
    }
}
