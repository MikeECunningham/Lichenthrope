//! Shared simulation version of Data/Scripts/level.as SetAnimUpdateFreqs.
//!
//! The interval controls root motion and collision updates. A local display
//! camera (including a spectator, split view, or a free replay camera) must
//! never decide it. Sample the whole party before querying animation needs,
//! then distribute one budget across all the eligible characters.
use super::{
    MOVEMENT_OBJECT_AS_CONTEXT, MOVEMENT_OBJECT_CONTROLLED, MOVEMENT_OBJECT_POSITION, Ptr, Storage,
    c_text, ffi, movement_object_as_set_script_update_period, movement_object_query_int_function,
    movement_object_rigged_object,
};
use crate::objects::riggedobject::rigged_object_set_anim_update_period;
use crate::scripting::angelscript::asfuncs::{as_get_num_characters, as_read_character};
type Point = [f32; 3];

#[derive(Clone, Copy)]
struct Request {
    distance: f32,
    hz: f32,
    needs: i32,
}

impl Request {
    fn new(position: Point, party: &[Point], needs: i32) -> Self {
        let mut nearest = f32::INFINITY;
        for member in party {
            let [x, y, z] = std::array::from_fn(|i| position[i] - member[i]);
            nearest = nearest.min(x * x + y * y + z * z);
        }
        // When the last player has left the scene, use the farthest band.
        let distance = nearest.sqrt();
        let hz = (120.0 / (distance * 0.5).clamp(2.0, 32.0)).max(15.0);
        Self {
            distance,
            hz,
            needs,
        }
    }

    fn periods(self, scale: f32, tethered: bool) -> (i32, i32) {
        if tethered {
            return (2, 2);
        }
        let limit = if self.needs == 2 {
            4
        } else if self.distance < 10.0 {
            8
        } else {
            10
        };
        let period = (120.0 / (self.hz * scale)) as i32;
        (period.clamp(4, limit), 4)
    }
}

struct Actor {
    id: i32,
    index: i32,
    position: Point,
    request: Option<Request>,
}
impl Actor {
    // A query can run a mod. Resolve the scene slot again after it returns
    // instead of carrying a borrowed object across that callback.
    unsafe fn resolve(&self) -> Option<Ptr> {
        unsafe {
            if self.index >= as_get_num_characters() {
                return None;
            }
            let actor = as_read_character(self.index);
            (!actor.is_null()
                && ffi::object_get_id(actor) == self.id
                && !actor.add(MOVEMENT_OBJECT_CONTROLLED).cast::<bool>().read())
            .then_some(actor)
        }
    }
}

// Called on the scene thread in the same level Update as the original.
// SAFETY: AttachScenegraph has established the scene and the actor contexts.
pub(crate) unsafe extern "C" fn update(budget: f32) {
    unsafe {
        let count = as_get_num_characters();
        let mut party = Vec::new();
        let mut actors = Vec::new();
        for index in 0..count {
            let actor = as_read_character(index);
            if actor.is_null() {
                continue;
            }
            let position = actor
                .add(MOVEMENT_OBJECT_POSITION)
                .cast::<Point>()
                .read_unaligned();
            if actor.add(MOVEMENT_OBJECT_CONTROLLED).cast::<bool>().read() {
                party.push(position);
            } else {
                actors.push(Actor {
                    id: ffi::object_get_id(actor),
                    index,
                    position,
                    request: None,
                });
            }
        }
        let storage = std::pin::pin!(Storage::<32>::new(Some(crate::text::destroy)));
        let query =
            storage.create(|dst| crate::text::from_c(dst, c_text(c"int NeedsAnimFrames()")));
        // All rates lie in [15,60] and are binary32. Sum in binary64 so
        // actor storage order cannot move a period across a boundary.
        let mut total = 0.0f64;
        for slot in &mut actors {
            let Some(actor) = slot.resolve() else {
                continue;
            };
            let needs = movement_object_query_int_function(actor, query);
            if needs != 0 {
                let request = Request::new(slot.position, &party, needs);
                total += f64::from(request.hz);
                slot.request = Some(request);
            }
        }
        if total == 0.0 {
            return;
        }
        let scale = budget / total as f32;
        for slot in actors {
            let Some(request) = slot.request else {
                continue;
            };
            let Some(actor) = slot.resolve() else {
                continue;
            };
            let context = ffi::unique_ptr_get(actor.add(MOVEMENT_OBJECT_AS_CONTEXT));
            let tether = ffi::as_context_get_var_ptr(context, c_text(c"tether_id"));
            let tethered = !tether.is_null() && tether.cast::<i32>().read() != -1;
            let (animation, script) = request.periods(scale, tethered);
            let rig = movement_object_rigged_object(actor);
            if !rig.is_null() {
                rigged_object_set_anim_update_period(rig, animation);
            }
            movement_object_as_set_script_update_period(actor, script);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nearest_player_budgets_independently_of_camera_and_seat_order() {
        let a = [55., 3., 23.];
        let b = [40., 3., -128.];
        let actor = [39., 3., -127.];
        let first = Request::new(actor, &[a, b], 1);
        let second = Request::new(actor, &[b, a], 1);
        assert_eq!(first.hz, 60.0);
        assert_eq!(first.periods(1.0, false), (4, 4));
        assert_eq!(first.periods(0.2, false), (8, 4));
        assert_eq!(first.periods(0.2, false), second.periods(0.2, false));
        assert_eq!(first.periods(0.2, true), (2, 2));
        let far = Request::new(actor, &[], 1);
        assert_eq!(far.hz, 15.0);
        assert_eq!(far.periods(0.4, false), (10, 4));
        assert_eq!(Request::new(actor, &[a], 2).periods(0.2, false), (4, 4));
    }
}
