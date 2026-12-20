// Altered Rust port of Bullet 2.89 InplaceSolverIslandCallback.
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
//! Hold the pointer vectors across steps, but never retain ownership of a
//! body or constraint. The caller's solveGroup callback is synchronous.
use super::{Ptr, quick_sort, solver_range};
type Submit = extern "C" fn(Ptr, *mut Ptr, i32, *mut Ptr, i32, *mut Ptr, i32);

#[repr(C)]
pub(in super::super) struct Tags {
    pub(in super::super) a: i32,
    pub(in super::super) b: i32,
}
impl Tags {
    fn island(self) -> i32 {
        if self.a >= 0 { self.a } else { self.b }
    }
}
type Tag = extern "C" fn(Ptr) -> Tags;

#[derive(Default)]
pub(in super::super) struct Queue {
    sorted: Vec<Ptr>,
    bodies: Vec<Ptr>,
    contacts: Vec<Ptr>,
    joints: Vec<Ptr>,
    tag: Option<Tag>,
}
fn base(data: &mut [Ptr]) -> *mut Ptr {
    if data.is_empty() {
        std::ptr::null_mut()
    } else {
        data.as_mut_ptr()
    }
}
unsafe fn append(to: &mut Vec<Ptr>, p: *const Ptr, n: i32) {
    if n > 0 {
        // SAFETY: Bullet lends its input pointer spans to processIsland
        // only through the synchronous callback. Copy the selected span.
        to.extend_from_slice(unsafe { std::slice::from_raw_parts(p, n as usize) });
    }
}
impl Queue {
    fn clear(&mut self) {
        self.bodies.clear();
        self.contacts.clear();
        self.joints.clear();
    }
    fn flush(&mut self, context: Ptr, submit: Submit) {
        // Bullet calls solveGroup once more after the last island even when
        // the previous group flushed exactly at the end of the input.
        submit(
            context,
            base(&mut self.bodies),
            self.bodies.len() as i32,
            base(&mut self.contacts),
            self.contacts.len() as i32,
            base(&mut self.joints),
            self.joints.len() as i32,
        );
        self.clear();
    }
}
#[unsafe(no_mangle)]
pub(in super::super) extern "C" fn lich_bt_queue_create() -> *mut Queue {
    Box::into_raw(Box::default())
}
#[unsafe(no_mangle)]
pub(in super::super) unsafe extern "C" fn lich_bt_queue_destroy(q: *mut Queue) {
    // SAFETY: created once by the native world, released by its destructor.
    unsafe { drop(Box::from_raw(q)) };
}
#[unsafe(no_mangle)]
pub(in super::super) unsafe extern "C" fn lich_bt_queue_reset(
    q: &mut Queue,
    constraints: *const Ptr,
    n: i32,
    tags: Tag,
) {
    q.clear();
    q.sorted.clear();
    q.tag = Some(tags);
    unsafe { append(&mut q.sorted, constraints, n) };
    quick_sort(&mut q.sorted, |a, b| tags(a).island() < tags(b).island());
}
#[unsafe(no_mangle)]
pub(in super::super) unsafe extern "C" fn lich_bt_queue_add(
    q: &mut Queue,
    context: Ptr,
    submit: Submit,
    id: i32,
    minimum: i32,
    bodies: *mut Ptr,
    n: i32,
    contacts: *mut Ptr,
    m: i32,
) {
    let Some(tag) = q.tag else { return };
    let pending = (q.contacts.len() + q.joints.len()) as i32;
    let range = solver_range(q.sorted.len() as i32, id, minimum, pending, m, |i| {
        tag(q.sorted[i as usize]).island()
    });
    let start = range.start.max(0) as usize;
    let selected = &mut q.sorted[start..start + range.count as usize];
    if range.immediate != 0 {
        submit(context, bodies, n, contacts, m, base(selected), range.count);
        return;
    }
    unsafe {
        append(&mut q.bodies, bodies, n);
        append(&mut q.contacts, contacts, m);
    }
    q.joints.extend_from_slice(selected);
    if range.flush != 0 {
        q.flush(context, submit);
    }
}
#[unsafe(no_mangle)]
pub(in super::super) extern "C" fn lich_bt_queue_finish(
    q: &mut Queue,
    context: Ptr,
    submit: Submit,
) {
    q.flush(context, submit);
    q.sorted.clear();
    q.tag = None;
}
