//! Rendering may occur zero or many times between ticks. Keep the displayed
//! pose only within Engine::Draw, including all split-screen views. Do not
//! dispatch editor, collision or script notifications for presentation.
use super::*;
use crate::objects::{
    envobject::{DisplayBounds, env_object_update_bounding_sphere},
    object::DisplayPose,
    riggedobject,
};
use std::cell::RefCell;

pub(super) unsafe fn update(graph: Ptr) {
    unsafe {
        let actors = view::elements::<8>(graph.add(SCENE_GRAPH_MOVEMENT_OBJECTS));
        for i in 0..actors.len() {
            let actor = actors.get(i).cast::<Ptr>().read();
            if !actor.is_null() {
                riggedobject::follow(ffi::movement_object_rigged_object(actor));
            }
        }
    }
}

struct Saved {
    id: i32,
    ptr: Ptr,
    pose: DisplayPose,
    bounds: Option<DisplayBounds>,
}
struct Frame {
    graph: Ptr,
    saved: Vec<Saved>,
}
thread_local! {
    static STACK: RefCell<Vec<Frame>> = const { RefCell::new(Vec::new()) };
}

#[must_use]
pub(crate) struct Drawing(*const Ptr);

impl Drawing {
    pub(crate) unsafe fn enter(scene_slot: *const Ptr) -> Option<Self> {
        if !fixed_mounts() {
            return None;
        }
        let graph = unsafe { scene_slot.read() };
        STACK.with_borrow_mut(|s| {
            s.push(Frame {
                graph,
                saved: Vec::new(),
            })
        });
        Some(Self(scene_slot))
    }
}

impl Drop for Drawing {
    fn drop(&mut self) {
        let frame = STACK.with_borrow_mut(|s| s.pop().unwrap());
        if frame.saved.is_empty() || frame.graph != unsafe { self.0.read() } {
            return;
        }
        for saved in frame.saved.into_iter().rev() {
            unsafe {
                if object(frame.graph, saved.id) == saved.ptr {
                    saved.pose.restore(saved.ptr);
                    if let Some(bounds) = saved.bounds {
                        bounds.restore(saved.ptr);
                    }
                }
            }
        }
    }
}

pub(crate) unsafe fn preview(obj: Ptr, position: Ptr, rotation: Ptr) {
    unsafe {
        let ready = STACK.with_borrow_mut(|frames| {
            let frame = frames.last_mut()?;
            if frame.graph.is_null() {
                return None;
            }
            let start = frame.saved.len();
            let mut queue = vec![obj];
            while let Some(ptr) = queue.pop() {
                let id = ffi::object_get_id(ptr);
                if object(frame.graph, id) != ptr {
                    frame.saved.truncate(start);
                    return None;
                }
                let kind = ffi::object_get_type(ptr);
                frame.saved.push(Saved {
                    bounds: (kind == ENV_OBJECT).then(|| DisplayBounds::capture(ptr)),
                    id,
                    ptr,
                    pose: DisplayPose::capture(ptr),
                });
                let node = Node {
                    id,
                    object: ptr,
                    kind,
                };
                queue.extend(node.children().map(|(child, _)| child));
            }
            Some(start)
        });
        if let Some(start) = ready {
            crate::objects::object::object_set_translation_rotation_fast(obj, position, rotation);
            if is_group(obj) {
                group::group_propagate_transforms_down_fast(obj, true);
            }
            STACK.with_borrow(|frames| {
                for saved in &frames.last().unwrap().saved[start..] {
                    if saved.bounds.is_some() {
                        env_object_update_bounding_sphere(saved.ptr);
                    }
                }
            });
        }
    }
}
