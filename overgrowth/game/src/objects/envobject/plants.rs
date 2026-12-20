//! Plant sway determines when an environment object retires from the
//! scene update list. An incorrect retirement can move a weapon or an
//! actor into an already visited slot. Keep the spring on the fixed clock.
use super::*;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Eq, PartialEq, Debug)]
pub(crate) struct Motion {
    shake: u32,
    angle: [u32; 3],
    velocity: [u32; 3],
    active: bool,
}

unsafe fn component(object: Ptr) -> Ptr {
    unsafe { ffi::unique_ptr_get(object.add(ENV_OBJECT_PLANT_COMPONENT)) }
}

impl Motion {
    unsafe fn read(plant: Ptr) -> Self {
        unsafe {
            Self {
                shake: plant.add(PLANT_COMPONENT_PLANT_SHAKE).cast::<u32>().read(),
                angle: plant.add(PLANT_COMPONENT_ANGLE).cast::<[u32; 3]>().read(),
                velocity: plant.add(PLANT_COMPONENT_ANG_VEL).cast::<[u32; 3]>().read(),
                active: plant.add(PLANT_COMPONENT_WAS_ACTIVE).cast::<bool>().read(),
            }
        }
    }
    pub(crate) unsafe fn capture(object: Ptr) -> Option<Self> {
        unsafe {
            let plant = component(object);
            (!plant.is_null()).then(|| Self::read(plant))
        }
    }

    pub(crate) fn words(&self) -> [u32; 8] {
        [
            self.shake,
            self.angle[0],
            self.angle[1],
            self.angle[2],
            self.velocity[0],
            self.velocity[1],
            self.velocity[2],
            self.active.into(),
        ]
    }

    unsafe fn apply(&self, plant: Ptr) {
        unsafe {
            plant
                .add(PLANT_COMPONENT_PLANT_SHAKE)
                .cast::<u32>()
                .write(self.shake);
            plant
                .add(PLANT_COMPONENT_ANGLE)
                .cast::<[u32; 3]>()
                .write(self.angle);
            plant
                .add(PLANT_COMPONENT_ANG_VEL)
                .cast::<[u32; 3]>()
                .write(self.velocity);
            plant
                .add(PLANT_COMPONENT_WAS_ACTIVE)
                .cast::<bool>()
                .write(self.active);
            // Redraw any cached transform from the discarded future.
            // The renderer owns the pivot, hull cache and this dirty bit.
            plant
                .add(PLANT_COMPONENT_NEEDS_SET_INACTIVE)
                .cast::<bool>()
                .write(true);
        }
    }
    pub(crate) unsafe fn restore(&self, object: Ptr) -> Result<(), &'static str> {
        unsafe {
            let plant = component(object);
            if plant.is_null() {
                return Err("retired plant component");
            }
            self.apply(plant);
            Ok(())
        }
    }
}

pub(super) unsafe fn moving(plant: Ptr) -> bool {
    unsafe {
        plant.add(PLANT_COMPONENT_PLANT_SHAKE).cast::<f32>().read() > 0.0001
            || view::Components::<3>::load(plant.add(PLANT_COMPONENT_ANGLE)).length_squared()
                > 0.0001
    }
}

/// Only the scene pass can retire motion in a recorded simulation.
pub(super) unsafe fn advance(plant: Ptr) -> bool {
    unsafe {
        let active = moving(plant);
        let was = plant
            .add(PLANT_COMPONENT_WAS_ACTIVE)
            .cast::<bool>()
            .replace(active);
        if was && !active {
            plant
                .add(PLANT_COMPONENT_NEEDS_SET_INACTIVE)
                .cast::<bool>()
                .write(true);
            plant
                .add(PLANT_COMPONENT_PLANT_SHAKE)
                .cast::<f32>()
                .write(0.);
        }
        active
    }
}

type V = view::Components<3>;

pub(super) unsafe fn integrate(plant: Ptr, dt: f32) {
    unsafe {
        let angle = plant.add(PLANT_COMPONENT_ANGLE);
        let velocity = plant.add(PLANT_COMPONENT_ANG_VEL);
        let shake = plant.add(PLANT_COMPONENT_PLANT_SHAKE).cast::<f32>();
        let v = V::load(velocity);
        let mut next = V::load(angle).add(v.mul(V::splat(dt)));
        let length = next.length_squared().sqrt();
        if length > 0.5 {
            next = next.div(V::splat(length)).mul(V::splat(0.5));
        }
        next.store(angle);
        let spring = next.mul(V::splat(dt)).mul(V::splat(20.));
        v.sub(spring).mul(V::splat(0.99)).store(velocity);
        *shake *= 0.99;
    }
}

pub(super) unsafe fn impact(plant: Ptr, position: Ptr, velocity: Ptr) {
    unsafe {
        let mut normal = V::splat(0.);
        crate::math::values::normalize((&raw mut normal).cast(), position);
        let delta = normal.cross(V::load(velocity)).mul(V::splat(0.01));
        let angular = plant.add(PLANT_COMPONENT_ANG_VEL);
        delta.add(V::load(angular)).store(angular);
        let shake = plant.add(PLANT_COMPONENT_PLANT_SHAKE).cast::<f32>();
        *shake = (*shake + delta.length_squared().sqrt()).min(1.);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contact_replayed_from_a_moving_spring_has_the_same_clamped_angle() {
        let mut storage = [0usize; 8];
        let plant = storage.as_mut_ptr().cast();
        let mut pos = [1f32, 0., 0.];
        let mut vel = [0f32, 0., 100.];
        unsafe {
            impact(plant, pos.as_mut_ptr().cast(), vel.as_mut_ptr().cast());
            let before = Motion::read(plant);
            assert_eq!(before.shake, 1f32.to_bits());
            assert_eq!(before.velocity[1], (-1f32).to_bits());
            let step = || {
                integrate(plant, 1.);
                Motion::read(plant)
            };
            let first = step();
            assert_eq!(first.angle[1], (-0.5f32).to_bits());
            before.apply(plant);
            assert_eq!(step(), first);
        }
    }
    #[test]
    fn rewind_around_sleep_repeats_membership_without_render_dependencies() {
        let mut storage = [0usize; 8];
        let plant = storage.as_mut_ptr().cast();
        unsafe {
            let initial = Motion {
                shake: (0.000105f32).to_bits(),
                angle: [0; 3],
                velocity: [0; 3],
                active: true,
            };
            initial.apply(plant);
            let play = |draws| {
                let mut frames = Vec::new();
                for _ in 0..10 {
                    let before = Motion::read(plant);
                    for _ in 0..draws {
                        let _ = moving(plant);
                        let _ = plant_component_needs_set_inactive(plant);
                    }
                    assert_eq!(Motion::read(plant), before);
                    if !advance(plant) {
                        break;
                    }
                    plant_component_update(plant, 1. / 120.);
                    frames.push(Motion::read(plant));
                }
                frames
            };
            let expected = play(0);
            assert!((1..10).contains(&expected.len()));
            assert_eq!(Motion::read(plant).shake, 0);
            initial.apply(plant);
            assert_eq!(play(4), expected);
        }
    }
}
